//! Per-file generation cache (PLAN_MIGRATION.md phase 7): the code of a page or a component is generated again only
//! when what it depends on changed; otherwise the text generated last time is reused. Pages and components are the
//! expensive files (everything else in `codegen::all_files` is regenerated every time). The result is byte-identical
//! to a full generation (test `cached_generation_is_byte_identical_after_random_edits`).
//!
//! What a page's or component's file depends on is summed up in a fingerprint:
//! - the **context**: the whole project except the widget trees (`Page.root`, `Component.root`): theme, app state,
//!   data types, settings, custom code, every page's name, route, params, state, app bar…;
//! - the **outline** of every widget tree of the project: each widget whole (kind, id, name, children, actions,
//!   animations, inspector, bindings, `spec`…) except a few appearance props (`cosmetic`) that only the widget's own
//!   file reads. Generators look into other trees (an action targets a widget of another page, query cache ids,
//!   Font Awesome, blur hash, child slots…), so every file depends on every outline;
//! - the file's **own tree** whole: its outline plus its appearance props.
//! So changing a colour, a size, a padding or (without translations) a text regenerates one file; anything else in a
//! tree regenerates every page and component, as before.
//!
//! The appearance props left out of the outlines are only read for the widget being written: no code that walks the
//! project's trees (`.pages` / `.components` / `app::find_node` / `inspector_export::nodes`: icons, `spec`,
//! bindings, cached images, auto size and gradients, kinds, ids, names, actions, queries, children) reads them.
//! Texts (`text`, `hint`, `label`) are only left out when the project isn't translated: `localization::expression`
//! looks a text up among every text of the project.
//!
//! The fingerprints cost a pass over the project (a serde serializer that hashes instead of writing text), much less
//! than generating it again (`cargo test gen_cache_timing -- --ignored --nocapture`). Files to make are made in
//! parallel.
use crate::export::codegen::CodeFile;
use crate::core::model::{Component, Page, Project};
use serde::ser::{self, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

/// The generated files of the last generations, by page or component (component?, id): when each was last used, and
/// its last few versions (the fingerprint each was made from, and the file), newest first. Several versions so that
/// undo/redo, or two copies of a project generated in turn (the editor and an agent's copy), keep their files.
#[derive(Default)]
struct Cache {
    clock: u64,
    entries: HashMap<(bool, u64), (u64, Vec<(u128, CodeFile)>)>,
}
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);
const VERSIONS: usize = 8;
/// More pages and components than this (many projects in one process: the tests) and the least recently used half
/// is forgotten.
const MAX_FILES: usize = 4096;

thread_local! {
    static DISABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// How many files the last `tree_files` of this thread made (not taken from the cache).
    static LAST_MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many page and component files the last generation on this thread made instead of reusing them.
#[cfg(any(test, feature = "test-support"))]
pub fn last_made() -> usize {
    LAST_MADE.with(|m| m.get())
}

/// Run `f` without the cache on this thread: every page and component generated from scratch (tests, measures).
#[cfg(any(test, feature = "test-support"))]
pub fn without<R>(f: impl FnOnce() -> R) -> R {
    let before = DISABLED.with(|d| d.replace(true));
    let r = f();
    DISABLED.with(|d| d.set(before));
    r
}

/// Forget every cached file.
#[allow(dead_code)]
pub fn clear() {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The code of every page then every component, in project order, reusing the files whose fingerprint didn't change.
/// The files to make are made in parallel.
pub fn tree_files(project: &Project) -> (Vec<CodeFile>, Vec<CodeFile>) {
    let jobs: Vec<Job> = project.pages.iter().map(Job::Page).chain(project.components.iter().map(Job::Component)).collect();
    let cached = !DISABLED.with(|d| d.get());
    let keys = if cached { fingerprints(project) } else { vec![] };
    let mut files: Vec<Option<CodeFile>> = vec![None; jobs.len()];
    if cached {
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(cache) = cache.as_mut() {
            cache.clock += 1;
            let clock = cache.clock;
            for (i, job) in jobs.iter().enumerate() {
                if let Some((used, versions)) = cache.entries.get_mut(&job.id()) {
                    if let Some(at) = versions.iter().position(|(key, _)| *key == keys[i]) {
                        // The version used goes first: the last ones used are the ones kept.
                        let version = versions.remove(at);
                        files[i] = Some(version.1.clone());
                        versions.insert(0, version);
                        *used = clock;
                    }
                }
            }
        }
    }
    let missing: Vec<usize> = (0..jobs.len()).filter(|i| files[*i].is_none()).collect();
    LAST_MADE.with(|m| m.set(missing.len()));
    for (i, file) in generate(project, &jobs, &missing) {
        files[i] = Some(file);
    }
    if cached && !missing.is_empty() {
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let cache = cache.get_or_insert_with(Cache::default);
        cache.clock += 1;
        let clock = cache.clock;
        for &i in &missing {
            let (used, versions) = cache.entries.entry(jobs[i].id()).or_default();
            *used = clock;
            versions.insert(0, (keys[i], files[i].clone().unwrap()));
            versions.truncate(VERSIONS);
        }
        // The least recently used files go first.
        if cache.entries.len() > MAX_FILES {
            let mut used: Vec<u64> = cache.entries.values().map(|(used, _)| *used).collect();
            used.sort_unstable();
            let keep_from = used[cache.entries.len() - MAX_FILES / 2];
            cache.entries.retain(|_, (used, _)| *used >= keep_from);
        }
    }
    let mut files = files.into_iter().map(Option::unwrap);
    let pages = files.by_ref().take(project.pages.len()).collect();
    (pages, files.collect())
}

#[derive(Clone, Copy)]
enum Job<'a> {
    Page(&'a Page),
    Component(&'a Component),
}

impl Job<'_> {
    fn id(&self) -> (bool, u64) {
        match self {
            Job::Page(p) => (false, p.id),
            Job::Component(c) => (true, c.id),
        }
    }
    fn make(&self, project: &Project) -> CodeFile {
        match self {
            Job::Page(p) => crate::export::codegen::page_file(project, p),
            Job::Component(c) => crate::export::codegen::component_file(project, c),
        }
    }
}

/// The files of `which`, made on several threads when there are several (each file is independent of the others).
fn generate(project: &Project, jobs: &[Job], which: &[usize]) -> Vec<(usize, CodeFile)> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(which.len()).min(8);
    if threads <= 1 {
        return which.iter().map(|&i| (i, jobs[i].make(project))).collect();
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, CodeFile)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut done = vec![];
            loop {
                let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&i) = which.get(n) else { break };
                done.push((i, jobs[i].make(project)));
            }
            done
        })).collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out
}

/// One fingerprint per page then per component (see the module doc).
fn fingerprints(project: &Project) -> Vec<u128> {
    let texts = crate::localization::codes(project).len() == 1 && crate::core::project_setting::lang::TRANSLATIONS.rows(project).is_empty();
    let mut shell = Fp::new(Mode::Shell, texts);
    let _ = project.serialize(&mut shell);
    let trees: Vec<(u128, u128)> = project.pages.iter().map(|p| tree(&p.root, texts)).chain(project.components.iter().map(|c| tree(&c.root, texts))).collect();
    let mut all = H::new(1);
    all.wide(shell.main.finish());
    all.word(texts as u64);
    for (outline, _) in &trees { all.wide(*outline); }
    let all = all.finish();
    let ids = project.pages.iter().map(|p| (false, p.id)).chain(project.components.iter().map(|c| (true, c.id)));
    ids.zip(&trees).map(|((component, id), (_, own))| {
        let mut h = H::new(2);
        h.wide(all);
        h.word(component as u64);
        h.word(id);
        h.wide(*own);
        h.finish()
    }).collect()
}

/// A fingerprint of the whole project (everything it serializes): what a view computed from it can be kept by.
pub fn project_fingerprint(project: &Project) -> u128 {
    let mut fp = Fp::new(Mode::Tree, false);
    let _ = project.serialize(&mut fp);
    let mut h = H::new(5);
    h.wide(fp.main.finish());
    h.wide(fp.cosmetic.finish());
    h.finish()
}

/// A widget tree's (outline, appearance props) hashes.
fn tree(root: &crate::core::model::Node, texts: bool) -> (u128, u128) {
    let mut fp = Fp::new(Mode::Tree, texts);
    let _ = root.serialize(&mut fp);
    (fp.main.finish(), fp.cosmetic.finish())
}

/// The props of a widget only its own file reads (its appearance; see the module doc), and its texts when `texts`
/// (the project isn't translated).
fn cosmetic(key: &str, texts: bool) -> bool {
    match key {
        "style" | "color" | "fill" | "border_color" | "border_width" | "radius" | "elevation" | "gradient" | "gradient_to"
        | "width_mode" | "width" | "height_mode" | "height" | "padding" | "main_axis" | "cross_axis" | "spacing" | "align"
        | "text_align" | "font_size" | "bold" | "italic" | "underline" | "icon_size" | "image_fit" | "max_lines" | "opacity" => true,
        "text" | "hint" | "label" => texts,
        _ => false,
    }
}

/// A fast 128-bit hash of a stream of 64-bit words (two lanes of folded multiplications, wyhash style). Not meant
/// against an attacker: only to tell a project's versions apart (a collision would reuse a stale file, ≈ 2⁻¹²⁸).
#[derive(Clone, Copy)]
struct H {
    a: u64,
    b: u64,
}

const K1: u64 = 0x9E37_79B9_7F4A_7C15;
const K2: u64 = 0xC2B2_AE3D_27D4_EB4F;
const K3: u64 = 0x1656_67B1_9E37_79F9;

#[inline]
fn fold(x: u64, k: u64) -> u64 {
    let r = (x as u128) * (k as u128);
    (r as u64) ^ ((r >> 64) as u64)
}

impl H {
    fn new(seed: u64) -> H {
        H { a: K3 ^ seed, b: K1.wrapping_add(seed) }
    }
    #[inline]
    fn word(&mut self, w: u64) {
        self.a = fold(self.a ^ w, K1);
        self.b = fold(self.b.rotate_left(23) ^ w, K2).wrapping_add(w);
    }
    fn wide(&mut self, w: u128) {
        self.word(w as u64);
        self.word((w >> 64) as u64);
    }
    /// Bytes, with their length first.
    fn bytes(&mut self, bytes: &[u8]) {
        self.word(bytes.len() as u64);
        let mut chunks = bytes.chunks_exact(8);
        for c in &mut chunks {
            self.word(u64::from_le_bytes(c.try_into().unwrap()));
        }
        let rest = chunks.remainder();
        if !rest.is_empty() {
            let mut last = [0u8; 8];
            last[..rest.len()].copy_from_slice(rest);
            self.word(u64::from_le_bytes(last));
        }
    }
    fn finish(&self) -> u128 {
        ((fold(self.a ^ K2, K3) as u128) << 64) | fold(self.b ^ self.a.rotate_left(32), K1) as u128
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// The project without its widget trees.
    Shell,
    /// A widget tree, appearance props apart.
    Tree,
}

#[derive(Clone, Copy, PartialEq)]
enum Frame {
    Other,
    /// A Page or a Component, in `Mode::Shell`: its `root` is left out.
    Holder,
    Node,
    /// A widget's own props, in `Mode::Tree`: appearance props go to the second hash.
    Props,
}

/// A serde serializer that hashes what it is given (no text is written): every value with a type tag, strings and
/// lists with their length, struct fields with their name, so two different values never give the same stream.
struct Fp {
    main: H,
    cosmetic: H,
    mode: Mode,
    texts: bool,
    to_cosmetic: bool,
    next_props: bool,
    frames: Vec<Frame>,
    /// Props also treated as appearance props (tests: proof that the random edits notice a wrong list).
    #[cfg(test)]
    extra: Vec<String>,
}

impl Fp {
    fn new(mode: Mode, texts: bool) -> Fp {
        Fp {
            main: H::new(3), cosmetic: H::new(4), mode, texts, to_cosmetic: false, next_props: false, frames: vec![],
            #[cfg(test)]
            extra: tests::EXTRA_COSMETIC.with(|e| e.borrow().clone()),
        }
    }
    fn h(&mut self) -> &mut H {
        if self.to_cosmetic { &mut self.cosmetic } else { &mut self.main }
    }
    fn tag(&mut self, t: u8) {
        self.h().word(t as u64);
    }
    fn value(&mut self, t: u8, v: u64) {
        let h = self.h();
        h.word(t as u64);
        h.word(v);
    }
    fn bytes(&mut self, t: u8, b: &[u8]) {
        let h = self.h();
        h.word(t as u64);
        h.bytes(b);
    }
    fn is_cosmetic(&self, frame: Frame, key: &str) -> bool {
        #[cfg(test)]
        if self.extra.iter().any(|e| e == key) { return true; }
        frame == Frame::Props && cosmetic(key, self.texts)
    }
}

#[derive(Debug)]
struct FpError;
impl std::fmt::Display for FpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("fingerprint") }
}
impl std::error::Error for FpError {}
impl ser::Error for FpError {
    fn custom<T: std::fmt::Display>(_: T) -> Self { FpError }
}

type R = Result<(), FpError>;

impl<'a> ser::Serializer for &'a mut Fp {
    type Ok = ();
    type Error = FpError;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, v: bool) -> R { self.value(1, v as u64); Ok(()) }
    fn serialize_i8(self, v: i8) -> R { self.serialize_i64(v as i64) }
    fn serialize_i16(self, v: i16) -> R { self.serialize_i64(v as i64) }
    fn serialize_i32(self, v: i32) -> R { self.serialize_i64(v as i64) }
    fn serialize_i64(self, v: i64) -> R { self.value(2, v as u64); Ok(()) }
    fn serialize_u8(self, v: u8) -> R { self.serialize_u64(v as u64) }
    fn serialize_u16(self, v: u16) -> R { self.serialize_u64(v as u64) }
    fn serialize_u32(self, v: u32) -> R { self.serialize_u64(v as u64) }
    fn serialize_u64(self, v: u64) -> R { self.value(3, v); Ok(()) }
    fn serialize_f32(self, v: f32) -> R { self.value(4, v.to_bits() as u64); Ok(()) }
    fn serialize_f64(self, v: f64) -> R { self.value(5, v.to_bits()); Ok(()) }
    fn serialize_char(self, v: char) -> R { self.value(6, v as u64); Ok(()) }
    fn serialize_str(self, v: &str) -> R { self.bytes(7, v.as_bytes()); Ok(()) }
    fn serialize_bytes(self, v: &[u8]) -> R { self.bytes(8, v); Ok(()) }
    fn serialize_none(self) -> R { self.tag(9); Ok(()) }
    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> R { self.tag(10); v.serialize(self) }
    fn serialize_unit(self) -> R { self.tag(11); Ok(()) }
    fn serialize_unit_struct(self, _: &'static str) -> R { self.tag(11); Ok(()) }
    fn serialize_unit_variant(self, _: &'static str, i: u32, _: &'static str) -> R { self.value(12, i as u64); Ok(()) }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _: &'static str, v: &T) -> R { v.serialize(self) }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(self, _: &'static str, i: u32, _: &'static str, v: &T) -> R {
        self.value(13, i as u64);
        v.serialize(self)
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self, FpError> { self.value(14, len.map_or(u64::MAX, |l| l as u64)); Ok(self) }
    fn serialize_tuple(self, len: usize) -> Result<Self, FpError> { self.serialize_seq(Some(len)) }
    fn serialize_tuple_struct(self, _: &'static str, len: usize) -> Result<Self, FpError> { self.serialize_seq(Some(len)) }
    fn serialize_tuple_variant(self, _: &'static str, i: u32, _: &'static str, len: usize) -> Result<Self, FpError> {
        self.value(13, i as u64);
        self.serialize_seq(Some(len))
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Self, FpError> { self.value(15, len.map_or(u64::MAX, |l| l as u64)); Ok(self) }
    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Self, FpError> {
        let props = std::mem::take(&mut self.next_props);
        let frame = match (self.mode, name) {
            (Mode::Shell, "Page" | "Component") => Frame::Holder,
            (Mode::Tree, "Node") => Frame::Node,
            (Mode::Tree, "Props") if props => Frame::Props,
            _ => Frame::Other,
        };
        self.frames.push(frame);
        self.tag(16);
        Ok(self)
    }
    fn serialize_struct_variant(self, _: &'static str, i: u32, _: &'static str, _: usize) -> Result<Self, FpError> {
        self.next_props = false;
        self.frames.push(Frame::Other);
        self.value(13, i as u64);
        self.tag(16);
        Ok(self)
    }
}

impl ser::SerializeSeq for &mut Fp {
    type Ok = ();
    type Error = FpError;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> R { v.serialize(&mut **self) }
    fn end(self) -> R { self.tag(17); Ok(()) }
}
impl ser::SerializeTuple for &mut Fp {
    type Ok = ();
    type Error = FpError;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> R { v.serialize(&mut **self) }
    fn end(self) -> R { self.tag(17); Ok(()) }
}
impl ser::SerializeTupleStruct for &mut Fp {
    type Ok = ();
    type Error = FpError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> R { v.serialize(&mut **self) }
    fn end(self) -> R { self.tag(17); Ok(()) }
}
impl ser::SerializeTupleVariant for &mut Fp {
    type Ok = ();
    type Error = FpError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> R { v.serialize(&mut **self) }
    fn end(self) -> R { self.tag(17); Ok(()) }
}
impl ser::SerializeMap for &mut Fp {
    type Ok = ();
    type Error = FpError;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> R { k.serialize(&mut **self) }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> R { v.serialize(&mut **self) }
    fn end(self) -> R { self.tag(18); Ok(()) }
}
impl ser::SerializeStruct for &mut Fp {
    type Ok = ();
    type Error = FpError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, key: &'static str, v: &T) -> R {
        self.bytes(19, key.as_bytes());
        match self.frames.last().copied().unwrap_or(Frame::Other) {
            // The widget trees are hashed apart (`tree`).
            Frame::Holder if key == "root" => Ok(()),
            Frame::Node if key == "props" => {
                self.next_props = true;
                v.serialize(&mut **self)
            }
            frame @ (Frame::Props | Frame::Node) if self.is_cosmetic(frame, key) => {
                let before = std::mem::replace(&mut self.to_cosmetic, true);
                self.bytes(19, key.as_bytes());
                let r = v.serialize(&mut **self);
                self.to_cosmetic = before;
                r
            }
            _ => v.serialize(&mut **self),
        }
    }
    fn skip_field(&mut self, key: &'static str) -> R {
        self.bytes(20, key.as_bytes());
        Ok(())
    }
    fn end(self) -> R {
        self.frames.pop();
        self.tag(21);
        Ok(())
    }
}
impl ser::SerializeStructVariant for &mut Fp {
    type Ok = ();
    type Error = FpError;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, key: &'static str, v: &T) -> R {
        self.bytes(19, key.as_bytes());
        v.serialize(&mut **self)
    }
    fn end(self) -> R {
        self.frames.pop();
        self.tag(21);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::property::inspector::Fresh;
    use crate::core::model::{Action, ActionCall, ActionFlow, ColorRef, Kind, Node, Project, Trigger};

    thread_local! {
        /// Widget fields wrongly treated as appearance on this thread (`cached_generation_is_byte_identical_after_random_edits`).
        pub(super) static EXTRA_COSMETIC: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// The 10 projects of gate T5 (golden/export.sh).
    fn projects() -> Vec<(String, Project)> {
        let mut files: Vec<_> = std::fs::read_dir(crate::repo::root().join("golden/project")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).map(|e| e.path()).collect();
        files.sort();
        let mut v: Vec<(String, Project)> = files.iter().map(|f| {
            (f.file_stem().unwrap().to_string_lossy().into_owned(), crate::core::model::project_from_json(&std::fs::read_to_string(f).unwrap()).unwrap())
        }).collect();
        v.push(("sample".into(), crate::core::model::project_from_template("Travel App", "My App")));
        v.push(("custom_sample".into(), crate::editor::code::custom::sample_project()));
        v.push(("kitchen_sink".into(), crate::export::codegen::kitchen_sink()));
        v
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: usize) -> usize { (self.next() % n.max(1) as u64) as usize }
    }

    fn roots(p: &mut Project) -> Vec<&mut Node> {
        p.pages.iter_mut().map(|p| &mut p.root).chain(p.components.iter_mut().map(|c| &mut c.root)).collect()
    }

    /// Paths (child indexes from the root) of every widget of a tree.
    fn paths(n: &Node, at: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        out.push(at.clone());
        for (i, c) in n.children.iter().enumerate() {
            at.push(i);
            paths(c, at, out);
            at.pop();
        }
    }

    fn at<'a>(n: &'a mut Node, path: &[usize]) -> &'a mut Node {
        path.iter().fold(n, |n, &i| &mut n.children[i])
    }

    /// One random edit of the kinds a person or an agent makes: appearance, texts, structure, actions, widgets copied
    /// between pages, page and project settings. Returns what it did.
    fn edit(p: &mut Project, rng: &mut Rng) -> String {
        let trees = p.pages.len() + p.components.len();
        if trees == 0 || p.pages.is_empty() { return "none".into(); }
        let t = rng.below(trees);
        let page_ids: Vec<u64> = p.pages.iter().map(|p| p.id).collect();
        let kind = rng.below(16);
        // A widget of another tree, for the copies and the actions that target a widget.
        let (other, target) = {
            let mut all = roots(p);
            let o = rng.below(all.len());
            let mut ps = vec![];
            paths(all[o], &mut vec![], &mut ps);
            let path = ps[rng.below(ps.len())].clone();
            let n = at(all[o], &path);
            (n.cloned_fresh(), n.id)
        };
        if kind == 11 {
            let i = rng.below(p.pages.len());
            p.pages[i].name.push('X');
            return "page renamed".into();
        }
        if kind == 12 {
            p.name.push('!');
            if let Some(v) = p.app_state.first_mut() { v.name.push('X'); }
            return "project settings".into();
        }
        if kind == 15 {
            // A Lottie on one page and, later, the action of another tree that controls it: the Lottie's own file
            // changes (FullLottieAnimation, actions::lottie_is_controlled).
            let lottie = Node::new(Kind::LottieAnimation);
            let id = lottie.id;
            let page = rng.below(p.pages.len());
            if !p.pages[page].root.can_take_child() { return "no room for a Lottie".into(); }
            p.pages[page].root.children.push(lottie);
            crate::export::codegen::all_files(p);
            let mut all = roots(p);
            let other = rng.below(all.len());
            let call = ActionCall { kind: "lottie_animation".into(), params: [("widget".to_string(), id.to_string())].into(), ..Default::default() };
            all[other].flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });
            return "a Lottie controlled from another tree".into();
        }
        let mut all = roots(p);
        let root = &mut *all[t];
        let mut ps = vec![];
        paths(root, &mut vec![], &mut ps);
        let path = ps[rng.below(ps.len())].clone();
        let n = at(root, &path);
        match kind {
            0 => {
                let d = 1.0 + rng.below(9) as f32;
                match rng.below(7) {
                    0 => n.props.width += d,
                    1 => n.props.height += d,
                    2 => n.props.padding[rng.below(4)] += d,
                    3 => *n.props.font_size_mut() += d,
                    4 => *n.props.radius_mut() += d,
                    5 => *n.props.spacing_mut() += d,
                    _ => *n.props.border_width_mut() += d,
                }
                format!("size of a {:?}", n.kind)
            }
            1 => {
                let c = ColorRef::theme(["Primary", "Error", "Secondary", "Alternate"][rng.below(4)]);
                match rng.below(3) { 0 => *n.props.fill_mut() = c, 1 => *n.props.color_mut() = c, _ => *n.props.border_color_mut() = c }
                format!("colour of a {:?}", n.kind)
            }
            2 => {
                n.props.text_mut().push_str(" edited");
                format!("text of a {:?}", n.kind)
            }
            3 => {
                if n.can_take_child() {
                    let mut text = Node::new(Kind::Text);
                    *text.props.text_mut() = "Added".into();
                    n.children.push(text);
                    format!("Text added to a {:?}", n.kind)
                } else {
                    *n.props.bold_mut() = !n.props.bold();
                    "bold".into()
                }
            }
            4 => {
                if let Some((last, parent)) = path.split_last() {
                    let removed = at(root, parent).children.remove(*last);
                    format!("{:?} removed", removed.kind)
                } else {
                    "root kept".into()
                }
            }
            5 => {
                *n.props.icon_mut() = if rng.below(2) == 0 { "fa:star".into() } else { "favorite".into() };
                format!("icon of a {:?}", n.kind)
            }
            6 => {
                let action = match rng.below(3) {
                    0 => Action::NavigateTo { page: page_ids[rng.below(page_ids.len())] },
                    1 => Action::Do(ActionCall { kind: "custom_action".into(), params: [("name".to_string(), "randomEdit".to_string())].into(), ..Default::default() }),
                    _ => Action::ShowSnackBar { message: "Hi".into(), millis: 1000 },
                };
                n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![action] });
                format!("action on a {:?}", n.kind)
            }
            7 => {
                let kind = other.kind;
                if root.can_take_child() { root.children.push(other); }
                format!("{kind:?} copied from another tree")
            }
            13 | 14 => {
                let action = ["lottie_animation", "scroll_to_index", "data_table", "clear_signatures", "scroll_to", "validate_form"][rng.below(6)];
                let call = ActionCall { kind: action.into(), params: [("widget".to_string(), target.to_string())].into(), ..Default::default() };
                n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(call)] });
                format!("{action} on a {:?} targeting a widget of any tree", n.kind)
            }
            8 => {
                n.props.spec.insert("line_style".into(), "dashed".into());
                n.props.spec.insert("blur_hash".into(), "true".into());
                format!("spec of a {:?}", n.kind)
            }
            9 => {
                *n.props.auto_size_mut() = !n.props.auto_size();
                *n.props.selectable_mut() = !n.props.selectable();
                format!("text settings of a {:?}", n.kind)
            }
            _ => {
                *n.props.image_path_mut() = "https://example.com/a.png".into();
                n.props.form_mut().cached = true;
                format!("image of a {:?}", n.kind)
            }
        }
    }

    fn same(name: &str, what: &str, cached: &[crate::export::codegen::CodeFile], full: &[crate::export::codegen::CodeFile]) {
        assert_eq!(cached.len(), full.len(), "{name} after {what}: not the same files");
        for (a, b) in cached.iter().zip(full) {
            assert_eq!(a.path, b.path, "{name} after {what}");
            assert!(a.text == b.text, "{name} after {what}: {} differs from a full generation", a.path);
        }
    }

    /// Random edits on the 10 projects of T5, each followed by a cached generation compared with one from scratch.
    /// Returns how many edits reused files, or the first difference.
    fn random_edits(rounds: usize) -> Result<usize, String> {
        let mut reused = 0;
        for (seed, (name, mut p)) in projects().into_iter().enumerate() {
            let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ ((seed as u64 + 1) * 0x1000_0001));
            crate::export::codegen::all_files(&p);
            let widgets: usize = p.pages.iter().map(|p| { let mut n = 0; p.root.walk(&mut |_| n += 1); n }).sum();
            for _ in 0..if widgets > 400 { rounds / 2 } else { rounds } {
                let what = edit(&mut p, &mut rng);
                let cached = crate::export::codegen::all_files(&p);
                let made = super::last_made();
                let full = super::without(|| crate::export::codegen::all_files(&p));
                if let Some((a, _)) = cached.iter().zip(&full).find(|(a, b)| a.path != b.path || a.text != b.text) {
                    return Err(format!("{name} after {what}: {} differs from a full generation", a.path));
                }
                assert_eq!(cached.len(), full.len(), "{name} after {what}");
                // Without a change, the same fingerprints: nothing would be made again. (Not checked through the cache:
                // other tests generate the same projects at the same time.)
                assert!(super::fingerprints(&p) == super::fingerprints(&p), "{name} after {what}: fingerprints change by themselves");
                if made < p.pages.len() + p.components.len() { reused += 1; }
            }
        }
        Ok(reused)
    }

    /// Gate of the cache: after random edits of every kind on the 10 projects of T5, the cached generation gives the
    /// same files, byte for byte, as a generation from scratch; and appearance edits don't regenerate everything.
    ///
    /// The same random edits are enough to catch a fingerprint that leaves out what other files read: with the
    /// widgets' actions, kinds and children wrongly taken as appearance, a cached file differs from a full generation.
    #[test]
    fn cached_generation_is_byte_identical_after_random_edits() {
        let reused = random_edits(30).unwrap();
        assert!(reused > 20, "the cache reused files after only {reused} edits");
        EXTRA_COSMETIC.with(|e| *e.borrow_mut() = ["flows", "kind", "children"].map(String::from).to_vec());
        let caught = random_edits(30);
        EXTRA_COSMETIC.with(|e| e.borrow_mut().clear());
        println!("wrong fingerprint caught: {caught:?}");
        assert!(caught.is_err(), "random edits didn't notice a wrong fingerprint");
    }

    /// Changing a colour on one page of a big project regenerates that page only.
    #[test]
    fn an_appearance_edit_regenerates_one_file() {
        let mut p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/project/vocostar.json")).unwrap()).unwrap();
        crate::export::codegen::all_files(&p);
        *p.pages[3].root.props.fill_mut() = ColorRef::theme("Error");
        let cached = crate::export::codegen::all_files(&p);
        assert_eq!(super::last_made(), 1);
        same("vocostar", "a colour", &cached, &super::without(|| crate::export::codegen::all_files(&p)));
    }

    /// Time of a full generation and of a cached one after an appearance change, on the biggest projects:
    /// `cargo test gen_cache_timing -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing measurement (--nocapture)"]
    fn gen_cache_timing() {
        use std::time::Instant;
        println!("| projet | pages et composants, un par un (avant) | all_files sans cache (en parallèle) | après un changement d'apparence | sans changement | empreintes |");
        println!("|---|---|---|---|---|---|");
        for name in ["medica", "vocostar", "rendez_vous", "travel_app"] {
            let mut p = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join(format!("golden/project/{name}.json"))).unwrap()).unwrap();
            let t = Instant::now();
            for _ in 0..3 { for pg in &p.pages { std::hint::black_box(crate::export::codegen::page_file(&p, pg)); } for c in &p.components { std::hint::black_box(crate::export::codegen::component_file(&p, c)); } }
            let serial = t.elapsed() / 3;
            let t = Instant::now();
            for _ in 0..3 { std::hint::black_box(super::without(|| crate::export::codegen::all_files(&p))); }
            let full = t.elapsed() / 3;
            crate::export::codegen::all_files(&p);
            let t = Instant::now();
            std::hint::black_box(super::fingerprints(&p));
            let fp = t.elapsed();
            let mut edit = std::time::Duration::ZERO;
            for i in 0..3 {
                let page = i % p.pages.len();
                p.pages[page].root.props.padding[0] += 1.0;
                let t = Instant::now();
                std::hint::black_box(crate::export::codegen::all_files(&p));
                edit += t.elapsed();
            }
            let t = Instant::now();
            std::hint::black_box(crate::export::codegen::all_files(&p));
            let unchanged = t.elapsed();
            println!("| {name} | {serial:.1?} | {full:.1?} | {:.1?} | {unchanged:.1?} | {fp:.1?} |", edit / 3);
        }
    }
}

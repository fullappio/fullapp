//! The artboards and animations of a Rive file (.riv), listed as the original's Rive Animation
//! panel lists them (right/strips/riveanimation: Artboard "New Artboard"; Animations Lightning 0,
//! Intro, Lightning 2, Intro Long, Main Loop, Lightning 3, Lightning 1 for jack-olantern.riv).
//! Format: "RIVE", major and minor version, file id, a table of contents giving the type of
//! the keys an older runtime may not know, then objects (type key, then properties until key 0).
//! Property types come from the registry of the rive 0.13.20 runtime FlutterFlow exports with
//! (rive_core_context.dart coreType), the table of contents for anything newer. The objects themselves (`objects`) and
//! the bytes read (`bytes`) are what `crate::render::rive::paint` draws an artboard from.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Debug, PartialEq)]
pub struct Artboard {
    pub name: String,
    /// Linear animations, in file order (state machines aren't listed).
    pub animations: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum State {
    Loading,
    Ready(Arc<Vec<Artboard>>),
    Error(String),
}

const MAX_BYTES: usize = 32 * 1024 * 1024;
const ARTBOARD: u64 = 1;
const LINEAR_ANIMATION: u64 = 31;
/// ComponentBase.name and AnimationBase.name.
const COMPONENT_NAME: u64 = 4;
const ANIMATION_NAME: u64 = 55;

const UINT_KEYS: &[u16] = &[
    5, 23, 40, 48, 49, 51, 53, 56, 57, 59, 60, 61, 67, 68, 69, 92, 93, 95, 102, 103, 110, 111, 112, 113, 117,
    119, 120, 121, 122, 125, 128, 129, 149, 151, 152, 155, 156, 158, 160, 165, 167, 168, 171, 173, 175, 178,
    179, 180, 195, 197, 198, 204, 206, 224, 225, 227, 228, 236, 237, 240, 249, 272, 279, 281, 284, 287, 289,
    296, 298, 301, 302, 312, 313, 316, 320, 325, 326, 335, 349, 350, 356, 357, 377, 378, 389, 392, 393, 399,
    400, 405, 408, 494, 536, 537, 538, 539, 546, 549, 550, 551, 554, 560, 564, 565, 566, 574, 577, 583, 586,
    587, 589, 590, 591, 596, 597, 598, 599, 600, 601, 602, 603, 604, 605, 607, 608, 609, 610, 611, 612, 613,
    614, 615, 616, 617, 618, 619, 620, 621, 622, 623, 624, 625, 626, 627, 628, 629, 630, 631, 632, 637, 648,
    649, 650, 653, 660, 683, 685,
];
const STRING_KEYS: &[u16] = &[
    4, 55, 138, 203, 212, 223, 246, 248, 268, 280, 359, 362, 557, 561, 578, 579, 582, 588, 635, 654, 662,
];
const DOUBLE_KEYS: &[u16] = &[
    7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 21, 24, 25, 26, 31, 33, 34, 35, 39, 42, 46, 47, 58, 63,
    64, 65, 66, 70, 79, 80, 81, 82, 83, 84, 85, 86, 87, 89, 90, 91, 96, 97, 98, 99, 100, 101, 104, 105, 106,
    107, 108, 109, 114, 115, 116, 123, 124, 126, 127, 140, 157, 161, 162, 163, 166, 172, 177, 182, 183, 184,
    185, 186, 187, 199, 200, 202, 207, 208, 215, 216, 229, 239, 243, 274, 285, 286, 288, 292, 297, 299, 300,
    303, 304, 305, 306, 307, 308, 317, 318, 319, 321, 322, 323, 324, 327, 328, 329, 330, 331, 332, 334, 336,
    337, 338, 339, 340, 363, 366, 367, 370, 371, 372, 373, 380, 381, 390, 406, 407, 498, 499, 500, 501, 502,
    503, 504, 505, 506, 507, 508, 509, 510, 511, 512, 513, 514, 515, 516, 517, 518, 519, 520, 521, 522, 523,
    524, 530, 575, 592, 636, 652,
];
const COLOR_KEYS: &[u16] = &[
    37, 38, 88, 555, 638, 651,
];
const BOOL_KEYS: &[u16] = &[
    32, 41, 50, 62, 94, 141, 164, 174, 181, 188, 189, 190, 191, 192, 193, 194, 196, 201, 238, 245, 333, 364,
    365, 376, 541, 547, 593, 606, 634, 647, 703,
];
const CALLBACK_KEYS: &[u16] = &[
    395, 401,
];

/// Whether a property is a double or a colour (`RiveCoreContext.coreType`).
pub fn is_double_or_color(key: u64) -> bool {
    u16::try_from(key).is_ok_and(|k| DOUBLE_KEYS.binary_search(&k).is_ok() || COLOR_KEYS.binary_search(&k).is_ok())
}

#[derive(Clone, Copy, PartialEq)]
enum Field { Uint, Str, Double, Color, Bool, Callback }

fn known(key: u64) -> Option<Field> {
    let key = u16::try_from(key).ok()?;
    let has = |t: &[u16]| t.binary_search(&key).is_ok();
    if has(UINT_KEYS) { Some(Field::Uint) } else if has(STRING_KEYS) { Some(Field::Str) } else if has(DOUBLE_KEYS) { Some(Field::Double) }
    else if has(COLOR_KEYS) { Some(Field::Color) } else if has(BOOL_KEYS) { Some(Field::Bool) } else if has(CALLBACK_KEYS) { Some(Field::Callback) } else { None }
}

struct Reader<'a> { b: &'a [u8], at: usize }

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let v = *self.b.get(self.at).ok_or("The Rive file ends too early.")?;
        self.at += 1;
        Ok(v)
    }
    fn var(&mut self) -> Result<u64, String> {
        let (mut v, mut shift) = (0u64, 0u32);
        loop {
            let c = self.byte()?;
            if shift < 64 { v |= u64::from(c & 0x7f) << shift; }
            shift += 7;
            if c < 0x80 { return Ok(v); }
        }
    }
    fn bytes(&mut self, n: usize) -> Result<&[u8], String> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.b.len()).ok_or("The Rive file ends too early.")?;
        let v = &self.b[self.at..end];
        self.at = end;
        Ok(v)
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// One property of an object as the file stores it (`CoreFieldType.deserialize`: a varuint, a UTF-8 string, a float32,
/// an ARGB uint32, a byte for a bool; a callback key carries no value; a list of bytes — an embedded asset, a mesh's
/// triangles, a CDN uuid — is kept as bytes).
#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    Uint(u64),
    Str(String),
    Double(f32),
    Color(u32),
    Bool(bool),
    Callback,
    Bytes(Arc<Vec<u8>>),
}

/// The byte lists (`List<int>` / `Uint8List` fields): FileAssetContents.bytes (an embedded image, font or sound),
/// Mesh.triangleIndexBytes, FileAsset.cdnUuid, NestedArtboard.dataBindPathIds, DataBind.sourcePathIds.
const BYTE_KEYS: &[u64] = &[212, 223, 359, 582, 588];

/// An object of the file: its type key and its properties in file order (`_readRuntimeObject`).
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub kind: u64,
    pub props: Vec<(u64, Prop)>,
}

/// Every object of a Rive file, in file order (rive_file.dart `RiveFile._`: the header, then objects until the end).
pub fn objects(b: &[u8]) -> Result<Vec<Object>, String> {
    if !b.starts_with(b"RIVE") { return Err("Not a Rive file.".into()); }
    let mut r = Reader { b, at: 4 };
    let major = r.var()?;
    if major != 7 { return Err(format!("Rive file version {major} isn't supported.")); }
    let (_minor, _file_id) = (r.var()?, r.var()?);
    let mut toc_keys = vec![];
    loop {
        let k = r.var()?;
        if k == 0 { break; }
        toc_keys.push(k);
    }
    let mut toc = HashMap::new();
    let (mut bits, mut bit) = (0u32, 8);
    for k in toc_keys {
        if bit == 8 { bits = r.u32()?; bit = 0; }
        toc.insert(k, [Field::Uint, Field::Str, Field::Double, Field::Color][((bits >> bit) & 3) as usize]);
        bit += 2;
    }
    let mut out = vec![];
    while r.at < b.len() {
        let kind = r.var()?;
        let mut props = vec![];
        loop {
            let key = r.var()?;
            if key == 0 { break; }
            let field = known(key).or_else(|| toc.get(&key).copied()).ok_or(format!("Unknown Rive property {key}."))?;
            let value = match field {
                Field::Uint => Prop::Uint(r.var()?),
                Field::Str => {
                    let n = usize::try_from(r.var()?).map_err(|e| e.to_string())?;
                    let v = r.bytes(n)?;
                    if BYTE_KEYS.contains(&key) { Prop::Bytes(Arc::new(v.to_vec())) } else { Prop::Str(String::from_utf8_lossy(v).into_owned()) }
                }
                Field::Double => Prop::Double(f32::from_bits(r.u32()?)),
                Field::Color => Prop::Color(r.u32()?),
                Field::Bool => Prop::Bool(r.byte()? == 1),
                Field::Callback => Prop::Callback,
            };
            props.push((key, value));
        }
        out.push(Object { kind, props });
    }
    Ok(out)
}

/// Every artboard of a Rive file with its linear animations.
pub fn parse(b: &[u8]) -> Result<Vec<Artboard>, String> {
    let mut boards: Vec<Artboard> = vec![];
    for o in objects(b)? {
        let name_key = match o.kind { ARTBOARD => COMPONENT_NAME, LINEAR_ANIMATION => ANIMATION_NAME, _ => continue };
        let name = o.props.iter().rev().find_map(|(k, v)| match v { Prop::Str(s) if *k == name_key => Some(s.clone()), _ => None });
        match o.kind {
            ARTBOARD => boards.push(Artboard { name: name.unwrap_or_default(), animations: vec![] }),
            _ => if let Some(board) = boards.last_mut() { board.animations.push(name.unwrap_or_default()); },
        }
    }
    Ok(boards)
}

fn cache() -> &'static Mutex<HashMap<String, State>> {
    static CACHE: OnceLock<Mutex<HashMap<String, State>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// The bytes of each file read, by source (what `crate::render::rive::paint` draws from).
fn raw() -> &'static Mutex<HashMap<String, Arc<Vec<u8>>>> {
    static RAW: OnceLock<Mutex<HashMap<String, Arc<Vec<u8>>>>> = OnceLock::new();
    RAW.get_or_init(Default::default)
}

/// The bytes of a file `contents` has read (None while it loads, when it couldn't be read, or for a preset state).
pub fn bytes(source: &str) -> Option<Arc<Vec<u8>>> {
    raw().lock().ok()?.get(source.trim()).cloned()
}

fn fetch(source: &str) -> Result<Vec<u8>, String> {
    const DOWNLOAD_ERROR: &str = "Could not download the Rive file. Check the path.";
    // The T6 bench serves its own files (as for a Lottie: `media::test_network_file`).
    if let Some(file) = crate::render::media::test_network_file(source) {
        return std::fs::read(file).map_err(|_| DOWNLOAD_ERROR.to_owned());
    }
    if source.starts_with("http://") || source.starts_with("https://") {
        let response = fullapp_platform::http::get(source, std::time::Duration::from_secs(20))
            .map_err(|_| DOWNLOAD_ERROR.to_owned())?
            .error_for_status()
            .map_err(|_| DOWNLOAD_ERROR.to_owned())?;
        fullapp_platform::http::read_limited(response, MAX_BYTES)
            .map_err(|_| DOWNLOAD_ERROR.to_owned())
    } else {
        std::fs::read(crate::render::media::local_path(source)).map_err(|_| "Rive file not found.".to_string())
    }
}

fn load(source: &str) -> State {
    match fetch(source).and_then(|b| parse(&b).map(|boards| (b, boards))) {
        Ok((b, boards)) => {
            if let Ok(mut raw) = raw().lock() { raw.insert(source.to_string(), Arc::new(b)); }
            State::Ready(Arc::new(boards))
        }
        Err(e) => State::Error(e),
    }
}

/// The file's contents, downloaded once in the background (Loading meanwhile).
pub fn contents(ctx: &egui::Context, source: &str) -> State {
    let source = source.trim();
    if source.is_empty() { return State::Error("Set the path of a Rive file.".into()); }
    let mut entries = cache().lock().unwrap();
    if let Some(state) = entries.get(source) { return state.clone(); }
    // FULLAPP_SYNC_MEDIA: read before drawing, as a one-pass capture needs (crate::render::media::load).
    if std::env::var_os("FULLAPP_SYNC_MEDIA").is_some() {
        drop(entries);
        let state = load(source);
        cache().lock().unwrap().insert(source.into(), state.clone());
        return state;
    }
    entries.insert(source.into(), State::Loading);
    let (source, ctx) = (source.to_owned(), ctx.clone());
    std::thread::spawn(move || {
        let state = load(&source);
        cache().lock().unwrap().insert(source, state);
        ctx.request_repaint();
    });
    State::Loading
}

/// Reads the file now (screenshots of the panel shouldn't catch it loading).
pub fn load_now(source: &str) {
    let source = source.trim();
    let state = load(source);
    cache().lock().unwrap().insert(source.into(), state);
}

/// The contents a test gives a path beforehand (the panel then reads neither the disk nor the network).
#[cfg(test)]
pub fn preset(source: &str, state: State) {
    cache().lock().unwrap().insert(source.trim().into(), state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_artboards_and_animations() {
        // An artboard "Board" (width 500) with one linear animation "Idle" and a state machine.
        let mut b = b"RIVE".to_vec();
        b.extend([7, 0, 1, 0]);
        b.extend([23, 0]);
        b.extend([1, 7, 0, 0, 0xfa, 0x43, 4, 5]);
        b.extend(b"Board");
        b.push(0);
        b.extend([31, 55, 4]);
        b.extend(b"Idle");
        b.extend([56, 60, 0]);
        b.extend([53, 55, 2]);
        b.extend(b"SM");
        b.push(0);
        let boards = parse(&b).unwrap();
        assert_eq!(boards, vec![Artboard { name: "Board".into(), animations: vec!["Idle".into()] }]);
    }
}

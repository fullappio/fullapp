//! The schema of FlutterFlow's project proto, learned from the marketplace's templates, and its check.
//!
//! Each template existed twice when FlutterFlow's own Dart classes were at hand: serialized (`templates/<id>.pbtxt`)
//! and as their proto3 JSON (`decoded/<id>.json`). Both write a message's fields in the order of their numbers, so
//! walking them side by side names every field number, its kind (the JSON's value against the wire's) and its enum's
//! values, by the message it sits in (`proto::Path`): `schema.json`, which `proto::decode` reads the templates with.
//! The same walk gives `legacy_tags.json`, the field numbers of the widget properties the oldest templates bind by
//! number (`props.legacyOverrides[].tagPath`, migrate.rs), as the former `legacy_tags.py` learned them.
//!
//! `fullapp --marketplace-schema learn <marketplace-local>` writes both files into `src/marketplace_import/`;
//! `fullapp --marketplace-schema check <marketplace-local>` decodes every template with the built-in schema and
//! compares it with its JSON (expected: identical, 629 / 629).

use super::json::{dumps, loads, Obj, J};
use super::proto::{base64, double_json, parse, scalar, timestamp, unpack, Field, Kind, Path, Scalar, Schema, Wire, DEPTH};
use indexmap::IndexMap;
use std::collections::{BTreeMap, HashMap};
use std::path::Path as FsPath;

/// What one value says of its field.
struct Obs {
    name: Option<String>,
    repeated: bool,
    wire: u8,
    kinds: Vec<Kind>,
    value: Option<(u64, String)>,
}

#[derive(Default)]
struct Acc {
    names: IndexMap<Option<String>, usize>,
    repeated: [usize; 2],
    /// By wire type: the observations, and how many each kind agrees with.
    kinds: BTreeMap<u8, (usize, BTreeMap<Kind, usize>)>,
    values: BTreeMap<u64, IndexMap<String, usize>>,
}

#[derive(Default)]
struct Learner {
    ids: HashMap<String, u32>,
    names: Vec<String>,
    acc: HashMap<(u32, u32), Acc>,
    /// Messages whose fields and JSON keys didn't pair up (unknown fields among them): walked again once the others
    /// are known.
    deferred: Vec<(J, Vec<u8>, Path)>,
    stats: BTreeMap<String, usize>,
}

fn int_value(v: u64) -> i64 {
    if v >= 1 << 63 { v as i64 as i32 as i64 } else { v as i64 }
}

fn zigzag(v: u64) -> i64 {
    ((v >> 1) as i64) ^ -((v & 1) as i64)
}

/// The kinds one value read from the wire agrees with, against its JSON.
fn candidates(w: Wire, j: &J) -> (Vec<Kind>, Option<(u64, String)>) {
    let mut out = vec![];
    let mut value = None;
    let no_values = HashMap::new();
    match (w, j) {
        (Wire::Varint(v), J::Bool(b)) => {
            if (v != 0) == *b {
                out.push(Kind::Scalar(Scalar::Bool));
            }
        }
        (Wire::Varint(v), J::Int(i)) => {
            if *i == int_value(v) {
                out.push(Kind::Scalar(Scalar::Int));
            }
            if *i == zigzag(v) {
                out.push(Kind::Scalar(Scalar::SInt32));
            }
        }
        (Wire::Varint(v), J::Str(s)) => {
            if s.trim_start_matches('-').bytes().all(|c| c.is_ascii_digit()) && !s.is_empty() && s != "-" {
                if *s == (v as i64).to_string() {
                    out.push(Kind::Scalar(Scalar::Int64));
                }
                if *s == v.to_string() {
                    out.push(Kind::Scalar(Scalar::UInt64));
                }
                if *s == zigzag(v).to_string() {
                    out.push(Kind::Scalar(Scalar::SInt64));
                }
            } else {
                out.push(Kind::Scalar(Scalar::Enum));
                value = Some((v, s.clone()));
            }
        }
        (Wire::Fixed64(v), j) => {
            if double_json(f64::from_bits(v)) == *j {
                out.push(Kind::Scalar(Scalar::Double));
            }
            if *j == J::Str(v.to_string()) {
                out.push(Kind::Scalar(Scalar::Fixed64));
            }
            if *j == J::Str((v as i64).to_string()) {
                out.push(Kind::Scalar(Scalar::SFixed64));
            }
        }
        (Wire::Fixed32(v), j) => {
            if double_json(f32::from_bits(v) as f64) == *j {
                out.push(Kind::Scalar(Scalar::Float));
            }
            if *j == J::Int(v as i64) {
                out.push(Kind::Scalar(Scalar::Fixed32));
            }
            if *j == J::Int(v as i32 as i64) {
                out.push(Kind::Scalar(Scalar::SFixed32));
            }
        }
        (Wire::Len(b), J::Str(s)) => {
            if String::from_utf8_lossy(b) == s.as_str() {
                out.push(Kind::Scalar(Scalar::String));
            }
            if base64(b) == *s {
                out.push(Kind::Scalar(Scalar::Bytes));
            }
            if scalar(Scalar::Timestamp, w, &no_values).as_ref() == Some(j) {
                out.push(Kind::Scalar(Scalar::Timestamp));
            }
        }
        _ => {}
    }
    let _ = timestamp;
    (out, value)
}

impl Learner {
    fn context_ids(&mut self, path: &Path) -> Vec<u32> {
        path.contexts(DEPTH).into_iter().map(|c| {
            let n = self.ids.len() as u32;
            *self.ids.entry(c.clone()).or_insert_with(|| {
                self.names.push(c);
                n
            })
        }).collect()
    }

    fn stat(&mut self, what: &str) {
        *self.stats.entry(what.to_string()).or_default() += 1;
    }

    fn record(&mut self, ctxs: &[u32], tag: u32, obs: Obs) {
        for &c in ctxs {
            let acc = self.acc.entry((c, tag)).or_default();
            *acc.names.entry(obs.name.clone()).or_default() += 1;
            acc.repeated[obs.repeated as usize] += 1;
            if obs.name.is_some() {
                let (total, kinds) = acc.kinds.entry(obs.wire).or_default();
                *total += 1;
                for k in &obs.kinds {
                    *kinds.entry(k.clone()).or_default() += 1;
                }
            }
            if let Some((v, name)) = &obs.value {
                *acc.values.entry(*v).or_default().entry(name.clone()).or_default() += 1;
            }
        }
    }

    /// The name the learned fields give field `tag` here (for the second walk).
    fn known(&self, ctxs: &[u32], tag: u32) -> Option<(Option<String>, bool)> {
        let mut best = None;
        for c in ctxs {
            let Some(acc) = self.acc.get(&(*c, tag)) else { break };
            let (name, _) = acc.names.iter().max_by_key(|(_, n)| **n)?;
            let is_enum = acc.kinds.get(&0).is_some_and(|(_, k)| k.contains_key(&Kind::Scalar(Scalar::Enum)));
            best = Some((name.clone(), is_enum));
            if acc.names.len() == 1 {
                break;
            }
        }
        best
    }

    fn message(&mut self, j: &J, bytes: &[u8], path: &Path, second: bool) {
        let Some(obj) = j.as_obj() else { self.stat("not an object"); return };
        let Some(fields) = parse(bytes) else { self.stat("unparsed"); return };
        let mut by_tag: Vec<(u32, Vec<Wire>)> = vec![];
        for (tag, w) in fields {
            match by_tag.iter_mut().find(|(t, _)| *t == tag) {
                Some((_, v)) => v.push(w),
                None => by_tag.push((tag, vec![w])),
            }
        }
        by_tag.sort_by_key(|(t, _)| *t);
        let ctxs = self.context_ids(path);
        let keys: Vec<&String> = obj.keys().collect();
        let mut pairs: Vec<(usize, &String)> = vec![];
        if by_tag.len() == keys.len() {
            pairs = (0..by_tag.len()).zip(keys.iter().copied()).collect();
        } else if !second {
            self.deferred.push((j.clone(), bytes.to_vec(), path.clone()));
            self.stat("deferred");
            return;
        } else {
            let mut used = vec![];
            let mut rest = vec![];
            for (i, (tag, _)) in by_tag.iter().enumerate() {
                match self.known(&ctxs, *tag) {
                    Some((Some(name), _)) if obj.contains_key(&name) && !used.contains(&name) => {
                        let key = obj.get_key_value(&name).unwrap().0;
                        pairs.push((i, key));
                        used.push(name);
                    }
                    _ => rest.push(i),
                }
            }
            let left: Vec<&String> = keys.iter().copied().filter(|k| !used.contains(k)).collect();
            if left.len() == rest.len() {
                pairs.extend(rest.into_iter().zip(left));
            } else if left.is_empty() {
                for i in rest {
                    let tag = by_tag[i].0;
                    match self.known(&ctxs, tag) {
                        // An enum value FlutterFlow's classes didn't know: left out, the field is known.
                        Some((Some(_), true)) => self.stat("unknown enum value"),
                        _ => {
                            self.record(&ctxs, tag, Obs { name: None, repeated: false, wire: by_tag[i].1[0].code(), kinds: vec![], value: None });
                            self.stat("unknown field");
                        }
                    }
                }
            } else {
                self.stat("unaligned");
                return;
            }
            pairs.sort();
        }
        for (i, key) in pairs {
            let (tag, values) = (by_tag[i].0, &by_tag[i].1);
            let jv = &obj[key];
            self.field(&ctxs, path, tag, key, values, jv, second);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn field(&mut self, ctxs: &[u32], path: &Path, tag: u32, key: &str, values: &[Wire], jv: &J, second: bool) {
        let name = Some(key.to_string());
        match jv {
            J::Arr(items) if items.first().is_some_and(J::is_obj) => {
                if items.len() != values.len() || !values.iter().all(|w| matches!(w, Wire::Len(_))) {
                    self.stat("repeated messages unaligned");
                    return;
                }
                self.record(ctxs, tag, Obs { name, repeated: true, wire: 2, kinds: vec![Kind::Message], value: None });
                let child = path.child(key);
                for (w, item) in values.iter().zip(items) {
                    if let Wire::Len(b) = w {
                        self.message(item, b, &child, second);
                    }
                }
            }
            J::Arr(items) => {
                // Each value on its own, else packed lists (numbers, enums) of one wire type.
                let mut expansions: Vec<Vec<Wire>> = vec![values.to_vec()];
                for kind in [Scalar::Int, Scalar::Float, Scalar::Double] {
                    expansions.push(values.iter().flat_map(|w| match w {
                        Wire::Len(b) => unpack(kind, b),
                        w => vec![*w],
                    }).collect());
                }
                for expanded in expansions {
                    if expanded.len() != items.len() {
                        continue;
                    }
                    let found: Vec<_> = expanded.iter().zip(items).map(|(w, x)| (w.code(), candidates(*w, x))).collect();
                    let common = found.iter().map(|(_, (k, _))| k.clone()).reduce(|a, b| a.into_iter().filter(|k| b.contains(k)).collect()).unwrap_or_default();
                    if common.is_empty() {
                        continue;
                    }
                    for (wire, (kinds, value)) in found {
                        self.record(ctxs, tag, Obs { name: name.clone(), repeated: true, wire, kinds, value });
                    }
                    return;
                }
                self.stat("repeated values unaligned");
            }
            J::Obj(o) => {
                if let Some(kind) = self.map_kind(o, values) {
                    self.record(ctxs, tag, Obs { name, repeated: false, wire: 2, kinds: vec![kind.clone()], value: None });
                    let child = path.child(&format!("{key}{{}}"));
                    let child_ctxs = self.context_ids(&child);
                    for w in values {
                        let Wire::Len(b) = w else { continue };
                        let Some(entry) = parse(b) else { continue };
                        let k = map_key(&entry);
                        let raw = entry.iter().rev().find(|(t, _)| *t == 2).map(|(_, w)| *w);
                        let Some(v) = o.get(&k) else { continue };
                        match (&kind, raw) {
                            (Kind::Map { value: None, .. }, Some(Wire::Len(b))) => self.message(v, b, &child, second),
                            (Kind::Map { value: Some(_), .. }, Some(w)) => {
                                let (kinds, value) = candidates(w, v);
                                self.record(&child_ctxs, 2, Obs { name: Some("#value".into()), repeated: false, wire: w.code(), kinds, value });
                            }
                            _ => {}
                        }
                    }
                    return;
                }
                let parts: Vec<&[u8]> = values.iter().filter_map(|w| if let Wire::Len(b) = w { Some(*b) } else { None }).collect();
                if parts.len() != values.len() {
                    self.stat("message not length-delimited");
                    return;
                }
                if parts.len() > 1 {
                    self.stat("message in parts");
                }
                self.record(ctxs, tag, Obs { name, repeated: false, wire: 2, kinds: vec![Kind::Message], value: None });
                self.message(jv, &parts.concat(), &path.child(key), second);
            }
            j => {
                let w = *values.last().unwrap();
                let (kinds, value) = candidates(w, j);
                if kinds.is_empty() {
                    self.stat(&format!("scalar unread {}.{key} ({w:?} / {})", path.0.last().map(String::as_str).unwrap_or(""), dumps(j)));
                    return;
                }
                if values.len() > 1 {
                    self.stat("scalar written twice");
                }
                self.record(ctxs, tag, Obs { name, repeated: false, wire: w.code(), kinds, value });
            }
        }
    }

    /// The map's kind when the values are a map's entries whose keys and values are the JSON object's.
    fn map_kind(&self, o: &Obj, values: &[Wire]) -> Option<Kind> {
        let mut int_key = false;
        let mut scalar_value: Option<Option<Vec<Kind>>> = None;
        let mut keys = vec![];
        for w in values {
            let Wire::Len(b) = w else { return None };
            let entry = parse(b)?;
            if entry.iter().any(|(t, _)| *t != 1 && *t != 2) {
                return None;
            }
            if entry.iter().any(|(t, w)| *t == 1 && matches!(w, Wire::Varint(_))) {
                int_key = true;
            }
            let k = map_key(&entry);
            let v = o.get(&k)?;
            let raw = entry.iter().rev().find(|(t, _)| *t == 2).map(|(_, w)| *w);
            let kinds = match (v, raw) {
                (J::Obj(_), Some(Wire::Len(_))) => None,
                (J::Obj(m), None) if m.is_empty() => None,
                (J::Obj(_), _) => return None,
                (v, Some(w)) => {
                    let (k, _) = candidates(w, v);
                    if k.is_empty() {
                        return None;
                    }
                    Some(k)
                }
                // A value left at its default.
                (J::Str(s), None) if s.is_empty() || s == "0" => Some(vec![Kind::Scalar(Scalar::String)]),
                (J::Int(0) | J::Bool(false), None) => Some(vec![]),
                _ => return None,
            };
            match (&scalar_value, kinds) {
                (None, k) => scalar_value = Some(k),
                (Some(None), None) => {}
                (Some(Some(a)), Some(b)) => scalar_value = Some(Some(a.iter().filter(|k| b.contains(k) || b.is_empty()).cloned().collect())),
                _ => return None,
            }
            keys.push(k);
        }
        let mut distinct: Vec<&String> = vec![];
        for k in &keys {
            if !distinct.contains(&k) {
                distinct.push(k);
            }
        }
        if distinct.len() != o.len() || !distinct.iter().zip(o.keys()).all(|(a, b)| *a == b) {
            return None;
        }
        // One entry that is also a message's field: a map only when its value isn't a field of its own.
        if values.len() == 1 {
            if let Wire::Len(b) = values[0] {
                let tags: std::collections::BTreeSet<u32> = parse(b)?.iter().map(|(t, _)| *t).collect();
                if tags.len() == o.len() && o.values().next().is_some_and(|v| !v.is_obj()) && !tags.contains(&2) {
                    return None;
                }
            }
        }
        let value = match scalar_value? {
            None => None,
            Some(kinds) => Some(kinds.into_iter().find_map(|k| if let Kind::Scalar(s) = k { Some(s) } else { None }).unwrap_or(Scalar::String)),
        };
        Some(Kind::Map { int_key, value })
    }

    fn finish(self) -> (String, BTreeMap<String, usize>) {
        let mut stats = self.stats;
        let preference = |k: &Kind| -> usize {
            [Kind::Message, Kind::Scalar(Scalar::String), Kind::Scalar(Scalar::Int), Kind::Scalar(Scalar::Bool), Kind::Scalar(Scalar::Enum), Kind::Scalar(Scalar::Double),
                Kind::Scalar(Scalar::Float), Kind::Scalar(Scalar::Int64), Kind::Scalar(Scalar::UInt64), Kind::Scalar(Scalar::Bytes), Kind::Scalar(Scalar::Timestamp)]
                .iter().position(|p| p == k).unwrap_or(99)
        };
        let mut fields: BTreeMap<(u32, u32), (Field, bool)> = BTreeMap::new();
        for ((c, tag), acc) in &self.acc {
            let mut ambiguous = acc.names.len() > 1 || (acc.repeated[0] > 0 && acc.repeated[1] > 0);
            let name = acc.names.iter().fold(None, |best: Option<(&Option<String>, usize)>, (n, c)| match best {
                Some((_, b)) if b >= *c => best,
                _ => Some((n, *c)),
            }).map(|(n, _)| n.clone()).unwrap_or(None);
            let mut kinds = vec![];
            for (wire, (total, counts)) in &acc.kinds {
                let Some((kind, n)) = counts.iter().max_by(|a, b| a.1.cmp(b.1).then(preference(b.0).cmp(&preference(a.0)))) else { continue };
                if n < total {
                    ambiguous = true;
                }
                kinds.push((*wire, kind.clone()));
            }
            let mut values = HashMap::new();
            for (v, names) in &acc.values {
                if names.len() > 1 {
                    ambiguous = true;
                }
                if let Some((n, _)) = names.iter().max_by_key(|(_, c)| **c) {
                    values.insert(*v, n.clone());
                }
            }
            let repeated = acc.repeated[1] > acc.repeated[0];
            fields.insert((*c, *tag), (Field { name, repeated, kinds, values }, ambiguous));
        }
        // Kept: each field's shortest context, and a longer one only when the one it extends is ambiguous.
        let mut enums: Vec<BTreeMap<u64, String>> = vec![];
        let mut contexts: BTreeMap<String, BTreeMap<u32, serde_json::Value>> = BTreeMap::new();
        for ((c, tag), (field, ambiguous)) in &fields {
            let ctx = &self.names[*c as usize];
            if let Some((_, shorter)) = ctx.split_once('/') {
                let Some(id) = self.ids.get(shorter) else { continue };
                if !fields.get(&(*id, *tag)).is_some_and(|(_, a)| *a) {
                    continue;
                }
            }
            if *ambiguous {
                *stats.entry(format!("ambiguous at depth {}", ctx.matches('/').count() + 1)).or_default() += 1;
            }
            let enum_id = (!field.values.is_empty()).then(|| {
                let table: BTreeMap<u64, String> = field.values.iter().map(|(k, v)| (*k, v.clone())).collect();
                match enums.iter().position(|e| *e == table) {
                    Some(i) => i,
                    None => {
                        enums.push(table);
                        enums.len() - 1
                    }
                }
            });
            let mut entry = vec![
                field.name.clone().map(serde_json::Value::String).unwrap_or(serde_json::Value::Null),
                serde_json::Value::String(if field.repeated { "repeated".into() } else { String::new() }),
                serde_json::Value::Array(field.kinds.iter().map(|(w, k)| serde_json::json!([w, k.code()])).collect()),
                enum_id.map(serde_json::Value::from).unwrap_or(serde_json::Value::Null),
            ];
            if *ambiguous {
                entry.push("ambiguous".into());
            }
            contexts.entry(ctx.clone()).or_default().insert(*tag, serde_json::Value::Array(entry));
        }
        let enums: Vec<serde_json::Value> = enums.into_iter().map(|e| serde_json::Value::Object(e.into_iter().map(|(k, v)| (k.to_string(), v.into())).collect())).collect();
        let mut out = String::from("{\"depth\":");
        out.push_str(&DEPTH.to_string());
        out.push_str(",\"enums\":[\n");
        out.push_str(&enums.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(",\n"));
        out.push_str("\n],\"contexts\":{\n");
        out.push_str(&contexts.iter().map(|(c, f)| format!("{}:{}", serde_json::Value::String(c.clone()), serde_json::to_string(f).unwrap())).collect::<Vec<_>>().join(",\n"));
        out.push_str("\n}}\n");
        (out, stats)
    }
}

fn map_key(entry: &[(u32, Wire)]) -> String {
    entry.iter().rev().find(|(t, _)| *t == 1).map(|(_, w)| match w {
        Wire::Len(k) => String::from_utf8_lossy(k).into_owned(),
        Wire::Varint(v) => (*v as i64).to_string(),
        _ => String::new(),
    }).unwrap_or_default()
}

/// The templates with their source and JSON, in the order of their identifiers: (id, message, source, JSON).
fn templates(root: &FsPath) -> Result<Vec<(String, String)>, String> {
    let report: BTreeMap<String, serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(root.join("decode-report.json")).map_err(|e| format!("decode-report.json: {e}"))?)
        .map_err(|e| e.to_string())?;
    Ok(report.into_iter().filter_map(|(id, r)| Some((id, r["schema"].as_str()?.to_string()))).collect())
}

/// `legacy_tags.json`, as `legacy_tags.py` learned it.
mod legacy_tags {
    use super::*;

    /// Python's `parse`: the fields, or None.
    fn py_parse(b: &[u8]) -> Option<Vec<(u32, Wire<'_>)>> {
        parse(b)
    }

    type Table = IndexMap<String, IndexMap<u32, IndexMap<String, usize>>>;

    pub fn learn(table: &mut Table, obj: &J, data: &[u8], ctx: Option<&str>) {
        let Some(fields) = py_parse(data) else { return };
        let Some(o) = obj.as_obj() else { return };
        let mut grouped: Vec<(u32, Vec<Wire>)> = vec![];
        for (tag, w) in fields {
            match grouped.last_mut() {
                Some((t, v)) if *t == tag => v.push(w),
                _ => grouped.push((tag, vec![w])),
            }
        }
        if grouped.len() != o.len() {
            return;
        }
        for ((tag, entries), (name, value)) in grouped.iter().zip(o.iter()) {
            let sub = if name == "props" { Some("props".to_string()) } else { ctx.filter(|c| !c.is_empty()).map(|c| format!("{c}.{name}")) };
            if let Some(ctx) = ctx {
                *table.entry(ctx.to_string()).or_default().entry(*tag).or_default().entry(name.clone()).or_default() += 1;
            }
            match value {
                J::Obj(v) => {
                    let first = if let Wire::Len(b) = entries[0] { py_parse(b) } else { None };
                    let is_map = entries.len() > 1 || (v.len() == 1 && first.as_ref().is_some_and(|f| !f.is_empty() && f[0].0 == 1
                        && matches!(f[0].1, Wire::Len(k) if k == v.keys().next().unwrap().as_bytes())));
                    if is_map {
                        for w in entries {
                            let f = if let Wire::Len(b) = w { py_parse(b) } else { None };
                            let Some(f) = f.filter(|f| !f.is_empty() && f[0].0 == 1) else { continue };
                            let Wire::Len(k) = f[0].1 else { continue };
                            let key = String::from_utf8_lossy(k).into_owned();
                            let inner = f.iter().find_map(|(t, w)| if *t == 2 { if let Wire::Len(b) = w { Some(*b) } else { None } } else { None });
                            if let (Some(item @ J::Obj(_)), Some(inner)) = (v.get(&key), inner) {
                                learn(table, item, inner, None);
                            }
                        }
                    } else if let Wire::Len(b) = entries[0] {
                        learn(table, value, b, sub.as_deref());
                    }
                }
                J::Arr(items) if items.first().is_some_and(J::is_obj) && entries.len() == items.len() => {
                    for (w, item) in entries.iter().zip(items) {
                        if let Wire::Len(b) = w {
                            learn(table, item, b, sub.as_deref());
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Fields never set in any template, deduced from their neighbours (the modern field beside them, or the same
    /// message elsewhere): the overrides pointing at them are rare (19 of 5 582 in the 629 templates).
    const GUESSED: &[(&str, &str, &str)] = &[("props.mediaDisplay", "1", "legacyPath"), ("props.calendar", "12", "legacyInitialDate"),
        ("props.dropDown.disabled", "1", "legacyDisabled"), ("props.dropDown.disabled", "2", "disabledValue"), ("props.webView", "7", "urlValue")];

    pub fn write(table: &Table) -> String {
        let mut out: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for (ctx, tags) in table {
            if !ctx.starts_with("props") || ctx.matches('.').count() > 5 || ["variable", "legacyOverrides", "functionCall"].iter().any(|p| ctx.contains(p)) {
                continue;
            }
            let mut sorted: Vec<_> = tags.iter().collect();
            sorted.sort_by_key(|(t, _)| **t);
            out.insert(ctx.clone(), sorted.into_iter().map(|(t, names)| {
                let best = names.iter().fold(None, |best: Option<(&String, usize)>, (n, c)| match best {
                    Some((_, b)) if b >= *c => best,
                    _ => Some((n, *c)),
                });
                (t.to_string(), best.map(|(n, _)| n.clone()).unwrap_or_default())
            }).collect());
        }
        for (ctx, tag, name) in GUESSED {
            out.entry(ctx.to_string()).or_default().entry(tag.to_string()).or_insert_with(|| name.to_string());
        }
        serde_json::to_string(&out).unwrap() + "\n"
    }
}

/// Learns the schema and the legacy tags from the templates of `root` (a `marketplace-local` folder with its
/// `decoded/` JSON): (schema.json, legacy_tags.json, what the walk met).
pub fn learn(root: &FsPath) -> Result<(String, String, BTreeMap<String, usize>), String> {
    let mut learner = Learner::default();
    let mut tags = IndexMap::new();
    for (id, schema) in templates(root)? {
        let bytes = std::fs::read(root.join(format!("templates/{id}.pbtxt"))).map_err(|e| format!("{id}: {e}"))?;
        let json = loads(&std::fs::read_to_string(root.join(format!("decoded/{id}.json"))).map_err(|e| format!("{id}: {e}"))?)?;
        learner.message(&json, &bytes, &Path::root(&schema), false);
        legacy_tags::learn(&mut tags, &json, &bytes, Some(""));
    }
    for (json, bytes, path) in std::mem::take(&mut learner.deferred) {
        learner.message(&json, &bytes, &path, true);
    }
    let (schema, stats) = learner.finish();
    Ok((schema, legacy_tags::write(&tags), stats))
}

/// Every template of `root` decoded with `schema` and compared with its JSON: (identical, the others with the first
/// difference).
pub fn check(root: &FsPath, schema: &Schema) -> Result<(usize, Vec<(String, String)>), String> {
    let mut same = 0;
    let mut different = vec![];
    for (id, kind) in templates(root)? {
        let bytes = std::fs::read(root.join(format!("templates/{id}.pbtxt"))).map_err(|e| format!("{id}: {e}"))?;
        let expected = loads(&std::fs::read_to_string(root.join(format!("decoded/{id}.json"))).map_err(|e| format!("{id}: {e}"))?)?;
        match super::proto::decode_with(schema, &bytes, &kind) {
            Ok(got) if dumps(&got) == dumps(&expected) => same += 1,
            Ok(got) => different.push((id, first_difference(&got, &expected, String::new()).unwrap_or_else(|| "key order".into()))),
            Err(e) => different.push((id, e)),
        }
    }
    Ok((same, different))
}

/// Where two values first differ (a path, and the two values there).
pub fn first_difference(a: &J, b: &J, at: String) -> Option<String> {
    match (a, b) {
        (J::Obj(x), J::Obj(y)) => {
            for (k, v) in x {
                match y.get(k) {
                    Some(w) => if let Some(d) = first_difference(v, w, format!("{at}.{k}")) { return Some(d) },
                    None => return Some(format!("{at}.{k}: only in the first ({})", short(v))),
                }
            }
            for (k, w) in y {
                if !x.contains_key(k) {
                    return Some(format!("{at}.{k}: only in the second ({})", short(w)));
                }
            }
            let (kx, ky): (Vec<_>, Vec<_>) = (x.keys().collect(), y.keys().collect());
            (kx != ky).then(|| format!("{at}: keys in another order ({kx:?} / {ky:?})"))
        }
        (J::Arr(x), J::Arr(y)) => {
            for (i, (v, w)) in x.iter().zip(y).enumerate() {
                if let Some(d) = first_difference(v, w, format!("{at}[{i}]")) {
                    return Some(d);
                }
            }
            (x.len() != y.len()).then(|| format!("{at}: {} items / {}", x.len(), y.len()))
        }
        _ => (a != b).then(|| format!("{at}: {} / {}", short(a), short(b))),
    }
}

fn short(v: &J) -> String {
    let s = dumps(v);
    if s.chars().count() > 160 { s.chars().take(160).collect::<String>() + "…" } else { s }
}

/// `fullapp --marketplace-schema learn|check <marketplace-local> [--out <folder>]`.
pub fn cli(args: &[String]) -> Result<(), String> {
    let (Some(action), Some(root)) = (args.first(), args.get(1)) else {
        return Err("--marketplace-schema learn|check <marketplace-local> [--out <folder>]".into());
    };
    let root = FsPath::new(root);
    match action.as_str() {
        "learn" => {
            let out = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from)
                .unwrap_or_else(|| FsPath::new(env!("CARGO_MANIFEST_DIR")).join("src/marketplace_import"));
            let (schema, tags, stats) = learn(root)?;
            std::fs::write(out.join("schema.json"), &schema).map_err(|e| e.to_string())?;
            std::fs::write(out.join("legacy_tags.json"), &tags).map_err(|e| e.to_string())?;
            for (k, n) in &stats {
                println!("{n:8} {k}");
            }
            println!("→ {}", out.display());
        }
        "check" => {
            let schema = match args.iter().position(|a| a == "--schema").and_then(|i| args.get(i + 1)) {
                Some(file) => Schema::read(&std::fs::read_to_string(file).map_err(|e| e.to_string())?)?,
                None => Schema::read(include_str!("schema.json"))?,
            };
            let (same, different) = check(root, &schema)?;
            for (id, why) in &different {
                println!("✗ {id}: {why}");
            }
            println!("{same} / {} templates decoded as their JSON", same + different.len());
            if !different.is_empty() {
                return Err(format!("{} templates differ", different.len()));
            }
        }
        _ => return Err("--marketplace-schema learn|check <marketplace-local>".into()),
    }
    Ok(())
}

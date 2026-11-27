//! The templates' sources (`templates/<id>.pbtxt`): FlutterFlow's project proto, serialized, read as the proto3 JSON
//! FlutterFlow's own Dart classes write (`toProto3Json`): field names, enum names, 64-bit integers as text, whole
//! numbers written without decimals, timestamps as RFC 3339 text, the unknown fields and enum values left out.
//!
//! The proto's definition isn't published: what each field number means is learned from the templates themselves
//! (`learn`), which existed twice when FlutterFlow's classes were at hand: serialized, and as their JSON. The schema
//! (`schema.json`) names each field by the message it sits in, a message being known by the fields that lead to it
//! (`^FFProject/widgetClasses{}/node/children/children+`, a field inside itself marked once); a field whose meaning
//! the last field names don't settle is looked up with more of them (`Schema::field`).

use super::json::{Obj, J};
use std::collections::HashMap;
use std::sync::OnceLock;

/// One field of a serialized message.
#[derive(Clone, Copy, Debug)]
pub enum Wire<'a> {
    Varint(u64),
    Fixed64(u64),
    Len(&'a [u8]),
    Fixed32(u32),
}

impl Wire<'_> {
    pub fn code(&self) -> u8 {
        match self {
            Wire::Varint(_) => 0,
            Wire::Fixed64(_) => 1,
            Wire::Len(_) => 2,
            Wire::Fixed32(_) => 5,
        }
    }
}

pub fn varint(b: &[u8], i: &mut usize) -> Option<u64> {
    let (mut result, mut shift) = (0u64, 0u32);
    loop {
        let x = *b.get(*i)?;
        *i += 1;
        if shift < 64 {
            result |= ((x & 0x7f) as u64) << shift;
        }
        shift += 7;
        if x < 0x80 {
            return Some(result);
        }
    }
}

/// The fields of a message as (number, value), or None when `b` isn't one.
pub fn parse(b: &[u8]) -> Option<Vec<(u32, Wire<'_>)>> {
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let key = varint(b, &mut i)?;
        let (tag, wire) = ((key >> 3) as u32, key & 7);
        if tag == 0 {
            return None;
        }
        let value = match wire {
            0 => Wire::Varint(varint(b, &mut i)?),
            1 => {
                let v = b.get(i..i + 8)?;
                i += 8;
                Wire::Fixed64(u64::from_le_bytes(v.try_into().ok()?))
            }
            2 => {
                let len = varint(b, &mut i)? as usize;
                let v = b.get(i..i.checked_add(len)?)?;
                i += len;
                Wire::Len(v)
            }
            5 => {
                let v = b.get(i..i + 4)?;
                i += 4;
                Wire::Fixed32(u32::from_le_bytes(v.try_into().ok()?))
            }
            _ => return None,
        };
        out.push((tag, value));
    }
    Some(out)
}

/// What a field's value is, as the JSON writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scalar {
    Bool,
    /// int32 or uint32: a number.
    Int,
    /// int64: a signed number as text.
    Int64,
    /// uint64: a number as text.
    UInt64,
    SInt32,
    SInt64,
    Enum,
    Double,
    Fixed64,
    SFixed64,
    Float,
    Fixed32,
    SFixed32,
    String,
    Bytes,
    /// google.protobuf.Timestamp: RFC 3339 text.
    Timestamp,
}

pub const SCALARS: &[(Scalar, &str)] = &[(Scalar::Bool, "bool"), (Scalar::Int, "int"), (Scalar::Int64, "int64"), (Scalar::UInt64, "uint64"),
    (Scalar::SInt32, "sint32"), (Scalar::SInt64, "sint64"), (Scalar::Enum, "enum"), (Scalar::Double, "double"), (Scalar::Fixed64, "fixed64"),
    (Scalar::SFixed64, "sfixed64"), (Scalar::Float, "float"), (Scalar::Fixed32, "fixed32"), (Scalar::SFixed32, "sfixed32"),
    (Scalar::String, "string"), (Scalar::Bytes, "bytes"), (Scalar::Timestamp, "timestamp")];

impl Scalar {
    pub fn name(self) -> &'static str {
        SCALARS.iter().find(|(s, _)| *s == self).map(|(_, n)| *n).unwrap_or("?")
    }

    pub fn from_name(name: &str) -> Option<Self> {
        SCALARS.iter().find(|(_, n)| *n == name).map(|(s, _)| *s)
    }

    /// The wire type of one value of this kind (packed lists hold them one after the other).
    pub fn wire(self) -> u8 {
        match self {
            Scalar::Bool | Scalar::Int | Scalar::Int64 | Scalar::UInt64 | Scalar::SInt32 | Scalar::SInt64 | Scalar::Enum => 0,
            Scalar::Double | Scalar::Fixed64 | Scalar::SFixed64 => 1,
            Scalar::Float | Scalar::Fixed32 | Scalar::SFixed32 => 5,
            Scalar::String | Scalar::Bytes | Scalar::Timestamp => 2,
        }
    }
}

/// A field's kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Scalar(Scalar),
    Message,
    /// A map: its key (string, or a number written as text) and its value (a message, else a scalar).
    Map { int_key: bool, value: Option<Scalar> },
}

impl Kind {
    pub fn code(&self) -> String {
        match self {
            Kind::Scalar(s) => s.name().to_string(),
            Kind::Message => "message".into(),
            Kind::Map { int_key, value } => format!("map<{},{}>", if *int_key { "int" } else { "string" }, value.map(Scalar::name).unwrap_or("message")),
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        if code == "message" {
            return Some(Kind::Message);
        }
        if let Some(inner) = code.strip_prefix("map<").and_then(|c| c.strip_suffix('>')) {
            let (key, value) = inner.split_once(',')?;
            return Some(Kind::Map { int_key: key == "int", value: if value == "message" { None } else { Some(Scalar::from_name(value)?) } });
        }
        Scalar::from_name(code).map(Kind::Scalar)
    }
}

/// A field of the schema: its name (None: a field FlutterFlow's classes didn't know, left out), its kind for each
/// wire type it is written with, whether the JSON lists it, and its enum's values.
#[derive(Clone, Debug, Default)]
pub struct Field {
    pub name: Option<String>,
    pub repeated: bool,
    pub kinds: Vec<(u8, Kind)>,
    pub values: HashMap<u64, String>,
}

impl Field {
    fn kind(&self, wire: u8) -> Option<&Kind> {
        self.kinds.iter().find(|(w, _)| *w == wire).map(|(_, k)| k)
            // A packed list of numbers: written as one length-delimited value.
            .or_else(|| (wire == 2).then(|| self.kinds.iter().find(|(_, k)| matches!(k, Kind::Scalar(s) if s.wire() != 2)).map(|(_, k)| k)).flatten())
    }
}

/// The learned schema: the fields of the messages known by their context (the last field names leading to them).
#[derive(Default)]
pub struct Schema {
    pub contexts: HashMap<String, HashMap<u32, Field>>,
    /// Contexts whose fields need a longer one: (context, field number).
    pub ambiguous: std::collections::HashSet<(String, u32)>,
    pub depth: usize,
}

/// The longest context a field is looked up with.
pub const DEPTH: usize = 12;

/// The path to a message, a field repeated inside itself (`children/children`) counted once.
#[derive(Clone, Default)]
pub struct Path(pub Vec<String>);

impl Path {
    pub fn root(schema: &str) -> Self {
        Path(vec![format!("^{schema}")])
    }

    /// The path to a field's message: a field inside a field of the same name is marked (`children`, then
    /// `children+` however deep the tree goes), so a message holding a list of its own name
    /// (`customCodeLibraries.customCodeLibraries`) isn't taken for the list's items.
    pub fn child(&self, name: &str) -> Self {
        let mut p = self.clone();
        let again = format!("{name}+");
        match p.0.last().map(String::as_str) {
            Some(last) if last == again => {}
            Some(last) if last == name => p.0.push(again),
            _ => p.0.push(name.to_string()),
        }
        p
    }

    /// Its contexts, the shortest first.
    pub fn contexts(&self, depth: usize) -> Vec<String> {
        let n = self.0.len();
        (1..=depth.min(n)).map(|l| self.0[n - l..].join("/")).collect()
    }
}

impl Schema {
    /// The schema FullApp reads the templates with (`schema.json`, written by `learn`).
    pub fn builtin() -> &'static Schema {
        static SCHEMA: OnceLock<Schema> = OnceLock::new();
        SCHEMA.get_or_init(|| Schema::read(include_str!("schema.json")).expect("schema.json"))
    }

    pub fn read(text: &str) -> Result<Schema, String> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let enums: Vec<HashMap<u64, String>> = v["enums"].as_array().ok_or("enums")?.iter().map(|e| {
            e.as_object().map(|o| o.iter().filter_map(|(k, n)| Some((k.parse().ok()?, n.as_str()?.to_string()))).collect()).unwrap_or_default()
        }).collect();
        let mut schema = Schema { depth: v["depth"].as_u64().unwrap_or(DEPTH as u64) as usize, ..Default::default() };
        for (ctx, fields) in v["contexts"].as_object().ok_or("contexts")? {
            let mut out = HashMap::new();
            for (tag, f) in fields.as_object().ok_or("fields")? {
                let tag: u32 = tag.parse().map_err(|_| "tag")?;
                // [name, "repeated"/"", [[wire, kind], …], enum, "ambiguous"?]
                let a = f.as_array().ok_or("field")?;
                let field = Field {
                    name: a[0].as_str().map(str::to_string),
                    repeated: a[1].as_str() == Some("repeated"),
                    kinds: a[2].as_array().map(|ks| ks.iter().filter_map(|k| Some((k[0].as_u64()? as u8, Kind::from_code(k[1].as_str()?)?))).collect()).unwrap_or_default(),
                    values: a[3].as_u64().and_then(|e| enums.get(e as usize)).cloned().unwrap_or_default(),
                };
                if a.get(4).and_then(|x| x.as_str()) == Some("ambiguous") {
                    schema.ambiguous.insert((ctx.clone(), tag));
                }
                out.insert(tag, field);
            }
            schema.contexts.insert(ctx.clone(), out);
        }
        Ok(schema)
    }

    /// Field `tag` of the message at `contexts` (shortest first): the shortest context that settles it, else the
    /// longest one known.
    pub fn field(&self, contexts: &[String], tag: u32) -> Option<&Field> {
        let mut best = None;
        for ctx in contexts {
            let Some(f) = self.contexts.get(ctx).and_then(|c| c.get(&tag)) else { break };
            best = Some(f);
            if !self.ambiguous.contains(&(ctx.clone(), tag)) {
                break;
            }
        }
        best
    }
}

fn zigzag(v: u64) -> i64 {
    ((v >> 1) as i64) ^ -((v & 1) as i64)
}

/// A decimal number as FlutterFlow's JSON writes it: whole numbers without decimals, NaN and infinities as text.
pub fn double_json(f: f64) -> J {
    if f.is_nan() {
        J::Str("NaN".into())
    } else if f.is_infinite() {
        J::Str(if f > 0.0 { "Infinity" } else { "-Infinity" }.into())
    } else if f == (f as i64) as f64 && f.abs() < 9.2e18 {
        J::Int(f as i64)
    } else {
        J::Float(f)
    }
}

/// RFC 3339 text of a timestamp, its fraction in milli-, micro- or nanoseconds as needed.
pub fn timestamp(seconds: i64, nanos: i64) -> String {
    let days = seconds.div_euclid(86400);
    let secs = seconds.rem_euclid(86400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    let fraction = if nanos == 0 {
        String::new()
    } else if nanos % 1_000_000 == 0 {
        format!(".{:03}", nanos / 1_000_000)
    } else if nanos % 1000 == 0 {
        format!(".{:06}", nanos / 1000)
    } else {
        format!(".{nanos:09}")
    };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}{fraction}Z", secs / 3600, secs / 60 % 60, secs % 60)
}

pub fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for chunk in b.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A scalar value read from the wire, as the JSON writes it (None: an enum value the schema doesn't know).
pub fn scalar(kind: Scalar, wire: Wire, values: &HashMap<u64, String>) -> Option<J> {
    Some(match (kind, wire) {
        (Scalar::Bool, Wire::Varint(v)) => J::Bool(v != 0),
        (Scalar::Int, Wire::Varint(v)) => J::Int(if v >= 1 << 63 { v as i64 as i32 as i64 } else { v as i64 }),
        (Scalar::Int64, Wire::Varint(v)) => J::Str((v as i64).to_string()),
        (Scalar::UInt64, Wire::Varint(v)) => J::Str(v.to_string()),
        (Scalar::SInt32, Wire::Varint(v)) => J::Int(zigzag(v)),
        (Scalar::SInt64, Wire::Varint(v)) => J::Str(zigzag(v).to_string()),
        (Scalar::Enum, Wire::Varint(v)) => J::Str(values.get(&v)?.clone()),
        (Scalar::Double, Wire::Fixed64(v)) => double_json(f64::from_bits(v)),
        (Scalar::Fixed64, Wire::Fixed64(v)) => J::Str(v.to_string()),
        (Scalar::SFixed64, Wire::Fixed64(v)) => J::Str((v as i64).to_string()),
        (Scalar::Float, Wire::Fixed32(v)) => double_json(f32::from_bits(v) as f64),
        (Scalar::Fixed32, Wire::Fixed32(v)) => J::Int(v as i64),
        (Scalar::SFixed32, Wire::Fixed32(v)) => J::Int(v as i32 as i64),
        (Scalar::String, Wire::Len(b)) => J::Str(String::from_utf8_lossy(b).into_owned()),
        (Scalar::Bytes, Wire::Len(b)) => J::Str(base64(b)),
        (Scalar::Timestamp, Wire::Len(b)) => {
            let (mut seconds, mut nanos) = (0i64, 0i64);
            for (tag, w) in parse(b)? {
                match (tag, w) {
                    (1, Wire::Varint(v)) => seconds = v as i64,
                    (2, Wire::Varint(v)) => nanos = v as i64 as i32 as i64,
                    _ => {}
                }
            }
            J::Str(timestamp(seconds, nanos))
        }
        _ => return None,
    })
}

/// The values a packed list holds.
pub fn unpack(kind: Scalar, b: &[u8]) -> Vec<Wire<'_>> {
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        match kind.wire() {
            0 => match varint(b, &mut i) {
                Some(v) => out.push(Wire::Varint(v)),
                None => break,
            },
            1 => match b.get(i..i + 8) {
                Some(v) => {
                    out.push(Wire::Fixed64(u64::from_le_bytes(v.try_into().unwrap())));
                    i += 8;
                }
                None => break,
            },
            5 => match b.get(i..i + 4) {
                Some(v) => {
                    out.push(Wire::Fixed32(u32::from_le_bytes(v.try_into().unwrap())));
                    i += 4;
                }
                None => break,
            },
            _ => break,
        }
    }
    out
}

/// The text field `name` of a serialized `schema` message's root (a library's project name), read without the rest.
pub fn root_text(bytes: &[u8], schema: &str, name: &str) -> Option<String> {
    let s = Schema::builtin();
    let contexts = Path::root(schema).contexts(s.depth);
    let mut found = None;
    for (tag, w) in parse(bytes)? {
        if let (Some(f), Wire::Len(b)) = (s.field(&contexts, tag), w) {
            if f.name.as_deref() == Some(name) {
                found = Some(String::from_utf8_lossy(b).into_owned());
            }
        }
    }
    found
}

/// The fields of a serialized `schema` message the learned schema doesn't know at all (`<message context> #<number>`):
/// a field FlutterFlow added since the schema was learned, which `decode` leaves out. (The fields FlutterFlow's
/// classes didn't know either are known, without a name.)
pub fn unknown_fields(bytes: &[u8], schema: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    unknown_in(Schema::builtin(), bytes, &Path::root(schema), &mut out);
    out
}

fn unknown_in(s: &Schema, bytes: &[u8], path: &Path, out: &mut std::collections::BTreeSet<String>) {
    let Some(fields) = parse(bytes) else { return };
    let contexts = path.contexts(s.depth);
    for (tag, w) in fields {
        let Some(field) = s.field(&contexts, tag) else {
            out.insert(format!("{} #{tag}", contexts.last().map(String::as_str).unwrap_or("")));
            continue;
        };
        let (Some(name), Wire::Len(b)) = (&field.name, w) else { continue };
        match field.kind(2) {
            Some(Kind::Message) => unknown_in(s, b, &path.child(name), out),
            Some(Kind::Map { value: None, .. }) => {
                for (t, entry) in parse(b).unwrap_or_default() {
                    if let (2, Wire::Len(v)) = (t, entry) {
                        unknown_in(s, v, &path.child(&format!("{name}{{}}")), out);
                    }
                }
            }
            _ => {}
        }
    }
}

/// A template's source read as FlutterFlow's JSON of it, `schema` its message (FFProject, FFWidgetClass,
/// FFCustomCode).
pub fn decode(bytes: &[u8], schema: &str) -> Result<J, String> {
    decode_with(Schema::builtin(), bytes, schema)
}

pub fn decode_with(s: &Schema, bytes: &[u8], schema: &str) -> Result<J, String> {
    message(s, bytes, &Path::root(schema)).map(J::Obj).ok_or_else(|| format!("This isn't a serialized {schema}."))
}

fn message(s: &Schema, bytes: &[u8], path: &Path) -> Option<Obj> {
    let fields = parse(bytes)?;
    let contexts = path.contexts(s.depth);
    // The values of each field in their order, the fields in the order of their numbers.
    let mut by_tag: Vec<(u32, Vec<Wire>)> = vec![];
    for (tag, w) in fields {
        match by_tag.iter_mut().find(|(t, _)| *t == tag) {
            Some((_, v)) => v.push(w),
            None => by_tag.push((tag, vec![w])),
        }
    }
    by_tag.sort_by_key(|(t, _)| *t);
    let mut out = Obj::new();
    for (tag, values) in by_tag {
        let Some(field) = s.field(&contexts, tag) else { continue };
        let Some(name) = &field.name else { continue };
        if let Some(v) = value(s, field, name, &values, path) {
            out.insert(name.clone(), v);
        }
    }
    Some(out)
}

fn value(s: &Schema, field: &Field, name: &str, values: &[Wire], path: &Path) -> Option<J> {
    let first = field.kind(values[0].code())?;
    match first {
        Kind::Map { int_key, value } => {
            let mut out = Obj::new();
            let child = path.child(&format!("{name}{{}}"));
            for w in values {
                let Wire::Len(b) = w else { continue };
                let entry = parse(b)?;
                let key = entry.iter().rev().find(|(t, _)| *t == 1).map(|(_, w)| match w {
                    Wire::Len(k) => String::from_utf8_lossy(k).into_owned(),
                    Wire::Varint(v) => if *int_key { (*v as i64).to_string() } else { v.to_string() },
                    _ => String::new(),
                }).unwrap_or_else(|| if *int_key { "0".into() } else { String::new() });
                let raw = entry.iter().rev().find(|(t, _)| *t == 2).map(|(_, w)| *w);
                let v = match value {
                    None => J::Obj(match raw {
                        Some(Wire::Len(b)) => message(s, b, &child)?,
                        _ => Obj::new(),
                    }),
                    Some(kind) => match raw {
                        Some(w) => match scalar(*kind, w, &field.values) {
                            Some(v) => v,
                            None => continue,
                        },
                        None => default_scalar(*kind, &field.values),
                    },
                };
                out.insert(key, v);
            }
            Some(J::Obj(out))
        }
        _ if field.repeated => {
            let mut out = vec![];
            let child = path.child(name);
            for w in values {
                match (field.kind(w.code()), w) {
                    (Some(Kind::Message), Wire::Len(b)) => out.push(J::Obj(message(s, b, &child)?)),
                    (Some(Kind::Scalar(k)), Wire::Len(b)) if k.wire() != 2 => {
                        out.extend(unpack(*k, b).into_iter().filter_map(|v| scalar(*k, v, &field.values)));
                    }
                    (Some(Kind::Scalar(k)), w) => out.extend(scalar(*k, *w, &field.values)),
                    _ => {}
                }
            }
            (!out.is_empty()).then_some(J::Arr(out))
        }
        Kind::Message => {
            // A message written in parts is their merge: the parts one after the other.
            let parts: Vec<&[u8]> = values.iter().filter_map(|w| if let Wire::Len(b) = w { Some(*b) } else { None }).collect();
            let joined;
            let bytes = if parts.len() == 1 { parts[0] } else { joined = parts.concat(); &joined };
            Some(J::Obj(message(s, bytes, &path.child(name))?))
        }
        Kind::Scalar(_) => {
            // The last value it was given (an unknown enum value leaves the one before).
            values.iter().rev().find_map(|w| match field.kind(w.code())? {
                Kind::Scalar(k) => scalar(*k, *w, &field.values),
                _ => None,
            })
        }
    }
}

/// The value a map's entry has when its value isn't written.
pub fn default_scalar(kind: Scalar, values: &HashMap<u64, String>) -> J {
    match kind {
        Scalar::Bool => J::Bool(false),
        Scalar::Int | Scalar::SInt32 | Scalar::Fixed32 | Scalar::SFixed32 | Scalar::Double | Scalar::Float => J::Int(0),
        Scalar::Int64 | Scalar::UInt64 | Scalar::SInt64 | Scalar::Fixed64 | Scalar::SFixed64 => J::Str("0".into()),
        Scalar::Enum => values.get(&0).cloned().map(J::Str).unwrap_or(J::Null),
        Scalar::String | Scalar::Bytes => J::Str(String::new()),
        Scalar::Timestamp => J::Str(timestamp(0, 0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_and_bytes_are_written_as_the_json_writes_them() {
        assert_eq!(timestamp(1633382414, 919000000), "2021-10-04T21:20:14.919Z");
        assert_eq!(timestamp(0, 0), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp(951782400, 1000), "2000-02-29T00:00:00.000001Z");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64(b"abc"), "YWJj");
        assert_eq!(double_json(2.0), J::Int(2));
        assert_eq!(double_json(f32::from_bits(0x3ecccccd) as f64), J::Float(0.4000000059604645));
    }
}

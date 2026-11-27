//! The values a template is migrated as: JSON whose objects keep their keys in the order they were set, as the
//! migration's rules expect (a key renamed goes last, a key replaced keeps its place), with integers and decimals
//! told apart (`1` and `1.0` are different values of the export).
//!
//! `dumps` writes them as the archives of the former Python chain did (`json.dumps(v, ensure_ascii=False,
//! separators=(",", ":"))`): the files given to the importer are the same text.

use indexmap::IndexMap;
use std::fmt::Write as _;

pub type Obj = IndexMap<String, J>;

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Obj),
}

impl Default for J {
    fn default() -> Self {
        J::Null
    }
}

impl From<&str> for J {
    fn from(s: &str) -> Self {
        J::Str(s.to_string())
    }
}

impl From<String> for J {
    fn from(s: String) -> Self {
        J::Str(s)
    }
}

impl From<Obj> for J {
    fn from(o: Obj) -> Self {
        J::Obj(o)
    }
}

impl From<Vec<J>> for J {
    fn from(a: Vec<J>) -> Self {
        J::Arr(a)
    }
}

impl From<bool> for J {
    fn from(b: bool) -> Self {
        J::Bool(b)
    }
}

impl From<i64> for J {
    fn from(i: i64) -> Self {
        J::Int(i)
    }
}

/// An object of `pairs`, in their order.
pub fn obj<const N: usize>(pairs: [(&str, J); N]) -> J {
    J::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// `{key: <key>}`.
pub fn key_ref(key: J) -> J {
    obj([("key", key)])
}

impl J {
    pub fn as_obj(&self) -> Option<&Obj> {
        match self {
            J::Obj(o) => Some(o),
            _ => None,
        }
    }

    pub fn as_obj_mut(&mut self) -> Option<&mut Obj> {
        match self {
            J::Obj(o) => Some(o),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&Vec<J>> {
        match self {
            J::Arr(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            J::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn is_obj(&self) -> bool {
        matches!(self, J::Obj(_))
    }

    pub fn is_null(&self) -> bool {
        matches!(self, J::Null)
    }

    /// `self[key]` when `self` is an object holding it.
    pub fn get(&self, key: &str) -> Option<&J> {
        self.as_obj().and_then(|o| o.get(key))
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut J> {
        self.as_obj_mut().and_then(|o| o.get_mut(key))
    }

    /// `self.get(key) or {}` read as an object (Python's `(x.get(k) or {}).get(…)`): the object, else an empty one.
    pub fn sub(&self, key: &str) -> &J {
        static EMPTY: std::sync::OnceLock<J> = std::sync::OnceLock::new();
        match self.get(key) {
            Some(v) if v.truthy() => v,
            _ => EMPTY.get_or_init(|| J::Obj(Obj::new())),
        }
    }

    /// The object's key `key`, as a string.
    pub fn str_at(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(J::as_str)
    }

    /// Python's truth of a value: `None`, `False`, `0`, `""`, `[]` and `{}` are false.
    pub fn truthy(&self) -> bool {
        match self {
            J::Null => false,
            J::Bool(b) => *b,
            J::Int(i) => *i != 0,
            J::Float(f) => *f != 0.0,
            J::Str(s) => !s.is_empty(),
            J::Arr(a) => !a.is_empty(),
            J::Obj(o) => !o.is_empty(),
        }
    }

    /// The elements of a list (none for anything else): Python's `for x in v or []` on a list.
    pub fn items(&self) -> &[J] {
        match self {
            J::Arr(a) => a,
            _ => &[],
        }
    }

    /// Python's `str(v)`.
    pub fn py_str(&self) -> String {
        match self {
            J::Str(s) => s.clone(),
            _ => self.py_repr(),
        }
    }

    /// Python's `repr(v)`.
    pub fn py_repr(&self) -> String {
        match self {
            J::Null => "None".into(),
            J::Bool(true) => "True".into(),
            J::Bool(false) => "False".into(),
            J::Int(i) => i.to_string(),
            J::Float(f) => float_repr(*f),
            J::Str(s) => py_str_repr(s),
            J::Arr(a) => format!("[{}]", a.iter().map(J::py_repr).collect::<Vec<_>>().join(", ")),
            J::Obj(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}: {}", py_str_repr(k), v.py_repr())).collect::<Vec<_>>().join(", ")),
        }
    }
}

static NULL: J = J::Null;

impl std::ops::Index<&str> for J {
    type Output = J;
    fn index(&self, key: &str) -> &J {
        self.get(key).unwrap_or(&NULL)
    }
}

impl std::ops::Index<usize> for J {
    type Output = J;
    fn index(&self, i: usize) -> &J {
        self.as_arr().and_then(|a| a.get(i)).unwrap_or(&NULL)
    }
}

/// Python's `repr` of a string (the quotes it picks, the escapes of the characters it doesn't print).
pub fn py_str_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                let _ = write!(out, "\\x{:02x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// Python's `repr` of a float: the shortest digits that read back the same number, written plainly from 1e-4 to
/// 1e16 (`0.0001`, `1e-05`, `1e+16`, `3.0`).
pub fn float_repr(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let sci = format!("{f:e}");
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => ("-", m),
        None => ("", mantissa),
    };
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let (digits, exp) = half_even(f.abs(), digits, exp);
    let decpt = exp + 1;
    if decpt <= -4 || decpt > 16 {
        let mut m = digits[..1].to_string();
        if digits.len() > 1 {
            m.push('.');
            m.push_str(&digits[1..]);
        }
        let e = decpt - 1;
        return format!("{sign}{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs());
    }
    let n = digits.len() as i32;
    let body = if decpt <= 0 {
        format!("0.{}{}", "0".repeat((-decpt) as usize), digits)
    } else if decpt >= n {
        format!("{}{}.0", digits, "0".repeat((decpt - n) as usize))
    } else {
        format!("{}.{}", &digits[..decpt as usize], &digits[decpt as usize..])
    };
    format!("{sign}{body}")
}

/// The shortest digits as Python picks them: of two as short that both read back the same number and lie as close
/// to it (`514.81817626953125` between `…312` and `…313`), the even one (Rust's formatting takes the upper one).
fn half_even(f: f64, digits: String, exp: i32) -> (String, i32) {
    let n = digits.len();
    let exact = |precision: usize| {
        let s = format!("{f:.precision$e}");
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        (m.chars().filter(|c| *c != '.').collect::<String>(), e.parse::<i32>().unwrap_or(0))
    };
    let (mut m, mut e) = exact(n + 24);
    if e != exp {
        return (digits, exp);
    }
    let tail = m[n..].to_string();
    if !(tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0')) {
        return (digits, exp);
    }
    // Possibly a tie: the whole expansion says.
    (m, e) = exact(800);
    if e != exp || !(m.as_bytes()[n] == b'5' && m[n + 1..].bytes().all(|b| b == b'0')) {
        return (digits, exp);
    }
    let head = &m[..n];
    let even = head.as_bytes()[n - 1] % 2 == 0;
    let candidate = if even { head.to_string() } else { return (digits, exp) };
    let text = format!("{}.{}e{exp}", &candidate[..1], &candidate[1..]);
    match text.parse::<f64>() {
        Ok(back) if back == f && candidate.len() == n => (candidate.trim_end_matches('0').to_string().max("0".into()), exp),
        _ => (digits, exp),
    }
}

/// The value as Python's `json.dumps(v, ensure_ascii=False, separators=(",", ":"))` writes it.
pub fn dumps(v: &J) -> String {
    let mut out = String::new();
    write_json(v, &mut out);
    out
}

fn write_json(v: &J, out: &mut String) {
    write_any(v, out, false);
}

/// The value as JavaScript's `JSON.stringify(v)` writes it (the catalogue's files, as the former Node collector wrote
/// them): numbers as JavaScript writes them, NaN and infinities as null.
pub fn dumps_js(v: &J) -> String {
    let mut out = String::new();
    write_any(v, &mut out, true);
    out
}

/// JavaScript's `Number.prototype.toString()` of a finite number: the shortest digits that read back the same,
/// without exponent from 1e-6 up to 1e21.
pub fn js_number(f: f64) -> String {
    if f == 0.0 {
        return "0".into();
    }
    if !f.is_finite() {
        return "null".into();
    }
    let sci = format!("{:e}", f.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exp.parse::<i32>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let mantissa = if k == 1 { digits.clone() } else { format!("{}.{}", &digits[..1], &digits[1..]) };
        format!("{mantissa}e{}{}", if n - 1 >= 0 { "+" } else { "-" }, (n - 1).abs())
    };
    if f < 0.0 { format!("-{body}") } else { body }
}

fn write_any(v: &J, out: &mut String, js: bool) {
    match v {
        J::Null => out.push_str("null"),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Int(i) => {
            let _ = write!(out, "{i}");
        }
        J::Float(f) if js => out.push_str(&js_number(*f)),
        J::Float(f) if f.is_nan() => out.push_str("NaN"),
        J::Float(f) if f.is_infinite() => out.push_str(if *f > 0.0 { "Infinity" } else { "-Infinity" }),
        J::Float(f) => out.push_str(&float_repr(*f)),
        J::Str(s) => write_str(s, out),
        J::Arr(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_any(x, out, js);
            }
            out.push(']');
        }
        J::Obj(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_str(k, out);
                out.push(':');
                write_any(x, out, js);
            }
            out.push('}');
        }
    }
}

fn write_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The value as Python's `json.dumps(v, indent=indent)` writes it (ASCII only, `", "` and `": "` between items when
/// not indented): the cache's index and errors.
pub fn dumps_ascii(v: &J, indent: Option<usize>) -> String {
    let mut out = String::new();
    write_ascii(v, indent, 0, &mut out);
    out
}

fn write_ascii(v: &J, indent: Option<usize>, depth: usize, out: &mut String) {
    let (open_sep, item_sep, close_sep) = match indent {
        Some(n) => (format!("\n{}", " ".repeat(n * (depth + 1))), format!(",\n{}", " ".repeat(n * (depth + 1))), format!("\n{}", " ".repeat(n * depth))),
        None => (String::new(), ", ".to_string(), String::new()),
    };
    match v {
        J::Str(s) => {
            let mut raw = String::new();
            write_str(s, &mut raw);
            for c in raw.chars() {
                if (c as u32) < 0x80 {
                    out.push(c);
                } else {
                    let mut units = [0u16; 2];
                    for u in c.encode_utf16(&mut units) {
                        let _ = write!(out, "\\u{:04x}", u);
                    }
                }
            }
        }
        J::Arr(a) if !a.is_empty() => {
            out.push('[');
            out.push_str(&open_sep);
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push_str(&item_sep);
                }
                write_ascii(x, indent, depth + 1, out);
            }
            out.push_str(&close_sep);
            out.push(']');
        }
        J::Obj(o) if !o.is_empty() => {
            out.push('{');
            out.push_str(&open_sep);
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push_str(&item_sep);
                }
                write_ascii(&J::Str(k.clone()), indent, depth + 1, out);
                out.push_str(": ");
                write_ascii(x, indent, depth + 1, out);
            }
            out.push_str(&close_sep);
            out.push('}');
        }
        other => write_json(other, out),
    }
}

/// A JSON text read with its objects' keys in their order and its decimals read exactly (Python's `json.loads`;
/// serde_json's quick reading of decimals is off by one unit in the last place for some).
pub fn loads(text: &str) -> Result<J, String> {
    let mut p = Parser { b: text.as_bytes(), i: 0, text };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i != p.b.len() {
        return Err(format!("extra data at {}", p.i));
    }
    Ok(v)
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    text: &'a str,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn err<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} at {}", self.i))
    }

    fn eat(&mut self, word: &str, v: J) -> Result<J, String> {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Ok(v)
        } else {
            self.err("unexpected text")
        }
    }

    fn value(&mut self) -> Result<J, String> {
        match self.b.get(self.i) {
            Some(b'{') => {
                self.i += 1;
                let mut o = Obj::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(J::Obj(o));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return self.err("expected ':'");
                    }
                    self.i += 1;
                    self.ws();
                    let v = self.value()?;
                    o.insert(k, v);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(J::Obj(o));
                        }
                        _ => return self.err("expected ',' or '}'"),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut a = vec![];
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(J::Arr(a));
                }
                loop {
                    self.ws();
                    a.push(self.value()?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(J::Arr(a));
                        }
                        _ => return self.err("expected ',' or ']'"),
                    }
                }
            }
            Some(b'"') => Ok(J::Str(self.string()?)),
            Some(b't') => self.eat("true", J::Bool(true)),
            Some(b'f') => self.eat("false", J::Bool(false)),
            Some(b'n') => self.eat("null", J::Null),
            Some(b'N') => self.eat("NaN", J::Float(f64::NAN)),
            Some(b'I') => self.eat("Infinity", J::Float(f64::INFINITY)),
            Some(b'-') if self.b[self.i..].starts_with(b"-Infinity") => self.eat("-Infinity", J::Float(f64::NEG_INFINITY)),
            Some(b'-' | b'0'..=b'9') => {
                let start = self.i;
                let mut float = false;
                while let Some(c) = self.b.get(self.i) {
                    match c {
                        b'0'..=b'9' | b'-' | b'+' => {}
                        b'.' | b'e' | b'E' => float = true,
                        _ => break,
                    }
                    self.i += 1;
                }
                let s = &self.text[start..self.i];
                if !float {
                    if let Ok(i) = s.parse::<i64>() {
                        return Ok(J::Int(i));
                    }
                }
                s.parse::<f64>().map(J::Float).map_err(|e| format!("{e} at {start}"))
            }
            _ => self.err("unexpected character"),
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let h = self.text.get(self.i..self.i + 4).ok_or("short escape")?;
        self.i += 4;
        u32::from_str_radix(h, 16).map_err(|e| e.to_string())
    }

    fn string(&mut self) -> Result<String, String> {
        if self.b.get(self.i) != Some(&b'"') {
            return self.err("expected a string");
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let start = self.i;
            while self.i < self.b.len() && self.b[self.i] != b'"' && self.b[self.i] != b'\\' {
                self.i += 1;
            }
            out.push_str(&self.text[start..self.i]);
            match self.b.get(self.i) {
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let c = *self.b.get(self.i).ok_or("short escape")?;
                    self.i += 1;
                    match c {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xd800..0xdc00).contains(&u) && self.b[self.i..].starts_with(b"\\u") {
                                let save = self.i;
                                self.i += 2;
                                let low = self.hex4()?;
                                if (0xdc00..0xe000).contains(&low) {
                                    u = 0x10000 + ((u - 0xd800) << 10) + (low - 0xdc00);
                                } else {
                                    self.i = save;
                                }
                            }
                            out.push(char::from_u32(u).unwrap_or('\u{fffd}'));
                        }
                        _ => return self.err("bad escape"),
                    }
                }
                _ => return self.err("unterminated string"),
            }
        }
    }
}

/// The value as the app's JSON (`serde_json::Value`, its objects sorted by key).
pub fn to_value(v: &J) -> serde_json::Value {
    use serde_json::Value;
    match v {
        J::Null => Value::Null,
        J::Bool(b) => Value::Bool(*b),
        J::Int(i) => Value::from(*i),
        J::Float(f) => serde_json::Number::from_f64(*f).map(Value::Number).unwrap_or(Value::Null),
        J::Str(s) => Value::String(s.clone()),
        J::Arr(a) => Value::Array(a.iter().map(to_value).collect()),
        J::Obj(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), to_value(x))).collect()),
    }
}

/// The app's JSON as a value of the migration (objects in their sorted order).
pub fn from_value(v: &serde_json::Value) -> J {
    use serde_json::Value;
    match v {
        Value::Null => J::Null,
        Value::Bool(b) => J::Bool(*b),
        Value::Number(n) => n.as_i64().map(J::Int).unwrap_or_else(|| J::Float(n.as_f64().unwrap_or(0.0))),
        Value::String(s) => J::Str(s.clone()),
        Value::Array(a) => J::Arr(a.iter().map(from_value).collect()),
        Value::Object(o) => J::Obj(o.iter().map(|(k, x)| (k.clone(), from_value(x))).collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_are_written_as_python_writes_them() {
        for (f, s) in [(1.0, "1.0"), (0.1, "0.1"), (1e16, "1e+16"), (1e15, "1000000000000000.0"), (0.0001, "0.0001"), (0.00001, "1e-05"),
            (-2.5, "-2.5"), (123.456, "123.456"), (1.5e-7, "1.5e-07"), (0.4000000059604645, "0.4000000059604645"), (514.81817626953125, "514.8181762695312"), (1107.6363525390625, "1107.6363525390625"), (1e22, "1e+22"), (12345678901234567.0, "1.2345678901234568e+16")] {
            assert_eq!(float_repr(f), s, "{f}");
        }
    }

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        for (f, s) in [(1.0, "1"), (4.5, "4.5"), (-2.25, "-2.25"), (4.666666666666667, "4.666666666666667"), (1e21, "1e+21"), (1e20, "100000000000000000000"),
            (0.000001, "0.000001"), (1.5e-7, "1.5e-7"), (123.456, "123.456"), (0.1, "0.1")] {
            assert_eq!(js_number(f), s, "{f}");
        }
        assert_eq!(dumps_js(&loads(r#"{"b":[1,2.0,4.5],"a":"é"}"#).unwrap()), r#"{"b":[1,2,4.5],"a":"é"}"#);
    }

    #[test]
    fn texts_are_escaped_as_python_escapes_them() {
        let v = loads(r#"{"b":"a\"\\\n\u0001é ","a":[1,2.5,true,null]}"#).unwrap();
        assert_eq!(dumps(&v), "{\"b\":\"a\\\"\\\\\\n\\u0001é\u{2028}\",\"a\":[1,2.5,true,null]}");
    }
}

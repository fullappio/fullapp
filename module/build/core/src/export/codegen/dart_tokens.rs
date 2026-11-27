//! Dart read as tokens, with their brackets matched: what the passes of lot 4i (PLAN_CODE_PROPRE.md phase 4) need to
//! find an expression's extent in the code the generator writes (crate::export::codegen::standard_const,
//! crate::export::codegen::widget_rules). Not a parser: identifiers, numbers, strings (one token each, interpolations
//! included), and one token per other character; comments and spaces are left out.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Ident,
    Number,
    /// A string literal; `interpolated` when it holds a `$name` or `${…}` (never in a raw string).
    Str { interpolated: bool },
    /// Any other character: `(`, `,`, `.`, `=`…
    Punct(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tok {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

pub(crate) struct Tokens<'a> {
    pub src: &'a str,
    pub toks: Vec<Tok>,
    /// For each opening `(`, `[` or `{`, the index of its closing token (and the other way round); None elsewhere.
    pub pair: Vec<Option<usize>>,
}

fn ident_start(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'_' || c == b'$' }
fn ident_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' || c == b'$' }

/// The end of the string literal that starts at `i` (its opening quote; `raw` after an `r`), and whether it
/// interpolates.
fn string_end(b: &[u8], i: usize, raw: bool) -> (usize, bool) {
    let q = b[i];
    let triple = b.len() >= i + 3 && b[i + 1] == q && b[i + 2] == q;
    let mut j = if triple { i + 3 } else { i + 1 };
    let mut interpolated = false;
    while j < b.len() {
        let c = b[j];
        if !raw && c == b'\\' { j += 2; continue; }
        if triple {
            if c == q && b.get(j + 1) == Some(&q) && b.get(j + 2) == Some(&q) { return (j + 3, interpolated); }
        } else if c == q {
            return (j + 1, interpolated);
        } else if c == b'\n' {
            return (j, interpolated);
        }
        if !raw && c == b'$' {
            if b.get(j + 1) == Some(&b'{') {
                interpolated = true;
                j = code_end(b, j + 2);
                continue;
            }
            if b.get(j + 1).is_some_and(|&c| ident_start(c) && c != b'$') { interpolated = true; }
        }
        j += 1;
    }
    (j, interpolated)
}

/// The end (after the closing `}`) of the code of an interpolation `${…}` whose code starts at `i`.
fn code_end(b: &[u8], mut i: usize) -> usize {
    let mut depth = 1usize;
    while i < b.len() {
        match b[i] {
            b'\'' | b'"' => { i = string_end(b, i, false).0; continue; }
            b'r' if matches!(b.get(i + 1), Some(b'\'' | b'"')) && (i == 0 || !ident_char(b[i - 1])) => { i = string_end(b, i + 1, true).0; continue; }
            b'/' if b.get(i + 1) == Some(&b'/') => { while i < b.len() && b[i] != b'\n' { i += 1; } continue; }
            b'{' => depth += 1,
            b'}' => { depth -= 1; if depth == 0 { return i + 1; } }
            _ => {}
        }
        i += 1;
    }
    i
}

pub(crate) fn tokens(src: &str) -> Tokens<'_> {
    let b = src.as_bytes();
    let mut toks = vec![];
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() { i += 1; continue; }
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' { i += 1; }
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let mut depth = 0usize;
            while i < b.len() {
                if b[i] == b'/' && b.get(i + 1) == Some(&b'*') { depth += 1; i += 2; continue; }
                if b[i] == b'*' && b.get(i + 1) == Some(&b'/') { depth -= 1; i += 2; if depth == 0 { break; } continue; }
                i += 1;
            }
            continue;
        }
        if c == b'r' && matches!(b.get(i + 1), Some(b'\'' | b'"')) {
            let (end, _) = string_end(b, i + 1, true);
            toks.push(Tok { kind: Kind::Str { interpolated: false }, start: i, end });
            i = end;
            continue;
        }
        if c == b'\'' || c == b'"' {
            let (end, interpolated) = string_end(b, i, false);
            toks.push(Tok { kind: Kind::Str { interpolated }, start: i, end });
            i = end;
            continue;
        }
        if ident_start(c) {
            let mut j = i;
            while j < b.len() && ident_char(b[j]) { j += 1; }
            toks.push(Tok { kind: Kind::Ident, start: i, end: j });
            i = j;
            continue;
        }
        if c.is_ascii_digit() {
            let mut j = i;
            if c == b'0' && matches!(b.get(i + 1), Some(b'x' | b'X')) {
                j += 2;
                while j < b.len() && b[j].is_ascii_hexdigit() { j += 1; }
            } else {
                while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'_') { j += 1; }
                if j < b.len() && b[j] == b'.' && b.get(j + 1).is_some_and(u8::is_ascii_digit) {
                    j += 1;
                    while j < b.len() && b[j].is_ascii_digit() { j += 1; }
                }
                if j < b.len() && matches!(b[j], b'e' | b'E') && b.get(j + 1).is_some_and(|c| c.is_ascii_digit() || *c == b'-' || *c == b'+') {
                    j += 2;
                    while j < b.len() && b[j].is_ascii_digit() { j += 1; }
                }
            }
            toks.push(Tok { kind: Kind::Number, start: i, end: j });
            i = j;
            continue;
        }
        // One token per other character (a multi-byte character is one token too).
        let len = src[i..].chars().next().map_or(1, char::len_utf8);
        toks.push(Tok { kind: Kind::Punct(if len == 1 { c } else { 0 }), start: i, end: i + len });
        i += len;
    }
    let mut pair = vec![None; toks.len()];
    let mut stack: Vec<usize> = vec![];
    for (k, t) in toks.iter().enumerate() {
        match t.kind {
            Kind::Punct(b'(' | b'[' | b'{') => stack.push(k),
            Kind::Punct(c @ (b')' | b']' | b'}')) => {
                let open = match c { b')' => b'(', b']' => b'[', _ => b'{' };
                if let Some(&o) = stack.last() {
                    if toks[o].kind == Kind::Punct(open) {
                        stack.pop();
                        pair[o] = Some(k);
                        pair[k] = Some(o);
                    }
                }
            }
            _ => {}
        }
    }
    Tokens { src, toks, pair }
}

impl<'a> Tokens<'a> {
    pub(crate) fn text(&self, k: usize) -> &'a str { &self.src[self.toks[k].start..self.toks[k].end] }

    pub(crate) fn is(&self, k: usize, c: u8) -> bool { self.toks.get(k).is_some_and(|t| t.kind == Kind::Punct(c)) }

    pub(crate) fn ident(&self, k: usize) -> Option<&'a str> {
        self.toks.get(k).filter(|t| t.kind == Kind::Ident).map(|t| &self.src[t.start..t.end])
    }

    /// Whether the tokens `k` and `k + 1` touch (`=>`, `?.`, `..`).
    pub(crate) fn joined(&self, k: usize) -> bool {
        k + 1 < self.toks.len() && self.toks[k].end == self.toks[k + 1].start
    }

    /// Whether `k` starts `=>`.
    pub(crate) fn arrow(&self, k: usize) -> bool { self.is(k, b'=') && self.is(k + 1, b'>') && self.joined(k) }

    /// The index after the type arguments `<…>` that start at `k` (a `<`), when they are type arguments (names, dots,
    /// commas, `?` and nested `<…>` only).
    pub(crate) fn type_args_end(&self, k: usize) -> Option<usize> {
        if !self.is(k, b'<') { return None; }
        let mut depth = 0usize;
        let mut i = k;
        while i < self.toks.len() {
            match self.toks[i].kind {
                Kind::Punct(b'<') => depth += 1,
                Kind::Punct(b'>') => { depth -= 1; if depth == 0 { return Some(i + 1); } }
                Kind::Punct(b',' | b'.' | b'?') | Kind::Ident => {}
                Kind::Punct(b'(') => i = self.pair[i]?,
                _ => return None,
            }
            i += 1;
        }
        None
    }

    /// The end (exclusive) of the expression that starts at `k`: the first `,`, `;` or closing bracket at its level.
    pub(crate) fn expression_end(&self, k: usize) -> usize {
        let mut i = k;
        while i < self.toks.len() {
            match self.toks[i].kind {
                Kind::Punct(b'(' | b'[' | b'{') => match self.pair[i] { Some(close) => i = close, None => return self.toks.len() },
                Kind::Punct(b'<') => {
                    if let Some(end) = self.type_args_end(i).filter(|&e| self.is(e, b'[') || self.is(e, b'{') || self.is(e, b'(')) {
                        i = end;
                        continue;
                    }
                }
                Kind::Punct(b',' | b';' | b')' | b']' | b'}') => return i,
                _ => {}
            }
            i += 1;
        }
        i
    }

    /// The items of the bracket that opens at `open`: each item's token range, split at the commas of its level (a
    /// trailing comma gives no empty item).
    pub(crate) fn items(&self, open: usize) -> Vec<(usize, usize)> {
        let Some(close) = self.pair[open] else { return vec![] };
        let mut out = vec![];
        let mut start = open + 1;
        let mut i = open + 1;
        while i < close {
            match self.toks[i].kind {
                Kind::Punct(b'(' | b'[' | b'{') => { i = self.pair[i].unwrap_or(close); }
                // Type arguments before a literal or a call (`<String, dynamic>{…}`): their commas aren't the item's.
                Kind::Punct(b'<') => {
                    if let Some(end) = self.type_args_end(i).filter(|&e| self.is(e, b'[') || self.is(e, b'{') || self.is(e, b'(')) {
                        i = end;
                        continue;
                    }
                }
                Kind::Punct(b',') => { out.push((start, i)); start = i + 1; }
                _ => {}
            }
            i += 1;
        }
        if start < close { out.push((start, close)); }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_comments_and_brackets() {
        let src = "Text('a ${b(\"}\")} c', r'$x') // (\n/* ( */ [1.5e3, 0xFF]";
        let t = tokens(src);
        let texts: Vec<&str> = (0..t.toks.len()).map(|k| t.text(k)).collect();
        assert_eq!(texts, ["Text", "(", "'a ${b(\"}\")} c'", ",", "r'$x'", ")", "[", "1.5e3", ",", "0xFF", "]"]);
        assert_eq!(t.toks[2].kind, Kind::Str { interpolated: true });
        assert_eq!(t.toks[4].kind, Kind::Str { interpolated: false });
        assert_eq!(t.pair[1], Some(5));
        assert_eq!(t.items(6), vec![(7, 8), (9, 10)]);
    }
}

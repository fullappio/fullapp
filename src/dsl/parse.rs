//! The lexer and recursive-descent parser of the Dart page format (crate::dsl): exactly the subset it writes, plus
//! the variations an agent naturally writes (double quotes, `const`, `<Widget>[…]`, comments, no trailing comma,
//! adjacent strings). Anything else is refused with its line and column.

use std::fmt;

/// Where something is in the text: line and column, both from 1 (the column counts characters).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Pos {
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

/// A problem in a Dart page, said where it is and, inside a widget, which one (`Text #56`).
#[derive(Clone, Debug, PartialEq)]
pub struct DslError {
    pub line: usize,
    pub column: usize,
    /// The widget it is in (`Text #56`, `Text (new)`), or the page / component.
    pub widget: Option<String>,
    pub message: String,
}

impl DslError {
    pub fn at(pos: Pos, widget: Option<&str>, message: impl Into<String>) -> DslError {
        DslError { line: pos.line, column: pos.column, widget: widget.map(str::to_string), message: message.into() }
    }
}

impl fmt::Display for DslError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.widget {
            Some(w) => write!(f, "{}:{}: {w}: {}", self.line, self.column, self.message),
            None => write!(f, "{}:{}: {}", self.line, self.column, self.message),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Str(String),
    /// A number as JSON text ("24", "24.0", "1e3"; Dart's hex and `.5` already turned into JSON).
    Num(String),
    Punct(char),
    Eof,
}

impl Tok {
    fn describe(&self) -> String {
        match self {
            Tok::Ident(s) => format!("`{s}`"),
            Tok::Str(_) => "a string".into(),
            Tok::Num(n) => format!("the number {n}"),
            Tok::Punct(c) => format!("`{c}`"),
            Tok::Eof => "the end of the file".into(),
        }
    }
}

struct Lexer<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    pos: Pos,
    /// Problems that don't stop reading (a `$` in a string).
    errors: Vec<DslError>,
}

impl<'a> Lexer<'a> {
    fn peek(&mut self) -> Option<char> {
        self.chars.peek().copied()
    }

    fn peek2(&self) -> Option<char> {
        let mut it = self.chars.clone();
        it.next();
        it.next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.chars.next()?;
        if c == '\n' {
            self.pos.line += 1;
            self.pos.column = 1;
        } else {
            self.pos.column += 1;
        }
        Some(c)
    }

    /// Spaces and comments (`//`, `/* */`, nested as in Dart).
    fn skip_blank(&mut self) -> Result<(), DslError> {
        loop {
            match (self.peek(), self.peek2()) {
                (Some(c), _) if c.is_whitespace() => { self.bump(); }
                (Some('/'), Some('/')) => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                (Some('/'), Some('*')) => {
                    let start = self.pos;
                    self.bump();
                    self.bump();
                    let mut depth = 1;
                    while depth > 0 {
                        match (self.bump(), self.peek()) {
                            (None, _) => return Err(DslError::at(start, None, "this /* comment is never closed: add */")),
                            (Some('*'), Some('/')) => { self.bump(); depth -= 1; }
                            (Some('/'), Some('*')) => { self.bump(); depth += 1; }
                            _ => {}
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn next(&mut self) -> Result<(Tok, Pos), DslError> {
        self.skip_blank()?;
        let start = self.pos;
        let Some(c) = self.peek() else { return Ok((Tok::Eof, start)) };
        if c == 'r' && matches!(self.peek2(), Some('\'') | Some('"')) {
            self.bump();
            return Ok((Tok::Str(self.string(start, true)?), start));
        }
        if c.is_alphabetic() || c == '_' {
            let mut s = String::new();
            while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                s.push(self.bump().unwrap());
            }
            return Ok((Tok::Ident(s), start));
        }
        if c.is_ascii_digit() || (c == '.' && self.peek2().is_some_and(|d| d.is_ascii_digit())) {
            return Ok((Tok::Num(self.number(start)?), start));
        }
        if c == '\'' || c == '"' {
            return Ok((Tok::Str(self.string(start, false)?), start));
        }
        self.bump();
        Ok((Tok::Punct(c), start))
    }

    /// A Dart number literal as JSON text: decimal kept as written (so that a stored f32 reads back the same),
    /// `0x…` and `.5` turned into their JSON form.
    fn number(&mut self, start: Pos) -> Result<String, DslError> {
        let mut s = String::new();
        if self.peek() == Some('0') && matches!(self.peek2(), Some('x') | Some('X')) {
            self.bump();
            self.bump();
            while self.peek().is_some_and(|c| c.is_ascii_alphanumeric()) {
                s.push(self.bump().unwrap());
            }
            return u64::from_str_radix(&s, 16).map(|n| n.to_string()).map_err(|_| DslError::at(start, None, format!("0x{s} isn't a number")));
        }
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            s.push(self.bump().unwrap());
        }
        if self.peek() == Some('.') && self.peek2().is_some_and(|d| d.is_ascii_digit()) {
            s.push(self.bump().unwrap());
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                s.push(self.bump().unwrap());
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            s.push(self.bump().unwrap());
            if matches!(self.peek(), Some('+') | Some('-')) {
                s.push(self.bump().unwrap());
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                s.push(self.bump().unwrap());
            }
        }
        if self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            let mut rest = s.clone();
            while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                rest.push(self.bump().unwrap());
            }
            return Err(DslError::at(start, None, format!("{rest} isn't a number")));
        }
        if s.starts_with('.') {
            s.insert(0, '0');
        }
        // Dart reads 007 as 7; JSON doesn't take leading zeros.
        if serde_json::from_str::<serde_json::Number>(&s).is_err() {
            s = match s.parse::<u64>() {
                Ok(n) => n.to_string(),
                Err(_) => s.parse::<f64>().ok().and_then(serde_json::Number::from_f64).map(|n| n.to_string()).ok_or_else(|| DslError::at(start, None, format!("{s} isn't a number")))?,
            };
        }
        Ok(s)
    }

    /// A string literal (its opening quote is next): '…', "…", '''…''', """…""", raw (r'…') or not.
    fn string(&mut self, start: Pos, raw: bool) -> Result<String, DslError> {
        let quote = self.bump().unwrap();
        let triple = self.peek() == Some(quote) && self.peek2() == Some(quote);
        if triple {
            self.bump();
            self.bump();
        }
        let mut out = String::new();
        loop {
            let at = self.pos;
            let Some(c) = self.bump() else {
                return Err(DslError::at(start, None, format!("this string is never closed: add its closing {}", if triple { format!("{quote}{quote}{quote}") } else { quote.to_string() })));
            };
            match c {
                c if c == quote => {
                    if !triple {
                        break;
                    }
                    if self.peek() == Some(quote) && self.peek2() == Some(quote) {
                        self.bump();
                        self.bump();
                        break;
                    }
                    out.push(c);
                }
                '\n' if !triple => return Err(DslError::at(start, None, format!("this string is never closed on its line: add its closing {quote}, or write \\n for a new line"))),
                '\\' if !raw => {
                    let Some(e) = self.bump() else { continue };
                    match e {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'v' => out.push('\u{b}'),
                        'x' => {
                            let h: String = (0..2).filter_map(|_| self.bump()).collect();
                            match u32::from_str_radix(&h, 16).ok().and_then(char::from_u32) {
                                Some(c) => out.push(c),
                                None => self.errors.push(DslError::at(at, None, format!("\\x{h} isn't a character: write \\xHH with two hex digits"))),
                            }
                        }
                        'u' => {
                            let h: String = if self.peek() == Some('{') {
                                self.bump();
                                let mut h = String::new();
                                while let Some(c) = self.bump() {
                                    if c == '}' { break; }
                                    h.push(c);
                                }
                                h
                            } else {
                                (0..4).filter_map(|_| self.bump()).collect()
                            };
                            match u32::from_str_radix(&h, 16).ok().and_then(char::from_u32) {
                                Some(c) => out.push(c),
                                None => self.errors.push(DslError::at(at, None, format!("\\u{h} isn't a character: write \\uXXXX or \\u{{X…}}"))),
                            }
                        }
                        '\n' => self.errors.push(DslError::at(at, None, "a \\ at the end of a line isn't a Dart escape: write \\n")),
                        other => out.push(other),
                    }
                }
                '$' if !raw => {
                    let mut name = String::new();
                    if self.peek() == Some('{') {
                        name.push('{');
                        while let Some(c) = self.peek() {
                            if c == quote || c == '\n' { break; }
                            name.push(self.bump().unwrap());
                            if c == '}' { break; }
                        }
                    } else {
                        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                            name.push(self.bump().unwrap());
                        }
                    }
                    self.errors.push(DslError::at(at, None, format!(
                        "string interpolation (${name}) isn't part of the format: write the text itself, and \\$ for a dollar sign")));
                    out.push('$');
                    out.push_str(&name);
                }
                c => out.push(c),
            }
        }
        Ok(out)
    }
}

/// A value as written, with where it starts.
#[derive(Clone, Debug)]
pub struct Expr {
    pub pos: Pos,
    pub kind: ExprKind,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Str(String),
    /// JSON number text.
    Num(String),
    Bool(bool),
    Null,
    List(Vec<Expr>),
    /// Entries in order, each key with where it is.
    Map(Vec<(String, Pos, Expr)>),
    Call(Call),
    /// Something refused (an error was recorded): a variable, a Dart expression.
    Invalid,
}

/// `Name(args)`: a widget, `Page` or `Component`.
#[derive(Clone, Debug)]
pub struct Call {
    pub name: String,
    pub pos: Pos,
    pub args: Vec<Arg>,
    /// Arguments written without a name (refused later, with the widget they belong to).
    pub positional: Vec<Expr>,
}

#[derive(Clone, Debug)]
pub struct Arg {
    pub name: String,
    pub pos: Pos,
    pub value: Expr,
}

pub struct Parser {
    toks: Vec<(Tok, Pos)>,
    i: usize,
    /// Problems that don't stop reading (a variable instead of a value…).
    pub errors: Vec<DslError>,
}

/// What a value is, as the parser's messages say it.
const VALUE: &str = "a value (a string, a number, true, false, null, [a list], {a map} or a Widget(…))";

impl Parser {
    pub fn new(text: &str) -> Result<Parser, Vec<DslError>> {
        let mut lexer = Lexer { chars: text.chars().peekable(), pos: Pos { line: 1, column: 1 }, errors: vec![] };
        let mut toks = vec![];
        loop {
            match lexer.next() {
                Ok((Tok::Eof, pos)) => {
                    toks.push((Tok::Eof, pos));
                    break;
                }
                Ok(t) => toks.push(t),
                Err(e) => {
                    lexer.errors.push(e);
                    return Err(lexer.errors);
                }
            }
        }
        Ok(Parser { toks, i: 0, errors: lexer.errors })
    }

    fn tok(&self) -> &Tok {
        &self.toks[self.i].0
    }

    fn pos(&self) -> Pos {
        self.toks[self.i].1
    }

    fn ahead(&self, n: usize) -> &Tok {
        &self.toks[(self.i + n).min(self.toks.len() - 1)].0
    }

    fn bump(&mut self) -> (Tok, Pos) {
        let t = self.toks[self.i].clone();
        if self.i + 1 < self.toks.len() {
            self.i += 1;
        }
        t
    }

    fn is(&self, c: char) -> bool {
        *self.tok() == Tok::Punct(c)
    }

    fn is_ident(&self, s: &str) -> bool {
        matches!(self.tok(), Tok::Ident(x) if x == s)
    }

    /// The file: `[final|var|const] [Type] name = Page(…);` (the declaration is optional), and nothing else.
    pub fn file(&mut self, expected: &str) -> Result<Call, DslError> {
        if self.is_ident("import") || self.is_ident("library") || self.is_ident("part") {
            return Err(DslError::at(self.pos(), None, format!("{} isn't part of the format: the file holds only `final … = {expected}(…);`, remove the line", self.tok().describe())));
        }
        if self.is_ident("final") || self.is_ident("var") || self.is_ident("const") {
            self.bump();
        }
        match (self.tok(), self.ahead(1), self.ahead(2)) {
            (Tok::Ident(_), Tok::Ident(_), Tok::Punct('=')) => { self.bump(); self.bump(); self.bump(); }
            (Tok::Ident(_), Tok::Punct('='), _) => { self.bump(); self.bump(); }
            _ => {}
        }
        while self.is_ident("const") || self.is_ident("new") {
            self.bump();
        }
        let (tok, pos) = self.bump();
        let call = match tok {
            Tok::Ident(name) if self.is('(') => {
                self.bump();
                self.call_args(name, pos)?
            }
            other => return Err(DslError::at(pos, None, format!("expected {expected}( to start the file, found {}", other.describe()))),
        };
        if self.is(';') {
            self.bump();
        }
        if *self.tok() != Tok::Eof {
            return Err(DslError::at(self.pos(), None, format!("expected the end of the file after the {}(…) that started at {}, found {}: a file holds one {}", call.name, call.pos, self.tok().describe(), expected.to_lowercase())));
        }
        Ok(call)
    }

    /// The arguments of `name(`, up to its `)`.
    fn call_args(&mut self, name: String, pos: Pos) -> Result<Call, DslError> {
        let mut call = Call { name, pos, args: vec![], positional: vec![] };
        loop {
            if self.is(')') {
                self.bump();
                return Ok(call);
            }
            if *self.tok() == Tok::Eof {
                return Err(DslError::at(call.pos, None, format!("{}( is never closed: add ) (the file ended at {})", call.name, self.pos())));
            }
            if self.is(']') || self.is('}') {
                return Err(DslError::at(self.pos(), None, format!("found {} but {}( opened at {} isn't closed: add ) before it", self.tok().describe(), call.name, call.pos)));
            }
            match (self.tok().clone(), self.ahead(1)) {
                (Tok::Ident(arg), Tok::Punct(':')) => {
                    let at = self.pos();
                    self.bump();
                    self.bump();
                    let value = self.value()?;
                    call.args.push(Arg { name: arg, pos: at, value });
                }
                _ => {
                    let value = self.value()?;
                    call.positional.push(value);
                }
            }
            if self.is(',') {
                self.bump();
            } else if !self.is(')') {
                let found = self.tok().describe();
                let hint = match self.tok() {
                    Tok::Punct(']') | Tok::Punct('}') | Tok::Eof => format!("{}( opened at {} isn't closed: add ) before it", call.name, call.pos),
                    _ => "add a comma between two arguments".into(),
                };
                return Err(DslError::at(self.pos(), None, format!("expected , or ) after the argument of {}(, found {found}: {hint}", call.name)));
            }
        }
    }

    /// A value.
    fn value(&mut self) -> Result<Expr, DslError> {
        while self.is_ident("const") || self.is_ident("new") {
            self.bump();
        }
        // `<Widget>[…]`, `<String, dynamic>{…}`: the type is left aside.
        if self.is('<') {
            let start = self.pos();
            let mut depth = 0;
            loop {
                match self.bump().0 {
                    Tok::Punct('<') => depth += 1,
                    Tok::Punct('>') => {
                        depth -= 1;
                        if depth == 0 { break; }
                    }
                    Tok::Ident(_) | Tok::Punct(',') | Tok::Punct('?') => {}
                    _ => return Err(DslError::at(start, None, "expected a type such as <Widget> before [ or {")),
                }
            }
            if !self.is('[') && !self.is('{') {
                return Err(DslError::at(self.pos(), None, format!("expected [ or {{ after the type that starts at {start}, found {}", self.tok().describe())));
            }
        }
        let (tok, pos) = self.bump();
        let kind = match tok {
            Tok::Str(mut s) => {
                // 'a' 'b' is one string in Dart.
                while let Tok::Str(more) = self.tok() {
                    s.push_str(more);
                    self.bump();
                }
                ExprKind::Str(s)
            }
            Tok::Num(n) => ExprKind::Num(n),
            Tok::Punct('-') => match self.bump() {
                (Tok::Num(n), _) => ExprKind::Num(format!("-{n}")),
                (other, at) => return Err(DslError::at(at, None, format!("expected a number after -, found {}: expressions aren't part of the format, only literal values", other.describe()))),
            },
            Tok::Punct('[') => {
                let mut items = vec![];
                loop {
                    if self.is(']') {
                        self.bump();
                        break;
                    }
                    if *self.tok() == Tok::Eof {
                        return Err(DslError::at(pos, None, format!("this [ is never closed: add ] (the file ended at {})", self.pos())));
                    }
                    if self.is('.') || self.is_ident("if") || self.is_ident("for") {
                        return Err(DslError::at(self.pos(), None, "spreads (...), `if` and `for` in a list aren't part of the format: write each item"));
                    }
                    items.push(self.value()?);
                    if self.is(',') {
                        self.bump();
                    } else if !self.is(']') {
                        let hint = match self.tok() { Tok::Punct(')') | Tok::Punct('}') | Tok::Eof => format!("the [ opened at {pos} isn't closed: add ] before it"), _ => "add a comma between two items".into() };
                        return Err(DslError::at(self.pos(), None, format!("expected , or ] after the item, found {}: {hint}", self.tok().describe())));
                    }
                }
                ExprKind::List(items)
            }
            Tok::Punct('{') => {
                let mut entries = vec![];
                loop {
                    if self.is('}') {
                        self.bump();
                        break;
                    }
                    if *self.tok() == Tok::Eof {
                        return Err(DslError::at(pos, None, format!("this {{ is never closed: add }} (the file ended at {})", self.pos())));
                    }
                    let (key_tok, key_pos) = self.bump();
                    let key = match key_tok {
                        Tok::Str(k) => k,
                        Tok::Ident(k) if self.is(':') => {
                            self.errors.push(DslError::at(key_pos, None, format!("a map key is a string: write '{k}'")));
                            k
                        }
                        other => return Err(DslError::at(key_pos, None, format!("expected a map key ('name'), found {}", other.describe()))),
                    };
                    if !self.is(':') {
                        return Err(DslError::at(self.pos(), None, format!("expected : after the map key '{key}', found {} (sets {{a, b}} aren't part of the format)", self.tok().describe())));
                    }
                    self.bump();
                    let value = self.value()?;
                    entries.push((key, key_pos, value));
                    if self.is(',') {
                        self.bump();
                    } else if !self.is('}') {
                        let hint = match self.tok() { Tok::Punct(')') | Tok::Punct(']') | Tok::Eof => format!("the {{ opened at {pos} isn't closed: add }} before it"), _ => "add a comma between two entries".into() };
                        return Err(DslError::at(self.pos(), None, format!("expected , or }} after the map entry, found {}: {hint}", self.tok().describe())));
                    }
                }
                ExprKind::Map(entries)
            }
            Tok::Ident(id) if id == "true" => ExprKind::Bool(true),
            Tok::Ident(id) if id == "false" => ExprKind::Bool(false),
            Tok::Ident(id) if id == "null" => ExprKind::Null,
            Tok::Ident(first) => {
                // A name, a.b.c, maybe called: only Kind(…) is a value of the format.
                let mut name = first;
                while self.is('.') {
                    self.bump();
                    match self.bump() {
                        (Tok::Ident(next), _) => { name.push('.'); name.push_str(&next); }
                        (other, at) => return Err(DslError::at(at, None, format!("expected a name after {name}., found {}", other.describe()))),
                    }
                }
                if self.is('(') {
                    self.bump();
                    let call = self.call_args(name, pos)?;
                    if call.name.contains('.') {
                        self.errors.push(DslError::at(pos, None, format!("{}(…) is a Dart call, not part of the format: widgets are written Kind(…) with named arguments, other values as literals", call.name)));
                        ExprKind::Invalid
                    } else {
                        ExprKind::Call(call)
                    }
                } else {
                    let hint = match name.rsplit_once('.') {
                        Some((_, last)) if last.chars().next().is_some_and(char::is_lowercase) && !name.starts_with("Colors.") => format!(" (maybe '{last}')"),
                        _ => String::new(),
                    };
                    self.errors.push(DslError::at(pos, None, format!(
                        "{name} is a Dart variable or constant, not part of the format: write the value itself as a literal{hint}")));
                    ExprKind::Invalid
                }
            }
            other => {
                return Err(DslError::at(pos, None, format!("expected {VALUE}, found {}", other.describe())));
            }
        };
        // Operators after a value: `'a' + b`, `x ?? y`, `a ? b : c`.
        if let Tok::Punct(c @ ('+' | '*' | '/' | '?' | '|' | '&' | '!' | '%' | '<' | '>' | '=' | '-')) = self.tok() {
            return Err(DslError::at(self.pos(), None, format!("unexpected `{c}`: expressions aren't part of the format, only literal values")));
        }
        Ok(Expr { pos, kind })
    }
}

use std::fmt;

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

#[derive(Clone, Debug, PartialEq)]
pub struct DslError {
    pub line: usize,
    pub column: usize,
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
        if serde_json::from_str::<serde_json::Number>(&s).is_err() {
            s = match s.parse::<u64>() {
                Ok(n) => n.to_string(),
                Err(_) => s.parse::<f64>().ok().and_then(serde_json::Number::from_f64).map(|n| n.to_string()).ok_or_else(|| DslError::at(start, None, format!("{s} isn't a number")))?,
            };
        }
        Ok(s)
    }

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
                    let mut inner = String::new();
                    if self.peek() == Some('{') {
                        name.push('{');
                        self.bump();
                        let mut depth = 1;
                        while let Some(c) = self.peek() {
                            if c == '\n' || (c == quote && depth <= 1) { break; }
                            self.bump();
                            name.push(c);
                            match c {
                                '{' => depth += 1,
                                '}' => {
                                    depth -= 1;
                                    if depth == 0 { break; }
                                }
                                _ => {}
                            }
                            inner.push(c);
                        }
                    } else {
                        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                            let c = self.bump().unwrap();
                            name.push(c);
                            inner.push(c);
                        }
                    }
                    if let Some(variable) = app_state_read(&inner) {
                        out.push_str(&format!("{{{{{variable}}}}}"));
                        continue;
                    }
                    let hint = if inner.chars().all(|c| c.is_alphanumeric() || c == '_') && !inner.is_empty() { inner.clone() } else { "name".into() };
                    self.errors.push(DslError::at(at, None, format!(
                        "string interpolation (${name}) isn't part of the format: a variable of the project (app state, page state, a constant) is written {{{{{hint}}}}} in the text ('Hello {{{{{hint}}}}}'), a computed text is a custom function's; \\$ is a dollar sign")));
                    out.push('$');
                    out.push_str(&name);
                }
                c => out.push(c),
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub pos: Pos,
    pub kind: ExprKind,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Str(String),
    Num(String),
    Bool(bool),
    Null,
    List(Vec<Expr>),
    Map(Vec<(String, Pos, Expr)>),
    Call(Call),
    Name(String),
    Member(Box<Expr>, String),
    Closure(Closure),
    Computed(String),
    Invalid,
}

#[derive(Clone, Debug)]
pub struct Call {
    pub name: String,
    pub pos: Pos,
    pub args: Vec<Arg>,
    pub positional: Vec<Expr>,
    pub target: Option<Box<Expr>>,
    pub types: Vec<String>,
}

impl Call {
    pub fn new(name: &str, pos: Pos) -> Call {
        Call { name: name.into(), pos, args: vec![], positional: vec![], target: None, types: vec![] }
    }

    pub fn arg(&self, name: &str) -> Option<&Expr> {
        self.args.iter().find(|a| a.name == name).map(|a| &a.value)
    }
}

#[derive(Clone, Debug)]
pub struct Arg {
    pub name: String,
    pub pos: Pos,
    pub value: Expr,
}

#[derive(Clone, Debug)]
pub struct Closure {
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub pos: Pos,
    pub kind: StmtKind,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    Expr(Expr),
    Assign(Expr, String, Option<Expr>),
    Other(String),
    Local(String, Expr),
}

pub(crate) fn app_state_read(text: &str) -> Option<String> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut classes = vec![crate::export::codegen::Names::STANDARD.app_state, crate::export::codegen::Names::FLUTTERFLOW.app_state];
    classes.dedup();
    let prefixes: Vec<String> = classes
        .iter()
        .flat_map(|c| {
            [
                format!("context.watch<{c}>()."), format!("context.read<{c}>()."), format!("{c}.instance."), format!("{c}()."),
                format!("Provider.of<{c}>(context)."), format!("Provider.of<{c}>(context,listen:false)."),
            ]
        })
        .collect();
    let rest = prefixes.iter().find_map(|p| t.strip_prefix(p.as_str()))?;
    let ident = rest.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && rest.chars().all(|c| c.is_alphanumeric() || c == '_');
    ident.then(|| rest.to_string())
}

pub struct Parser {
    toks: Vec<(Tok, Pos)>,
    i: usize,
    pub errors: Vec<DslError>,
}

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

    fn call_args(&mut self, name: String, pos: Pos) -> Result<Call, DslError> {
        let mut call = Call::new(&name, pos);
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

    fn joined(&self, n: usize) -> bool {
        let (a, b) = (self.toks[(self.i + n - 1).min(self.toks.len() - 1)].1, self.toks[(self.i + n).min(self.toks.len() - 1)].1);
        a.line == b.line && b.column == a.column + 1
    }

    fn is_arrow(&self) -> bool {
        self.is('=') && *self.ahead(1) == Tok::Punct('>') && self.joined(1)
    }

    fn value(&mut self) -> Result<Expr, DslError> {
        let first = self.unary()?;
        self.binary_rest(first)
    }

    fn binary_rest(&mut self, first: Expr) -> Result<Expr, DslError> {
        if !self.binary_ahead() {
            return Ok(first);
        }
        let pos = first.pos;
        let mut what = String::new();
        while self.binary_ahead() {
            if self.is('?') && !(*self.ahead(1) == Tok::Punct('?') && self.joined(1)) {
                self.bump();
                self.value()?;
                if !self.is(':') {
                    return Err(DslError::at(self.pos(), None, format!("expected : in the condition that starts at {pos}, found {}", self.tok().describe())));
                }
                self.bump();
                self.value()?;
                what = "a condition (a ? b : c)".into();
                continue;
            }
            let op = match self.bump() {
                (Tok::Ident(w), _) => w,
                (Tok::Punct(c), _) => {
                    let mut op = c.to_string();
                    while matches!(self.tok(), Tok::Punct('=' | '&' | '|' | '?' | '<' | '>')) && self.joined_prev() {
                        if let (Tok::Punct(c), _) = self.bump() { op.push(c); }
                    }
                    op
                }
                _ => String::new(),
            };
            if what.is_empty() {
                what = match op.as_str() {
                    "??" => "a default value (a ?? b)".into(),
                    "as" | "is" => format!("a type test ({op})"),
                    "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||" => format!("a comparison ({op})"),
                    _ => format!("a computation ({op})"),
                };
            }
            self.unary()?;
        }
        Ok(Expr { pos, kind: ExprKind::Computed(what) })
    }

    fn joined_prev(&self) -> bool {
        if self.i == 0 { return false; }
        let (a, b) = (self.toks[self.i - 1].1, self.toks[self.i].1);
        a.line == b.line && b.column == a.column + 1
    }

    fn binary_ahead(&self) -> bool {
        match self.tok() {
            Tok::Punct('=') => *self.ahead(1) == Tok::Punct('=') && self.joined(1),
            Tok::Punct('!') => *self.ahead(1) == Tok::Punct('=') && self.joined(1),
            Tok::Punct('+' | '-' | '*' | '/' | '%' | '<' | '>' | '&' | '|' | '?' | '^') => {
                !(matches!(self.tok(), Tok::Punct('+' | '-')) && matches!(self.ahead(1), Tok::Punct('+' | '-' | '=')) && self.joined(1))
                    && !(matches!(self.tok(), Tok::Punct('*' | '/' | '%' | '&' | '|' | '^' | '?')) && *self.ahead(1) == Tok::Punct('=') && self.joined(1) && *self.ahead(2) != Tok::Punct('='))
            }
            Tok::Ident(w) => w == "is" || w == "as",
            _ => false,
        }
    }

    fn unary(&mut self) -> Result<Expr, DslError> {
        while self.is_ident("const") || self.is_ident("new") || self.is_ident("await") {
            self.bump();
        }
        if self.is('!') {
            let pos = self.pos();
            self.bump();
            self.unary()?;
            return Ok(Expr { pos, kind: ExprKind::Computed("a negation (!)".into()) });
        }
        if self.is('-') && !matches!(self.ahead(1), Tok::Num(_)) {
            let pos = self.pos();
            self.bump();
            self.unary()?;
            return Ok(Expr { pos, kind: ExprKind::Computed("a computation (-)".into()) });
        }
        let mut e = self.primary()?;
        loop {
            if self.is('?') && *self.ahead(1) == Tok::Punct('.') && self.joined(1) {
                self.bump();
            }
            if self.is('!') && !(*self.ahead(1) == Tok::Punct('=') && self.joined(1)) {
                self.bump();
                continue;
            }
            if self.is('.') {
                self.bump();
                if self.is('.') {
                    return Err(DslError::at(self.pos(), None, "a cascade (..) isn't part of the format: write each value"));
                }
                let (name, at) = match self.bump() {
                    (Tok::Ident(n), at) => (n, at),
                    (other, at) => return Err(DslError::at(at, None, format!("expected a name after `.`, found {}", other.describe()))),
                };
                let types = self.type_args();
                if self.is('(') {
                    self.bump();
                    let mut call = self.call_args(name, at)?;
                    call.types = types;
                    call.pos = e.pos;
                    call.target = Some(Box::new(e));
                    e = Expr { pos: call.pos, kind: ExprKind::Call(call) };
                } else {
                    e = match e.kind {
                        ExprKind::Member(target, path) => Expr { pos: e.pos, kind: ExprKind::Member(target, format!("{path}.{name}")) },
                        ExprKind::Name(path) => Expr { pos: e.pos, kind: ExprKind::Name(format!("{path}.{name}")) },
                        _ => Expr { pos: e.pos, kind: ExprKind::Member(Box::new(e), name) },
                    };
                }
                continue;
            }
            if self.is('[') && matches!(e.kind, ExprKind::Name(_) | ExprKind::Member(..) | ExprKind::Call(_)) {
                let pos = e.pos;
                self.bump();
                let index = self.value()?;
                if !self.is(']') {
                    return Err(DslError::at(self.pos(), None, format!("expected ] after the index, found {}", self.tok().describe())));
                }
                self.bump();
                e = match (&e.kind, &index.kind) {
                    (ExprKind::Name(path), ExprKind::Num(n)) if path.starts_with("Colors.") => Expr { pos, kind: ExprKind::Name(format!("{path}.shade{n}")) },
                    _ => Expr { pos, kind: ExprKind::Computed("an index (a[i])".into()) },
                };
                continue;
            }
            return Ok(e);
        }
    }

    fn type_args(&mut self) -> Vec<String> {
        if !self.is('<') {
            return vec![];
        }
        let mut j = 1;
        let mut depth = 1;
        loop {
            match self.ahead(j) {
                Tok::Punct('<') => depth += 1,
                Tok::Punct('>') => {
                    depth -= 1;
                    if depth == 0 { break; }
                }
                Tok::Ident(_) | Tok::Punct(',') | Tok::Punct('?') => {}
                _ => return vec![],
            }
            j += 1;
        }
        if *self.ahead(j + 1) != Tok::Punct('(') {
            return vec![];
        }
        let mut out = vec![];
        self.bump();
        for _ in 1..j {
            if let (Tok::Ident(t), _) = self.bump() { out.push(t); }
        }
        self.bump();
        out
    }

    fn closure_ahead(&self) -> bool {
        let mut j = 1;
        loop {
            match self.ahead(j) {
                Tok::Punct(')') => break,
                Tok::Ident(_) | Tok::Punct(',') | Tok::Punct('?') | Tok::Punct('<') | Tok::Punct('>') => {}
                _ => return false,
            }
            j += 1;
        }
        match self.ahead(j + 1) {
            Tok::Punct('{') => true,
            Tok::Punct('=') => *self.ahead(j + 2) == Tok::Punct('>'),
            Tok::Ident(a) => a == "async",
            _ => false,
        }
    }

    fn closure(&mut self) -> Result<Expr, DslError> {
        let (_, pos) = self.bump();
        let mut params = vec![];
        let mut last = None;
        while !self.is(')') {
            match self.bump() {
                (Tok::Ident(n), _) => last = Some(n),
                (Tok::Punct(','), _) => params.extend(last.take()),
                _ => {}
            }
        }
        params.extend(last.take());
        self.bump();
        if self.is_ident("async") {
            self.bump();
            if self.is('*') { self.bump(); }
        }
        let body = if self.is_arrow() {
            self.bump();
            self.bump();
            vec![self.statement_expr()?]
        } else if self.is('{') {
            self.block()?
        } else {
            return Err(DslError::at(self.pos(), None, format!("expected => or {{ after the function's parameters, found {}", self.tok().describe())));
        };
        Ok(Expr { pos, kind: ExprKind::Closure(Closure { params, body }) })
    }

    fn block(&mut self) -> Result<Vec<Stmt>, DslError> {
        let (_, open) = self.bump();
        let mut out = vec![];
        loop {
            if self.is('}') {
                self.bump();
                return Ok(out);
            }
            if *self.tok() == Tok::Eof {
                return Err(DslError::at(open, None, "this { is never closed: add }"));
            }
            if self.is(';') {
                self.bump();
                continue;
            }
            out.push(self.statement()?);
        }
    }

    fn statement(&mut self) -> Result<Stmt, DslError> {
        let pos = self.pos();
        let other = match self.tok() {
            Tok::Ident(w) if ["if", "for", "while", "do", "switch", "try"].contains(&w.as_str()) => Some(format!("`{w}`")),
            Tok::Ident(w) if ["final", "var", "late"].contains(&w.as_str()) => Some("a local variable".to_string()),
            Tok::Ident(w) if w == "return" => Some("return".to_string()),
            Tok::Ident(_) if matches!(self.ahead(1), Tok::Ident(_)) && matches!(self.ahead(2), Tok::Punct('=') | Tok::Punct(';')) => Some("a local variable".to_string()),
            Tok::Ident(w) if w == "const" && matches!(self.ahead(1), Tok::Ident(_)) && matches!(self.ahead(2), Tok::Ident(_) | Tok::Punct('=')) => Some("a local variable".to_string()),
            _ => None,
        };
        if matches!(self.tok(), Tok::Ident(w) if w == "final" || w == "var") && matches!(self.ahead(1), Tok::Ident(_)) && *self.ahead(2) == Tok::Punct('=') {
            let start = self.i;
            let errors = self.errors.len();
            self.bump();
            let name = match self.bump().0 { Tok::Ident(n) => n, _ => unreachable!("an identifier") };
            self.bump();
            let read = self.unary().and_then(|t| self.binary_rest(t));
            match read {
                Ok(e) if self.is(';') || self.is('}') => {
                    if self.is(';') {
                        self.bump();
                    }
                    return Ok(Stmt { pos, kind: StmtKind::Local(name, e) });
                }
                _ => {
                    self.i = start;
                    self.errors.truncate(errors);
                }
            }
        }
        if let Some(what) = other {
            if what == "return" && *self.ahead(1) == Tok::Punct(';') {
                self.bump();
                self.bump();
                return Ok(Stmt { pos, kind: StmtKind::Other("return".into()) });
            }
            self.skip_statement()?;
            return Ok(Stmt { pos, kind: StmtKind::Other(what) });
        }
        let s = self.statement_expr()?;
        if self.is(';') {
            self.bump();
        } else if !self.is('}') {
            return Err(DslError::at(self.pos(), None, format!("expected ; after the statement that starts at {pos}, found {}", self.tok().describe())));
        }
        Ok(s)
    }

    fn statement_expr(&mut self) -> Result<Stmt, DslError> {
        let pos = self.pos();
        let target = self.unary()?;
        let op = match (self.tok(), self.ahead(1)) {
            (Tok::Punct('='), t) if *t != Tok::Punct('=') && *t != Tok::Punct('>') => "=".to_string(),
            (Tok::Punct(c @ ('+' | '-' | '*' | '/' | '?')), Tok::Punct('=')) if self.joined(1) => format!("{c}="),
            (Tok::Punct('+'), Tok::Punct('+')) if self.joined(1) => "++".into(),
            (Tok::Punct('-'), Tok::Punct('-')) if self.joined(1) => "--".into(),
            _ => {
                let e = self.binary_rest(target)?;
                return Ok(Stmt { pos, kind: StmtKind::Expr(e) });
            }
        };
        for _ in 0..op.len() {
            self.bump();
        }
        let value = if op == "++" || op == "--" { None } else { Some(self.value()?) };
        Ok(Stmt { pos, kind: StmtKind::Assign(target, op, value) })
    }

    fn skip_statement(&mut self) -> Result<(), DslError> {
        let start = self.pos();
        let mut depth = 0i32;
        loop {
            match self.tok() {
                Tok::Eof => return Err(DslError::at(start, None, "this statement is never closed: add ; or }")),
                Tok::Punct('(') | Tok::Punct('[') | Tok::Punct('{') => depth += 1,
                Tok::Punct(')') | Tok::Punct(']') => depth -= 1,
                Tok::Punct('}') => {
                    if depth == 0 { return Ok(()); }
                    depth -= 1;
                    if depth == 0 {
                        self.bump();
                        if self.is_ident("else") { continue; }
                        return Ok(());
                    }
                }
                Tok::Punct(';') if depth == 0 => {
                    self.bump();
                    return Ok(());
                }
                _ => {}
            }
            self.bump();
        }
    }

    fn primary(&mut self) -> Result<Expr, DslError> {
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
        if self.is('(') {
            if self.closure_ahead() {
                return self.closure();
            }
            self.bump();
            let inner = self.value()?;
            if !self.is(')') {
                return Err(DslError::at(self.pos(), None, format!("expected ) after the value in parentheses, found {}", self.tok().describe())));
            }
            self.bump();
            return Ok(inner);
        }
        let (tok, pos) = self.bump();
        let kind = match tok {
            Tok::Str(mut s) => {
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
                        return Err(DslError::at(self.pos(), None, "spreads (...), `if` and `for` in a list aren't part of the format: write each item (a list made from data: generated children, get_formats('dynamic'))"));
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
                let mut name = first;
                while self.is('.') && matches!(self.ahead(1), Tok::Ident(_)) {
                    self.bump();
                    if let (Tok::Ident(next), _) = self.bump() {
                        name.push('.');
                        name.push_str(&next);
                    }
                }
                let types = self.type_args();
                if self.is('(') {
                    self.bump();
                    let mut call = self.call_args(name, pos)?;
                    call.types = types;
                    ExprKind::Call(call)
                } else {
                    ExprKind::Name(name)
                }
            }
            other => {
                return Err(DslError::at(pos, None, format!("expected {VALUE}, found {}", other.describe())));
            }
        };
        Ok(Expr { pos, kind })
    }
}

pub(crate) fn parse_value(text: &str) -> Option<Expr> {
    let mut p = Parser::new(text).ok()?;
    let e = p.value().ok()?;
    (p.errors.is_empty() && *p.tok() == Tok::Eof).then_some(e)
}

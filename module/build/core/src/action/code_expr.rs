//! A Code Expression in an action's value (FlutterFlow's « Code Expression » value source): `{{= expression}}`.
//!
//! Written where a value reads a variable as `{{name}}`, it computes the value from variables (app state, page state,
//! constants, an earlier action's result, the trigger's inputs such as `reorderableOldIndex`) with a small part of Dart:
//! numbers, 'text', `true` / `false`, `+ - * / %`, comparisons, `&& || !`, `cond ? a : b`, parentheses, an item of a
//! list `items[i]` and a list's or text's `.length`. It is what lets a reorderable list's On Reorder move its item with
//! Update App State alone (the original needs a custom action):
//!
//! ```text
//! Insert at Index   index '{{reorderableNewIndex}}'  value '{{= tasks[reorderableOldIndex]}}'
//! Remove from Index index '{{= reorderableOldIndex < reorderableNewIndex ? reorderableOldIndex : reorderableOldIndex + 1}}'
//! ```
//!
//! The export writes it as Dart, each name read as `{{name}}` is (`custom::value_dart`); the preview computes it with
//! the variables' values (`app::resolve_vars`). Anything else is refused with a message (`error`).

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Num(String),
    Str(String),
    Name(String),
    Op(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(String),
    Str(String),
    Bool(bool),
    Var(String),
    Index(Box<Expr>, Box<Expr>),
    Length(Box<Expr>),
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Bin(&'static str, Box<Expr>, Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
    /// A field of a value that isn't a name (`items[0].title`, `e.app_page` inside a lambda is a dotted `Var`).
    Field(Box<Expr>, String),
    /// `list.where(e => condition)`: the items for which the condition holds (FlutterFlow's « Filter List Items »).
    Where(Box<Expr>, String, Box<Expr>),
    /// `list.contains(value)`.
    Contains(Box<Expr>, Box<Expr>),
    /// `list.sortBy(e => key)` / `list.sortByDesc(e => key)` (FlutterFlow's « Sort List Items »).
    SortBy(Box<Expr>, String, Box<Expr>, bool),
    /// `list.uniqueBy(e => key)`: the first item of each key, in order (FlutterFlow's « Unique List Items »).
    UniqueBy(Box<Expr>, String, Box<Expr>),
}

pub const OPS: [&str; 23] = ["&&", "||", "==", "=>", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "?", ":", "(", ")", "[", "]", ".", ","];

/// The text after `{{=` of a value that is a code expression (`{{= tasks[i]}}` → `tasks[i]`).
pub fn of_key(key: &str) -> Option<&str> {
    key.trim().strip_prefix('=').map(str::trim)
}

pub fn tokens(s: &str) -> Result<Vec<Tok>, String> {
    let mut out = vec![];
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || (chars[i] == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))) {
                i += 1;
            }
            out.push(Tok::Num(chars[start..i].iter().collect()));
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(Tok::Name(chars[start..i].iter().collect()));
        } else if c == '\'' || c == '"' {
            let mut text = String::new();
            i += 1;
            loop {
                match chars.get(i) {
                    None => return Err(format!("the text that starts with {c} isn't closed")),
                    Some(&q) if q == c => break,
                    Some('\\') => {
                        text.push(*chars.get(i + 1).ok_or("a \\ ends the expression")?);
                        i += 2;
                    }
                    Some(&x) => {
                        text.push(x);
                        i += 1;
                    }
                }
            }
            i += 1;
            out.push(Tok::Str(text));
        } else {
            let rest: String = chars[i..].iter().take(2).collect();
            let op = OPS.iter().find(|op| rest.starts_with(**op)).ok_or_else(|| format!("{c} isn't part of a code expression"))?;
            if *op == "," {
                return Err(", isn't part of a code expression (no calls)".into());
            }
            out.push(Tok::Op(op));
            i += op.chars().count();
        }
    }
    Ok(out)
}

pub struct Parser {
    pub toks: Vec<Tok>,
    pub at: usize,
}

impl Parser {
    pub fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }
    pub fn eat(&mut self, op: &str) -> bool {
        let found = matches!(self.peek(), Some(Tok::Op(o)) if *o == op);
        if found {
            self.at += 1;
        }
        found
    }
    pub fn expect(&mut self, op: &str) -> Result<(), String> {
        match self.eat(op) {
            true => Ok(()),
            false => Err(format!("expected {op}{}", self.found())),
        }
    }
    pub fn found(&self) -> String {
        match self.peek() {
            None => " at the end".into(),
            Some(Tok::Op(o)) => format!(", found {o}"),
            Some(Tok::Name(n)) => format!(", found {n}"),
            Some(Tok::Num(n)) => format!(", found {n}"),
            Some(Tok::Str(s)) => format!(", found '{s}'"),
        }
    }
    pub fn cond(&mut self) -> Result<Expr, String> {
        let c = self.binary(0)?;
        if self.eat("?") {
            let a = self.cond()?;
            self.expect(":")?;
            let b = self.cond()?;
            return Ok(Expr::Cond(Box::new(c), Box::new(a), Box::new(b)));
        }
        Ok(c)
    }
    pub fn binary(&mut self, level: usize) -> Result<Expr, String> {
        const LEVELS: [&[&str]; 6] = [&["||"], &["&&"], &["==", "!="], &["<", "<=", ">", ">="], &["+", "-"], &["*", "/", "%"]];
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut left = self.binary(level + 1)?;
        while let Some(Tok::Op(op)) = self.peek().cloned() {
            if !LEVELS[level].contains(&op) {
                break;
            }
            self.at += 1;
            let right = self.binary(level + 1)?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }
    pub fn unary(&mut self) -> Result<Expr, String> {
        if self.eat("!") {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        if self.eat("-") {
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        let mut e = match self.peek().cloned() {
            Some(Tok::Num(n)) => { self.at += 1; Expr::Num(n) }
            Some(Tok::Str(s)) => { self.at += 1; Expr::Str(s) }
            Some(Tok::Name(n)) if n == "true" || n == "false" => { self.at += 1; Expr::Bool(n == "true") }
            Some(Tok::Name(n)) => {
                self.at += 1;
                Expr::Var(n)
            }
            Some(Tok::Op("(")) => {
                self.at += 1;
                let e = self.cond()?;
                self.expect(")")?;
                e
            }
            _ => return Err(format!("expected a value{}", self.found())),
        };
        loop {
            if self.eat("[") {
                let i = self.cond()?;
                self.expect("]")?;
                e = Expr::Index(Box::new(e), Box::new(i));
            } else if self.eat(".") {
                match self.peek().cloned() {
                    Some(Tok::Name(n)) if n == "length" => { self.at += 1; e = Expr::Length(Box::new(e)); }
                    // `.where(e => …)`, `.sortBy(e => …)`, `.sortByDesc(e => …)`: a lambda over the items.
                    Some(Tok::Name(n)) if matches!(n.as_str(), "where" | "sortBy" | "sortByDesc" | "uniqueBy") && matches!(self.toks.get(self.at + 1), Some(Tok::Op("("))) => {
                        self.at += 2;
                        let wrapped = self.eat("(");
                        let Some(Tok::Name(param)) = self.peek().cloned() else { return Err(format!("expected the item's name in .{n}(…){}", self.found())) };
                        self.at += 1;
                        if wrapped { self.expect(")")?; }
                        self.expect("=>")?;
                        let body = self.cond()?;
                        self.expect(")")?;
                        e = match n.as_str() {
                            "where" => Expr::Where(Box::new(e), param, Box::new(body)),
                            "uniqueBy" => Expr::UniqueBy(Box::new(e), param, Box::new(body)),
                            other => Expr::SortBy(Box::new(e), param, Box::new(body), other == "sortByDesc"),
                        };
                    }
                    Some(Tok::Name(n)) if n == "contains" && matches!(self.toks.get(self.at + 1), Some(Tok::Op("("))) => {
                        self.at += 2;
                        let item = self.cond()?;
                        self.expect(")")?;
                        e = Expr::Contains(Box::new(e), Box::new(item));
                    }
                    // A field of a variable (`user.name`), read as `{{user.name}}` is.
                    Some(Tok::Name(n)) => {
                        self.at += 1;
                        e = match e {
                            Expr::Var(v) => Expr::Var(format!("{v}.{n}")),
                            other => Expr::Field(Box::new(other), n),
                        };
                    }
                    _ => return Err(format!("expected a name after .{}", self.found())),
                }
            } else {
                break;
            }
        }
        Ok(e)
    }
}

/// The expression read, or why it can't be.
pub fn parse(source: &str) -> Result<Expr, String> {
    let mut p = Parser { toks: tokens(source)?, at: 0 };
    if p.toks.is_empty() {
        return Err("the code expression is empty: write it after {{= (e.g. {{= count + 1}})".into());
    }
    let e = p.cond()?;
    if p.at < p.toks.len() {
        return Err(format!("unexpected{}", p.found().trim_start_matches(", found")));
    }
    Ok(e)
}

/// Why a code expression can't be used (None: it can).
pub fn error(source: &str) -> Option<String> {
    parse(source).err().map(|e| format!("code expression {{{{= {source}}}}}: {e}"))
}

/// The expression in Dart, each name written by `name` (the way `{{name}}` is: `custom::value_dart`).
pub fn dart(e: &Expr, name: &dyn Fn(&str) -> String) -> String {
    match e {
        Expr::Num(n) => n.clone(),
        Expr::Str(s) => crate::export::codegen::state_literal(crate::core::model::VarType::String, s),
        Expr::Bool(b) => b.to_string(),
        Expr::Var(v) => name(v),
        Expr::Index(l, i) => format!("{}[{}]", dart(l, name), dart(i, name)),
        Expr::Length(l) => format!("{}.length", dart(l, name)),
        Expr::Not(x) => format!("!{}", dart(x, name)),
        Expr::Neg(x) => format!("-{}", dart(x, name)),
        Expr::Bin(op, a, b) => format!("({} {op} {})", dart(a, name), dart(b, name)),
        Expr::Cond(c, a, b) => format!("({} ? {} : {})", dart(c, name), dart(a, name), dart(b, name)),
        // These come from an import's generated lists, written by `dart_dynamic`; here as plain Dart.
        Expr::Field(x, f) => format!("{}.{f}", dart(x, name)),
        Expr::Where(l, p, c) => format!("{}.where(({p}) => {}).toList()", dart(l, name), dart(c, name)),
        Expr::Contains(l, x) => format!("{}.contains({})", dart(l, name), dart(x, name)),
        Expr::SortBy(..) | Expr::UniqueBy(..) => dart_dynamic(e),
    }
}

/// The expression in Dart over JSON-like values (`List<dynamic>` of maps: the app state lists of the export), names
/// written as they are (local variables): a field is read from a map or a struct (`operator []`), comparisons go through text as the
/// preview's do (`eval`), a condition is true when it reads « true ». An import's generated lists (FlutterFlow's
/// filtered, sorted, conditional list values) are written so.
pub fn dart_dynamic(e: &Expr) -> String {
    let d = dart_dynamic;
    let truthy = |x: &Expr| format!("(({}).toString() == 'true')", d(x));
    // A JSON map's field, or a data struct's (its `operator []`, codegen::app_state): an app state list holds either
    // (VocoStar's custom actions put structs in the lists; `as Map?` threw on them).
    let field = |base: String, path: &str| path.split('.').filter(|f| !f.is_empty()).fold(base, |acc, f| format!("(({acc} as dynamic)?[{}])", crate::export::codegen::state_literal(crate::core::model::VarType::String, f)));
    let list = |x: &Expr| format!("(({}) as List? ?? const [])", d(x));
    match e {
        Expr::Num(n) => n.clone(),
        Expr::Str(s) => crate::export::codegen::state_literal(crate::core::model::VarType::String, s),
        Expr::Bool(b) => b.to_string(),
        Expr::Var(v) => {
            let (base, path) = v.split_once('.').unwrap_or((v.as_str(), ""));
            field(base.to_string(), path)
        }
        Expr::Field(x, f) => field(d(x), f),
        Expr::Index(l, i) => format!("{}[({}) as int]", list(l), d(i)),
        Expr::Length(l) => format!("(({}) as dynamic).length", d(l)),
        Expr::Not(x) => format!("!{}", truthy(x)),
        Expr::Neg(x) => format!("-({})", d(x)),
        Expr::Bin(op @ ("==" | "!="), a, b) => format!("(({}).toString() {op} ({}).toString())", d(a), d(b)),
        Expr::Bin(op @ ("&&" | "||"), a, b) => format!("({} {op} {})", truthy(a), truthy(b)),
        Expr::Bin(op @ ("<" | "<=" | ">" | ">="), a, b) => format!("((num.tryParse(({}).toString()) ?? 0) {op} (num.tryParse(({}).toString()) ?? 0))", d(a), d(b)),
        Expr::Bin(op, a, b) => format!("({} {op} {})", d(a), d(b)),
        Expr::Cond(c, a, b) => format!("({} ? {} : {})", truthy(c), d(a), d(b)),
        Expr::Where(l, p, c) => format!("{}.where(({p}) => {}).toList()", list(l), truthy(c)),
        Expr::Contains(l, x) => format!("{}.map((x) => x.toString()).contains(({}).toString())", list(l), d(x)),
        Expr::UniqueBy(l, p, k) => format!("(() {{ final seen = <String>{{}}; return {}.where(({p}) => seen.add(({}).toString())).toList(); }})()", list(l), d(k)),
        Expr::SortBy(l, p, k, desc) => {
            let (a, b) = if *desc { ("b", "a") } else { ("a", "b") };
            format!("(List.of({})..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))((({p}) => {})({a}), (({p}) => {})({b}))))", list(l), d(k), d(k))
        }
    }
}

/// A value of the preview: text, or JSON (a list, a number).
pub fn json(v: &str) -> serde_json::Value {
    serde_json::from_str(v).unwrap_or_else(|_| serde_json::Value::String(v.to_string()))
}

pub fn text(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", f as i64),
            _ => n.to_string(),
        },
        other => other.to_string(),
    }
}

pub fn number(v: &serde_json::Value) -> Option<f64> {
    match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// The expression's value in the preview, from the variables' values as the preview keeps them (text; a list as its
/// JSON); None when a name is unknown or a value isn't of its kind.
pub fn eval(e: &Expr, vars: &HashMap<String, String>) -> Option<String> {
    value(e, vars).map(|v| text(&v))
}

/// A list's items: a list variable never set reads as nothing (« », null) in the preview and as `[]` in the app, where
/// filtering or sorting it gives an empty list (VocoStar's library, empty until the API fills it, drew its template).
pub fn items_of(v: serde_json::Value) -> Option<Vec<serde_json::Value>> {
    match v {
        serde_json::Value::Array(a) => Some(a),
        serde_json::Value::Null => Some(vec![]),
        serde_json::Value::String(s) if s.trim().is_empty() => Some(vec![]),
        _ => None,
    }
}

pub fn value(e: &Expr, vars: &HashMap<String, String>) -> Option<serde_json::Value> {
    use serde_json::Value;
    let num = |x: f64| serde_json::Number::from_f64(x).map(Value::Number);
    Some(match e {
        Expr::Num(n) => num(n.parse().ok()?)?,
        Expr::Str(s) => Value::String(s.clone()),
        Expr::Bool(b) => Value::Bool(*b),
        Expr::Var(v) => match vars.get(v) {
            Some(x) => json(x),
            // A field of a variable holding JSON (an item of a list in a lambda: `e.title`).
            None => {
                let (base, path) = v.split_once('.')?;
                let mut x = json(vars.get(base)?);
                for f in path.split('.') { x = x.get(f).cloned().unwrap_or(Value::Null); }
                x
            }
        },
        Expr::Field(x, f) => value(x, vars)?.get(f).cloned().unwrap_or(Value::Null),
        Expr::Where(l, p, c) => {
            let items = items_of(value(l, vars)?)?;
            let mut kept = vec![];
            for item in items {
                let mut scope = vars.clone();
                scope.insert(p.clone(), item.to_string());
                if truthy(&value(c, &scope)?) { kept.push(item); }
            }
            Value::Array(kept)
        }
        Expr::Contains(l, x) => {
            let wanted = text(&value(x, vars)?);
            Value::Bool(value(l, vars)?.as_array().is_some_and(|a| a.iter().any(|i| text(i) == wanted)))
        }
        Expr::UniqueBy(l, p, k) => {
            let mut seen = std::collections::BTreeSet::new();
            let items = items_of(value(l, vars)?)?;
            Value::Array(items.into_iter().filter(|item| {
                let mut scope = vars.clone();
                scope.insert(p.clone(), item.to_string());
                seen.insert(text(&value(k, &scope).unwrap_or(Value::Null)))
            }).collect())
        }
        Expr::SortBy(l, p, k, desc) => {
            let items = items_of(value(l, vars)?)?;
            let mut keyed: Vec<(Value, Value)> = items.into_iter().map(|item| {
                let mut scope = vars.clone();
                scope.insert(p.clone(), item.to_string());
                (value(k, &scope).unwrap_or(Value::Null), item)
            }).collect();
            keyed.sort_by(|(a, _), (b, _)| match (number(a), number(b)) {
                (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                _ => text(a).cmp(&text(b)),
            });
            if *desc { keyed.reverse(); }
            Value::Array(keyed.into_iter().map(|(_, i)| i).collect())
        }
        Expr::Index(l, i) => {
            let list = value(l, vars)?;
            let i = number(&value(i, vars)?)?;
            list.as_array()?.get(usize::try_from(i as i64).ok()?)?.clone()
        }
        Expr::Length(l) => match value(l, vars)? {
            Value::Array(a) => num(a.len() as f64)?,
            Value::String(s) => num(s.chars().count() as f64)?,
            _ => return None,
        },
        Expr::Not(x) => Value::Bool(!truthy(&value(x, vars)?)),
        Expr::Neg(x) => num(-number(&value(x, vars)?)?)?,
        Expr::Cond(c, a, b) => match truthy(&value(c, vars)?) {
            true => value(a, vars)?,
            false => value(b, vars)?,
        },
        Expr::Bin(op, a, b) => {
            let (a, b) = (value(a, vars)?, value(b, vars)?);
            match *op {
                "&&" => Value::Bool(truthy(&a) && truthy(&b)),
                "||" => Value::Bool(truthy(&a) || truthy(&b)),
                "==" => Value::Bool(text(&a) == text(&b)),
                "!=" => Value::Bool(text(&a) != text(&b)),
                "+" if number(&a).is_none() || number(&b).is_none() => Value::String(text(&a) + &text(&b)),
                op => {
                    let (x, y) = (number(&a)?, number(&b)?);
                    match op {
                        "<" => Value::Bool(x < y),
                        "<=" => Value::Bool(x <= y),
                        ">" => Value::Bool(x > y),
                        ">=" => Value::Bool(x >= y),
                        "+" => num(x + y)?,
                        "-" => num(x - y)?,
                        "*" => num(x * y)?,
                        "/" if y != 0.0 => num(x / y)?,
                        "%" if y != 0.0 => num(x % y)?,
                        _ => return None,
                    }
                }
            }
        }
    })
}

pub fn truthy(v: &serde_json::Value) -> bool {
    v == &serde_json::Value::Bool(true) || text(v) == "true"
}

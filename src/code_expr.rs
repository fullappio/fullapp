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
enum Tok {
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
}

const OPS: [&str; 22] = ["&&", "||", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "?", ":", "(", ")", "[", "]", ".", ","];

/// The text after `{{=` of a value that is a code expression (`{{= tasks[i]}}` → `tasks[i]`).
pub fn of_key(key: &str) -> Option<&str> {
    key.trim().strip_prefix('=').map(str::trim)
}

fn tokens(s: &str) -> Result<Vec<Tok>, String> {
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

struct Parser {
    toks: Vec<Tok>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }
    fn eat(&mut self, op: &str) -> bool {
        let found = matches!(self.peek(), Some(Tok::Op(o)) if *o == op);
        if found {
            self.at += 1;
        }
        found
    }
    fn expect(&mut self, op: &str) -> Result<(), String> {
        match self.eat(op) {
            true => Ok(()),
            false => Err(format!("expected {op}{}", self.found())),
        }
    }
    fn found(&self) -> String {
        match self.peek() {
            None => " at the end".into(),
            Some(Tok::Op(o)) => format!(", found {o}"),
            Some(Tok::Name(n)) => format!(", found {n}"),
            Some(Tok::Num(n)) => format!(", found {n}"),
            Some(Tok::Str(s)) => format!(", found '{s}'"),
        }
    }
    fn cond(&mut self) -> Result<Expr, String> {
        let c = self.binary(0)?;
        if self.eat("?") {
            let a = self.cond()?;
            self.expect(":")?;
            let b = self.cond()?;
            return Ok(Expr::Cond(Box::new(c), Box::new(a), Box::new(b)));
        }
        Ok(c)
    }
    fn binary(&mut self, level: usize) -> Result<Expr, String> {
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
    fn unary(&mut self) -> Result<Expr, String> {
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
                    // A field of a variable (`user.name`), read as `{{user.name}}` is.
                    Some(Tok::Name(n)) => match e {
                        Expr::Var(v) => { self.at += 1; e = Expr::Var(format!("{v}.{n}")); }
                        _ => return Err(format!("only .length can follow a list item or a bracket (found .{n})")),
                    },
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
        Expr::Str(s) => crate::codegen::state_literal(crate::model::VarType::String, s),
        Expr::Bool(b) => b.to_string(),
        Expr::Var(v) => name(v),
        Expr::Index(l, i) => format!("{}[{}]", dart(l, name), dart(i, name)),
        Expr::Length(l) => format!("{}.length", dart(l, name)),
        Expr::Not(x) => format!("!{}", dart(x, name)),
        Expr::Neg(x) => format!("-{}", dart(x, name)),
        Expr::Bin(op, a, b) => format!("({} {op} {})", dart(a, name), dart(b, name)),
        Expr::Cond(c, a, b) => format!("({} ? {} : {})", dart(c, name), dart(a, name), dart(b, name)),
    }
}

/// A value of the preview: text, or JSON (a list, a number).
fn json(v: &str) -> serde_json::Value {
    serde_json::from_str(v).unwrap_or_else(|_| serde_json::Value::String(v.to_string()))
}

fn text(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", f as i64),
            _ => n.to_string(),
        },
        other => other.to_string(),
    }
}

fn number(v: &serde_json::Value) -> Option<f64> {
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

fn value(e: &Expr, vars: &HashMap<String, String>) -> Option<serde_json::Value> {
    use serde_json::Value;
    let num = |x: f64| serde_json::Number::from_f64(x).map(Value::Number);
    Some(match e {
        Expr::Num(n) => num(n.parse().ok()?)?,
        Expr::Str(s) => Value::String(s.clone()),
        Expr::Bool(b) => Value::Bool(*b),
        Expr::Var(v) => json(vars.get(v)?),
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

fn truthy(v: &serde_json::Value) -> bool {
    v == &serde_json::Value::Bool(true) || text(v) == "true"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// A reorderable list moves its item with Update App State alone (FORMATS.md's recipe): exported as Dart that
    /// inserts the old item at the new index and removes its old place, and the preview moves it the same way, up or
    /// down (Flutter's onReorder gives the new index before the item is taken out). An expression that can't be read is
    /// an error of the project that blocks the export.
    /// A page with a reorderable list of the app state list `tasks`, moving its item in On Reorder (FORMATS.md's
    /// recipe); the id of the list.
    fn reorder_project() -> (crate::model::Project, u64) {
        use crate::model::{ActionFlow, Kind, Node, Project, Trigger, VarType, Variable};
        let mut p = Project::blank("Reorder");
        let mut tasks = Variable::new("tasks", VarType::String, "Wash, Cook, Read");
        tasks.is_list = true;
        p.app_state.push(tasks);
        let mut list = Node::new(Kind::ListView);
        list.props.list_view_mut().reorderable = true;
        list.props.height_mode = crate::model::SizeMode::Fixed;
        list.props.height = 300.0;
        list.children = vec![Node::new(Kind::Text)];
        list.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "task".into(), value: Some(crate::bindings::Binding::new(crate::bindings::Source::AppState, "tasks")), max_items: 0 });
        list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: crate::dsl::formats::reorder_example("tasks").to_vec() });
        let list_id = list.id;
        p.pages[0].root.children.push(list);
        (p, list_id)
    }

    /// `reorder_project` written for `flutter analyze` (T2): FLOWCRAFT_T2_OUT=<file.json>, then --export it.
    #[test]
    #[ignore = "writes a project for flutter analyze (FLOWCRAFT_T2_OUT)"]
    fn reorder_t2_project() {
        let out = std::env::var("FLOWCRAFT_T2_OUT").expect("FLOWCRAFT_T2_OUT=<file.json>");
        std::fs::write(out, crate::model::project_to_json(&reorder_project().0)).unwrap();
    }

    #[test]
    fn a_reorderable_list_moves_its_item_with_update_app_state() {
        use crate::model::{Action, VarType};
        let (mut p, list_id) = reorder_project();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFAppState().tasks = FFAppState().tasks.toList()..insert(reorderableNewIndex, FFAppState().tasks[reorderableOldIndex]);"), "{code}");
        assert!(code.contains("FFAppState().tasks = FFAppState().tasks.toList()..removeAt(((reorderableOldIndex < reorderableNewIndex) ? reorderableOldIndex : (reorderableOldIndex + 1)));"), "{code}");
        assert!(crate::diagnostics::of_project(&p).iter().all(|d| !d.message.contains("code expression")));
        // The preview: each action's value and index resolved with the variables, then the list operation.
        let moved = |old: usize, new: usize| {
            let mut vars: HashMap<String, String> = HashMap::new();
            vars.insert("tasks".into(), r#"["a","b","c","d"]"#.into());
            vars.insert("reorderableOldIndex".into(), old.to_string());
            vars.insert("reorderableNewIndex".into(), new.to_string());
            for a in crate::dsl::formats::reorder_example("tasks") {
                let Action::UpdateAppState { op, value, index, .. } = a else { unreachable!() };
                let cur = vars["tasks"].clone();
                let next = crate::actions::list_update(&cur, VarType::String, op, &crate::app::resolve_vars(&value, &vars), &crate::app::resolve_vars(&index, &vars));
                vars.insert("tasks".into(), next);
            }
            vars["tasks"].clone()
        };
        // Flutter's ReorderableListView: dragging "a" below "c" gives (0, 3); "d" above "b" gives (3, 1).
        assert_eq!(moved(0, 3), r#"["b","c","a","d"]"#);
        assert_eq!(moved(3, 1), r#"["a","d","b","c"]"#);
        assert_eq!(moved(1, 1), r#"["a","b","c","d"]"#);
        // A mistake in an expression is an error that blocks the export.
        let Action::UpdateAppState { index, .. } = &mut p.pages[0].root.find_mut(list_id).unwrap().flows[0].actions[1] else { unreachable!() };
        *index = "{{= reorderableOldIndex +}}".into();
        let d = crate::diagnostics::of_project(&p);
        assert!(d.iter().any(|d| d.blocks_export && d.at == Some((p.pages[0].id, list_id)) && d.message == "code expression {{= reorderableOldIndex +}}: expected a value at the end"), "{:?}", d.iter().map(|d| &d.message).collect::<Vec<_>>());
    }

    #[test]
    fn expressions_are_read_written_and_computed() {
        let e = parse("reorderableOldIndex < reorderableNewIndex ? reorderableOldIndex : reorderableOldIndex + 1").unwrap();
        let name = |n: &str| if n == "tasks" { "FFAppState().tasks".to_string() } else { n.to_string() };
        assert_eq!(dart(&e, &name), "((reorderableOldIndex < reorderableNewIndex) ? reorderableOldIndex : (reorderableOldIndex + 1))");
        let v = vars(&[("reorderableOldIndex", "3"), ("reorderableNewIndex", "1"), ("tasks", r#"["a","b","c","d"]"#)]);
        assert_eq!(eval(&e, &v).as_deref(), Some("4"));
        let item = parse("tasks[reorderableOldIndex]").unwrap();
        assert_eq!(dart(&item, &name), "FFAppState().tasks[reorderableOldIndex]");
        assert_eq!(eval(&item, &v).as_deref(), Some("d"));
        assert_eq!(eval(&parse("tasks.length - 1").unwrap(), &v).as_deref(), Some("3"));
        assert_eq!(eval(&parse("'n' + tasks.length").unwrap(), &v).as_deref(), Some("n4"));
        assert_eq!(eval(&parse("!(1 > 2) && true").unwrap(), &v).as_deref(), Some("true"));
        assert_eq!(dart(&parse("user.name").unwrap(), &|n: &str| format!("<{n}>")), "<user.name>");
        assert_eq!(parse("f(1, 2)").unwrap_err(), ", isn't part of a code expression (no calls)");
        assert_eq!(parse("a +").unwrap_err(), "expected a value at the end");
        assert_eq!(parse("a b").unwrap_err(), "unexpected b");
        assert_eq!(parse("tasks[1").unwrap_err(), "expected ] at the end");
        assert!(error("1 # 2").unwrap().contains("# isn't part of a code expression"));
    }
}

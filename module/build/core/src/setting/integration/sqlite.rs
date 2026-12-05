use crate::core::model::Project;
use crate::core::project_setting as setting;
use ecolor::Color32;

pub const DOCS: &str = "https://docs.flutterflow.io/integrations/database/sqlite/";
pub const SUBTITLE: &str = "Store data on the device so your app works offline.";
pub const TIP_NAME: &str = "Renaming re-initializes the database on the user's device.";
pub const TIP_FILE: &str = "A pre-populated database to start from.";
pub const TIP_VARIABLES: &str = "Values you pass in, used in the query as ${variableName}.";
pub const TIP_COLUMNS: &str = "Names must match the columns your query returns. Order does not matter.";
pub const TABS: [&str; 3] = ["Configuration", "Read Queries", "Update Queries"];

pub const TYPES: [(&str, char); 9] = [
    ("Integer", '\u{e0ef}'), ("Double", '\u{e132}'), ("String", '\u{e198}'), ("ImagePath", '\u{e0f6}'),
    ("VideoPath", '\u{e1a5}'), ("AudioPath", '\u{e122}'), ("Boolean", '\u{e18b}'), ("DateTime", '\u{e087}'), ("JSON", '\u{e36a}'),
];

pub fn name_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == ' ' }
pub fn ident_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

pub const ERROR_OFF: &str = "SQLite is off: turn it on in Settings › Backend › SQLite.";

/// The name of the database file on the device: the one typed in Settings, or one made from the project name.
pub fn database_name(p: &Project) -> String {
    let typed = setting::sqlite::NAME.str(p).trim();
    if !typed.is_empty() { return typed.to_string(); }
    default_name(p)
}

/// A valid database name made from the project name (4 characters or more, letters, digits and spaces).
pub fn default_name(p: &Project) -> String {
    let base: String = p.name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ').collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    let base = if base.is_empty() { "app".to_string() } else { base };
    if base.chars().count() >= 4 { base } else { format!("{base} data") }
}

/// Switches SQLite on or off; switching it on names the database after the project when it has no name yet.
pub fn turn_on(p: &mut Project, on: bool) {
    setting::sqlite::ENABLED.set(p, on);
    if on && setting::sqlite::NAME.is_blank(p) { setting::sqlite::NAME.set(p, default_name(p)); }
}

/// A database file to start from was chosen; without one the app creates an empty database on first launch.
pub fn has_file(p: &Project) -> bool { !setting::sqlite::DATABASE.is_blank(p) }

pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !setting::sqlite::ENABLED.on(p) { return v; }
    let name = setting::sqlite::NAME.str(p).trim();
    if !name.is_empty() && name.chars().count() < 4 { v.push((2, "SQLite Configuration: SQLite database name must have 4 or more characters.".to_string())); }
    v
}

/// The variables of a query, `${name}`, and the older `[name]` when `name` is one of its declared variables. A variable
/// written in quotes (`'${name}'`, as in an interpolated string) takes its quotes along: it is bound as a value.
pub fn placeholders(sql: &str, declared: &[String]) -> Vec<(std::ops::Range<usize>, String)> {
    let mut out = vec![];
    let mut i = 0;
    let bytes = sql.as_bytes();
    while i < bytes.len() {
        let found = if sql[i..].starts_with("${") {
            sql[i + 2..].find('}').map(|end| (i..i + 3 + end, sql[i + 2..i + 2 + end].trim().to_string()))
        } else if bytes[i] == b'[' {
            sql[i + 1..].find(']').map(|end| (i..i + 2 + end, sql[i + 1..i + 1 + end].trim().to_string())).filter(|(_, n)| declared.iter().any(|d| d == n))
        } else { None };
        match found {
            Some((r, name)) if !name.is_empty() => {
                let quoted = r.start > 0 && r.end < bytes.len() && matches!(bytes[r.start - 1], b'\'' | b'"') && bytes[r.end] == bytes[r.start - 1];
                let range = if quoted { r.start - 1..r.end + 1 } else { r.clone() };
                i = range.end;
                out.push((range, name));
            }
            Some((r, _)) => i = r.end,
            None => i += 1,
        }
    }
    out
}

fn declared(q: &SqlQuery) -> Vec<String> { q.variables.iter().map(|r| row_of(r).0).filter(|n| !n.trim().is_empty()).collect() }

/// Rewrites the older `[name]` variables of a query as `${name}`, the one syntax of the dialog and the export.
pub fn normalize(q: &mut SqlQuery) -> bool {
    let found = placeholders(&q.sql, &declared(q));
    if found.iter().all(|(r, _)| q.sql[r.clone()].trim_start_matches(['\'', '"']).starts_with("${")) { return false; }
    let mut out = String::new();
    let mut last = 0;
    for (r, name) in found {
        let text = &q.sql[r.clone()];
        let (open, close) = if text.starts_with(['\'', '"']) { (&text[..1], &text[text.len() - 1..]) } else { ("", "") };
        out.push_str(&q.sql[last..r.start]);
        out.push_str(&format!("{open}${{{name}}}{close}"));
        last = r.end;
    }
    out.push_str(&q.sql[last..]);
    q.sql = out;
    true
}

/// The statement with `?` for each variable, and the variable of each `?` in order.
pub fn bound_query(q: &SqlQuery) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut names = vec![];
    let mut last = 0;
    for (r, name) in placeholders(&q.sql, &declared(q)) {
        out.push_str(&q.sql[last..r.start]);
        out.push('?');
        names.push(name);
        last = r.end;
    }
    out.push_str(&q.sql[last..]);
    (out, names)
}

/// A query of Settings › SQLite by name, and whether it is a read query.
pub fn named_query(p: &Project, name: &str) -> Option<(SqlQuery, bool)> {
    let name = name.trim();
    if name.is_empty() { return None; }
    for (key, read) in [(setting::sqlite::READ_QUERIES, true), (setting::sqlite::UPDATE_QUERIES, false)] {
        let list: Vec<SqlQuery> = key.load(p);
        if let Some(mut q) = list.into_iter().find(|q| q.name.trim() == name) { normalize(&mut q); return Some((q, read)); }
    }
    None
}

/// Does a statement return rows (SELECT, WITH, PRAGMA, VALUES, EXPLAIN)?
pub fn reads(sql: &str) -> bool {
    let first = sql.trim_start().split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("").to_ascii_uppercase();
    matches!(first.as_str(), "SELECT" | "WITH" | "PRAGMA" | "VALUES" | "EXPLAIN")
}

pub fn sql_variables(sql: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for (_, name) in placeholders(sql, &[]) {
        if !out.contains(&name) { out.push(name); }
    }
    out
}

pub const STATEMENTS: [&str; 14] = ["SELECT", "WITH", "INSERT", "UPDATE", "DELETE", "REPLACE", "CREATE", "DROP", "ALTER", "PRAGMA", "VALUES", "EXPLAIN", "BEGIN", "UPSERT"];

pub fn query_error(q: &SqlQuery, read: bool, others: &[SqlQuery]) -> Option<String> {
    if q.name.trim().is_empty() { return Some("SQLite query has no name.".into()); }
    let first = q.sql.trim_start().split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("").to_ascii_uppercase();
    if q.sql.trim().is_empty() { return Some("SQLite query is invalid.".into()); }
    if q.variables.iter().any(|v| v.first().is_none_or(|n| n.trim().is_empty())) { return Some("One of the query variables has no name.".into()); }
    for name in sql_variables(&q.sql) {
        if !q.variables.iter().any(|v| v.first().is_some_and(|n| *n == name)) {
            return Some(format!("Variable \"{name}\" present in the query is not defined as a variable."));
        }
    }
    if read && q.columns.iter().any(|v| v.first().is_none_or(|n| n.trim().is_empty())) { return Some("One of the output columns has no name.".into()); }
    if !STATEMENTS.contains(&first.as_str()) || !balanced(&q.sql) { return Some("SQLite query is invalid.".into()); }
    if others.iter().any(|o| o.name.trim() == q.name.trim()) { return Some(format!("A query named \"{}\" already exists.", q.name.trim())); }
    None
}

pub fn balanced(sql: &str) -> bool {
    let (mut depth, mut quote) = (0i32, None::<char>);
    for c in sql.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"' | '`') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => { depth -= 1; if depth < 0 { return false; } }
            _ => {}
        }
    }
    depth == 0 && quote.is_none()
}

pub fn row_of(r: &[String]) -> (String, String, bool, bool) {
    let get = |i: usize| r.get(i).cloned().unwrap_or_default();
    let ty = if get(1).is_empty() { "String".to_string() } else { get(1) };
    (get(0), ty, get(2) == "true", get(3) != "false")
}

pub fn queries_key(read: bool) -> setting::Json { if read { setting::sqlite::READ_QUERIES } else { setting::sqlite::UPDATE_QUERIES } }

#[derive(Clone, Default)]
pub struct View {
    pub tab: usize,
    pub asset_list: bool,
    pub dialog: Option<Dialog>,
}

#[derive(Clone, Default)]
pub struct Dialog {
    pub read: bool,
    pub index: Option<usize>,
    pub query: SqlQuery,
    pub before: SqlQuery,
    pub side: usize,
    pub open_row: Option<usize>,
    pub filter: String,
    pub type_list: Option<usize>,
    pub confirm: bool,
    pub focus_new: bool,
}

pub const VIEW: &str = "sqlite-view";

pub fn db_assets(p: &Project) -> Vec<String> {
    p.assets.iter().filter(|a| { let l = a.to_ascii_lowercase(); l.ends_with(".db") || l.ends_with(".sqlite") || l.ends_with(".sqlite3") }).cloned().collect()
}

pub const KEYWORD: Color32 = Color32::from_rgb(0xE0, 0x8E, 0x56);
pub const CODE: Color32 = Color32::from_rgb(0xD6, 0xDA, 0xDF);
pub const KEYWORDS: &[&str] = &["SELECT", "FROM", "WHERE", "AND", "OR", "NOT", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "ON", "AS", "ORDER", "BY", "GROUP", "HAVING", "LIMIT", "OFFSET", "DISTINCT", "NULL", "IS", "IN", "LIKE", "BETWEEN", "CREATE", "TABLE", "DROP", "ALTER", "WITH", "UNION", "ALL", "ASC", "DESC", "CASE", "WHEN", "THEN", "ELSE", "END", "EXISTS", "REPLACE", "COUNT", "PRAGMA"];

pub fn filtered(d: &Dialog, side: usize) -> Vec<usize> {
    let rows = if side == 0 { &d.query.variables } else { &d.query.columns };
    let q = d.filter.trim().to_lowercase();
    (0..rows.len()).filter(|i| q.is_empty() || rows[*i].first().is_some_and(|n| n.to_lowercase().contains(&q))).collect()
}

pub fn add_row(d: &mut Dialog) {
    let rows = if d.side == 0 { &mut d.query.variables } else { &mut d.query.columns };
    rows.push(vec![String::new(), "String".into(), "false".into(), "true".into()]);
    d.open_row = Some(rows.len() - 1);
    d.focus_new = true;
    d.filter.clear();
    d.type_list = None;
}

/// The single condition of everything SQLite exports (manager, queries, actions, widget queries): SQLite is on.
pub fn exported(p: &Project) -> bool {
    setting::sqlite::ENABLED.on(p)
}

pub fn dart_type(ty: &str) -> &'static str {
    match ty { "Integer" => "int", "Double" => "double", "Boolean" => "bool", "DateTime" => "DateTime", "JSON" => "dynamic", _ => "String" }
}

pub fn field_type(r: &[String]) -> String {
    let (_, ty, list, nullable) = row_of(r);
    let base = dart_type(&ty);
    if list { format!("List<{base}>") } else if base == "dynamic" || !nullable { base.to_string() } else { format!("{base}?") }
}

pub fn bound(sql: &str) -> (String, Vec<String>) {
    bound_query(&SqlQuery { sql: sql.to_string(), ..Default::default() })
}

pub fn function_name(name: &str) -> String { format!("perform{}", crate::export::codegen::pascal(name)) }

pub fn arg(r: &[String]) -> String {
    let (name, ty, list, nullable) = row_of(r);
    let v = crate::action::ident(&name);
    let q = if nullable && !list { "?" } else { "" };
    if list { return format!("jsonEncode({v})"); }
    match ty.as_str() {
        "DateTime" => format!("{v}{q}.millisecondsSinceEpoch"),
        "Boolean" => if q.is_empty() { format!("({v} ? 1 : 0)") } else { format!("({v} == null ? null : ({v} ? 1 : 0))") },
        "JSON" => format!("jsonEncode({v})"),
        _ => v,
    }
}

pub fn export_files(p: &Project) -> Vec<crate::export::codegen::CodeFile> {
    if !exported(p) { return vec![]; }
    let name = database_name(p);
    let load = |key: setting::Json| -> Vec<SqlQuery> { let mut l: Vec<SqlQuery> = key.load(p); l.iter_mut().for_each(|q| { normalize(q); }); l.retain(|q| !q.name.trim().is_empty()); l };
    let reads = load(setting::sqlite::READ_QUERIES);
    let updates = load(setting::sqlite::UPDATE_QUERIES);
    let lit = |s: &str| crate::export::codegen::dart_str(s);
    let params = |q: &SqlQuery| -> String {
        let list: Vec<String> = q.variables.iter().filter(|r| !row_of(r).0.trim().is_empty()).map(|r| {
            let (n, _, _, nullable) = row_of(r);
            let ty = field_type(r);
            let required = if nullable && !row_of(r).2 { "" } else { "required " };
            format!("{required}{ty} {}", crate::action::ident(&n))
        }).collect();
        if list.is_empty() { String::new() } else { format!(", {{{}}}", list.join(", ")) }
    };
    let args = |q: &SqlQuery| -> String {
        let (_, names) = bound_query(q);
        names.iter().map(|n| q.variables.iter().find(|r| row_of(r).0 == *n).map(|r| arg(r)).unwrap_or_else(|| "null".into())).collect::<Vec<_>>().join(", ")
    };
    let call_args = |q: &SqlQuery| -> String {
        q.variables.iter().filter(|r| !row_of(r).0.trim().is_empty()).map(|r| { let n = crate::action::ident(&row_of(r).0); format!(", {n}: {n}") }).collect()
    };
    let uses_json = reads.iter().chain(&updates).any(|q| q.variables.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" }))
        || reads.iter().any(|q| q.columns.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" }));
    let mut m = String::from("import 'dart:convert';\nimport 'dart:io';\n\nimport 'package:flutter/foundation.dart';\nimport 'package:flutter/services.dart';\nimport 'package:path/path.dart' as p;\nimport 'package:sqflite/sqflite.dart';\n\n");
    if !reads.is_empty() { m.push_str("import 'queries/read.dart';\n"); }
    if !updates.is_empty() { m.push_str("import 'queries/update.dart';\n"); }
    if !reads.is_empty() { m.push_str("export 'queries/read.dart';\n"); }
    if !updates.is_empty() { m.push_str("export 'queries/update.dart';\n"); }
    m.push_str(&format!(r#"
/// The app's SQLite database (Settings › Backend › SQLite): one file on the device, opened in read-write mode by the
/// widget queries, the actions and the named queries alike.
class SQLiteManager {{
  SQLiteManager._();

  static SQLiteManager? _instance;
  static SQLiteManager get instance => _instance ??= SQLiteManager._();

  static const String databaseName = {};
  static const bool hasInitialFile = {};
  static Future<Database>? _opening;

  /// Opens the database once; the first launch copies assets/database.db when the project has a database file,
  /// otherwise creates an empty database.
  static Future<Database> open() {{
    if (kIsWeb) return Future.error(UnsupportedError('SQLite runs on Android, iOS, macOS, Windows and Linux, not on the web.'));
    return _opening ??= initializeDatabaseFromDbFile(databaseName, '$databaseName.db');
  }}

  static Future<void> initialize() async {{
    if (kIsWeb) return;
    await open();
  }}

  Future<Database> get database => open();

  /// A value SQLite keeps: booleans as 0/1, dates as milliseconds since the epoch, lists and maps as JSON.
  static Object? sqlValue(Object? value) {{
    if (value is bool) return value ? 1 : 0;
    if (value is DateTime) return value.millisecondsSinceEpoch;
    if (value is List || value is Map) return jsonEncode(value);
    return value;
  }}

  /// Runs a statement that returns rows.
  Future<List<Map<String, Object?>>> read(String sql, [List<Object?> args = const []]) async =>
      (await open()).rawQuery(sql, args.map(sqlValue).toList());

  /// Runs a statement that changes the database (INSERT, UPDATE, DELETE, CREATE…).
  Future<void> write(String sql, [List<Object?> args = const []]) async =>
      (await open()).execute(sql, args.map(sqlValue).toList());
"#, lit(&name), has_file(p)));
    for q in &reads {
        let row = format!("{}Row", crate::export::codegen::pascal(&q.name));
        m.push_str(&format!("\n  Future<List<{row}>> {}({}) async => {}(await open(){});\n", crate::action::ident(&q.name), params(q).trim_start_matches(", "), function_name(&q.name), call_args(q)));
    }
    for q in &updates {
        m.push_str(&format!("\n  Future<void> {}({}) async => {}(await open(){});\n", crate::action::ident(&q.name), params(q).trim_start_matches(", "), function_name(&q.name), call_args(q)));
    }
    m.push_str("}\n\n/// Opens the database `dbFileName` of the device, made from assets/database.db the first time when the project has a\n/// database file, empty otherwise.\nFuture<Database> initializeDatabaseFromDbFile(String dbName, String dbFileName) async {\n  final path = p.join(await getDatabasesPath(), dbFileName);\n  if (SQLiteManager.hasInitialFile && !await databaseExists(path)) {\n    await Directory(p.dirname(path)).create(recursive: true);\n    final data = await rootBundle.load('assets/database.db');\n    final bytes = data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);\n    await File(path).writeAsBytes(bytes, flush: true);\n  }\n  return openDatabase(path);\n}\n");
    let mut files = vec![crate::export::codegen::CodeFile { path: "lib/backend/sqlite/sqlite_manager.dart".into(), text: m }];
    if !reads.is_empty() {
        let mut r = String::new();
        if uses_json { r.push_str("import 'dart:convert';\n\n"); }
        r.push_str("import 'package:sqflite/sqflite.dart';\n\n/// A row a read query returns.\nclass SqliteRow {\n  SqliteRow(this.data);\n\n  final Map<String, dynamic> data;\n\n  T? getField<T>(String name) {\n    final value = data[name];\n    if (value == null) return null;\n    if (T == DateTime && value is int) return DateTime.fromMillisecondsSinceEpoch(value) as T;\n    if (T == DateTime && value is String) return DateTime.tryParse(value) as T?;\n    if (T == bool && value is int) return (value != 0) as T;\n    if (T == double && value is int) return value.toDouble() as T;\n    return value is T ? value : null;\n  }\n}\n");
        for q in &reads {
            let row = format!("{}Row", crate::export::codegen::pascal(&q.name));
            let (sql, _) = bound_query(q);
            r.push_str(&format!("\n/// {}\nFuture<List<{row}>> {}(Database database{}) async {{\n  final rows = await database.rawQuery({}, [{}]);\n  return rows.map((e) => {row}(e)).toList();\n}}\n\nclass {row} extends SqliteRow {{\n  {row}(super.data);\n", q.name, function_name(&q.name), params(q), lit(&sql), args(q)));
            for c in &q.columns {
                let (n, ty, list, nullable) = row_of(c);
                if n.trim().is_empty() { continue; }
                let getter = crate::action::ident(&n);
                if list || ty == "JSON" {
                    let t = if list { format!("List<{}>", dart_type(&ty)) } else { "dynamic".into() };
                    let cast = if list { format!("(jsonDecode(raw) as List).cast<{}>()", dart_type(&ty)) } else { "jsonDecode(raw)".into() };
                    r.push_str(&format!("\n  {t}{} get {getter} {{\n    final raw = getField<String>({});\n    return raw == null ? {} : {cast};\n  }}\n", if list && nullable { "?" } else { "" }, lit(&n), if list && !nullable { "const []" } else { "null" }));
                } else {
                    let base = dart_type(&ty);
                    if nullable { r.push_str(&format!("\n  {base}? get {getter} => getField<{base}>({});\n", lit(&n))); }
                    else { r.push_str(&format!("\n  {base} get {getter} => getField<{base}>({})!;\n", lit(&n))); }
                }
            }
            r.push_str("}\n");
        }
        files.push(crate::export::codegen::CodeFile { path: "lib/backend/sqlite/queries/read.dart".into(), text: r });
    }
    if !updates.is_empty() {
        let mut u = String::new();
        if updates.iter().any(|q| q.variables.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" })) { u.push_str("import 'dart:convert';\n\n"); }
        u.push_str("import 'package:sqflite/sqflite.dart';\n");
        for q in &updates {
            let (sql, _) = bound_query(q);
            u.push_str(&format!("\n/// {}\nFuture<void> {}(Database database{}) async {{\n  await database.execute({}, [{}]);\n}}\n", q.name, function_name(&q.name), params(q), lit(&sql), args(q)));
        }
        files.push(crate::export::codegen::CodeFile { path: "lib/backend/sqlite/queries/update.dart".into(), text: u });
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(name: &str, sql: &str, vars: &[&[&str]], cols: &[&[&str]]) -> SqlQuery {
        let rows = |r: &[&[&str]]| r.iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect();
        SqlQuery { name: name.into(), sql: sql.into(), variables: rows(vars), columns: rows(cols) }
    }

    #[test]
    fn names_are_filtered_as_the_original() {
        let f = |s: &str, ok: fn(char) -> bool| s.chars().filter(|c| ok(*c)).collect::<String>();
        assert_eq!(f("cd-é 1.db", name_char), "cd 1db");
        assert_eq!(f("mon nom-requête 1!", name_char), "mon nomrequte 1");
        assert_eq!(f("nom colonne-1", ident_char), "nomcolonne1");
        assert_eq!(f("col2_b", ident_char), "col2_b");
    }

    #[test]
    fn the_dialog_refuses_what_the_original_refuses() {
        assert_eq!(query_error(&q("", "", &[], &[]), true, &[]).unwrap(), "SQLite query has no name.");
        assert_eq!(query_error(&q("testRead", "", &[], &[]), true, &[]).unwrap(), "SQLite query is invalid.");
        let sql = "SELECT nomcolonne FROM items WHERE id = ${userId} AND x = ${inconnu}";
        assert_eq!(query_error(&q("testRead", sql, &[&["userId", "String"]], &[]), true, &[]).unwrap(), "Variable \"inconnu\" present in the query is not defined as a variable.");
        assert_eq!(query_error(&q("u", "UPDATE items SET a = 1", &[&["", "String"]], &[]), false, &[]).unwrap(), "One of the query variables has no name.");
        assert!(query_error(&q("ok", "SELECT a FROM t WHERE id = ${id}", &[&["id", "Integer", "false", "false"]], &[&["a", "String"]]), true, &[]).is_none());
    }

    #[test]
    fn switching_sqlite_on_is_enough() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert!(issues(&p).is_empty());
        turn_on(&mut p, true);
        assert!(issues(&p).is_empty() && exported(&p), "a name is made from the project and no file is needed");
        assert_eq!((setting::sqlite::NAME.get(&p), database_name(&p)), ("mytesta".to_string(), "mytesta".to_string()));
        setting::sqlite::NAME.set(&mut p, "ab");
        assert_eq!(issues(&p).len(), 1);
        setting::sqlite::NAME.set(&mut p, "");
        assert_eq!(database_name(&p), "mytesta");
        p.name = "a!".into();
        assert_eq!(default_name(&p), "a data");
        let files = export_files(&p);
        let m = &files[0].text;
        assert!(m.contains("static const bool hasInitialFile = false;") && !m.contains("readOnly"), "{m}");
        setting::sqlite::DATABASE.set(&mut p, crate::repo::root().join("golden/sqlite/online_actions.db").display().to_string());
        assert!(export_files(&p)[0].text.contains("static const bool hasInitialFile = true;"));
        turn_on(&mut p, false);
        assert!(!exported(&p) && export_files(&p).is_empty());
    }

    #[test]
    fn one_variable_syntax_the_older_one_is_read_and_rewritten() {
        let mut legacy = q("Get", "SELECT * FROM t WHERE price > [minPrice] AND name = '${name}' AND [col] = 1", &[&["minPrice", "Double"], &["name", "String"]], &[]);
        assert_eq!(bound_query(&legacy), ("SELECT * FROM t WHERE price > ? AND name = ? AND [col] = 1".to_string(), vec!["minPrice".to_string(), "name".to_string()]));
        assert!(normalize(&mut legacy));
        assert_eq!(legacy.sql, "SELECT * FROM t WHERE price > ${minPrice} AND name = '${name}' AND [col] = 1");
        assert!(!normalize(&mut legacy));
        assert_eq!(sql_variables(&legacy.sql), vec!["minPrice".to_string(), "name".to_string()]);
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        setting::sqlite::READ_QUERIES.store(&mut p, &vec![q("Get", "SELECT * FROM t WHERE price > [minPrice]", &[&["minPrice", "Double"]], &[])]);
        migrate_sqlite(&mut p);
        assert_eq!(setting::sqlite::READ_QUERIES.load::<Vec<SqlQuery>>(&p)[0].sql, "SELECT * FROM t WHERE price > ${minPrice}");
    }

    #[test]
    fn the_export_has_the_manager_and_the_queries() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        setting::sqlite::ENABLED.set(&mut p, true);
        setting::sqlite::NAME.set(&mut p, "shop data");
        setting::sqlite::DATABASE.set(&mut p, crate::repo::root().join("golden/sqlite/online_actions.db").display().to_string());
        let reads = vec![q("Get Items", "SELECT id, name FROM items WHERE price > ${minPrice}", &[&["minPrice", "Double", "false", "false"]], &[&["id", "Integer", "false", "false"], &["name", "String", "false", "true"]])];
        let updates = vec![q("Rename", "UPDATE items SET name = ${name} WHERE id = ${id}", &[&["name", "String", "false", "true"], &["id", "Integer", "false", "false"]], &[])];
        setting::sqlite::READ_QUERIES.store(&mut p, &reads);
        setting::sqlite::UPDATE_QUERIES.store(&mut p, &updates);
        let files = export_files(&p);
        let get = |path: &str| files.iter().find(|f| f.path == path).map(|f| f.text.clone()).unwrap();
        let m = get("lib/backend/sqlite/sqlite_manager.dart");
        assert!(m.contains("static const String databaseName = 'shop data';"));
        assert!(m.contains("Future<List<GetItemsRow>> getItems({required double minPrice}) async => performGetItems(await open(), minPrice: minPrice);"), "{m}");
        assert!(m.contains("Future<void> write(String sql, [List<Object?> args = const []])") && m.contains("if (value is bool) return value ? 1 : 0;"), "{m}");
        let r = get("lib/backend/sqlite/queries/read.dart");
        assert!(r.contains("Future<List<GetItemsRow>> performGetItems(Database database, {required double minPrice})"));
        assert!(r.contains("'SELECT id, name FROM items WHERE price > ?', [minPrice]"));
        assert!(r.contains("int get id => getField<int>('id')!;"));
        assert!(r.contains("String? get name => getField<String>('name');"));
        let u = get("lib/backend/sqlite/queries/update.dart");
        assert!(u.contains("Future<void> performRename(Database database, {String? name, required int id})"));
        assert!(u.contains("await database.execute('UPDATE items SET name = ? WHERE id = ?', [name, id]);"), "{u}");
        setting::sqlite::ENABLED.set(&mut p, false);
        assert!(export_files(&p).is_empty());
    }
}

#[cfg(any(test, feature = "test-support"))]
pub const TEST_PROJECT_FILE: &str = "golden/project/sqlite_actions.json";

/// SQLite on, no database file (an empty database made on the device): update queries that create a table and add a
/// row, a read query with a boolean variable, the actions that run them, raw SQL that reads and writes, and a list
/// that shows the read query.
#[cfg(any(test, feature = "test-support"))]
pub fn test_project() -> Project {
    use crate::core::bindings::Input;
    use crate::core::model::*;
    let mut p = crate::core::model::project_from_template("Blank", "sqlite_actions");
    turn_on(&mut p, true);
    setting::sqlite::NAME.set(&mut p, "notes data");
    let row = |r: &[&str]| r.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let query = |name: &str, sql: &str, vars: &[&[&str]], cols: &[&[&str]]| SqlQuery { name: name.into(), sql: sql.into(), variables: vars.iter().map(|r| row(r)).collect(), columns: cols.iter().map(|r| row(r)).collect() };
    setting::sqlite::UPDATE_QUERIES.store(&mut p, &vec![
        query("Create Notes Table", "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0, due INTEGER)", &[], &[]),
        query("Add Note", "INSERT INTO notes (title, done, due) VALUES (${title}, ${done}, ${due})", &[&["title", "String", "false", "false"], &["done", "Boolean", "false", "false"], &["due", "DateTime", "false", "true"]], &[]),
        query("Finish Note", "UPDATE notes SET done = 1 WHERE id = ${id}", &[&["id", "Integer", "false", "false"]], &[]),
    ]);
    setting::sqlite::READ_QUERIES.store(&mut p, &vec![
        query("Get Notes", "SELECT id, title, done, due FROM notes WHERE done = ${done} ORDER BY id", &[&["done", "Boolean", "false", "false"]], &[&["id", "Integer", "false", "false"], &["title", "String", "false", "false"], &["done", "Boolean", "false", "false"], &["due", "DateTime", "false", "true"]]),
    ]);
    let call = |kind: &str, params: &[(&str, &str)], out: &str| {
        let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
        for (k, v) in params { c.params.insert((*k).into(), (*v).into()); }
        if !out.is_empty() { c.output = out.into(); }
        Action::Do(c)
    };
    let button = |id: u64, label: &str, actions: Vec<Action>| {
        let mut b = Node::new(Kind::Button);
        b.id = id;
        *b.props.text_mut() = label.into();
        b.flows.push(ActionFlow { trigger: Trigger::OnTap, actions });
        b
    };
    let mut title = Node::new(Kind::TextField);
    title.id = 9801;
    *title.props.label_mut() = "Title".into();
    let typed = format!("{{{{{}9801}}}}", crate::editor::data::variable_sources::WIDGET_REF);
    let mut list = Node::new(Kind::ListView);
    list.id = 9810;
    let mut q = crate::core::model::inspector::BackendQuery { kind: crate::core::model::inspector::QueryKind::Sqlite, source: "Get Notes".into(), ..Default::default() };
    q.arguments.insert("done".into(), Input::literal(VarType::Boolean, "false"));
    list.inspector.backend = Some(q);
    p.pages[0].root.children = vec![
        title,
        button(9802, "Set up", vec![call("sqlite_run_query", &[("query", "Create Notes Table")], "")]),
        button(9803, "Add", vec![call("sqlite_run_query", &[("query", "Add Note"), ("arg:title", &typed), ("arg:done", "false")], "")]),
        button(9804, "Finish", vec![call("sqlite_run_query", &[("query", "Finish Note"), ("arg:id", "1")], "")]),
        button(9805, "Load", vec![call("sqlite_run_query", &[("query", "Get Notes"), ("arg:done", "false")], "notes")]),
        button(9806, "Count", vec![call("sqlite_query", &[("query", "SELECT COUNT(*) AS n FROM notes")], "count")]),
        button(9807, "Clean", vec![call("sqlite_query", &[("query", "DELETE FROM notes WHERE done = 1")], "")]),
        list,
    ];
    p
}

#[cfg(test)]
mod project_tests {
    use super::*;

    fn golden() -> Project {
        crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join(TEST_PROJECT_FILE)).unwrap()).unwrap()
    }

    #[test]
    #[ignore = "writes golden/project/sqlite_actions.json from test_project()"]
    fn write_the_test_project() {
        std::fs::write(crate::repo::root().join(TEST_PROJECT_FILE), crate::core::model::project_to_json(&test_project())).unwrap();
    }

    #[test]
    fn widgets_actions_and_named_queries_share_one_read_write_database() {
        let p = golden();
        assert!(issues(&p).is_empty());
        for c in crate::action::export::calls(&p) { assert!(crate::action::export::problems(&c, &p).is_empty(), "{}: {:?}", c.kind, crate::action::export::problems(&c, &p)); }
        let files = crate::export::codegen::all_files(&p);
        let get = |end: &str| files.iter().find(|f| f.path.ends_with(end)).map(|f| f.text.clone()).unwrap_or_else(|| panic!("no {end}"));
        let all: String = files.iter().map(|f| f.text.as_str()).collect();
        assert!(!all.contains("readOnly") && !all.contains("app.db"), "a single file, opened read-write");
        assert!(get("sqlite_native.dart").contains("SQLiteManager.instance.read(sql, args)"));
        assert!(get("core/queries.dart").contains("'SELECT id, title, done, due FROM notes WHERE done = ? ORDER BY id', [values['arg.done']]"));
        for want in ["await SQLiteManager.instance.createNotesTable();", "await SQLiteManager.instance.addNote(title: ", "done: false", "await SQLiteManager.instance.finishNote(id: 1);",
            "notes = await SQLiteManager.instance.getNotes(done: false);", "final count = await SQLiteManager.instance.read('SELECT COUNT(*) AS n FROM notes');",
            "await SQLiteManager.instance.write('DELETE FROM notes WHERE done = 1');", "await SQLiteManager.initialize();"] {
            assert!(all.contains(want), "{want}");
        }
        assert!(!crate::export::codegen::pubspec::pubspec(&p).text.contains("assets/database.db"), "no file, no asset");
        let mut off = p.clone();
        turn_on(&mut off, false);
        let c = crate::action::export::calls(&off).into_iter().find(|c| c.kind == "sqlite_run_query").unwrap();
        assert!(crate::action::export::problems(&c, &off).contains(&ERROR_OFF.to_string()));
        assert!(!crate::export::codegen::all_files(&off).iter().any(|f| f.text.contains("SQLiteManager")), "one condition: SQLite on");
    }

    fn flutter() -> std::path::PathBuf {
        if let Some(f) = std::env::var_os("FLUTTER") { return f.into(); }
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        ["flutter/bin/flutter", "development/flutter/bin/flutter"].iter().map(|p| home.join(p)).find(|p| p.is_file()).unwrap_or_else(|| "flutter".into())
    }

    const DART_TEST: &str = r#"import 'package:flutter_test/flutter_test.dart';
import 'package:sqflite_common_ffi/sqflite_ffi.dart';
import 'package:__PACKAGE__/backend/sqlite/sqlite_manager.dart';
import 'package:__PACKAGE__/core/sqlite_native.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() {
    sqfliteFfiInit();
    databaseFactory = databaseFactoryFfi;
  });

  test('SQLite: the actions write, the queries and the widget runtime read the same file', () async {
    await SQLiteManager.initialize();
    await SQLiteManager.instance.createNotesTable();
    await SQLiteManager.instance.write('DELETE FROM notes');
    await SQLiteManager.instance.addNote(title: 'Milk', done: false, due: DateTime.utc(2026, 12, 4));
    await SQLiteManager.instance.addNote(title: 'Bread', done: true);
    final open = await SQLiteManager.instance.getNotes(done: false);
    expect(open.map((n) => n.title), ['Milk']);
    expect(open.single.done, isFalse);
    expect(open.single.due, DateTime.utc(2026, 12, 4).toLocal());
    await SQLiteManager.instance.finishNote(id: open.single.id);
    expect(await SQLiteManager.instance.getNotes(done: false), isEmpty);
    final rows = await sqliteRead('SELECT title FROM notes WHERE done = ? ORDER BY id', [true]);
    expect(rows.map((r) => r['title']), ['Milk', 'Bread']);
    expect((await SQLiteManager.instance.read('SELECT COUNT(*) AS n FROM notes')).single['n'], 2);
    print('SQLITE_E2E_OK');
  });
}
"#;

    #[test]
    #[ignore = "needs Flutter and libsqlite3: cargo test -p fullapp-build-core sqlite_end_to_end -- --ignored --nocapture"]
    fn sqlite_end_to_end() {
        use std::process::Command;
        let p = golden();
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
        let dir = std::env::temp_dir().join(format!("fullapp-sqlite-e2e-{stamp}"));
        std::fs::create_dir_all(&dir).unwrap();
        crate::export::codegen::export_report(&p, &dir).unwrap_or_else(|e| panic!("export: {e}"));
        let pubspec_path = dir.join("pubspec.yaml");
        let pubspec = std::fs::read_to_string(&pubspec_path).unwrap();
        let package = pubspec.lines().find_map(|l| l.strip_prefix("name: ")).unwrap().trim().to_string();
        let pubspec = if pubspec.contains("  flutter_test:") { pubspec.replacen("dev_dependencies:\n", "dev_dependencies:\n  sqflite_common_ffi: any\n", 1) } else { pubspec.replacen("dev_dependencies:\n", "dev_dependencies:\n  flutter_test:\n    sdk: flutter\n  sqflite_common_ffi: any\n", 1) };
        std::fs::write(&pubspec_path, pubspec).unwrap();
        std::fs::create_dir_all(dir.join("test")).unwrap();
        std::fs::write(dir.join("test/sqlite_e2e_test.dart"), DART_TEST.replace("__PACKAGE__", &package)).unwrap();
        let flutter = flutter();
        let got = Command::new(&flutter).args(["pub", "get", "--suppress-analytics"]).current_dir(&dir).output().unwrap();
        assert!(got.status.success(), "flutter pub get: {}{}", String::from_utf8_lossy(&got.stdout), String::from_utf8_lossy(&got.stderr));
        let run = Command::new(&flutter).args(["test", "--suppress-analytics", "test/sqlite_e2e_test.dart"]).current_dir(&dir).output().unwrap();
        let out = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(run.status.success() && out.contains("SQLITE_E2E_OK"), "flutter test failed:\n{out}");
        println!("SQLite end to end: the exported app created its table, wrote and read rows through the actions, the named queries and the widget runtime, in one database file");
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SqlQuery {
    pub name: String,
    pub sql: String,
    pub variables: Vec<Vec<String>>,
    pub columns: Vec<Vec<String>>,
}

pub fn migrate_sqlite(p: &mut Project) {
    for key in [setting::sqlite::READ_QUERIES, setting::sqlite::UPDATE_QUERIES] {
        let mut list: Vec<SqlQuery> = key.load(p);
        if list.iter_mut().fold(false, |changed, q| normalize(q) | changed) { key.store(p, &list); }
    }
    if setting::sqlite::QUERIES_MIGRATED.on(p) { return; }
    let old = setting::sqlite::QUERIES.rows(p);
    if old.is_empty() { return; }
    for (key, read) in [(setting::sqlite::READ_QUERIES, true), (setting::sqlite::UPDATE_QUERIES, false)] {
        let mut entries: Vec<SqlQuery> = key.load(p);
        for row in &old {
            let sql = row.get(1).cloned().unwrap_or_default();
            let first = sql.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
            let is_read = matches!(first.as_str(), "SELECT" | "WITH" | "PRAGMA" | "EXPLAIN");
            let name = row.first().cloned().unwrap_or_default();
            if is_read == read && !entries.iter().any(|q| q.name == name && q.sql == sql) {
                entries.push(SqlQuery { name, sql, ..Default::default() });
            }
        }
        if !entries.is_empty() { key.store(p, &entries); }
    }
    setting::sqlite::QUERIES_MIGRATED.set(p, true);
}

#[cfg(test)]
mod migration_tests {
    use super::*;

    #[test]
    fn sqlite_legacy_queries_remain_available_after_upgrade() {
        let mut p = Project::blank("SQLite");
        setting::sqlite::QUERIES.set_rows(&mut p, &[vec!["GetNotes".into(), "SELECT * FROM Notes".into()], vec!["AddNote".into(), "INSERT INTO Notes VALUES (1)".into()]]);
        migrate_sqlite(&mut p); migrate_sqlite(&mut p);
        let n = |k: setting::Json| k.load::<Vec<SqlQuery>>(&p).len();
        assert_eq!(n(setting::sqlite::READ_QUERIES), 1);
        assert_eq!(n(setting::sqlite::UPDATE_QUERIES), 1);
        assert_eq!(setting::sqlite::QUERIES.rows(&p).len(), 2);
    }
}

//! INTEGRATIONS › SQLite as FlutterFlow Studio 7.2.44 draws it, measured on its captures
//! (evidence/settings-parite-20261121/flutterflow/06-integrations/02-sqlite, 1600×1000): « Enable SQLite », the three
//! tabs (Configuration, Read Queries, Update Queries), the folding « Database » card (Database Name, filtered as it is
//! typed; Database File (.db), an asset of the project, and Upload asset), the query lists and the « New SQLite
//! query » dialog (Query name, the SQL editor with its line numbers and keywords, Variables and Output columns: name,
//! one of the nine types, List, Nullable — List hides Nullable — the filter, the row that folds) and « Discard new
//! query? » when there is something to lose.
//!
//! The settings are the project's: `sqlite.enabled`, `sqlite.name`, `sqlite.database` (the asset's source),
//! `sqlite.read_queries` and `sqlite.update_queries` (JSON, `SqlQuery`). Turning SQLite off keeps them, as the
//! original. The exported app opens the database from its asset under the name given, and has a function per query
//! (`export_files`: lib/backend/sqlite/, sqflite and path in pubspec.yaml, SQLiteManager.initialize() in main.dart).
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

/// The nine types a variable or a column may have (the original's _kAllowedSQLiteParameterTypes, in its order),
/// with their glyph.
pub const TYPES: [(&str, char); 9] = [
    ("Integer", '\u{e0ef}'), ("Double", '\u{e132}'), ("String", '\u{e198}'), ("ImagePath", '\u{e0f6}'),
    ("VideoPath", '\u{e1a5}'), ("AudioPath", '\u{e122}'), ("Boolean", '\u{e18b}'), ("DateTime", '\u{e087}'), ("JSON", '\u{e36a}'),
];

// ------------------------------------------------------------------------------------------------ the rules

/// Database Name and a query's name keep letters, digits and spaces (the original drops the rest as it is typed).
pub fn name_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == ' ' }
/// A variable's or a column's name: letters, digits and « _ » (it is a Dart and SQL identifier).
pub fn ident_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// The Issues panel's « SQLite Configuration » errors.
pub fn issues(p: &Project) -> Vec<(u8, String)> {
    let mut v = vec![];
    if !setting::sqlite::ENABLED.on(p) { return v; }
    let name = setting::sqlite::NAME.str(p).trim();
    if name.is_empty() { v.push((2, "SQLite Configuration: SQLite database name is empty.".to_string())); }
    if name.chars().count() < 4 { v.push((2, "SQLite Configuration: SQLite database name must have 4 or more characters.".to_string())); }
    if setting::sqlite::DATABASE.is_blank(p) {
        v.push((2, "SQLite Configuration: SQLite initialization database file or SQL script must be provided.".to_string()));
    }
    v
}

/// The variables a query's SQL names: `${name}` (the original's) and FullApp's older `[name]`.
pub fn sql_variables(sql: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut rest = sql;
    while let Some(i) = rest.find("${") {
        let after = &rest[i + 2..];
        let Some(end) = after.find('}') else { break };
        let name = after[..end].trim().to_string();
        if !name.is_empty() && !out.contains(&name) { out.push(name); }
        rest = &after[end + 1..];
    }
    out
}

pub const STATEMENTS: [&str; 14] = ["SELECT", "WITH", "INSERT", "UPDATE", "DELETE", "REPLACE", "CREATE", "DROP", "ALTER", "PRAGMA", "VALUES", "EXPLAIN", "BEGIN", "UPSERT"];

/// Why a query can't be added (the original's toast), or None: its name, its SQL, its variables and columns.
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
    // A statement SQLite can't start with, or quotes and brackets left open (the original lets them through to the
    // app, where the query fails).
    if !STATEMENTS.contains(&first.as_str()) || !balanced(&q.sql) { return Some("SQLite query is invalid.".into()); }
    if others.iter().any(|o| o.name.trim() == q.name.trim()) { return Some(format!("A query named \"{}\" already exists.", q.name.trim())); }
    None
}

/// Quotes and brackets that close.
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

/// A field (variable or column): [name, type, list, nullable]; older rows have only the first two.
pub fn row_of(r: &[String]) -> (String, String, bool, bool) {
    let get = |i: usize| r.get(i).cloned().unwrap_or_default();
    let ty = if get(1).is_empty() { "String".to_string() } else { get(1) };
    (get(0), ty, get(2) == "true", get(3) != "false")
}

pub fn queries_key(read: bool) -> setting::Json { if read { setting::sqlite::READ_QUERIES } else { setting::sqlite::UPDATE_QUERIES } }

// ------------------------------------------------------------------------------------------------ the state

#[derive(Clone, Default)]
pub struct View {
    pub tab: usize,
    pub asset_list: bool,
    pub dialog: Option<Dialog>,
}

#[derive(Clone, Default)]
pub struct Dialog {
    pub read: bool,
    /// The query edited (its index), or a new one.
    pub index: Option<usize>,
    pub query: SqlQuery,
    /// What it was when the dialog opened (nothing lost: no confirmation).
    pub before: SqlQuery,
    /// 0: Variables, 1: Output columns.
    pub side: usize,
    pub open_row: Option<usize>,
    pub filter: String,
    pub type_list: Option<usize>,
    pub confirm: bool,
    /// The row just added: its name field takes the focus.
    pub focus_new: bool,
}

pub const VIEW: &str = "sqlite-view";

/// The database files of the project (.db, .sqlite, .sqlite3).
pub fn db_assets(p: &Project) -> Vec<String> {
    p.assets.iter().filter(|a| { let l = a.to_ascii_lowercase(); l.ends_with(".db") || l.ends_with(".sqlite") || l.ends_with(".sqlite3") }).cloned().collect()
}

// ------------------------------------------------------------------------------------------------ the dialog

/// The SQL editor's colours: keywords, the rest, the line numbers.
pub const KEYWORD: Color32 = Color32::from_rgb(0xE0, 0x8E, 0x56);
pub const CODE: Color32 = Color32::from_rgb(0xD6, 0xDA, 0xDF);
pub const KEYWORDS: &[&str] = &["SELECT", "FROM", "WHERE", "AND", "OR", "NOT", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "ON", "AS", "ORDER", "BY", "GROUP", "HAVING", "LIMIT", "OFFSET", "DISTINCT", "NULL", "IS", "IN", "LIKE", "BETWEEN", "CREATE", "TABLE", "DROP", "ALTER", "WITH", "UNION", "ALL", "ASC", "DESC", "CASE", "WHEN", "THEN", "ELSE", "END", "EXISTS", "REPLACE", "COUNT", "PRAGMA"];

/// The rows the filter keeps (all of them when it's empty).
pub fn filtered(d: &Dialog, side: usize) -> Vec<usize> {
    let rows = if side == 0 { &d.query.variables } else { &d.query.columns };
    let q = d.filter.trim().to_lowercase();
    (0..rows.len()).filter(|i| q.is_empty() || rows[*i].first().is_some_and(|n| n.to_lowercase().contains(&q))).collect()
}

/// A new row: unnamed, String, not a list, nullable; open.
pub fn add_row(d: &mut Dialog) {
    let rows = if d.side == 0 { &mut d.query.variables } else { &mut d.query.columns };
    rows.push(vec![String::new(), "String".into(), "false".into(), "true".into()]);
    d.open_row = Some(rows.len() - 1);
    d.focus_new = true;
    d.filter.clear();
    d.type_list = None;
}

// ------------------------------------------------------------------------------------------------ the export

/// Whether the exported app has the database: SQLite on, a name of 4 or more, its file.
pub fn exported(p: &Project) -> bool {
    setting::sqlite::ENABLED.on(p) && issues(p).is_empty()
}

pub fn dart_type(ty: &str) -> &'static str {
    match ty { "Integer" => "int", "Double" => "double", "Boolean" => "bool", "DateTime" => "DateTime", "JSON" => "dynamic", _ => "String" }
}

/// A variable's or a column's Dart type: `List<T>`, `T?` when nullable.
pub fn field_type(r: &[String]) -> String {
    let (_, ty, list, nullable) = row_of(r);
    let base = dart_type(&ty);
    if list { format!("List<{base}>") } else if base == "dynamic" || !nullable { base.to_string() } else { format!("{base}?") }
}

/// The query's SQL with its `${name}` as `?`, and the variables in the order they come.
pub fn bound(sql: &str) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut names = vec![];
    let mut rest = sql;
    while let Some(i) = rest.find("${") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let Some(end) = after.find('}') else { out.push_str(&rest[i..]); rest = ""; break };
        names.push(after[..end].trim().to_string());
        out.push('?');
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    (out, names)
}

/// A query's Dart name: perform + its name in PascalCase.
pub fn function_name(name: &str) -> String { format!("perform{}", crate::export::codegen::pascal(name)) }

/// The value a variable gives the query (a DateTime as milliseconds, a list as JSON, a bool as 0/1).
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

/// The files of lib/backend/sqlite/: the manager that opens the database, the read and update queries.
pub fn export_files(p: &Project) -> Vec<crate::export::codegen::CodeFile> {
    if !exported(p) { return vec![]; }
    let name = setting::sqlite::NAME.str(p).trim().to_string();
    let reads: Vec<SqlQuery> = setting::sqlite::READ_QUERIES.load(p);
    let updates: Vec<SqlQuery> = setting::sqlite::UPDATE_QUERIES.load(p);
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
        let (_, names) = bound(&q.sql);
        names.iter().map(|n| q.variables.iter().find(|r| row_of(r).0 == *n).map(|r| arg(r)).unwrap_or_else(|| "null".into())).collect::<Vec<_>>().join(", ")
    };
    let call_args = |q: &SqlQuery| -> String {
        q.variables.iter().filter(|r| !row_of(r).0.trim().is_empty()).map(|r| { let n = crate::action::ident(&row_of(r).0); format!(", {n}: {n}") }).collect()
    };
    let uses_json = reads.iter().chain(&updates).any(|q| q.variables.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" }))
        || reads.iter().any(|q| q.columns.iter().any(|r| { let (_, ty, list, _) = row_of(r); list || ty == "JSON" }));
    // The manager.
    let mut m = String::from("import 'dart:io';\n\nimport 'package:flutter/foundation.dart';\nimport 'package:flutter/services.dart';\nimport 'package:path/path.dart' as p;\nimport 'package:sqflite/sqflite.dart';\n\n");
    if !reads.is_empty() { m.push_str("import 'queries/read.dart';\n"); }
    if !updates.is_empty() { m.push_str("import 'queries/update.dart';\n"); }
    if !reads.is_empty() { m.push_str("export 'queries/read.dart';\n"); }
    if !updates.is_empty() { m.push_str("export 'queries/update.dart';\n"); }
    m.push_str(&format!("\n/// The app's SQLite database (Settings › SQLite), copied from its asset on first launch.\nclass SQLiteManager {{\n  SQLiteManager._();\n\n  static SQLiteManager? _instance;\n  static SQLiteManager get instance => _instance ??= SQLiteManager._();\n\n  static const String databaseName = {};\n  static Database? _database;\n  Database get database => _database!;\n\n  static Future<void> initialize() async {{\n    if (kIsWeb) return;\n    _database = await initializeDatabaseFromDbFile(databaseName, '$databaseName.db');\n  }}\n", lit(&name)));
    for q in &reads {
        let row = format!("{}Row", crate::export::codegen::pascal(&q.name));
        m.push_str(&format!("\n  Future<List<{row}>> {}({}) => {}(database{});\n", crate::action::ident(&q.name), params(q).trim_start_matches(", "), function_name(&q.name), call_args(q)));
    }
    for q in &updates {
        m.push_str(&format!("\n  Future<void> {}({}) => {}(database{});\n", crate::action::ident(&q.name), params(q).trim_start_matches(", "), function_name(&q.name), call_args(q)));
    }
    m.push_str("}\n\n/// Opens the database `dbFileName` of the device, made from assets/database.db the first time.\nFuture<Database> initializeDatabaseFromDbFile(String dbName, String dbFileName) async {\n  final path = p.join(await getDatabasesPath(), dbFileName);\n  if (!await databaseExists(path)) {\n    await Directory(p.dirname(path)).create(recursive: true);\n    final data = await rootBundle.load('assets/database.db');\n    final bytes = data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);\n    await File(path).writeAsBytes(bytes, flush: true);\n  }\n  return openDatabase(path);\n}\n");
    let mut files = vec![crate::export::codegen::CodeFile { path: "lib/backend/sqlite/sqlite_manager.dart".into(), text: m }];
    if !reads.is_empty() {
        let mut r = String::new();
        if uses_json { r.push_str("import 'dart:convert';\n\n"); }
        r.push_str("import 'package:sqflite/sqflite.dart';\n\n/// A row a read query returns.\nclass SqliteRow {\n  SqliteRow(this.data);\n\n  final Map<String, dynamic> data;\n\n  T? getField<T>(String name) {\n    final value = data[name];\n    if (value == null) return null;\n    if (T == DateTime && value is int) return DateTime.fromMillisecondsSinceEpoch(value) as T;\n    if (T == DateTime && value is String) return DateTime.tryParse(value) as T?;\n    if (T == bool && value is int) return (value != 0) as T;\n    if (T == double && value is int) return value.toDouble() as T;\n    return value is T ? value : null;\n  }\n}\n");
        for q in &reads {
            let row = format!("{}Row", crate::export::codegen::pascal(&q.name));
            let (sql, _) = bound(&q.sql);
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
            let (sql, _) = bound(&q.sql);
            u.push_str(&format!("\n/// {}\nFuture<void> {}(Database database{}) async {{\n  await database.rawQuery({}, [{}]);\n}}\n", q.name, function_name(&q.name), params(q), lit(&sql), args(q)));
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
    fn issues_follow_the_original() {
        let mut p = crate::core::model::project_from_template("Blank", "mytesta");
        assert!(issues(&p).is_empty());
        setting::sqlite::ENABLED.set(&mut p, true);
        assert_eq!(issues(&p).len(), 3);
        setting::sqlite::NAME.set(&mut p, "ab");
        assert_eq!(issues(&p).len(), 2);
        setting::sqlite::NAME.set(&mut p, "abcd");
        assert_eq!(issues(&p).len(), 1);
        setting::sqlite::DATABASE.set(&mut p, crate::repo::root().join("golden/sqlite/online_actions.db").display().to_string());
        assert!(issues(&p).is_empty());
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
        let r = get("lib/backend/sqlite/queries/read.dart");
        assert!(r.contains("Future<List<GetItemsRow>> performGetItems(Database database, {required double minPrice})"));
        assert!(r.contains("'SELECT id, name FROM items WHERE price > ?', [minPrice]"));
        assert!(r.contains("int get id => getField<int>('id')!;"));
        assert!(r.contains("String? get name => getField<String>('name');"));
        let u = get("lib/backend/sqlite/queries/update.dart");
        assert!(u.contains("Future<void> performRename(Database database, {String? name, required int id})"));
        setting::sqlite::ENABLED.set(&mut p, false);
        assert!(export_files(&p).is_empty());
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

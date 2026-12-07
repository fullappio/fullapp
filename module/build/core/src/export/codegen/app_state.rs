use super::*;

pub fn state_decode(n: &Names, ty: VarType, value: &str) -> String {
    match ty {
        VarType::Integer => format!("({value} as num).toInt()"),
        VarType::Double => format!("({value} as num).toDouble()"),
        VarType::Boolean => format!("{value} as bool"),
        VarType::Color => format!("Color(({value} as num).toInt())"),
        VarType::DateTime => format!("DateTime.parse({value} as String)"),
        VarType::DataType => value.into(),
        VarType::LatLng => format!("{}({value}) ?? const LatLng(0.0, 0.0)", n.lat_lng_of),
        _ => format!("{value} as String"),
    }
}

pub fn state_encode(ty: VarType, value: &str) -> String {
    match ty {
        VarType::Color => format!("{value}.toARGB32()"),
        VarType::DateTime => format!("{value}.toIso8601String()"),
        VarType::DataType => format!("({value} == null || {value} is Map ? {value} : {value}.toMap())"),
        VarType::LatLng => format!("'${{{value}.latitude}},${{{value}.longitude}}'"),
        _ => value.into(),
    }
}

pub fn app_state_file(project: &Project) -> CodeFile {
    let names = &Names::STANDARD;
    let secure = crate::core::project_setting::state::SECURE_PERSISTED.on(project);
    let mut t = String::from("import 'dart:convert';\nimport 'package:flutter/material.dart';\nimport 'package:shared_preferences/shared_preferences.dart';\n");
    if secure {
        t.push_str("import 'package:flutter_secure_storage/flutter_secure_storage.dart';\n");
    }
    if project.app_state.iter().chain(project.constants.iter()).any(|v| v.ty == VarType::LatLng) {
        t.push_str(&format!("import '{}';\n", names.support("lat_lng.dart")));
    }
    t.push_str(&format!("\n/// The app's state, shared by every page.\n///\n/// main.dart provides it to the app (`MultiProvider`). In a widget's build, read a value with\n/// `context.select<{s}, T>((s) => s.value)`: the widget is rebuilt when that value changes. A list, a map or JSON\n/// is read in a record, `context.select<{s}, (List<T>,)>((s) => (s.value,)).$1`, so that it is compared as the same\n/// object and not item by item: give it a new one to change it. Write a value with\n/// `context.read<{s}>().value = …` (each setter notifies the widgets that read it). Without a `BuildContext`\n/// (a timer, a background task, custom code), use `{s}.instance`.\nclass {s} extends ChangeNotifier {{\n  {s}._();\n\n  /// The app's one state: what main.dart provides.\n  static final {s} instance = {s}._();\n\n  late SharedPreferences prefs;\n", s = names.app_state));
    if secure {
        t.push_str("  final _secureStorage = const FlutterSecureStorage();\n  Future<void> _persistQueue = Future<void>.value();\n\n  void _persistSecure(String key, String value) {\n    _persistQueue = _persistQueue.then((_) => _secureStorage.write(key: key, value: value)).catchError((Object error, StackTrace stack) {\n      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));\n    });\n  }\n");
    }
    t.push_str("\n  Future initializePersistedState() async {\n    prefs = await SharedPreferences.getInstance();\n");
    if project.app_state.iter().any(|v| v.persisted) {
        t.push_str("    // A value saved by an earlier version of the app is read under its older key (`ff_<name>`) when the new\n    // one is absent: the app keeps what it saved on the device.\n");
    }
    for v in project.app_state.iter().filter(|v| v.persisted) {
        let name = camel(&v.name);
        let structured = v.is_list || matches!(v.ty, VarType::Color | VarType::DateTime | VarType::DataType);
        let read_key = |key: String| if secure { format!("await _secureStorage.read(key: '{key}')") } else { format!("prefs.get('{key}')") };
        let read = format!("{} ?? {}", read_key(format!("{}{name}", names.persist_prefix)), read_key(format!("{}{name}", Names::FLUTTERFLOW.persist_prefix)));
        let decoded = if v.is_list {
            format!("(value as List).map((item) => {}).toList()", state_decode(names, v.ty, "item"))
        } else { state_decode(names, v.ty, "value") };
        t.push_str(&format!("    try {{\n      final stored = {read};\n      if (stored != null) {{\n"));
        if secure {
            t.push_str("        final dynamic value = jsonDecode(stored);\n");
        } else if structured {
            t.push_str("        final dynamic value = jsonDecode(stored as String);\n");
        } else { t.push_str("        final dynamic value = stored;\n"); }
        t.push_str(&format!("        _{name} = {decoded};\n      }}\n    }} catch (error, stack) {{\n      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));\n    }}\n"));
    }
    t.push_str("  }\n\n  void update(VoidCallback callback) {\n    callback();\n    notifyListeners();\n  }\n");
    for v in &project.app_state {
        let n = camel(&v.name);
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        let init = if v.is_list {
            let values = serde_json::from_str::<Vec<serde_json::Value>>(&v.default).unwrap_or_default();
            let items = values.iter().map(|item| {
                let text = item.as_str().map(str::to_string).unwrap_or_else(|| item.to_string());
                state_literal(v.ty, &text)
            }).collect::<Vec<_>>();
            format!("[{}]", items.join(", "))
        } else { state_literal(v.ty, &v.default) };
        t.push_str(&format!("\n  {ty} _{n} = {init};\n  {ty} get {n} => _{n};\n  set {n}({ty} value) {{\n    _{n} = value;\n"));
        if v.persisted {
            let encoded = if v.is_list {
                format!("value.map((item) => {}).toList()", state_encode(v.ty, "item"))
            } else { state_encode(v.ty, "value") };
            if secure {
                t.push_str(&format!("    _persistSecure('{}{n}', jsonEncode({encoded}));\n", names.persist_prefix));
            } else {
                let setter = match v.ty {
                    VarType::Integer => "setInt",
                    VarType::Double => "setDouble",
                    VarType::Boolean => "setBool",
                    _ => "setString",
                };
                let (setter, encoded) = if v.is_list || matches!(v.ty, VarType::Color | VarType::DateTime | VarType::DataType) {
                    ("setString", format!("jsonEncode({encoded})"))
                } else { (setter, encoded) };
                t.push_str(&format!("    prefs.{setter}('{}{n}', {encoded});\n", names.persist_prefix));
            }
        }
        t.push_str("    notifyListeners();\n");
        t.push_str("  }\n");
    }
    for v in &project.constants {
        let n = camel(&v.name);
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        let init = if v.is_list {
            let values = serde_json::from_str::<Vec<serde_json::Value>>(&v.default).unwrap_or_default();
            let items = values.iter().map(|item| {
                let text = item.as_str().map(str::to_string).unwrap_or_else(|| item.to_string());
                state_literal(v.ty, &text)
            }).collect::<Vec<_>>();
            format!("List<{}>.unmodifiable([{}])", v.ty.dart(), items.join(", "))
        } else { state_literal(v.ty, &v.default) };
        t.push_str(&format!("\n  {ty} get {n} => {init};\n"));
    }
    t.push_str("}\n");
    CodeFile { path: "lib/app_state.dart".into(), text: t }
}

pub fn struct_file(names: &Names, dt: &DataType) -> CodeFile {
    let class = format!("{}Struct", pascal(&dt.name));
    let self_snake = snake(&dt.name);
    let mut t = String::from("import 'package:flutter/material.dart';\n");
    if dt.fields.iter().any(|f| f.ty == VarType::LatLng) { t.push_str(&format!("import '{}';\n", names.support_import("lat_lng.dart"))); }
    let enum_of = |f: &Variable| (f.ty == VarType::Enum && !f.data_type.trim().is_empty()).then(|| pascal(&f.data_type));
    let struct_of = |f: &Variable| (f.ty == VarType::DataType && !f.data_type.trim().is_empty()).then(|| format!("{}Struct", pascal(&f.data_type)));
    if dt.fields.iter().any(|f| enum_of(f).is_some()) { t.push_str("import '/backend/schema/enums/enums.dart';\n"); }
    let mut imported_structs = std::collections::BTreeSet::new();
    for f in &dt.fields {
        if f.ty == VarType::DataType && !f.data_type.trim().is_empty() {
            let s = snake(&f.data_type);
            if s != self_snake && imported_structs.insert(s.clone()) {
                t.push_str(&format!("import '/backend/schema/structs/{s}_struct.dart';\n"));
            }
        }
    }
    t.push('\n');
    t.push_str(&format!("class {class} {{\n"));
    let ty_of = |f: &Variable| { let item = enum_of(f).or_else(|| struct_of(f)).unwrap_or_else(|| f.ty.dart().to_string()); if f.is_list { format!("List<{item}>") } else { item } };
    let default_of = |f: &Variable| -> Option<String> {
        if f.is_list { return Some("const []".into()); }
        if let Some(s) = struct_of(f) { return Some(format!("{s}()")); }
        if let Some(e) = enum_of(f).filter(|_| !f.default.trim().is_empty() && f.default.chars().all(|c| c.is_alphanumeric() || c == '_')) {
            return Some(format!("{e}.{}", f.default.trim()));
        }
        match f.ty { VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath => Some("''".into()), VarType::Integer => Some("0".into()), VarType::Double => Some("0.0".into()), VarType::Boolean => Some("false".into()), _ => None }
    };
    let field_of = |f: &Variable| if default_of(f).is_some() { format!("_{}", camel(&f.name)) } else { camel(&f.name) };
    if dt.fields.is_empty() {
        t.push_str(&format!("  {class}();\n\n"));
    } else {
        let params: Vec<String> = dt.fields.iter().map(|f| if default_of(f).is_some() { format!("{}? {}", ty_of(f), camel(&f.name)) } else { format!("this.{}", camel(&f.name)) }).collect();
        let inits: Vec<String> = dt.fields.iter().filter(|f| default_of(f).is_some()).map(|f| format!("{} = {}", field_of(f), camel(&f.name))).collect();
        let inits = if inits.is_empty() { String::new() } else { format!(" : {}", inits.join(",\n        ")) };
        t.push_str(&format!("  {class}({{\n    {},\n  }}){inits};\n\n", params.join(",\n    ")));
    }
    for f in &dt.fields {
        let ty = ty_of(f);
        let n = camel(&f.name);
        let mut chars = n.chars();
        let has = format!("has{}{}", chars.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(), chars.as_str());
        let field = field_of(f);
        t.push_str(&format!("  {ty}? {field};\n"));
        if let Some(d) = default_of(f) {
            t.push_str(&format!("  {ty} get {n} => {field} ?? {d};\n  set {n}({ty}? val) => {field} = val;\n"));
        }
        if dt.fields.iter().any(|o| camel(&o.name) == has) { t.push('\n'); } else { t.push_str(&format!("  bool {has}() => {field} != null;\n\n")); }
    }
    t.push_str(&format!("\n  static {class} fromMap(Map<String, dynamic> data) => {class}(\n"));
    for f in &dt.fields {
        if f.ty == VarType::LatLng && !f.is_list {
            t.push_str(&format!("        {n}: {lat_lng_of}(data[{key}]),\n", n = camel(&f.name), lat_lng_of = names.lat_lng_of, key=crate::localization::dart_string(&f.name)));
            continue;
        }
        if let Some(e) = enum_of(f) {
            let one = format!("(v is {e} ? v : deserializeEnum<{e}>(v?.toString()))");
            let read = if f.is_list { format!("(data[{key}] as List?)?.map((v) => {one}).whereType<{e}>().toList()", key = crate::localization::dart_string(&f.name)) }
                else { format!("((v) => {one})(data[{key}])", key = crate::localization::dart_string(&f.name)) };
            t.push_str(&format!("        {n}: {read},\n", n = camel(&f.name)));
            continue;
        }
        if let Some(s) = struct_of(f) {
            let one = format!("(v is {s} ? v : (v is Map ? {s}.fromMap(Map<String, dynamic>.from(v)) : null))");
            let read = if f.is_list { format!("(data[{key}] as List?)?.map((v) => {one}).whereType<{s}>().toList()", key = crate::localization::dart_string(&f.name)) }
                else { format!("((v) => {one})(data[{key}])", key = crate::localization::dart_string(&f.name)) };
            t.push_str(&format!("        {n}: {read},\n", n = camel(&f.name)));
            continue;
        }
        t.push_str(&format!("        {n}: data[{key}],\n", n = camel(&f.name),key=crate::localization::dart_string(&f.name)));
    }
    t.push_str("      );\n\n  Map<String, dynamic> toMap() => {\n");
    for f in &dt.fields {
        if f.ty == VarType::LatLng && !f.is_list {
            t.push_str(&format!("        {key}: {n} == null ? null : '${{{n}!.latitude}},${{{n}!.longitude}}',\n", n = field_of(f),key=crate::localization::dart_string(&f.name)));
            continue;
        }
        if enum_of(f).is_some() {
            let write = if f.is_list { format!("{}?.map((e) => e.serialize()).toList()", field_of(f)) } else { format!("{}?.serialize()", field_of(f)) };
            t.push_str(&format!("        {key}: {write},\n", key = crate::localization::dart_string(&f.name)));
            continue;
        }
        if struct_of(f).is_some() {
            let write = if f.is_list { format!("{}?.map((e) => e.toMap()).toList()", field_of(f)) } else { format!("{}?.toMap()", field_of(f)) };
            t.push_str(&format!("        {key}: {write},\n", key = crate::localization::dart_string(&f.name)));
            continue;
        }
        t.push_str(&format!("        {key}: {n},\n", n = field_of(f),key=crate::localization::dart_string(&f.name)));
    }
    t.push_str(&format!("      }};\n\n  static {class} fromSerializableMap(Map<String, dynamic> data) => fromMap(data);\n\n  Map<String, dynamic> toSerializableMap() => toMap();\n"));
    t.push_str("\n  dynamic operator [](String key) => toMap()[key];\n}\n");
    CodeFile { path: format!("lib/backend/schema/structs/{}_struct.dart", snake(&dt.name)), text: t }
}

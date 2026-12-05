use crate::{export::codegen::{camel, pascal, state_literal, CodeFile}, editor::property::inspector::*, core::model::*};

pub fn nodes(project: &Project) -> Vec<&Node> {
    fn collect<'a>(node: &'a Node, result: &mut Vec<&'a Node>) { result.push(node); for child in &node.children { collect(child, result); } }
    let mut result = vec![];
    for root in project.roots() { collect(root, &mut result); }
    result
}
/// SQLite widget queries and actions run on the app's one database (`SQLiteManager`), only when SQLite is switched on.
pub fn uses_sqlite(project: &Project) -> bool {
    crate::setting::integration::sqlite::exported(project) && (uses_query(project, QueryKind::Sqlite) || crate::action::export::uses_sqlite(project))
}

pub fn uses_query(project: &Project, kind: QueryKind) -> bool { nodes(project).iter().any(|n| n.inspector.backend.as_ref().is_some_and(|q| q.kind == kind)) }
pub fn uses_firestore(project: &Project) -> bool {
    uses_query(project, QueryKind::Collection) || uses_query(project, QueryKind::Document) || crate::widget::google_map::uses_firestore(project)
}
pub fn uses_animations(project: &Project) -> bool { nodes(project).iter().any(|n| !n.animations.is_empty()) }

pub fn query_values(query: &BackendQuery, project: &Project) -> String {
    let mut arguments=query.arguments.clone();
    if query.kind==QueryKind::Api {if let Some(call)=project.api_calls.iter().find(|c|c.name==query.source){
        for variable in &call.variables{arguments.entry(variable.name.clone()).or_insert_with(||crate::core::bindings::Input::literal(variable.ty,&variable.default));}
    }}
    let mut values = arguments.iter().map(|(key, value)| (format!("arg.{key}"), input_dart(value, project))).collect::<Vec<_>>();
    values.extend(query.filters.iter().enumerate().map(|(i, f)| (format!("filter.{i}"), input_dart(&f.value, project))));
    values.extend([("reference".into(), input_dart(&query.reference, project)), ("search".into(), input_dart(&query.search, project)),
        ("unique".into(), input_dart(&query.cache.unique_key, project)), ("override".into(), input_dart(&query.cache.override_cache, project))]);
    format!("<String, dynamic>{{{}}}", values.iter().map(|(k,v)| format!("{}: {v}", state_literal(VarType::String,k))).collect::<Vec<_>>().join(", "))
}

pub fn query_widget(widget: &QueryWidget, project: &Project, loading: bool) -> String {
    let child = if widget.kind == "Image" && !widget.image.is_empty() {
        let path = if widget.image_type == "Asset" { crate::render::media::export_path(&widget.image) } else { widget.image.clone() };
        format!("Image.{}({}, width: {}, fit: BoxFit.contain)", if widget.image_type == "Asset" { "asset" } else { "network" }, state_literal(VarType::String, &path), widget.width)
    } else if widget.kind == "Component" {
        project.component(widget.component).map(|c| format!("{}({})", crate::export::codegen::Names::STANDARD.component_class(&c.name), crate::widget::component_ref::default_args(c))).unwrap_or_else(|| "const SizedBox.shrink()".into())
    } else if loading { "const Center(child: CircularProgressIndicator())".into() } else { "const SizedBox.shrink()".into() };
    let child = format!("Padding(padding: EdgeInsets.all({}), child: {child})", widget.padding);
    if widget.center { format!("Center(child: {child})") } else { child }
}

pub fn animation_groups(node: &Node, project: &Project) -> String {
    let options = serde_json::to_string(&node.inspector.animation_options).unwrap();
    let effects = node.animations.iter().map(|animation| {
        let value = |key: &str, default: f64| animation.settings.values.get(key).map(|v| input_dart(v, project)).unwrap_or_else(|| format!("{default:?}"));
        let mut values = animation_fields_for(animation).iter().map(|(key, _, default, _, _)| format!("'{}': {}", key, value(key, *default))).collect::<Vec<_>>();
        if matches!(animation.effect, Effect::Tint | Effect::Shimmer) { values.push(format!("'color': {}", animation.settings.values.get("color").map(|v|input_dart(v,project)).unwrap_or_else(|| if animation.effect == Effect::Tint && animation.settings.original_units { "Colors.black".into() } else { "Colors.white".into() }))); }
        format!("<String, dynamic>{{'effect': '{}', 'trigger': {}, 'curve': {}, 'duration': {}, 'delay': {}, 'originalUnits': {}, {}}}",
            animation.effect.label(), usize::from(animation.trigger == AnimTrigger::OnActionTrigger), state_literal(VarType::String, &animation.settings.curve),
            value("duration",animation.duration_ms as f64), value("delay",animation.delay_ms as f64), animation.settings.original_units, values.join(", "))
    }).collect::<Vec<_>>().join(", ");
    format!("effects: [{effects}], options: (jsonDecode({}) as List),", state_literal(VarType::String,&options))
}

pub fn files(project: &Project) -> Vec<CodeFile> {
    let names = &crate::export::codegen::Names::STANDARD;
    let mut text = names.apply(include_str!("inspector_runtime.dart"));
    let queries = nodes(project).into_iter().filter(|n| n.inspector.backend.is_some()).collect::<Vec<_>>();
    let config: std::collections::BTreeMap<String, &BackendQuery> = queries.iter().map(|n| (n.id.to_string(), n.inspector.backend.as_ref().unwrap())).collect();
    text.push_str(&format!("\nfinal Map<String, dynamic> {backend_configurations} = (jsonDecode({}) as Map).cast<String, dynamic>();\n", state_literal(VarType::String,&serde_json::to_string(&config).unwrap()), backend_configurations = names.backend_configurations));
    let firestore = (uses_query(project, QueryKind::Collection) || uses_query(project, QueryKind::Document)) && crate::setting::project_setup::firebase::export::ready(project);
    let supabase = uses_query(project, QueryKind::Supabase) && crate::setting::integration::supabase::page::ready(project);
    let appwrite = uses_query(project, QueryKind::Appwrite) && crate::setting::integration::appwrite::active(project);
    let algolia = uses_query(project, QueryKind::Algolia);
    let sqlite = uses_sqlite(project);
    if firestore { text.insert_str(0,"import 'dart:collection';\nimport 'package:cloud_firestore/cloud_firestore.dart';\n"); text.push_str(&names.apply(FIRESTORE)); }
    if supabase { text.insert_str(0,"import 'package:supabase_flutter/supabase_flutter.dart';\n"); text.push_str(&names.apply(SUPABASE)); }
    if appwrite { text.insert_str(0,"import '/backend/appwrite/appwrite.dart';\n"); text.push_str(&names.apply(APPWRITE)); }
    if algolia { text.insert_str(0,"import 'package:http/http.dart' as http;\n"); text.push_str(&names.apply(ALGOLIA)); }
    if sqlite { text.insert_str(0,"import 'sqlite_stub.dart' if (dart.library.io) 'sqlite_native.dart';\n"); }
    if uses_query(project,QueryKind::Api) && !project.api_calls.is_empty() { text.insert_str(0,"import '/backend/api_requests/api_calls.dart';\n"); }
    if uses_animations(project) {
        text.insert_str(0,"import 'package:flutter_animate/flutter_animate.dart';\n");
        text.push_str(&format!("\nconst double {radians_per_degree} = {RADIANS_PER_DEGREE};\n", radians_per_degree = names.radians_per_degree));
        text.push_str(&names.apply(include_str!("inspector_animations.dart")));
    }
    let reads_settings = queries.iter().any(|n| n.inspector.backend.as_ref().is_some_and(|q| matches!(q.kind, QueryKind::Supabase | QueryKind::Appwrite | QueryKind::Algolia) || (firestore && matches!(q.kind, QueryKind::Collection | QueryKind::Document))));
    text.push_str(&format!("\nStream<dynamic> {backend_stream}(String id, Map<String, dynamic> values, int pageLimit) {{\n{}  switch (id) {{\n", if reads_settings { names.apply("  final q = «backend_configurations»[id] as Map<String, dynamic>;\n") } else { String::new() }, backend_stream = names.backend_stream));
    let names_of = names;
    for node in &queries {
        let query = node.inspector.backend.as_ref().unwrap();
        text.push_str(&format!("    case '{}':\n",node.id));
        let expression = match query.kind {
            QueryKind::Collection | QueryKind::Document if firestore => names.apply("«firestore_query»(q, values, pageLimit)"),
            QueryKind::Collection | QueryKind::Document => "Stream.error(StateError('Turn on and connect Firebase in Settings › Backend › Firebase.'))".into(),
            QueryKind::Supabase if supabase => names.apply("«supabase_query»(q, values, pageLimit)"),
            QueryKind::Supabase => "Stream.error(StateError('Connect Supabase in Project Settings > Backend > Supabase.'))".into(),
            QueryKind::Appwrite if appwrite => names.apply("«appwrite_query»(q, values, pageLimit)"),
            QueryKind::Appwrite => "Stream.error(StateError('Enable and connect Appwrite in Settings.'))".into(),
            QueryKind::Algolia => format!("Stream.fromFuture({algolia_query}(q, values, {}, {}))",state_literal(VarType::String,&crate::core::project_setting::algolia::APP_ID.get(project)),state_literal(VarType::String,&crate::core::project_setting::algolia::SEARCH_KEY.get(project)), algolia_query = names.algolia_query),
            QueryKind::Sqlite => {
                let sql: Vec<crate::setting::integration::sqlite::SqlQuery> = crate::core::project_setting::sqlite::READ_QUERIES.load(project);
                if !sqlite { "Stream.error(StateError('Turn on SQLite in Settings › Backend.'))".into() }
                else if let Some(sql) = sql.iter().find(|s| s.name == query.source) {
                    let (statement, names) = crate::setting::integration::sqlite::bound_query(sql);
                    let values: Vec<String> = names.iter().map(|name| format!("values[{}]", state_literal(VarType::String, &format!("arg.{name}")))).collect();
                    format!("Stream.fromFuture({sqlite_read}({}, [{}]))",state_literal(VarType::String,&statement),values.join(", "), sqlite_read = names_of.sqlite_read)
                } else { "Stream.error(StateError('Select an existing SQLite read query.'))".into() }
            }
            QueryKind::Api => {
                if let Some(call) = project.api_calls.iter().find(|c| c.name == query.source) {
                    let args = call.variables.iter().map(|v| format!("{}: values[{}]",camel(&v.name),state_literal(VarType::String,&format!("arg.{}",v.name)))).collect::<Vec<_>>().join(", ");
                    format!("Stream.fromFuture({}Call.call({args}).then((response) {{ if (!response.succeeded) throw StateError('API returned HTTP ${{response.statusCode}}'); return response.jsonBody; }}))",pascal(&call.name))
                } else { "Stream.error(StateError('Select an existing API call.'))".into() }
            }
        };
        text.push_str(&format!("      return {expression};\n"));
    }
    text.push_str("    default: return Stream.error(StateError('Unknown backend query: $id'));\n  }\n}\n");
    let mut files = vec![CodeFile { path:names.apply("lib/«support_dir»/inspector_runtime.dart"),text }];
    if sqlite {
        files.push(CodeFile { path:names.apply("lib/«support_dir»/sqlite_stub.dart"),text:names.apply("Future<List<Map<String, Object?>>> «sqlite_read»(String sql, List<Object?> args) => Future.error(UnsupportedError('SQLite runs on Android, iOS, macOS, Windows and Linux, not on the web.'));\n") });
        files.push(CodeFile { path:names.apply("lib/«support_dir»/sqlite_native.dart"),text:names.apply(SQLITE) });
    }
    files
}

const FIRESTORE: &str = r#"
/// A document of a query: its fields (`doc['name']`, its `'reference'` too) and its reference as the record classes
/// have it (`doc.reference`): the imported templates read a document both ways.
class FirestoreDocumentData extends MapView<String, dynamic> {
  FirestoreDocumentData(this.reference, Map<String, dynamic> data) : super(<String, dynamic>{...data, 'reference': reference});
  final DocumentReference reference;
}

Stream<dynamic> «firestore_query»(Map<String, dynamic> q, Map<String, dynamic> values, int pageLimit) {
  if (q['kind'] == 'Document') {
    final reference = values['reference'];
    final doc = reference is DocumentReference ? reference : reference is FirestoreDocumentData ? reference.reference : FirebaseFirestore.instance.doc(reference.toString().contains('/') ? reference.toString() : '${q['source']}/$reference');
    final stream = q['single_time'] == true ? Stream.fromFuture(doc.get()) : doc.snapshots();
    return stream.map((snap) => snap.exists ? FirestoreDocumentData(snap.reference, (snap.data() as Map).cast<String, dynamic>()) : null);
  }
  Query<Map<String, dynamic>> query = FirebaseFirestore.instance.collection(q['source'] as String);
  final conditions = <Filter>[];
  final filters = q['filters'] as List;
  for (var i = 0; i < filters.length; i++) {
    final f = filters[i] as Map; dynamic value = values['filter.$i'];
    if (value == null && q['filter_null'] != true) continue;
    if (value == '' && q['ignore_empty'] == true) continue;
    if (['In', 'Not In', 'Array Contains Any'].contains(f['relation']) && value is String) value = jsonDecode(value);
    final field = f['field'] as String;
    conditions.add(switch(f['relation']) {
      'Not Equal To' => Filter(field, isNotEqualTo: value),
      'Less Than' => Filter(field, isLessThan: value),
      'Less Than Or Equal To' => Filter(field, isLessThanOrEqualTo: value),
      'Greater Than' => Filter(field, isGreaterThan: value),
      'Greater Than Or Equal To' => Filter(field, isGreaterThanOrEqualTo: value),
      'In' => Filter(field, whereIn: value as Iterable),
      'Not In' => Filter(field, whereNotIn: value as Iterable),
      'Array Contains' => Filter(field, arrayContains: value),
      'Array Contains Any' => Filter(field, arrayContainsAny: value as Iterable),
      _ => value == null ? Filter(field, isNull: true) : Filter(field, isEqualTo: value),
    });
  }
  if (conditions.isNotEmpty) query = query.where(conditions.reduce((a, b) => q['filter_any'] == true ? Filter.or(a,b) : Filter.and(a,b)));
  for (final order in q['orders'] as List) { query = query.orderBy(order['field'] as String, descending: order['descending'] == true); }
  final limit = q['single'] == true ? 1 : «query_limit»(q, pageLimit);
  if (limit > 0) query = query.limit(limit);
  if (q['infinite_scroll'] == true) {
    return «listen_to_loaded_documents»(query, q['listen_for_changes'] == true);
  }
  final stream = q['single_time'] == true ? Stream.fromFuture(query.get()) : query.snapshots();
  return stream.map((snapshot) {
    final docs = snapshot.docs.map((doc) => FirestoreDocumentData(doc.reference, doc.data())).toList();
    return q['single'] == true ? (docs.isEmpty ? null : docs.first) : docs;
  });
}

// paginationPropertiesWidget 0x1f73e84: listen to loaded documents only.
// Insertions, deletions and sort-field changes must not change list membership.
Stream<dynamic> «listen_to_loaded_documents»(Query<Map<String,dynamic>> query, bool listen) {
  final subscriptions = <StreamSubscription>[];
  var cancelled = false;
  late final StreamController<dynamic> controller;
  controller = StreamController<dynamic>(onListen: () async {
    try {
      final initial = await query.get();
      if (cancelled) return;
      final rows = initial.docs.map((doc) => FirestoreDocumentData(doc.reference, doc.data())).toList();
      controller.add(List<Map<String,dynamic>>.of(rows));
      if (!listen || initial.docs.isEmpty) { await controller.close(); return; }
      for (var index = 0; index < initial.docs.length; index++) {
        final slot = index;
        subscriptions.add(initial.docs[index].reference.snapshots().listen((snapshot) {
          if (cancelled || !snapshot.exists) return;
          rows[slot] = FirestoreDocumentData(snapshot.reference, snapshot.data()!);
          controller.add(List<Map<String,dynamic>>.of(rows));
        }, onError: (Object error, StackTrace stack) { if (!cancelled) controller.addError(error, stack); }));
      }
    } catch (error, stack) {
      if (!cancelled) { controller.addError(error, stack); await controller.close(); }
    }
  }, onCancel: () async {
    cancelled = true;
    final pending = subscriptions.map((subscription) => subscription.cancel()).toList();
    subscriptions.clear();
    await Future.wait(pending);
  });
  return controller.stream;
}
"#;

const SUPABASE: &str = r#"
Stream<dynamic> «supabase_query»(Map<String, dynamic> q, Map<String, dynamic> values, int pageLimit) {
  final live = q['listen_for_changes'] == true;
  dynamic query = live ? Supabase.instance.client.from(q['source'] as String).stream(primaryKey: [(q['primary_key'] ?? 'id') as String]) : Supabase.instance.client.from(q['source'] as String).select();
  final filters = q['filters'] as List;
  for (var i = 0; i < filters.length; i++) {
    final f = filters[i] as Map; dynamic value = values['filter.$i']; final field = f['field'] as String;
    if (['In','Not In','Contains'].contains(f['relation']) && value is String) value = jsonDecode(value);
    query = switch(f['relation']) {
      'Not Equal To' => query.neq(field, value), 'Less Than' => query.lt(field,value),
      'Less Than Or Equal To' => query.lte(field,value), 'Greater Than' => query.gt(field,value),
      'Greater Than Or Equal To' => query.gte(field,value), 'In' => query.inFilter(field,value as List),
      'Not In' => query.not(field,'in','(${(value as List).join(',')})'), 'Is' => query.isFilter(field,value),
      'Like' => query.like(field,value.toString()), 'ILike' => query.ilike(field,value.toString()),
      'Contains' => query.contains(field,value),
      'Search (Full-Text)' => query.textSearch(field,value.toString(), config: (f['language'] as String).isEmpty ? null : f['language'], type: switch(f['search_type']) { 'All Words' => TextSearchType.plain, 'Phrase' => TextSearchType.phrase, 'Raw tsquery' => null, _ => TextSearchType.websearch }),
      _ => query.eq(field,value),
    };
  }
  for (final order in q['orders'] as List) { query = query.order(order['field'] as String, ascending: order['descending'] != true); }
  final limit = q['single'] == true ? 1 : «query_limit»(q,pageLimit); if (limit > 0) query = query.limit(limit);
  dynamic result(dynamic rows) => q['single'] == true ? ((rows as List).isEmpty ? null : rows.first) : rows;
  return live ? (query as Stream).map(result) : Stream.fromFuture((query as Future).then(result));
}
"#;

const APPWRITE: &str = r#"
Stream<dynamic> «appwrite_query»(Map<String, dynamic> q, Map<String, dynamic> values, int pageLimit) {
  final queries = <String>[];
  final filters = q['filters'] as List;
  for (var i = 0; i < filters.length; i++) {
    final f = filters[i] as Map;
    final field = f['field'] as String;
    final relation = f['relation'];
    if (relation == 'Is Null') {
      queries.add(Query.isNull(field));
      continue;
    }
    if (relation == 'Is Not Null') {
      queries.add(Query.isNotNull(field));
      continue;
    }
    dynamic value = values['filter.$i'];
    if (['In', 'Not In', 'Contains', 'Not Contains'].contains(relation) && value is String) {
      final trimmed = value.trim();
      if (trimmed.startsWith('[') && trimmed.endsWith(']')) value = jsonDecode(trimmed);
    }
    if ((q['ignore_empty'] == true || f['ignore_empty'] == true) && (value == null || value == '' || (value is List && value.isEmpty))) {
      continue;
    }
    final val = AppwriteFilters.value(value);
    queries.add(switch (relation) {
      'Not Equal To' => Query.notEqual(field, val),
      'Less Than' => Query.lessThan(field, val),
      'Less Than Or Equal To' => Query.lessThanEqual(field, val),
      'Greater Than' => Query.greaterThan(field, val),
      'Greater Than Or Equal To' => Query.greaterThanEqual(field, val),
      'In' => Query.containsAny(field, val is List ? val : [val]),
      'Not In' => Query.notContains(field, val),
      'Contains' => Query.contains(field, val),
      'Not Contains' => Query.notContains(field, val),
      'Starts With' => Query.startsWith(field, '${val ?? ''}'),
      'Ends With' => Query.endsWith(field, '${val ?? ''}'),
      'Search (Full-Text)' => Query.search(field, '${val ?? ''}'),
      _ => val == null ? Query.isNull(field) : Query.equal(field, val),
    });
  }
  for (final order in q['orders'] as List) {
    queries.add(order['descending'] == true ? Query.orderDesc(order['field'] as String) : Query.orderAsc(order['field'] as String));
  }
  final limit = q['single'] == true ? 1 : «query_limit»(q, pageLimit);
  if (limit > 0) queries.add(Query.limit(limit));
  return Stream.fromFuture(AppwriteBackend.databases.listDocuments(
    databaseId: AppwriteBackend.databaseId,
    collectionId: q['source'] as String,
    queries: queries,
  ).then((result) {
    final rows = result.documents.map((document) => document.data).toList();
    return q['single'] == true ? (rows.isEmpty ? null : rows.first) : rows;
  }));
}
"#;

const ALGOLIA: &str = r#"
Future<dynamic> «algolia_query»(Map<String, dynamic> q, Map<String, dynamic> values, String appId, String searchKey) async {
  if (appId.isEmpty || searchKey.isEmpty) throw StateError('Configure Algolia Application ID and Search API Key.');
  final response = await http.post(Uri.https('$appId-dsn.algolia.net', '/1/indexes/${Uri.encodeComponent(q['source'] as String)}/query'),
    headers: {'X-Algolia-Application-Id': appId, 'X-Algolia-API-Key':searchKey, 'Content-Type':'application/json'},
    body: jsonEncode({'query': values['search'], if ((q['limit'] as num) > 0) 'hitsPerPage':q['limit']}));
  if (response.statusCode < 200 || response.statusCode >= 300) throw StateError('Algolia returned HTTP ${response.statusCode}');
  return (jsonDecode(response.body) as Map)['hits'];
}
"#;

/// The widget queries read the app's one SQLite database, the one `SQLiteManager` opens in read-write mode.
const SQLITE: &str = r#"import '/backend/sqlite/sqlite_manager.dart';
Future<List<Map<String,Object?>>> «sqlite_read»(String sql, List<Object?> args) => SQLiteManager.instance.read(sql, args);
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_empty_state_component_gets_its_parameters() {
        let mut project = Project::blank("Test");
        let mut root = Node::new(Kind::Column);
        root.inspector.component_parameters.push(Variable::new("icon", VarType::String, ""));
        root.inspector.component_parameters.push(Variable::new("title", VarType::String, "Nothing here"));
        project.components.push(Component { id: 7, name: "emptyState".into(), root });
        let widget = QueryWidget { kind: "Component".into(), component: 7, padding: 0.0, center: false, ..Default::default() };
        assert_eq!(
            query_widget(&widget, &project, false),
            "Padding(padding: EdgeInsets.all(0), child: EmptyState(icon: '', title: 'Nothing here'))"
        );
    }

    #[test]
    fn appwrite_widget_query_exports_full_operators_and_sqlite_stub_matches_platforms() {
        let mut p = Project::blank("Queries");
        crate::core::project_setting::appwrite::ENABLED.set(&mut p, true);
        crate::core::project_setting::appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        crate::core::project_setting::appwrite::PROJECT_ID.set(&mut p, "proj-1");
        crate::core::project_setting::sqlite::ENABLED.set(&mut p, true);
        let mut list = Node::new(Kind::ListView);
        list.inspector.backend = Some(BackendQuery { kind: QueryKind::Appwrite, source: "todos".into(), ..Default::default() });
        let mut sql = Node::new(Kind::ListView);
        sql.inspector.backend = Some(BackendQuery { kind: QueryKind::Sqlite, source: "listTodos".into(), ..Default::default() });
        p.pages[0].root.children = vec![list, sql];
        let generated = files(&p);
        let runtime = &generated[0].text;
        for expected in ["Query.startsWith", "Query.endsWith", "Query.notContains", "Query.isNull", "Query.isNotNull", "AppwriteFilters.value", "jsonDecode", "ignore_empty"] {
            assert!(runtime.contains(expected), "Missing {expected} in\n{runtime}");
        }
        let stub = generated.iter().find(|f| f.path.ends_with("sqlite_stub.dart")).unwrap();
        assert!(stub.text.contains("Android, iOS, macOS, Windows and Linux"), "{}", stub.text);
    }
}

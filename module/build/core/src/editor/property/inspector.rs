use crate::core::{bindings::{Binding, Input, Source}, model::*};
use crate::core::project_setting as setting;

pub use crate::core::model::inspector::*;

pub trait Fresh {
    fn cloned_fresh(&self) -> Node;
}

impl Fresh for Node {
    fn cloned_fresh(&self) -> Node {
        let mut n = self.clone();
        let mut ids = std::collections::HashMap::new();
        n.walk_mut(&mut |x| {let id=crate::core::model::new_id(); ids.insert(x.id,id);x.id=id;});
        remap_references(&mut n,&ids);
        n
    }
}

pub fn allow_focus_border(n: &Node) -> bool {
    if n.kind == Kind::TextField && password_icon_focusable(n) {
        return true;
    }
    !matches!(n.kind, Kind::DropDown | Kind::IconButton) && n.flows.iter().any(|f| !f.actions.is_empty())
}

pub fn password_icon_focusable(n: &Node) -> bool {
    n.kind == Kind::TextField && n.props.obscure() && n.props.password_toggle() && n.props.password_icon_traversal()
}

pub fn shows_focus_border(n: &Node) -> bool {
    allow_focus_border(n) && n.inspector.focus_border.as_ref().is_some_and(|f| f.show)
}

pub fn focus_border_errors(n: &Node) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if let Some(f) = n.inspector.focus_border.as_ref().filter(|_| shows_focus_border(n)) {
        if f.width.is_none() { errors.push("Focus border width is not set"); }
        if f.color == ColorRef::None { errors.push("Focus border color is not set"); }
    }
    errors
}

pub fn dynamic_supported(kind: Kind) -> bool {
    matches!(kind, Kind::Column | Kind::Row | Kind::Flex | Kind::Stack | Kind::ListView | Kind::GridView |
        Kind::PageView | Kind::Wrap | Kind::StaggeredView | Kind::Carousel | Kind::SwipeableStack | Kind::PaginatedDataTable
        | Kind::StickyHeader)
}

pub fn dynamic_configurable(node: &Node) -> bool {
    let backend_list = node.inspector.backend.as_ref().is_some_and(|query| match query.kind {
        QueryKind::Collection | QueryKind::Supabase | QueryKind::Appwrite => !query.single,
        QueryKind::Algolia | QueryKind::Sqlite => true,
        QueryKind::Document | QueryKind::Api => false,
    });
    dynamic_supported(node.kind) && !backend_list
}

pub fn dynamic_name_error(name: &str) -> Option<&'static str> {
    if name.is_empty() { return Some("Name cannot be empty"); }
    if name.len() < 2 { return Some("Name must be at least 2 characters long."); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some("First character can't be number."); }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return Some("Name contains invalid character."); }
    if name.contains("__") { return Some("Invalid name (double underscore)."); }
    if name.starts_with('_') || name.ends_with('_') { return Some("Name shouldn't start or end with an underscore."); }
    const RESERVED: &[&str] = &["else","enum","in","assert","super","extends","is","switch",
        "break","this","case","throw","catch","false","new","true","class","final","null",
        "try","const","finally","on","continue","for","var","void","default","while",
        "rethrow","with","do","bool","int","double","if","return","override",
        "algoliaSearchResults","LatLng","String","reference","parentReference","Page"];
    let camel = if name == name.to_ascii_uppercase() { name.to_ascii_lowercase() } else { crate::export::codegen::camel(name) };
    if RESERVED.contains(&name) || RESERVED.contains(&camel.as_str()) || !valid_identifier(name) {
        return Some("Cannot use a reserved keyword or an existing library name.");
    }
    None
}

pub fn variable_name_error(name: &str, others: &[&str]) -> Option<String> {
    if let Some(error) = dynamic_name_error(name) {
        return Some(if error.starts_with("Cannot use") {
            format!("Cannot use \"{name}\" as it is a reserved keyword in Dart or already used by an existing library.")
        } else {
            error.to_string()
        });
    }
    others.contains(&name).then(|| format!("Name \"{name}\" already in use."))
}

pub fn variable_name_text(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect()
}

pub fn triggers(node: &Node) -> Vec<Trigger> {
    use Trigger::*;
    let declared = crate::widget::spec(node.kind).map_or(crate::widget::TAPS, |s| s.triggers);
    let mut result: Vec<Trigger> = declared.iter().copied().filter(|t| *t != OnReorder || node.props.list_view().reorderable).collect();
    for flow in &node.flows { if !result.contains(&flow.trigger) { result.push(flow.trigger); } }
    if result.contains(&OnTap) { result.push(OnShortcut(crate::action::shortcuts::next(node))); }
    result
}

pub fn component_parameter_title(variable: &Variable) -> String {
    let ty = if variable.ty == VarType::ImagePath { "Image Path" } else { variable.ty.label() };
    let ty = if variable.is_list { format!("List < {ty} >") } else { ty.into() };
    format!("{}  [{}]", variable.name, ty)
}

pub fn query_sources(project: &Project, kind: QueryKind) -> Vec<String> {
    match kind {
        QueryKind::Collection | QueryKind::Document => project.collections.iter().map(|c| c.name.clone()).collect(),
        QueryKind::Algolia => setting::algolia::INDEXES.rows(project).iter().filter_map(|row|row.first().cloned()).collect(),
        QueryKind::Supabase => project.data_types.iter().filter(|table| table.folder == "Supabase").map(|c| c.name.clone()).collect(),
        QueryKind::Appwrite => project.data_types.iter().filter(|table| table.folder == "Appwrite").map(|c| c.name.clone()).collect(),
        QueryKind::Api => project.api_calls.iter().map(|call| call.name.clone()).collect(),
        QueryKind::Sqlite => setting::sqlite::READ_QUERIES.load::<Vec<crate::setting::integration::sqlite::SqlQuery>>(project)
            .into_iter().map(|query| query.name).collect(),
    }
}
pub fn query_fields<'a>(project: &'a Project, query: &BackendQuery) -> Vec<&'a Variable> {
    match query.kind {
        QueryKind::Collection | QueryKind::Document => project.collections.iter().find(|c| c.name == query.source),
        QueryKind::Supabase => project.data_types.iter().find(|c| c.folder == "Supabase" && c.name == query.source),
        QueryKind::Appwrite => project.data_types.iter().find(|c| c.folder == "Appwrite" && c.name == query.source),
        QueryKind::Sqlite | QueryKind::Api | QueryKind::Algolia => None,
    }.map(|c| c.fields.iter().collect()).unwrap_or_default()
}

#[derive(Clone, Default)]
pub struct QueryWindow { pub open: bool, pub kind: Option<usize>, pub source: String, pub menu: bool }

pub fn window_kinds(project: &Project) -> Vec<(&'static str, Option<QueryKind>)> {
    let mut v = vec![("Query Collection", Some(QueryKind::Collection)), ("Document from Reference", Some(QueryKind::Document)), ("API Call", Some(QueryKind::Api))];
    if !query_sources(project, QueryKind::Supabase).is_empty() { v.push(("Supabase Query", Some(QueryKind::Supabase))); }
    if !query_sources(project, QueryKind::Appwrite).is_empty() { v.push(("Appwrite Query", Some(QueryKind::Appwrite))); }
    if !query_sources(project, QueryKind::Sqlite).is_empty() { v.push(("SQLite Query", Some(QueryKind::Sqlite))); }
    v.extend([("Algolia Search", Some(QueryKind::Algolia)), ("Custom Class Query", None)]);
    v
}

pub const SOURCE_HINT: &str = "Select an existing data source.";

pub fn query_errors(project: &Project, query: &BackendQuery) -> Vec<String> {
    let mut issues = vec![];
    if !query_sources(project, query.kind).contains(&query.source) { issues.push(SOURCE_HINT.into()); }
    if query.cache.enabled && query.cache.name.trim().is_empty() { issues.push("Enter a query name to enable caching.".into()); }
    let fields = query_fields(project, query);
    for (i, filter) in query.filters.iter().enumerate() { if !fields.iter().any(|v| v.name == filter.field) { issues.push(format!("Select a field for filter {}.", i + 1)); } }
    if query.kind == QueryKind::Supabase && query.listen_for_changes && query.filters.len() > 1 { issues.push("Supabase real-time streaming supports only one filter.".into()); }
    if query.infinite_scroll && query.kind == QueryKind::Supabase && query.orders.is_empty() { issues.push("Order by the table's primary key for infinite scroll.".into()); }
    if query.kind == QueryKind::Supabase && !crate::setting::integration::supabase::page::ready(project) { issues.push("Turn on and connect Supabase in Project Settings › Backend › Supabase before running this query.".into()); }
    if query.kind == QueryKind::Appwrite && !crate::setting::integration::appwrite::active(project) { issues.push("Enable and connect Appwrite in Settings before running this query.".into()); }
    if query.kind == QueryKind::Sqlite && !crate::setting::integration::sqlite::exported(project) { issues.push(crate::setting::integration::sqlite::ERROR_OFF.into()); }
    if query.kind == QueryKind::Api { if let Some(error) = crate::action::online::streaming_query_error(project, &query.source) { issues.push(error.into()); } }
    issues
}

pub fn project_errors(project: &Project) -> Vec<String> {
    widget_errors(project).into_iter().map(|(owner, _, message)| {
        let name = project.page(owner).map(|pg| pg.name.clone()).or_else(|| project.component(owner).map(|c| c.name.clone())).unwrap_or_default();
        format!("{name} › {message}")
    }).collect()
}

pub fn widget_errors(project: &Project) -> Vec<(u64, u64, String)> {
    let mut errors = vec![];
    let owners = project.owned_roots().into_iter();
    for (owner, root) in owners {
        root.walk(&mut |node| errors.extend(node_errors(project, node).into_iter().map(|e| (owner, node.id, e))));
    }
    errors
}

pub fn node_errors(project: &Project, node: &Node) -> Vec<String> {
    let mut errors = vec![];
    let name = node.display_name();
    for (key,input) in crate::widget::field::present(node) {
        let mut binding=Binding::new(Source::Sample,"Property");binding.args.insert(key.to_string(),input);
        if let Some(error)=crate::editor::data::variable_sources::validate(&binding){errors.push(format!("{name}: {error}"));}
    }
    errors.extend(additional_errors(node.kind,&node.inspector.additional_properties).into_iter().map(|error|format!("{name}: {error}")));
    if let Some(query) = &node.inspector.backend {
        let sourced = query_sources(project, query.kind).contains(&query.source);
        let source_error = match query.kind {
            _ if sourced => None,
            QueryKind::Collection | QueryKind::Document if query.source.trim().is_empty() => Some(format!("Collection not set in backend query for {name}")),
            QueryKind::Collection | QueryKind::Document => Some(format!("Non-existent Collection specified in backend query for {name}")),
            QueryKind::Api => Some("API call not found".to_string()),
            QueryKind::Supabase => Some(format!("Table is not properly set in database query for {name}")),
            QueryKind::Appwrite => Some(format!("Collection is not properly set in the Appwrite query for {name}")),
            QueryKind::Sqlite => Some("SQLite query not found".to_string()),
            QueryKind::Algolia => Some(format!("{name}: Select an existing data source.")),
        };
        errors.extend(source_error);
        errors.extend(query_errors(project,query).into_iter().filter(|e| e != SOURCE_HINT).map(|error|format!("{name}: {error}")));
    }
    if let Some(dynamic) = &node.inspector.dynamic {
        if dynamic_name_error(&dynamic.variable).is_some() {
            errors.push(format!("Dynamic children variable name is invalid on {name}"));
        } else if dynamic.value.is_none() || node.children.is_empty() {
            errors.push(format!("Dynamic children variable not properly configured for {name}"));
        }
    }
    errors
}

pub fn remap_references(node: &mut Node, ids: &std::collections::HashMap<u64,u64>) {
    fn binding(binding: &mut Binding, ids: &std::collections::HashMap<u64,u64>) {
        if matches!(binding.source,Source::DynamicItem|Source::BackendQuery) { if let Some(id) = binding.page { if let Some(new) = ids.get(&id) {binding.page=Some(*new);} } }
        if matches!(binding.source,Source::WidgetState|Source::WidgetFocus) { if let Ok(id)=binding.name.parse::<u64>() {if let Some(new)=ids.get(&id) {binding.name=new.to_string();}} }
        for value in binding.args.values_mut() { input(value,ids); }
    }
    fn input(value: &mut Input, ids:&std::collections::HashMap<u64,u64>) {if let Some(b)=value.variable.as_mut(){binding(b,ids);}}
    fn actions(list: &mut [crate::core::model::Action], ids: &std::collections::HashMap<u64,u64>) {
        use crate::core::model::Action;
        for action in list {
            match action {
                Action::Do(call) => {
                    let widget_params: Vec<&str> = crate::action::def(&call.kind).map(|d| d.params.iter().filter(|p| matches!(p.kind, crate::action::P::Widget(_))).map(|p| p.key).collect()).unwrap_or_default();
                    for key in widget_params {
                        if let Some(value) = call.params.get_mut(key) {
                            if let Some(new) = value.trim().parse::<u64>().ok().and_then(|id| ids.get(&id)) { *value = new.to_string(); }
                        }
                    }
                }
                Action::Conditional { then, else_ifs, otherwise, .. } => {
                    actions(then, ids);
                    for branch in else_ifs { actions(&mut branch.actions, ids); }
                    actions(otherwise, ids);
                }
                Action::Loop { body, .. } => actions(body, ids),
                Action::Parallel { branches } => for branch in branches { actions(branch, ids); },
                Action::TryCatch { body, catch } => { actions(body, ids); actions(catch, ids); }
                _ => {}
            }
        }
    }
    node.walk_mut(&mut |node| {
        for flow in &mut node.flows { actions(&mut flow.actions, ids); }
        for b in node.props.bindings.values_mut(){binding(b,ids);}
        if let Some(dynamic)=node.inspector.dynamic.as_mut(){if let Some(b)=dynamic.value.as_mut(){binding(b,ids);}}
        for value in node.inspector.component_arguments.values_mut(){input(value,ids);}
        for animation in &mut node.animations {for value in animation.settings.values.values_mut(){input(value,ids);}}
        if let Some(query)=node.inspector.backend.as_mut(){
            for value in query.arguments.values_mut(){input(value,ids);}
            for filter in &mut query.filters{input(&mut filter.value,ids);}
            for value in [&mut query.reference,&mut query.search,&mut query.cache.unique_key,&mut query.cache.override_cache]{input(value,ids);}
        }
    });
}

pub fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && chars.all(|c| c.is_ascii_alphanumeric() || c == '_') &&
        !["class", "if", "else", "return", "null", "true", "false", "final", "var", "void", "this", "widget", "context", "super"].contains(&name)
}

#[derive(Clone, PartialEq)]
pub struct DraftField { pub var: Variable, pub typed: bool, pub open: bool, pub list_open: bool }

#[derive(Clone, Default)]
pub struct StateDraft { pub owner: u64, pub fields: Vec<DraftField>, pub type_menu: Option<usize>, pub focus: Option<usize> }

pub fn state_type_label(v: &Variable) -> String {
    let base = match v.ty { VarType::DataType | VarType::Enum | VarType::CustomClass if !v.data_type.is_empty() => v.data_type.clone(), ty => ty.label().to_string() };
    if v.is_list { format!("List < {base} >") } else { base }
}

pub const SEMANTIC_PROPERTIES: &[(&str, u8)] = &[
    ("Is Container", 0), ("Is Image", 0), ("Is Button", 0), ("Is Heading", 0), ("Explicit Child Nodes", 0), ("Exclude Semantics", 0),
    ("Merge Semantics", 0), ("Is Live Region", 0), ("Hint Text", 1), ("Tooltip Text", 1), ("On Tap Hint", 1), ("On Long Press Hint", 1),
    ("Ordinal Sort Key", 2), ("Value", 1), ("Enabled", 0), ("On Tap Action", 0), ("Checked", 0), ("Selected", 0), ("Toggled", 0), ("Is Link", 0),
    ("Is Text Field", 0), ("Is Slider", 0), ("Increased Value", 1), ("Decreased Value", 1), ("Is Keyboard Key", 0), ("Read Only", 0),
    ("Obscured", 0), ("Multiline", 0), ("Focusable", 0), ("Focused", 0), ("Hidden", 0), ("Names Route", 0), ("Scopes Route", 0),
    ("In Mutually Exclusive Group", 0), ("Block User Actions", 0), ("Mixed", 0), ("Link URL", 1), ("Heading Level", 2), ("Max Value Length", 2),
    ("Current Value Length", 2), ("Identifier", 1), ("On Tap Hint ", 1), ("On Long Press Hint ", 1),
];
pub const SEMANTIC_ROLES: &[&str] = &["None", "Main", "Navigation", "Region", "Complementary", "Content Info", "Form", "Dialog", "Alert Dialog", "Alert", "Status", "List", "Tab Panel", "Loading Spinner"];

pub fn semantic_key(name: &str) -> String { format!("sem_{}", name.trim().to_lowercase().replace(' ', "_")) }

pub fn missing_semantic_label_warning(project: &crate::core::model::Project, n: &Node) -> Option<String> {
    let on = setting::a11y::SEMANTIC_WARNINGS.on(project);
    let acts = n.flows.iter().any(|f| matches!(f.trigger, Trigger::OnTap | Trigger::OnLongPress) && !f.actions.is_empty());
    (on && acts && !matches!(n.kind, Kind::Button | Kind::IconButton) && n.inspector.semantic_label.trim().is_empty())
        .then(|| format!("{} has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget.", n.display_name()))
}

pub fn additional_supported(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::Container | Kind::Card | Kind::Image | Kind::CircleImage | Kind::Icon |
        Kind::Row | Kind::Column | Kind::Stack | Kind::ListView | Kind::GridView | Kind::Wrap | Kind::Divider | Kind::VerticalDivider | Kind::Spacer
        | Kind::AspectRatio | Kind::Badge | Kind::Barcode | Kind::DragTarget | Kind::Blur | Kind::Carousel | Kind::Checkbox | Kind::ConditionalBuilder
        | Kind::Draggable | Kind::Expandable | Kind::Flex | Kind::FlippableCard | Kind::IconButton | Kind::LottieAnimation | Kind::Markdown
        | Kind::MouseRegion | Kind::ProgressBar | Kind::RatingBar | Kind::RichText | Kind::RiveAnimation | Kind::Signature | Kind::Slider
        | Kind::StaggeredView | Kind::Form | Kind::StickyHeader | Kind::Switch | Kind::TextField | Kind::ToggleIcon | Kind::Transform | Kind::SlidableListTile | Kind::ListTile | Kind::PageView | Kind::PinCode | Kind::TabBar | Kind::CheckboxListTile | Kind::SwitchListTile | Kind::Tooltip
        | Kind::ShaderWrapper | Kind::ShaderFill)
}
pub fn additional_errors(kind: Kind, code: &str) -> Vec<String> {
    let mut errors = vec![]; let mut names = vec![];
    for (i, line) in code.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        let Some((name, _)) = line.trim().split_once(':') else { errors.push(format!("Line {}: use a named argument followed by a comma.", i + 1)); continue };
        let name = name.trim();
        let controlled = ["key", "child", "children", "width", "height", "padding", "color", "decoration", "alignment", "style", "maxLines", "textAlign", "mainAxisAlignment", "crossAxisAlignment", "mainAxisSize", "fit", "crossAxisCount", "childAspectRatio", "elevation", "shape", "size"];
        if !valid_identifier(name) || !line.trim_end().ends_with(',') { errors.push(format!("Line {}: use one named argument per line, ending with a comma.", i + 1)); }
        if controlled.contains(&name) || advanced_fields(kind).iter().any(|field|field.key==name) { errors.push(format!("{name} is managed by the properties panel.")); }
        if names.contains(&name) { errors.push(format!("{name} is set more than once.")); } names.push(name);
    }
    if !additional_supported(kind) && !code.trim().is_empty() { errors.push("This widget does not support additional Flutter properties.".into()); }
    errors
}

pub fn advanced_fields(kind:Kind)->Vec<crate::widget::Field> {
    crate::widget::field::declared(kind).iter().filter(|f| f.exported()).copied().collect()
}
pub fn apply_advanced(code:&str,node:&Node,project:&Project)->String {
    let mut code=code.to_string();let mut arguments=vec![];
    for f in advanced_fields(node.kind) {
        let (key,options,prefix)=(f.key,f.options,f.written);
        let Some(input)=f.input(&node.props) else{continue};
        let input=&input;
        if prefix=="special" {
            if input.variable.is_some() && key=="cursorColor" { arguments.push(format!("{key}: {},", input_dart(input,project))); continue; }
            if let Some(argument)=crate::widget::text_field::special_argument(key,&input.value,&mut code) { arguments.push(argument); }
            continue;
        }
        if prefix=="list" { if !input.value.is_empty() { arguments.push(format!("{key}: [{}],", input.value)); } continue; }
        if !options.is_empty() && input.value.is_empty() { continue; }
        if key=="maxLength"&&input.variable.is_none()&&input.value=="0"{continue;}
        if crate::widget::list_view::advanced_left_out(key,&code){continue;}
        if key=="mainAxisSize"&&matches!(node.kind,Kind::Row|Kind::Column|Kind::Flex){continue;}
        if node.kind==Kind::GridView&&crate::widget::grid_view::writes_field(project,node,key){continue;}
        let value=if !options.is_empty(){
            if !options.iter().any(|o| o.split('|').next()==Some(input.value.as_str())){continue;}
            if prefix=="constructor"{if input.value=="Default"{continue;}format!("const {}()",input.value)}else{format!("{prefix}.{}",input.value)}
        }else{input_dart(input,project)};
        let default=match key {"mainAxisSize"=>Some("MainAxisSize.max"),"shrinkWrap"=>Some("true"),_ if node.kind==Kind::ListView=>crate::widget::list_view::written_default(key),_=>None};
        if let Some(default)=default{let old=format!("{key}: {default},");if code.contains(&old){code=code.replacen(&old,&format!("{key}: {value},"),1);continue;}}
        arguments.push(format!("{key}: {value},"));
    }
    if node.kind==Kind::TextField{crate::widget::text_field::join_formatters(&mut arguments);}
    if arguments.is_empty(){code}
    else if node.kind==Kind::TextField{crate::widget::text_field::insert_advanced(&code,node.id,&arguments.join("\n"))}
    else{insert_additional(&code,node.kind,&arguments.join("\n"))}
}

pub fn insert_additional(code: &str, kind: Kind, arguments: &str) -> String {
    let constructor = match kind {
        Kind::Image | Kind::CircleImage => "Image.", Kind::VerticalDivider => "VerticalDivider(",
        Kind::ListView => crate::widget::list_view::constructor(code),
        Kind::Expandable => "ExpandablePanel(",
        _ => kind.dart_name(),
    };
    let found = if kind == Kind::Text {
        code.match_indices("Text(").map(|(i, _)| i)
            .find(|&i| { let before = &code[..i]; before.is_empty() || before.ends_with("AutoSize") || before.ends_with("Gradient") || !before.ends_with(|c: char| c.is_alphanumeric() || c == '_') })
            .map(|i| i + "Text".len())
    } else if kind == Kind::StaggeredView {
        code.rfind("MasonryGridView.count(").map(|start| start + "MasonryGridView.count".len())
    } else {
        code.find(constructor).and_then(|start| code[start..].find('(').map(|i|start+i))
    };
    let Some(start) = found else { return code.into() };
    match child_argument(code, start) {
        Some(at) => {
            let line = code[..at].rfind('\n').map_or(0, |i| i + 1);
            let indent = &code[line..at];
            let mut result = code.to_string();
            if indent.chars().all(char::is_whitespace) {
                result.insert_str(line, &arguments.lines().map(|l| format!("{indent}{}\n", l.trim_start())).collect::<String>());
            } else { result.insert_str(at, &format!("{arguments}\n")); }
            result
        }
        None => insert_at_close(code, start, arguments),
    }
}

pub fn child_argument(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0; let mut quote = None; let mut escaped = false;
    let mut last = None; let mut start = None;
    for (i, c) in code[open..].char_indices() {
        let at = open + i;
        if escaped { escaped = false; continue; }
        if let Some(q) = quote { if c == '\\' { escaped = true; } else if c == q { quote = None; } continue; }
        if depth == 1 && start.is_none() && !c.is_whitespace() && c != ')' { start = Some(at); }
        match c {
            '\'' | '"' => quote = Some(c),
            '(' | '[' | '{' => { depth += 1; if depth == 1 { start = None; } }
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    if start.is_some() { last = start; }
                    let first = last?;
                    return (code[first..].starts_with("child:") || code[first..].starts_with("children:")).then_some(first);
                }
            }
            ',' if depth == 1 => { if start.is_some() { last = start; } start = None; }
            _ => {}
        }
    }
    None
}

pub fn closing_paren(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0; let mut quote = None; let mut escaped = false;
    for (i, c) in code[open..].char_indices() {
        if escaped { escaped = false; continue; }
        if let Some(q) = quote { if c == '\\' { escaped = true; } else if c == q { quote = None; } continue; }
        if c == '\'' || c == '"' { quote = Some(c); continue; }
        if c == '(' { depth += 1; } else if c == ')' {
            depth -= 1;
            if depth == 0 { return Some(open + i); }
        }
    }
    None
}

pub fn insert_at_close(code: &str, open: usize, arguments: &str) -> String {
    let Some(at) = closing_paren(code, open) else { return code.into() };
    let mut result = code.to_string();
    let comma = if code[..at].trim_end().ends_with([',','(']) { "" } else { "," };
    result.insert_str(at,&format!("{comma}\n{arguments}\n"));
    result
}

pub fn dynamic_item_dart(binding: &Binding) -> String {
    let (name, path) = binding.name.split_once('.').unwrap_or((&binding.name, ""));
    let mut value = crate::export::codegen::camel(name);
    for field in path.split('.').filter(|field| !field.is_empty()) {
        value = format!("{value}[{}]", crate::export::codegen::state_literal(VarType::String, field));
    }
    value
}

pub fn input_dart(input: &Input, project: &Project) -> String {
    input.variable.as_ref().map(|binding| crate::editor::data::variable_sources::dart(binding, project))
        .unwrap_or_else(|| if serde_json::from_str::<Vec<serde_json::Value>>(&input.value).is_ok() {
            crate::export::codegen::list_literal(input.ty,&input.value)
        } else { crate::export::codegen::state_literal(input.ty, &input.value) })
}

pub fn json_text(value: &serde_json::Value) -> String {
    value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string())
}

pub fn bind_item(template: &Node, owner: u64, variable: &str, index: usize, value: &serde_json::Value) -> Node {
    let item = |binding: &mut Binding| {
        if binding.source != Source::DynamicItem || binding.page != Some(owner) { return; }
        let v = if binding.name == format!("{variable}Index") { serde_json::json!(index) }
        else {
            let mut v = value;
            for key in binding.name.split('.').skip(1) { v = v.get(key).unwrap_or(&serde_json::Value::Null); }
            v.clone()
        };
        let ty = binding.ty.unwrap_or(match v { serde_json::Value::Number(_) => VarType::Double, serde_json::Value::Bool(_) => VarType::Boolean, _ => VarType::String });
        *binding = Binding::new(Source::Sample, "Generated item");
        binding.args.insert("value".into(), Input::literal(ty, json_text(&v)));
    };
    let mut child = template.clone();
    child.walk_mut(&mut |n| {
        n.props.bindings.values_mut().for_each(item);
        n.inspector.component_arguments.values_mut().filter_map(|input| input.variable.as_deref_mut()).for_each(item);
        if let Some(list) = n.inspector.dynamic.as_mut().and_then(|d| d.value.as_mut()) {
            list.args.values_mut().filter_map(|input| input.variable.as_deref_mut()).for_each(item);
        }
    });
    child
}

pub fn bind_column(template: &Node, table: u64, index: usize) -> Node {
    let state = format!("{table}:_DynamicColumnIndex_");
    let mut child = template.clone();
    child.walk_mut(&mut |n| {
        for binding in n.props.bindings.values_mut().filter(|b| b.source == Source::WidgetState && b.name == state) {
            let ty = binding.ty.unwrap_or(VarType::Integer);
            *binding = Binding::new(Source::Sample, "Generated item");
            binding.args.insert("value".into(), Input::literal(ty, index.to_string()));
        }
    });
    child
}

pub fn animation_fields(effect: Effect) -> Vec<(&'static str, &'static str, f64, f64, f64)> {
    match effect {
        Effect::Fade => vec![("begin", "Initial Opacity", 0.0, 0.0, 1.0), ("end", "Final Opacity", 1.0, 0.0, 1.0)],
        Effect::Slide => vec![("beginX", "Initial Position X", 0.0, -2000.0, 2000.0), ("beginY", "Initial Position Y", 0.0, -2000.0, 2000.0),
            ("endX", "Final Position X", 0.0, -2000.0, 2000.0), ("endY", "Final Position Y", 0.0, -2000.0, 2000.0)],
        Effect::Scale => vec![("beginX", "Initial Scale X", 1.0, 0.0, 10.0), ("beginY", "Initial Scale Y", 1.0, 0.0, 10.0),
            ("endX", "Final Scale X", 1.0, 0.0, 10.0), ("endY", "Final Scale Y", 1.0, 0.0, 10.0)],
        Effect::Rotate => vec![("begin", "Initial Turns", 0.0, -10.0, 10.0), ("end", "Final Turns", 1.0, -10.0, 10.0)],
        Effect::Shake => vec![("hz", "Frequency (Hz)", 10.0, 0.1, 30.0), ("offsetX", "Horizontal Offset (dx)", 0.0, -100.0, 100.0),
            ("offsetY", "Vertical Offset (dy)", 0.0, -100.0, 100.0), ("rotation", "Rotation Angle (degrees)", 5.0, -180.0, 180.0)],
        Effect::Blur => vec![("beginX", "Initial Radius X", 0.0, 0.0, 100.0), ("beginY", "Initial Radius Y", 0.0, 0.0, 100.0),
            ("endX", "Final Radius X", 4.0, 0.0, 100.0), ("endY", "Final Radius Y", 4.0, 0.0, 100.0)],
        Effect::Saturate => vec![("begin", "Initial Strength (%)", 0.0, 0.0, 400.0), ("end", "Final Strength (%)", 100.0, 0.0, 400.0)],
        Effect::Tilt => vec![("beginX", "Initial Tilt X (degrees)", 0.0, -360.0, 360.0), ("beginY", "Initial Tilt Y (degrees)", 0.0, -360.0, 360.0),
            ("endX", "Final Tilt X (degrees)", 0.0, -360.0, 360.0), ("endY", "Final Tilt Y (degrees)", 20.0, -360.0, 360.0)],
        Effect::Flip => vec![("begin", "Initial Flip", 1.0, -10.0, 10.0), ("end", "Final Flips", 2.0, -10.0, 10.0)],
        Effect::Shimmer => vec![("angle", "Angle", 30.0, -360.0, 360.0)],
        Effect::Tint => vec![("begin", "Initial Strength (%)", 0.0, 0.0, 100.0), ("end", "Final Strength (%)", 100.0, 0.0, 100.0)],
    }
}

pub fn animation_fields_for(animation: &Animation) -> Vec<(&'static str, &'static str, f64, f64, f64)> {
    if !animation.settings.original_units {
        if animation.effect == Effect::Tint {
            return vec![("begin", "Initial Strength", 0.0, 0.0, 1.0), ("end", "Final Strength", 1.0, 0.0, 1.0)];
        }
        if animation.effect == Effect::Flip {
            return vec![("beginX", "Initial Angle X", 0.0, -360.0, 360.0), ("beginY", "Initial Angle Y", 0.0, -360.0, 360.0),
                ("endX", "Final Angle X", 0.0, -360.0, 360.0), ("endY", "Final Angle Y", 180.0, -360.0, 360.0)];
        }
    }
    animation_fields(animation.effect)
}
pub fn new_animation(effect: Effect, trigger: AnimTrigger) -> Animation {
    Animation { trigger, effect, delay_ms: 0, duration_ms: if effect == Effect::Shake { 1000 } else { 600 }, settings: Default::default() }
}
pub const ANIMATION_CURVES: &[&str] = &["Ease In", "Ease In Out", "Ease Out", "Bounce", "Elastic", "Linear", "Ease In Out Quint"];
pub const RADIANS_PER_DEGREE: f64 = 0.017453292519943295;

pub fn curve(curve: &str, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let cubic = |x1: f32, x2: f32| {
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..24 {
            let u = (lo + hi) * 0.5;
            let x = 3.0*(1.0-u).powi(2)*u*x1 + 3.0*(1.0-u)*u*u*x2 + u.powi(3);
            if (x-t).abs()<0.001 { return 3.0*(1.0-u)*u*u+u.powi(3); }
            if x < t { lo = u; } else { hi = u; }
        }
        let u = (lo + hi) * 0.5;
        3.0*(1.0-u)*u*u + u.powi(3)
    };
    if t == 0.0 || t == 1.0 { return t; }
    match curve {
        "Linear" => t, "Ease In" => cubic(0.42,1.0), "Ease Out" => cubic(0.0,0.58),
        "Ease In Out Quint" => cubic(0.86,0.07),
        "Bounce" => {
            if t < 1.0/2.75 { 7.5625*t*t }
            else if t < 2.0/2.75 { let u=t-1.5/2.75; 7.5625*u*u+0.75 }
            else if t < 2.5/2.75 { let u=t-2.25/2.75; 7.5625*u*u+0.9375 }
            else { let u=t-2.625/2.75; 7.5625*u*u+0.984375 }
        },
        "Elastic" => 2.0_f32.powf(-10.0*t)*((t-0.1)*std::f32::consts::TAU/0.4).sin()+1.0,
        _ => cubic(0.42,0.58),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appwrite_list_query_hides_dynamic_children_like_collection_and_supabase() {
        let mut list = Node::new(Kind::ListView);
        list.inspector.backend = Some(BackendQuery { kind: QueryKind::Appwrite, source: "todos".into(), single: false, ..Default::default() });
        assert!(!dynamic_configurable(&list));
        list.inspector.backend.as_mut().unwrap().single = true;
        assert!(dynamic_configurable(&list));
    }

    #[test]
    fn sqlite_query_fields_do_not_fall_through_to_firestore_collections() {
        let mut p = Project::blank("Sqlite");
        p.collections.push(DataType { name: "items".into(), fields: vec![Variable::new("name", VarType::String, "")], folder: String::new() });
        let q = BackendQuery { kind: QueryKind::Sqlite, source: "items".into(), ..Default::default() };
        assert!(query_fields(&p, &q).is_empty());
    }

    #[test]
    fn query_errors_reports_the_actual_filter_index() {
        let mut p = Project::blank("Filters");
        p.collections.push(DataType { name: "items".into(), fields: vec![Variable::new("title", VarType::String, "")], folder: String::new() });
        let q = BackendQuery {
            kind: QueryKind::Collection,
            source: "items".into(),
            cache: QueryCache { enabled: true, name: String::new(), ..Default::default() },
            filters: vec![
                QueryFilter { field: "title".into(), ..Default::default() },
                QueryFilter { field: "missing".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        let errs = query_errors(&p, &q);
        assert!(errs.contains(&"Select a field for filter 2.".to_string()), "{errs:?}");
    }
}

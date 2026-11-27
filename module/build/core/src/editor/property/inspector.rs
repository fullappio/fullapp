//! Contextual object inspector. Reference images and field provenance are in
//! evidence/object-inspector-reference; a saved configuration is never a claim
//! that an authenticated backend request has succeeded.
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



/// allowFocusBorderConfig (0x13f6d94): never a DropDown (it has its own Focus Border Color),
/// otherwise only a widget with actions. (Tooltips and a Text Field's password icon have their own
/// cases in the original, not rebuilt. Icon Buttons aren't wrapped by any generator that calls
/// wrapWithFocusIndicator, so they're left out too.)
pub fn allow_focus_border(n: &Node) -> bool {
    if n.kind == Kind::TextField && password_icon_focusable(n) {
        return true;
    }
    !matches!(n.kind, Kind::DropDown | Kind::IconButton) && n.flows.iter().any(|f| !f.actions.is_empty())
}

/// isPasswordIconKeyboardFocusConfigAvailable (0x480ca4): a password field whose eye icon is shown
/// and can be reached with the keyboard.
pub fn password_icon_focusable(n: &Node) -> bool {
    n.kind == Kind::TextField && n.props.obscure() && n.props.password_toggle() && n.props.password_icon_traversal()
}

/// Whether the node draws a focus border when it has keyboard focus.
pub fn shows_focus_border(n: &Node) -> bool {
    allow_focus_border(n) && n.inspector.focus_border.as_ref().is_some_and(|f| f.show)
}

/// _misconfiguredFocusBorderErrors (0x13f5db4).
pub fn focus_border_errors(n: &Node) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if let Some(f) = n.inspector.focus_border.as_ref().filter(|_| shows_focus_border(n)) {
        if f.width.is_none() { errors.push("Focus border width is not set"); }
        if f.color == ColorRef::None { errors.push("Focus border color is not set"); }
    }
    errors
}


pub fn dynamic_supported(kind: Kind) -> bool {
    // Verified multi-child families; Form, TabBar, ConditionalBuilder, and the
    // two-sided FlippableCard are deliberately not treated as list builders.
    matches!(kind, Kind::Column | Kind::Row | Kind::Flex | Kind::Stack | Kind::ListView | Kind::GridView |
        Kind::PageView | Kind::Wrap | Kind::StaggeredView | Kind::Carousel | Kind::SwipeableStack | Kind::PaginatedDataTable
        // 60-stickyheader/01: its content can be generated (the tab bar has the tab).
        | Kind::StickyHeader)
}

/// Original inspector predicate 0x1f9cecc: allowDynamicChildren(node) &&
/// !node.backendQuery.parameter.isList. API responses here are raw JSON;
/// they still need an explicit list/path selection in the generator.
pub fn dynamic_configurable(node: &Node) -> bool {
    let backend_list = node.inspector.backend.as_ref().is_some_and(|query| match query.kind {
        QueryKind::Collection | QueryKind::Supabase => !query.single,
        QueryKind::Algolia | QueryKind::Sqlite => true,
        QueryKind::Document | QueryKind::Api => false,
    });
    dynamic_supported(node.kind) && !backend_list
}

/// Default checks observed in 0xbb8cf0, called by 0x1f94d14. Project/library
/// collision discovery remains the local identifier adapter (see MECHANICS).
pub fn dynamic_name_error(name: &str) -> Option<&'static str> {
    if name.is_empty() { return Some("Name cannot be empty"); }
    if name.len() < 2 { return Some("Name must be at least 2 characters long."); }
    if name.starts_with(|c: char| c.is_ascii_digit()) { return Some("First character can't be number."); }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return Some("Name contains invalid character."); }
    if name.contains("__") { return Some("Invalid name (double underscore)."); }
    if name.starts_with('_') || name.ends_with('_') { return Some("Name shouldn't start or end with an underscore."); }
    // Original literal collection PP+0x3b310 (44 words), not an invented list
    // of every current Dart keyword. Compare its raw and camel-case names.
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

/// FlutterFlow's name check of a variable (App State, constants, a data type's fields: variableNameValidator
/// 0x3d058c / 0xbb8cf0, seen in 7.2.41: shots/chasse-bugs/ff/C8), with its exact messages: the rules of
/// `dynamic_name_error`, the reserved word said by name, then a name another of the list already has.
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

/// What FlutterFlow's name fields keep of a typed name: letters, digits and `_` (it drops a space as it is typed,
/// `my var` → `myvar`).
pub fn variable_name_text(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect()
}

pub fn triggers(node: &Node) -> Vec<Trigger> {
    use Trigger::*;
    let declared = crate::widget::spec(node.kind).map_or(crate::widget::TAPS, |s| s.triggers);
    let mut result: Vec<Trigger> = declared.iter().copied().filter(|t| *t != OnReorder || node.props.list_view().reorderable).collect();
    for flow in &node.flows { if !result.contains(&flow.trigger) { result.push(flow.trigger); } }
    // « On Shortcut Press » on a widget with gestures: one more than it has (crate::action::shortcuts).
    if result.contains(&OnTap) { result.push(OnShortcut(crate::action::shortcuts::next(node))); }
    result
}

// ComponentPropertyEditor.get_title, 0x24b743c; parameterTypeTitle,
// 0x111e990. Data Type/Enum retain this model's local labels.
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
        QueryKind::Api => project.api_calls.iter().map(|call| call.name.clone()).collect(),
        QueryKind::Sqlite => setting::sqlite::READ_QUERIES.load::<Vec<crate::setting::integration::sqlite::SqlQuery>>(project)
            .into_iter().map(|query| query.name).collect(),
    }
}
pub fn query_fields<'a>(project: &'a Project, query: &BackendQuery) -> Vec<&'a Variable> {
    let schema = if query.kind == QueryKind::Supabase { &project.data_types } else { &project.collections };
    schema.iter().find(|c| c.name == query.source).map(|c| c.fields.iter().collect()).unwrap_or_default()
}

/// The "Backend Query" window's state: open, the chosen type (index in its menu), the source.
#[derive(Clone, Default)]
pub struct QueryWindow { pub open: bool, pub kind: Option<usize>, pub source: String, pub menu: bool }

/// The query types the window offers, in the original's order (orig/05-backend/03): Supabase
/// only once its tables are imported; Custom Class Query isn't part of this version.
pub fn window_kinds(project: &Project) -> Vec<(&'static str, Option<QueryKind>)> {
    let mut v = vec![("Query Collection", Some(QueryKind::Collection)), ("Document from Reference", Some(QueryKind::Document)), ("API Call", Some(QueryKind::Api))];
    if !query_sources(project, QueryKind::Supabase).is_empty() { v.push(("Supabase Query", Some(QueryKind::Supabase))); }
    // SQLite only once the project has its queries, as Supabase (02-onglets-page/09: FlutterFlow 7.2.44 lists five).
    if !query_sources(project, QueryKind::Sqlite).is_empty() { v.push(("SQLite Query", Some(QueryKind::Sqlite))); }
    v.extend([("Algolia Search", Some(QueryKind::Algolia)), ("Custom Class Query", None)]);
    v
}

/// The query window's hint while no source is chosen (the project's error says it in FlutterFlow's words: `node_errors`).
pub const SOURCE_HINT: &str = "Select an existing data source.";

pub fn query_errors(project: &Project, query: &BackendQuery) -> Vec<String> {
    let mut issues = vec![];
    if !query_sources(project, query.kind).contains(&query.source) { issues.push(SOURCE_HINT.into()); }
    if query.cache.enabled && query.cache.name.trim().is_empty() { issues.push("Enter a query name to enable caching.".into()); }
    let fields = query_fields(project, query);
    for filter in &query.filters { if !fields.iter().any(|v| v.name == filter.field) { issues.push(format!("Select a field for filter {}.", issues.len() + 1)); } }
    if query.kind == QueryKind::Supabase && query.listen_for_changes && query.filters.len() > 1 { issues.push("Supabase real-time streaming supports only one filter.".into()); }
    if query.infinite_scroll && query.kind == QueryKind::Supabase && query.orders.is_empty() { issues.push("Order by the table's primary key for infinite scroll.".into()); }
    if query.kind == QueryKind::Supabase && !setting::supabase::ENABLED.on(project) { issues.push("Enable and connect Supabase in Settings before running this query.".into()); }
    if query.kind == QueryKind::Sqlite && setting::sqlite::DATABASE.str(project).is_empty() { issues.push("Upload the SQLite database in Settings before running this query.".into()); }
    // A call processing a streaming response is only run by an API Call action (crate::action::online).
    if query.kind == QueryKind::Api { if let Some(error) = crate::action::online::streaming_query_error(project, &query.source) { issues.push(error.into()); } }
    issues
}

/// Each problem said with its page or component ("HomePage › Collection not set in backend query for Column"), for
/// the export's report; the editor lists them at their widget (`widget_errors`).
pub fn project_errors(project: &Project) -> Vec<String> {
    widget_errors(project).into_iter().map(|(owner, _, message)| {
        let name = project.page(owner).map(|pg| pg.name.clone()).or_else(|| project.component(owner).map(|c| c.name.clone())).unwrap_or_default();
        format!("{name} › {message}")
    }).collect()
}

/// The widgets' problems with their page or component and widget ids: FlutterFlow's messages, which name the widget
/// ("Collection not set in backend query for Column", 7.2.41 pp+0xd79a0; seen: shots/chasse-bugs/ff/C10). They were
/// "Column: Select an existing data source.", which didn't say which of a project's Columns.
pub fn widget_errors(project: &Project) -> Vec<(u64, u64, String)> {
    let mut errors = vec![];
    let owners = project.owned_roots().into_iter();
    for (owner, root) in owners {
        root.walk(&mut |node| errors.extend(node_errors(project, node).into_iter().map(|e| (owner, node.id, e))));
    }
    errors
}

/// A widget's problems.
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
        // FlutterFlow's messages for the source of each kind of query (pp+0xd79a0…, "API call not found", "SQLite
        // query not found", "Table is not properly set in database query for …").
        let source_error = match query.kind {
            _ if sourced => None,
            QueryKind::Collection | QueryKind::Document if query.source.trim().is_empty() => Some(format!("Collection not set in backend query for {name}")),
            QueryKind::Collection | QueryKind::Document => Some(format!("Non-existent Collection specified in backend query for {name}")),
            QueryKind::Api => Some("API call not found".to_string()),
            QueryKind::Supabase => Some(format!("Table is not properly set in database query for {name}")),
            QueryKind::Sqlite => Some("SQLite query not found".to_string()),
            QueryKind::Algolia => Some(format!("{name}: Select an existing data source.")),
        };
        errors.extend(source_error);
        errors.extend(query_errors(project,query).into_iter().filter(|e| e != SOURCE_HINT).map(|error|format!("{name}: {error}")));
    }
    if let Some(dynamic) = &node.inspector.dynamic {
        // FlutterFlow's two messages (pp+0xd7980, pp+0xd7990).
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
    // An action's widget (Validate Form's Form, Set Form Field's field…): the copy's own when it was copied with it,
    // as FlutterFlow's paste and Duplicate (shots/chasse-bugs/ff2, D1); a widget outside the copy stays the original.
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

/// One field of the State Management draft (rubriques20261114/orig/02-page-tabs): the variable,
/// whether a type was chosen ("Select type" until then), the card open, the list editor open.
#[derive(Clone, PartialEq)]
pub struct DraftField { pub var: Variable, pub typed: bool, pub open: bool, pub list_open: bool }

#[derive(Clone, Default)]
pub struct StateDraft { pub owner: u64, pub fields: Vec<DraftField>, pub type_menu: Option<usize>, pub focus: Option<usize> }

/// The type's label as the original's cards show it ("List < String >").
pub fn state_type_label(v: &Variable) -> String {
    let base = match v.ty { VarType::DataType | VarType::Enum | VarType::CustomClass if !v.data_type.is_empty() => v.data_type.clone(), ty => ty.label().to_string() };
    if v.is_list { format!("List < {base} >") } else { base }
}

/// The advanced semantic properties the original lists, in order (orig/10-documentation/04-06):
/// a switch, a text field, or a short (half-width) field.
pub const SEMANTIC_PROPERTIES: &[(&str, u8)] = &[
    ("Is Container", 0), ("Is Image", 0), ("Is Button", 0), ("Is Heading", 0), ("Explicit Child Nodes", 0), ("Exclude Semantics", 0),
    ("Merge Semantics", 0), ("Is Live Region", 0), ("Hint Text", 1), ("Tooltip Text", 1), ("On Tap Hint", 1), ("On Long Press Hint", 1),
    ("Ordinal Sort Key", 2), ("Value", 1), ("Enabled", 0), ("On Tap Action", 0), ("Checked", 0), ("Selected", 0), ("Toggled", 0), ("Is Link", 0),
    ("Is Text Field", 0), ("Is Slider", 0), ("Increased Value", 1), ("Decreased Value", 1), ("Is Keyboard Key", 0), ("Read Only", 0),
    ("Obscured", 0), ("Multiline", 0), ("Focusable", 0), ("Focused", 0), ("Hidden", 0), ("Names Route", 0), ("Scopes Route", 0),
    ("In Mutually Exclusive Group", 0), ("Block User Actions", 0), ("Mixed", 0), ("Link URL", 1), ("Heading Level", 2), ("Max Value Length", 2),
    ("Current Value Length", 2), ("Identifier", 1), ("On Tap Hint ", 1), ("On Long Press Hint ", 1),
];
/// The semantic roles (orig/10-documentation/07-09).
pub const SEMANTIC_ROLES: &[&str] = &["None", "Main", "Navigation", "Region", "Complementary", "Content Info", "Form", "Dialog", "Alert Dialog", "Alert", "Status", "List", "Tab Panel", "Loading Spinner"];

/// A semantic property's key among the widget fields.
pub fn semantic_key(name: &str) -> String { format!("sem_{}", name.trim().to_lowercase().replace(' ', "_")) }

/// _missingSemanticLabelWarning (0x13fa3c8) when _nodeMissingSemanticLabel (0x13fa4ac) holds.
pub fn missing_semantic_label_warning(project: &crate::core::model::Project, n: &Node) -> Option<String> {
    let on = setting::a11y::SEMANTIC_WARNINGS.on(project);
    let acts = n.flows.iter().any(|f| matches!(f.trigger, Trigger::OnTap | Trigger::OnLongPress) && !f.actions.is_empty());
    (on && acts && !matches!(n.kind, Kind::Button | Kind::IconButton) && n.inspector.semantic_label.trim().is_empty())
        .then(|| format!("{} has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget.", n.display_name()))
}

pub fn additional_supported(kind: Kind) -> bool {
    // The original shows the section on these too (right/strips: AspectRatio, Badge, Barcode, Blur,
    // Carousel, Checkbox, ConditionalBuilder, Draggable, Expandable, Flex, FlippableCard,
    // IconButton, LottieAnimation, Markdown, MouseRegion, ProgressBar, RatingBar, RichText,
    // RiveAnimation, Signature, Slider, StaggeredView, StickyHeader, Switch, TextField,
    // ToggleIcon, Transform).
    matches!(kind, Kind::Text | Kind::Container | Kind::Card | Kind::Image | Kind::CircleImage | Kind::Icon |
        Kind::Row | Kind::Column | Kind::Stack | Kind::ListView | Kind::GridView | Kind::Wrap | Kind::Divider | Kind::VerticalDivider | Kind::Spacer
        | Kind::AspectRatio | Kind::Badge | Kind::Barcode | Kind::DragTarget | Kind::Blur | Kind::Carousel | Kind::Checkbox | Kind::ConditionalBuilder
        | Kind::Draggable | Kind::Expandable | Kind::Flex | Kind::FlippableCard | Kind::IconButton | Kind::LottieAnimation | Kind::Markdown
        | Kind::MouseRegion | Kind::ProgressBar | Kind::RatingBar | Kind::RichText | Kind::RiveAnimation | Kind::Signature | Kind::Slider
        | Kind::StaggeredView | Kind::Form | Kind::StickyHeader | Kind::Switch | Kind::TextField | Kind::ToggleIcon | Kind::Transform | Kind::SlidableListTile | Kind::ListTile | Kind::PageView | Kind::PinCode | Kind::TabBar | Kind::CheckboxListTile | Kind::SwitchListTile | Kind::Tooltip
        // widgets/flutterflow/44-shaderwrapper, 45-shaderfill.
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
        // TextField's (crate::widget::text_field).
        if prefix=="special" {
            // A special field set from a variable writes the variable (a TextField's Cursor Color ⚙).
            if input.variable.is_some() && key=="cursorColor" { arguments.push(format!("{key}: {},", input_dart(input,project))); continue; }
            if let Some(argument)=crate::widget::text_field::special_argument(key,&input.value,&mut code) { arguments.push(argument); }
            continue;
        }
        if prefix=="list" { if !input.value.is_empty() { arguments.push(format!("{key}: [{}],", input.value)); } continue; }
        if !options.is_empty() && input.value.is_empty() { continue; }
        if key=="maxLength"&&input.variable.is_none()&&input.value=="0"{continue;}
        // ScrollablePositionedList has no `primary` argument (crate::widget::list_view).
        if crate::widget::list_view::advanced_left_out(key,&code){continue;}
        // Row, Column and Flex write Main Axis Size themselves (crate::widget::flex): adding it here wrote it twice.
        if key=="mainAxisSize"&&matches!(node.kind,Kind::Row|Kind::Column|Kind::Flex){continue;}
        // A GridView writes Axis, Shrink Wrap, Primary and Scroll Physics itself when set (crate::widget::grid_view).
        if node.kind==Kind::GridView&&crate::widget::grid_view::writes_field(project,node,key){continue;}
        let value=if !options.is_empty(){
            if !options.iter().any(|o| o.split('|').next()==Some(input.value.as_str())){continue;}
            if prefix=="constructor"{if input.value=="Default"{continue;}format!("const {}()",input.value)}else{format!("{prefix}.{}",input.value)}
        }else{input_dart(input,project)};
        // A ListView writes `primary: false,` and `scrollDirection: Axis.vertical,` itself (crate::widget::list_view).
        let default=match key {"mainAxisSize"=>Some("MainAxisSize.max"),"shrinkWrap"=>Some("true"),_ if node.kind==Kind::ListView=>crate::widget::list_view::written_default(key),_=>None};
        if let Some(default)=default{let old=format!("{key}: {default},");if code.contains(&old){code=code.replacen(&old,&format!("{key}: {value},"),1);continue;}}
        arguments.push(format!("{key}: {value},"));
    }
    if node.kind==Kind::TextField{crate::widget::text_field::join_formatters(&mut arguments);}
    if arguments.is_empty(){code}
    // TextField uses TextFormField (crate::widget::text_field::insert_advanced).
    else if node.kind==Kind::TextField{crate::widget::text_field::insert_advanced(&code,node.id,&arguments.join("\n"))}
    else{insert_additional(&code,node.kind,&arguments.join("\n"))}
}

pub fn insert_additional(code: &str, kind: Kind, arguments: &str) -> String {
    let constructor = match kind {
        Kind::Image | Kind::CircleImage => "Image.", Kind::VerticalDivider => "VerticalDivider(",
        Kind::ListView => crate::widget::list_view::constructor(code),
        // An Expandable's code is a Container around its ExpandablePanel.
        Kind::Expandable => "ExpandablePanel(",
        _ => kind.dart_name(),
    };
    // A Text's constructor is Text, AutoSizeText or GradientText, maybe inside a SelectionArea or an
    // AnimatedDefaultTextStyle: the first one standing as a word (not the "Text" of "TextStyle").
    let found = if kind == Kind::Text {
        code.match_indices("Text(").map(|(i, _)| i)
            .find(|&i| { let before = &code[..i]; before.is_empty() || before.ends_with("AutoSize") || before.ends_with("Gradient") || !before.ends_with(|c: char| c.is_alphanumeric() || c == '_') })
            .map(|i| i + "Text".len())
    } else if kind == Kind::StaggeredView {
        // A StaggeredView's MasonryGridView comes after its children (`final children = …; return
        // MasonryGridView.count(…)`): the last one is its own.
        code.rfind("MasonryGridView.count(").map(|start| start + "MasonryGridView.count".len())
    } else {
        code.find(constructor).and_then(|start| code[start..].find('(').map(|i|start+i))
    };
    let Some(start) = found else { return code.into() };
    // Before its child (`child:` / `children:` written last, as Dart wants them: sort_child_properties_last).
    match child_argument(code, start) {
        Some(at) => {
            // At the child's indentation when it starts its line.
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

/// Where the last argument of the call whose parenthesis is at `open` starts in `code`, when it is its `child:` or
/// `children:` (strings skipped, nested brackets counted).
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

/// The index of the parenthesis closing the one at `open` in `code` (strings skipped).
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

/// `arguments` on their own lines before the parenthesis closing the one at `open`.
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

/// A generated child (or table cell) with the list item's values in place of its
/// Generated Dynamic Children bindings.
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
        // The item passed to a component (VocoStar UserLibrary's media cards) and read by a list inside it (onboard02's
        // answers of each question): each copy gets its own item.
        n.inspector.component_arguments.values_mut().filter_map(|input| input.variable.as_deref_mut()).for_each(item);
        if let Some(list) = n.inspector.dynamic.as_mut().and_then(|d| d.value.as_mut()) {
            list.args.values_mut().filter_map(|input| input.variable.as_deref_mut()).for_each(item);
        }
    });
    child
}

/// The builder repeats a generated table's first header and cell once per column, each with that
/// column's "Dynamic Column Index" (FFPaginatedDataTableClass builder 0xb6b608).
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
    // getAnimationEffectDefaults (0x1610460), isInSelector=false. The selector
    // demo has different values; it is not the saved effect's default.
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
// Original ffValueDegreesToRadians, 0x1e369c / PP+0x3ff10. Exported to Dart.
pub const RADIANS_PER_DEGREE: f64 = 0.017453292519943295;

pub fn curve(curve: &str, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    // kCurveNameToCurveMap (0x4ecca8). Solve cubic x before evaluating y;
    // applying a polynomial directly to time does not match Flutter's Cubic.
    let cubic = |x1: f32, x2: f32| {
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..24 {
            let u = (lo + hi) * 0.5;
            let x = 3.0*(1.0-u).powi(2)*u*x1 + 3.0*(1.0-u)*u*u*x2 + u.powi(3);
            // Flutter Cubic's stopping criterion is an x error below 0.001.
            // A more precise solve visibly disagrees near the steep Quint bend.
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

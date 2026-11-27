//! The code of a widget tree (`Gen`): each widget's own code comes from its registry entry (crate::widget::WidgetSpec::code);
//! here are the wrappers common to every widget (query, animation, opacity, keys, semantics, visibility, Expanded,
//! bound size, focus, gestures, alignment, padding), the children lists and the callbacks.

use super::*;

/// generateFocusBorderProps (0x1fb7e4) for FullFocusIndicator: `border:` (Border.all, or
/// FlutterFlowStyledBorder for a dotted / dashed / dash-dotted style, 0x1fbf70), `borderRadius:` and
/// `padding:`; unset width or colour are left out.
pub fn focus_border_props(n: &Names, f: &crate::editor::property::inspector::FocusBorder) -> Vec<String> {
    focus_border_props_named(n, f, "border", "borderRadius", "padding")
}

/// generateFocusBorderProps with its borderPropName / radiusPropName / paddingPropName.
pub fn focus_border_props_named(n: &Names, f: &crate::editor::property::inspector::FocusBorder, border: &str, radius: &str, padding: &str) -> Vec<String> {
    let mut side = Vec::new();
    if f.color != ColorRef::None { side.push(format!("color: {}", color(&f.color))); }
    if let Some(w) = f.width { side.push(format!("width: {}", crate::render::shaders::dart_double(w as f64))); }
    let mut out = Vec::new();
    if f.style.styled() {
        let mut parts = vec![format!("side: BorderSide({})", side.join(", ")), format!("style: {}.{}", n.dash_style, f.style.dash_name())];
        if let Some(l) = f.dash_length.filter(|_| f.style != crate::editor::property::inspector::FocusBorderStyle::Dotted) { parts.push(format!("dashLength: {}", crate::render::shaders::dart_double(l as f64))); }
        if let Some(g) = f.dash_gap { parts.push(format!("dashGap: {}", crate::render::shaders::dart_double(g as f64))); }
        out.push(format!("{border}: {}({}),", n.styled_border, parts.join(", ")));
    } else {
        out.push(format!("{border}: Border.all({}),", side.join(", ")));
    }
    out.push(format!("{radius}: BorderRadius.circular({}),", crate::render::shaders::dart_double(f.radius as f64)));
    if f.padding > 0.0 { out.push(format!("{padding}: EdgeInsets.all({}),", crate::render::shaders::dart_double(f.padding as f64))); }
    out
}

/// Whether a widget under `root` shows a focus border.
pub fn uses_focus_border(root: &Node) -> bool {
    root.any(&|n| crate::editor::property::inspector::shows_focus_border(n))
}

pub(crate) struct Gen<'a> {
    pub(crate) project: &'a Project,
    pub(crate) out: String,
    /// In cells: a callback's body is written on a generator of its own (`callback_body`, from code that only reads
    /// this one), whose imports and use of the app state come back here.
    pub(crate) uses_state: std::cell::Cell<bool>,
    /// Imports the code written so far needs, declared where it is built (crate::core::dart::Call::imports).
    pub(crate) imports: std::cell::RefCell<std::collections::BTreeSet<&'static str>>,
    /// The names of the exported code, in the project's code style.
    pub(crate) names: &'static Names,
    /// The page whose file is being written (the form actions reach the fields of their page).
    pub(crate) page: Option<u64>,
    /// The component whose file is being written (Execute Callback calls its Action parameters).
    pub(crate) component: Option<u64>,
    /// Set while the app's action blocks are written (lib/actions/action_blocks.dart): no widget state there.
    pub(crate) in_action_block: bool,
    /// The numbered outputs of the flow being written (crate::action::numbered_outputs), keyed by the call's address;
    /// None outside a flow.
    pub(crate) output_names: Option<std::collections::HashMap<usize, String>>,
    /// Set while a page's or component's file is written in the standard style: each widget's code starts with a
    /// mark, `/*@node <id>*/`, which crate::export::codegen::widget_rules reads (to cut a big build into named widgets) and
    /// takes out.
    pub(crate) mark_nodes: bool,
}

/// A scrollable's controller kept in the page state: its own ScrollController, disposed
/// with the page (scrollableInitStateCode 0x496a74 / scrollableDisposeCode 0x496990; the
/// page's PrimaryScrollController is only used when an app bar needs it, not modelled).
pub(crate) fn scroll_controller(id: u64) -> String {
    format!("_scrollControllers['{id}'] ??= ScrollController()")
}

impl<'a> Gen<'a> {
    pub(crate) fn new(project: &'a Project) -> Self {
        Gen {
            project,
            out: String::new(),
            uses_state: Default::default(),
            imports: Default::default(),
            names: &Names::STANDARD,
            page: None,
            component: None,
            in_action_block: false,
            output_names: None,
            mark_nodes: false,
        }
    }

    /// A generator of its own for a part of this one's code (a callback's body): the same page or component, action
    /// block and flow.
    pub(crate) fn child(&self) -> Gen<'a> {
        Gen { page: self.page, component: self.component, in_action_block: self.in_action_block, output_names: self.output_names.clone(), mark_nodes: self.mark_nodes, ..Gen::new(self.project) }
    }

    /// Whether an app state update is followed by `safeSetState(() {})`, which rebuilds the page. The page (lot 4i) is
    /// rebuilt by the values it selects (`context.select`, lot 4b), and the update says nothing
    /// more, so that a page with no state of its own can be a StatelessWidget; unless the page shows a Custom Widget,
    /// whose code may read the state itself (`AppState.instance`) and only shows the change when the page is rebuilt.
    pub(crate) fn rebuilds_after_app_state(&self) -> bool {
        // An action block has no widget to rebuild (its function takes only the context).
        !self.in_action_block && self.root().is_none_or(|root| root.any(&|n| n.kind == Kind::CustomWidget))
    }

    /// The root of the page or component whose code is being written.
    pub(crate) fn root(&self) -> Option<&'a Node> {
        let project: &'a Project = self.project;
        self.page.and_then(|id| project.page(id)).map(|p| &p.root)
            .or_else(|| self.component.and_then(|id| project.component(id)).map(|c| &c.root))
    }

    pub(crate) fn text(&self, value: &str) -> String { crate::localization::expression(self.project, value) }

    pub(crate) fn bound_text(&self, p: &WidgetProps, key: &str, value: &str) -> String {
        // The value's type: the variable's when it is read as it is (an import may have typed the binding String for a
        // DateTime parameter, or left it unset), else the binding's.
        let known = p.bindings.get(key).and_then(|b| match b.operation.as_str() {
            // Media paths are text in Dart.
            "" => crate::core::bindings::declared(self.project, b).map(|v| match v.ty {
                VarType::ImagePath | VarType::VideoPath | VarType::AudioPath => (VarType::String, v.is_list),
                t => (t, v.is_list),
            }),
            "Number of Items" => Some((VarType::Integer, false)),
            "Is Set and Not Empty" => Some((VarType::Boolean, false)),
            _ => None,
        }.or(b.ty.map(|t| (t, false))));
        match crate::core::bindings::dart_value(self.project, p, key) {
            // A text showing a value that isn't text (a date, a number, a list) writes it as text (VocoStar's
            // `Text((widget.createdAt ?? DateTime.now()))`, a DateTime parameter with no type on its binding, didn't
            // compile).
            Some(v) if known.is_some_and(|(t, list)| t != VarType::String || list) => format!("({v}).toString()"),
            Some(v) => v,
            None => self.text(value),
        }
    }

    pub(crate) fn bound_color(&self, p: &WidgetProps, key: &str, value: &ColorRef) -> String {
        crate::core::bindings::dart_value(self.project, p, key).unwrap_or_else(|| color(value))
    }

    pub(crate) fn number<T: std::fmt::Display>(&self, p: &WidgetProps, key: &str, value: T) -> crate::core::bindings::Number<T> {
        crate::core::bindings::number(self.project, p, key, value)
    }

    pub(crate) fn integer<T: std::fmt::Display>(&self, p: &WidgetProps, key: &str, value: T) -> String {
        crate::core::bindings::dart_value(self.project, p, key).map(|v| format!("({v}).toInt()")).unwrap_or_else(|| value.to_string())
    }

    pub(crate) fn dimension(&self, p: &WidgetProps, key: &str, mode: SizeMode, value: f32) -> Option<String> {
        if p.bindings.contains_key(key) { Some(self.number(p, key, value).to_string()) }
        // The size pair's % mode (right panel): a share of the screen.
        else if mode == SizeMode::Fixed && p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
            Some(format!("MediaQuery.sizeOf(context).{key} * {:.2}", value / 100.0))
        }
        else { dim(mode, value) }
    }

    /// Write a call built as a tree (crate::core::dart).
    pub(crate) fn call(&mut self, c: &crate::core::dart::Call, ind: usize) {
        self.imports.borrow_mut().extend(c.all_imports());
        let mut lines = vec![];
        c.lines(ind, &mut lines);
        for (i, l) in lines {
            self.line(i, &l);
        }
    }

    pub(crate) fn line(&mut self, ind: usize, s: &str) {
        for _ in 0..ind {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    pub(crate) fn node(&mut self, n: &Node, ind: usize) {
        self.node_inner(n, ind, true);
    }

    /// Whether the widget `id` is a child of a Row, Column or Flex (where Expanded / Flexible apply); a widget the
    /// project doesn't hold (one the generator makes) keeps its wrapper.
    fn in_flex(&self, id: u64) -> bool {
        let roots = self.project.roots().into_iter();
        for root in roots {
            if let Some((parent, _)) = root.parent_of(id) {
                return root.find(parent).is_none_or(|p| matches!(p.kind, Kind::Row | Kind::Column | Kind::Flex));
            }
            if root.id == id { return true; }
        }
        true
    }

    fn visibility_condition(&self, n: &Node) -> Option<String> {
        let mut conditions = vec![];
        if let Some(value) = crate::core::bindings::dart_value(self.project, &n.props, "visible") { conditions.push(value); }
        else if !n.props.visible { return Some("false".into()); }
        if !n.props.visible_if.is_empty() {
            // A Boolean parameter of the component the widget is in (an import keeps its name): `widget.job`, not
            // `job`, which isn't defined in the component's state (VocoStar CardCloneList didn't compile).
            let parameter = self.project.components.iter().find(|c| c.root.find(n.id).is_some())
                .and_then(|c| c.root.inspector.component_parameters.iter().find(|v| v.name == n.props.visible_if && v.ty == VarType::Boolean && !v.is_list));
            // A parameter of the page the widget is on (SoftHouse's Agendamento reads « agendaEmpresa », a condition the
            // import couldn't say): set; a name nothing declares (Treads' « condition »): as the builder last showed it,
            // hidden (the import keeps the name only for a most recent value of false). Either was a bare name that
            // didn't compile.
            let name = &n.props.visible_if;
            let page = self.page.and_then(|id| self.project.page(id));
            let page_param = page.and_then(|p| p.params.iter().find(|v| v.name == *name));
            // Only a bare name can name nothing: a custom function's call (`fn:{…}`, Medica's sameValue) or a field
            // (`a.b`) is written as such.
            let bare = name.chars().all(|c| c.is_alphanumeric() || c == '_');
            let declared = !bare || self.project.app_state.iter().chain(&self.project.constants).any(|v| v.name == *name)
                || page.is_some_and(|p| p.state.iter().any(|v| v.name == *name))
                || self.project.components.iter().find(|c| c.root.find(n.id).is_some()).is_some_and(|c| c.root.inspector.component_state.iter().any(|v| v.name == *name));
            conditions.push(match (parameter, page_param) {
                (Some(v), _) => format!("(widget.{} ?? false)", crate::export::codegen::camel(&v.name)),
                (None, Some(v)) => format!("(widget.{} != null)", crate::export::codegen::camel(&v.name)),
                (None, None) if declared => crate::editor::code::custom::value_dart(&format!("{{{{{name}}}}}"), &Default::default(), self.project),
                (None, None) => "false".into(),
            });
        }
        if !n.props.responsive_visibility.all() {
            conditions.push(n.props.responsive_visibility.dart());
        }
        (!conditions.is_empty()).then(|| conditions.join(" && "))
    }

    pub(crate) fn collection_node(&mut self, n: &Node, ind: usize) {
        // Filter before divide(): hidden children must not leave empty spacing.
        if let Some(condition) = self.visibility_condition(n) {
            self.line(ind, &format!("if ({condition})"));
        }
        self.node_inner(n, ind, false);
    }

    fn node_inner(&mut self, n: &Node, ind: usize, check_visibility: bool) {
        // A Custom Widget's (a component instance's) flows connected to its callbacks (crate::widget::custom_widget) aren't gestures.
        let callbacks = crate::widget::custom_widget::callback_triggers(self.project, n);
        let own = crate::widget::own_wrappers(n.kind);
        let tap: Option<Vec<Action>> = n
            .flows
            .iter()
            .find(|f| f.trigger == Trigger::OnTap && !callbacks.contains(&f.trigger) && !f.actions.is_empty() && !own.tap)
            .map(|f| f.actions.clone());
        let base = ind;
        let mut ind = ind;
        // Expanded / Flexible first, the direct child of its Row, Column or Flex (only a Visibility may stand around
        // it): written inside an animation (FadeTransition), an Opacity, a Semantics or a backend query it was
        // Flutter's « Incorrect use of ParentDataWidget » (VocoStar onboard05's animated Text). Elsewhere (a
        // ListView's child, an import's « expandedType: EXPANDED » under a list) it isn't written: the canvas, as
        // Flutter's layout, ignores it there (VocoStar SettingsSupport, UserPlayerMedia).
        let flexed = (n.props.flex > 0 || n.props.bindings.contains_key("flex")) && !own.flex && self.in_flex(n.id);
        let mut visibility = check_visibility.then(|| self.visibility_condition(n)).flatten();
        if flexed {
            if let Some(cond) = visibility.take() {
                self.line(ind, &format!("Visibility(visible: {cond}, child:"));
                ind += 1;
            }
            let wrapper = if n.props.flexible { "Flexible" } else { "Expanded" };
            self.line(ind, &format!("{wrapper}(flex: {}, child:", self.integer(&n.props, "flex", n.props.flex)));
            ind += 1;
        }
        if self.mark_nodes {
            self.line(ind, &format!("/*@node {}*/", n.id));
        }
        if let Some(query) = &n.inspector.backend {
            let values = crate::editor::property::inspector_export::query_values(query, self.project);
            let cache_name=if query.cache.enabled&&!query.cache.name.is_empty(){format!("{:?}:{}:{}",query.kind,query.source,query.cache.name)}else{format!("{}:{:?}:{}",n.id,query.kind,query.source)};
            // A request the Refresh Database Request action refreshes: its count is part of its key (crate::action::export).
            if crate::action::export::targets(self.project, &["refresh_database_request"]).contains(&n.id) {
                self.line(ind, &format!("{}(requestKey: '${{{}({}, {values}, this, {})}}:${{{}['{}'] ?? 0}}',",self.names.backend_query,self.names.query_request_key,state_literal(VarType::String,&cache_name),query.cache.scope == "App Level", self.names.backend_refreshes, n.id));
            } else {
                self.line(ind, &format!("{}(requestKey: {}({}, {values}, this, {}),",self.names.backend_query,self.names.query_request_key,state_literal(VarType::String,&cache_name),query.cache.scope == "App Level"));
            }
            self.line(ind + 1, &format!("stream: (limit) => {}('{}', {values}, limit),", self.names.backend_stream, n.id));
            self.line(ind + 1, &format!("cache: {}, overrideCache: {} == true, hideIfEmpty: {}, pageSize: {}, maxItems: {},", query.cache.enabled, crate::editor::property::inspector::input_dart(&query.cache.override_cache, self.project), query.hide_if_empty,
                if query.infinite_scroll { query.effective_page_size() } else { 0 }, query.limit));
            self.line(ind + 1, &format!("loading: {},", crate::editor::property::inspector_export::query_widget(&query.loading,self.project,true)));
            if query.show_empty { self.line(ind + 1, &format!("empty: {},", crate::editor::property::inspector_export::query_widget(&query.empty,self.project,false))); }
            // On Data Change: its actions after each new result.
            if let Some(flow) = n.flows.iter().find(|f| f.trigger == Trigger::OnDataChange && !f.actions.is_empty()) {
                self.line(ind + 1, &format!("onData: (query{}) async {{", n.id));
                self.actions(ind + 2, &flow.actions);
                self.line(ind + 1, "},");
            }
            self.line(ind + 1, &format!("builder: (context, query{}) =>",n.id));
            ind += 1;
        }
        if !n.animations.is_empty() {
            self.line(ind, &format!("{}(id: '{}', {} child:", self.names.animated_widget, n.id, crate::editor::property::inspector_export::animation_groups(n,self.project)));
            ind += 1;
        }
        for line in n.inspector.documentation.lines() { self.line(ind, &format!("// {line}")); }
        if let Some(open) = crate::editor::property::opacity::dart_open(&n.props.opacity, self.project) {
            self.line(ind, &open);
            ind += 1;
        }
        // A step of a walkthrough: its key, which the walkthrough points at (crate::action::export).
        if crate::action::export::is_walkthrough_target(self.project, n.id) {
            self.line(ind, &format!("KeyedSubtree(key: {}('{}'), child:", self.names.walkthrough_key, n.id));
            ind += 1;
        }
        if !n.inspector.testing_key.is_empty() {
            self.line(ind, &format!("KeyedSubtree(key: ValueKey({}), child:", state_literal(VarType::String, &n.inspector.testing_key)));
            ind += 1;
        }
        if !n.inspector.semantic_label.is_empty() || n.inspector.exclude_semantics {
            self.line(ind, &format!("Semantics(label: {}, excludeSemantics: {}, child:", state_literal(VarType::String, &n.inspector.semantic_label), n.inspector.exclude_semantics));
            ind += 1;
        }
        if let Some(cond) = visibility {
            self.line(ind, &format!("Visibility(visible: {cond}, child:"));
            ind += 1;
        }
        // A size bound to a variable, in a SizedBox around the widget unless the widget writes it itself.
        let (own_width, own_height) = crate::widget::own_bound_size(n.kind);
        let bound_width = n.props.bindings.contains_key("width") && !own_width;
        let bound_height = n.props.bindings.contains_key("height") && !own_height;
        if bound_width || bound_height {
            let width = bound_width.then(|| self.number(&n.props, "width", n.props.width).to_string()).unwrap_or_else(|| "null".into());
            let height = bound_height.then(|| self.number(&n.props, "height", n.props.height).to_string()).unwrap_or_else(|| "null".into());
            self.line(ind, &format!("SizedBox(width: {width}, height: {height}, child:"));
            ind += 1;
        }
        // wrapInDisabledState (0x18b50c): "Exclude Focus" takes the widget out of keyboard focus
        // and disables its semantics while the condition holds.
        if crate::editor::property::inspector::allow_focus_border(n) {
            let exclude = crate::core::bindings::dart_value(self.project, &n.props, "exclude_focus")
                .or_else(|| n.inspector.exclude_focus.then(|| "true".to_string()));
            if let Some(cond) = exclude {
                self.line(ind, &format!("ExcludeFocus(excluding: {cond}, child: Semantics(enabled: !({cond}), child:"));
                ind += 2;
            }
            // wrapInFocusTraversalWidget (0x1faad4): an order above 0, then the traversal group.
            if let Some(order) = n.inspector.focus_order.filter(|o| *o > 0.0) {
                self.line(ind, &format!("FocusTraversalOrder(order: NumericFocusOrder({}), child:", crate::render::shaders::dart_double(order as f64)));
                ind += 1;
            }
            if n.inspector.focus_traversal_group {
                self.line(ind, "FocusTraversalGroup(policy: OrderedTraversalPolicy(), child:");
                ind += 1;
            }
        }
        let has_other_gestures=n.flows.iter().any(|f|matches!(f.trigger,Trigger::OnDoubleTap|Trigger::OnLongPress)&&!f.actions.is_empty()&&!callbacks.contains(&f.trigger));
        // wrapWithFocusIndicator (0x1fb460): with a focus border the tap wrapper is a FullFocusIndicator.
        let focus = (crate::editor::property::inspector::shows_focus_border(n) && !own.focus_border).then(|| n.inspector.focus_border.clone()).flatten();
        if tap.is_some()||has_other_gestures {
            self.line(ind, &if focus.is_some() { format!("{}(", self.names.focus_indicator) } else { "InkWell(".into() });
            if let Some(acts)=&tap {
                self.line(ind + 1, "onTap: () async {");
                self.actions(ind + 2, acts);
                self.line(ind + 1, "},");
            }
            for (trigger, callback) in [(Trigger::OnDoubleTap,"onDoubleTap"),(Trigger::OnLongPress,"onLongPress")] {
                if let Some(flow)=n.flows.iter().find(|f| f.trigger==trigger && !f.actions.is_empty() && !callbacks.contains(&trigger)) {
                    self.line(ind+1,&format!("{callback}: () async {{")); self.actions(ind+2,&flow.actions); self.line(ind+1,"},");
                }
            }
            if let Some(f) = &focus {
                for line in focus_border_props(self.names, f) {
                    self.line(ind + 1, &line);
                }
            }
            self.line(ind + 1, "child:");
            ind += 1;
        } else if let Some(f) = focus.as_ref().filter(|_| own.focus_indicator) {
            // ButtonCodeGen (0x41f93c): the button keeps its onPressed; the indicator only draws the
            // border while the button has keyboard focus.
            self.line(ind, &format!("{}(", self.names.focus_indicator));
            for line in focus_border_props(self.names, f) {
                self.line(ind + 1, &line);
            }
            self.line(ind + 1, "child:");
            ind += 1;
        }
        // On Shortcut Press: its keys bound to its actions around the widget, which takes the keyboard's focus to get
        // them (crate::action::shortcuts).
        let shortcuts: Vec<(Vec<u64>, &ActionFlow)> = n.flows.iter().filter_map(|f| match f.trigger {
            Trigger::OnShortcut(i) if !f.actions.is_empty() => Some((crate::action::shortcuts::keys(n, i), f)).filter(|(k, _)| !k.is_empty()),
            _ => None,
        }).collect();
        if !shortcuts.is_empty() {
            self.line(ind, "CallbackShortcuts(");
            self.line(ind + 1, "bindings: {");
            for (keys, flow) in shortcuts {
                self.line(ind + 2, &format!("{}: () async {{", crate::action::shortcuts::dart_activator(&keys)));
                self.actions(ind + 3, &flow.actions);
                self.line(ind + 2, "},");
            }
            self.line(ind + 1, "},");
            self.line(ind + 1, "child:");
            ind += 1;
            self.line(ind, "Focus(autofocus: true, child:");
            ind += 1;
        }
        // The finer gestures (On Tap Down… On Pan Update): a GestureDetector around it, the gesture's details given to
        // its actions.
        let gestures: Vec<_> = Trigger::GESTURES.iter().filter_map(|(t, callback, arg)| n.flows.iter().find(|f| f.trigger == *t && !f.actions.is_empty()).map(|f| (*callback, *arg, f))).collect();
        if !gestures.is_empty() {
            self.line(ind, "GestureDetector(");
            for (callback, arg, flow) in gestures {
                self.line(ind + 1, &format!("{callback}: ({arg}) async {{"));
                let start = self.out.len();
                self.actions(ind + 2, &flow.actions);
                // The gesture's values the flow reads, under FlutterFlow's names (its action inputs).
                let body = self.out.split_off(start);
                for line in gesture_inputs(callback, &body) { self.line(ind + 2, &line); }
                self.out.push_str(&body);
                self.line(ind + 1, "},");
            }
            self.line(ind + 1, "child:");
            ind += 1;
        }
        // On Pull To Refresh: a RefreshIndicator around the scrollable.
        if let Some(flow) = n.flows.iter().find(|f| f.trigger == Trigger::OnPullToRefresh && !f.actions.is_empty()) {
            self.line(ind, "RefreshIndicator(");
            self.line(ind + 1, "onRefresh: () async {");
            self.actions(ind + 2, &flow.actions);
            self.line(ind + 1, "},");
            self.line(ind + 1, "child:");
            ind += 1;
        }
        // The widget's own alignment: an Align around it, outside its padding (as FlutterFlow writes it).
        if let Some((x, y)) = crate::render::align_self(n) {
            self.line(ind, &format!("Align(alignment: AlignmentDirectional({x:.1}, {y:.1}), child:"));
            ind += 1;
        }
        if n.props.padding != [0.0; 4] && !own.padding {
            self.line(ind, &format!("Padding(padding: {}, child:", edge(&n.props.padding)));
            ind += 1;
        }
        // A Button's padding around it (its `padding` is FullButtonOptions' own).
        if let Some(outer) = crate::widget::outer_padding(n) {
            self.line(ind, &format!("Padding(padding: {}, child:", edge(&outer)));
            ind += 1;
        }
        // A Custom Widget's Enforce Width and Height (crate::widget::custom_widget).
        if let Some(line) = crate::widget::custom_widget::enforced_size(self, n) {
            self.line(ind, &line);
            ind += 1;
        }
        let widget_start = self.out.len();
        self.widget(n, ind);
        let generated = self.out.split_off(widget_start);
        self.out.push_str(&crate::editor::property::inspector::apply_advanced(&self.widget_callbacks(n,&generated),n,self.project));
        if !n.inspector.additional_properties.trim().is_empty() && crate::editor::property::inspector::additional_errors(n.kind, &n.inspector.additional_properties).is_empty() {
            let original = self.out.split_off(widget_start);
            self.out.push_str(&crate::widget::insert_additional(&original, n));
        }
        while ind > base {
            ind -= 1;
            self.line(ind, "),");
        }
    }

    /// The body of a callback (`variable` set to the new value, kept in `_values`; the actions of `triggers`, On
    /// Toggled On / Off under their test), written at the margin on a generator of its own.
    pub(crate) fn callback_body(&self, n:&Node, triggers:&[Trigger], variable:&str) -> String {
        let mut g=self.child();
        if !variable.is_empty() {g.line(0,&format!("safeSetState(() {{ _values['{}'] = {variable}; }});",n.id));}
        for flow in &n.flows {if triggers.contains(&flow.trigger) {
            let conditional=match flow.trigger {Trigger::OnToggledOn=>Some(format!("{variable} == true")),Trigger::OnToggledOff=>Some(format!("{variable} == false")),_=>None};
            if let Some(condition)=conditional.as_ref(){g.line(0,&format!("if ({condition}) {{"));}
            g.actions(usize::from(conditional.is_some()),&flow.actions);
            if conditional.is_some(){g.line(0,"}");}
        }}
        self.imports.borrow_mut().extend(g.imports.into_inner());
        if g.uses_state.get() { self.uses_state.set(true); }
        g.out
    }

    fn widget_callbacks(&self,n:&Node,code:&str)->String {
        let mut code=code.to_string();
        for variable in ["v","val","c"] {
            let old=format!("({variable}) => safeSetState(() {{ _values['{}'] = {variable}; }})",n.id);
            if code.contains(&old) {
                let body=self.callback_body(n,&[Trigger::OnChanged,Trigger::OnSelected,Trigger::OnToggledOn,Trigger::OnToggledOff],variable);
                code=code.replace(&old,&format!("({variable}) async {{\n{body}}}"));
            }
        }
        if n.flows.iter().any(|f|f.trigger==Trigger::OnFocusChange) {
            let body=self.callback_body(n,&[Trigger::OnFocusChange],"");
            let expression=code.trim_end().trim_end_matches(',');
            code=format!("Focus(onFocusChange: (focused) async {{\n{body}}}, child: {expression}),\n");
        }
        code
    }

    fn children_sep(&mut self, n: &Node, ind: usize, sep: Option<String>) {
        if self.dynamic_list(n, ind, "children: ", sep.clone()) { return; }
        self.line(ind, "children: <Widget>[");
        for c in &n.children {
            self.collection_node(c, ind + 1);
        }
        match sep {
            Some(s) => self.line(ind, &format!("].divide({s}),")),
            None => self.line(ind, "],"),
        }
    }

    /// The children of `n` for a call written at `ind` (crate::core::dart::Child::Lines): `children: <Widget>[…],` or the
    /// generated list, at the arguments' level, separated by `sep` when given.
    pub(crate) fn children_block(&mut self, n: &Node, ind: usize, sep: Option<String>) -> crate::core::dart::Block {
        self.block(ind + 1, |g, at| g.children_sep(n, at, sep))
    }

    /// The children of a Row or Column with Start / End Spacing, for a call written at `ind`: the list written out
    /// (never generated), then `].divide(sep)` and `ends` (`.addToStart(…)`, `.addToEnd(…)`).
    pub(crate) fn children_block_ends(&mut self, n: &Node, ind: usize, sep: Option<String>, ends: &str) -> crate::core::dart::Block {
        self.block(ind + 1, |g, at| {
            g.line(at, "children: <Widget>[");
            for c in &n.children { g.collection_node(c, at + 1); }
            g.line(at, &format!("]{}{ends},", sep.map(|s| format!(".divide({s})")).unwrap_or_default()));
        })
    }

    /// `child:` then the first child of `n`, for a call written at `ind` (crate::core::dart::Child::Lines); None without
    /// children.
    pub(crate) fn child_block(&mut self, n: &Node, ind: usize) -> Option<crate::core::dart::Block> {
        self.padded_child_block(n, ind, &[0.0; 4])
    }

    /// `child_block` with the child in a Padding when `padding` is set (a Card's padding is inside it).
    pub(crate) fn padded_child_block(&mut self, n: &Node, ind: usize, padding: &[f32; 4]) -> Option<crate::core::dart::Block> {
        let c = n.children.first()?;
        Some(self.block(ind + 1, |g, at| {
            g.line(at, "child:");
            if *padding == [0.0; 4] {
                g.node(c, at + 1);
            } else {
                g.line(at + 1, &format!("Padding(padding: {}, child:", edge(padding)));
                g.node(c, at + 2);
                g.line(at + 1, "),");
            }
        }))
    }

    /// The code `write` writes at level `ind`, taken out of the output as a block to print at that level. It is
    /// written where it will be printed (an action's body in a callback sits at the margin whatever the depth),
    /// and on this generator, so its imports reach `imports` and its use of the app state `uses_state`.
    pub(crate) fn block(&mut self, ind: usize, write: impl FnOnce(&mut Self, usize)) -> crate::core::dart::Block {
        let start = self.out.len();
        write(self, ind);
        let text = self.out.split_off(start);
        crate::core::dart::block(&text, ind)
    }

    pub(crate) fn dynamic_items(&self, n: &Node) -> Option<(String, String)> {
        let dynamic = n.inspector.dynamic.as_ref().filter(|d| crate::editor::property::inspector::dynamic_supported(n.kind) && crate::editor::property::inspector::dynamic_name_error(&d.variable).is_none())?;
        let source = dynamic.value.as_ref()?;
        n.children.first()?;
        let value = crate::editor::data::variable_sources::dart(source, self.project);
        let value = if source.source == crate::core::bindings::Source::BackendQuery {
            let path = source.args.get("path").map(|v| v.value.as_str()).unwrap_or("$");
            format!("{}({value}, {})", self.names.query_path, state_literal(VarType::String, path))
        } else { value };
        let list = if dynamic.max_items > 0 { format!("(({value}) as List? ?? const []).take({}).toList()", dynamic.max_items) }
            else { format!("(({value}) as List? ?? const [])") };
        Some((list, camel(&dynamic.variable)))
    }

    pub(crate) fn dynamic_list(&mut self, n: &Node, ind: usize, prefix: &str, sep: Option<String>) -> bool {
        let Some((list, variable)) = self.dynamic_items(n) else { return false };
        let template = &n.children[0];
        self.line(ind, &format!("{prefix}(() {{"));
        self.line(ind + 1, &format!("final items{} = {list};", n.id));
        self.line(ind + 1, &format!("return List<Widget>.generate(items{}.length, ({variable}Index) {{", n.id));
        let item = self.out.len();
        self.line(ind + 2, &format!("final {variable} = items{}[{variable}Index];", n.id));
        self.line(ind + 2, "return [");
        self.collection_node(template, ind + 3);
        self.allow_unused_item(item, ind + 2, &variable);
        self.line(ind + 2, "].first;");
        self.line(ind + 1, "});");
        self.line(ind, &format!("}})(){},", sep.map(|s| format!(".divide({s})")).unwrap_or_default()));
        true
    }

    /// A generated child's item (`final name = items12[nameIndex];`, written at `at`) that its template doesn't use was
    /// an unused_local_variable warning in the app: it gets an ignore comment, as an action's unread output does.
    pub(crate) fn allow_unused_item(&mut self, at: usize, ind: usize, variable: &str) {
        let used = regex::Regex::new(&format!(r"(?:^|[^.\w$]){}\b", regex::escape(variable))).unwrap();
        let rest = self.out[at..].split_once('\n').map(|(_, rest)| rest).unwrap_or("");
        if !used.is_match(rest) {
            self.out.insert_str(at, &format!("{}// ignore: unused_local_variable\n", "  ".repeat(ind)));
        }
    }

    /// The widget itself, without the wrappers of `node_inner`: its registry entry's code (crate::widget).
    fn widget(&mut self, n: &Node, ind: usize) {
        let Some(spec) = crate::widget::spec(n.kind) else { return self.line(ind, "const SizedBox(),") };
        // The widget whose flows are being written, for Settings › Google Analytics (crate::setting::integration::analytics).
        let _widget = crate::setting::integration::analytics::WidgetScope::enter(n);
        match (spec.code)(self, n, ind) {
            crate::widget::Code::Call(c) => self.call(&c, ind),
            crate::widget::Code::Line(line) => self.line(ind, &line),
            crate::widget::Code::Written => {}
        }
    }

    /// One child as a single expression: `[child][0]` keeps every generated widget ending in `,`.
    pub(crate) fn one(&mut self, n: Option<&Node>, ind: usize, fallback: &str) {
        match n {
            Some(c) => {
                self.line(ind, "[");
                self.node(c, ind + 1);
                self.line(ind, "][0],");
            }
            None => self.line(ind, &format!("{fallback},")),
        }
    }

    fn child_of(&mut self, n: &Node, ind: usize) {
        self.line(ind, "child:");
        self.one(n.children.first(), ind + 1, "const SizedBox()");
    }

    /// `child:` then the first child of `n` as one expression (`[child][0],`, or `const SizedBox(),` without one), for
    /// a call written at `ind` (crate::core::dart::Child::Lines): the single-child wrappers (AspectRatio, Blur, Transform,
    /// MouseRegion).
    pub(crate) fn one_child_block(&mut self, n: &Node, ind: usize) -> crate::core::dart::Block {
        self.block(ind + 1, |g, at| g.child_of(n, at))
    }

    pub(crate) fn list(&mut self, kids: &[Node], ind: usize) {
        self.line(ind, "[");
        for c in kids {
            self.collection_node(c, ind + 1);
        }
        self.line(ind, "],");
    }
}

/// The declarations of a gesture's values a flow reads (FlutterFlow's action inputs `ON_GESTURE_DETECTOR_LOCAL_POSITION_X`,
/// `…_DELTA_Y`, read as `onGestureDetectorLocalPositionX`…), from the callback's `details`.
pub(crate) fn gesture_inputs(callback: &str, body: &str) -> Vec<String> {
    let has_delta = matches!(callback, "onHorizontalDragUpdate" | "onVerticalDragUpdate" | "onPanUpdate");
    let has_position = callback != "onTapCancel";
    let mut out = vec![];
    for (name, value, ok) in [
        ("onGestureDetectorLocalPositionX", "details.localPosition.dx", has_position), ("onGestureDetectorLocalPositionY", "details.localPosition.dy", has_position),
        ("onGestureDetectorGlobalPositionX", "details.globalPosition.dx", has_position), ("onGestureDetectorGlobalPositionY", "details.globalPosition.dy", has_position),
        ("onGestureDetectorDeltaX", "details.delta.dx", has_delta), ("onGestureDetectorDeltaY", "details.delta.dy", has_delta),
    ] {
        let used = body.match_indices(name).any(|(i, _)| !body[..i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.')
            && !body[i + name.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'));
        if used { out.push(format!("final {name} = {};", if ok { value } else { "0.0" })); }
    }
    out
}

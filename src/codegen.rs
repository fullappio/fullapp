//! Turns a project into a Flutter project's source files (what "View Code" and "Download Code" show).

use crate::model::*;

pub struct CodeFile {
    pub path: String,
    pub text: String,
}

pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

pub fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for (i, c) in name.chars().enumerate() {
        if !c.is_alphanumeric() {
            up = true;
            continue;
        }
        if i == 0 {
            out.extend(c.to_lowercase());
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

pub fn pascal(name: &str) -> String {
    let c = camel(name);
    let mut ch = c.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().collect::<String>() + ch.as_str(),
        None => "Page".into(),
    }
}

/// generateFocusBorderProps (0x1fb7e4) for FFFocusIndicator: `border:` (Border.all, or
/// FlutterFlowStyledBorder for a dotted / dashed / dash-dotted style, 0x1fbf70), `borderRadius:` and
/// `padding:`; unset width or colour are left out.
pub fn focus_border_props(f: &crate::inspector::FocusBorder) -> Vec<String> {
    focus_border_props_named(f, "border", "borderRadius", "padding")
}

/// generateFocusBorderProps with its borderPropName / radiusPropName / paddingPropName.
pub fn focus_border_props_named(f: &crate::inspector::FocusBorder, border: &str, radius: &str, padding: &str) -> Vec<String> {
    let mut side = Vec::new();
    if f.color != ColorRef::None { side.push(format!("color: {}", color(&f.color))); }
    if let Some(w) = f.width { side.push(format!("width: {}", crate::shaders::dart_double(w as f64))); }
    let mut out = Vec::new();
    if f.style.styled() {
        let mut parts = vec![format!("side: BorderSide({})", side.join(", ")), format!("style: {}", f.style.dart())];
        if let Some(l) = f.dash_length.filter(|_| f.style != crate::inspector::FocusBorderStyle::Dotted) { parts.push(format!("dashLength: {}", crate::shaders::dart_double(l as f64))); }
        if let Some(g) = f.dash_gap { parts.push(format!("dashGap: {}", crate::shaders::dart_double(g as f64))); }
        out.push(format!("{border}: FlutterFlowStyledBorder({}),", parts.join(", ")));
    } else {
        out.push(format!("{border}: Border.all({}),", side.join(", ")));
    }
    out.push(format!("{radius}: BorderRadius.circular({}),", crate::shaders::dart_double(f.radius as f64)));
    if f.padding > 0.0 { out.push(format!("{padding}: EdgeInsets.all({}),", crate::shaders::dart_double(f.padding as f64))); }
    out
}

/// Whether a widget under `root` shows a focus border.
pub fn uses_focus_border(root: &Node) -> bool {
    let mut found = false;
    root.walk(&mut |n| found |= crate::inspector::shows_focus_border(n));
    found
}

/// App Details "Enable Text Selection" (projectHasAppWideTextSelection 0x41d0a4).
pub fn app_text_selection(project: &Project) -> bool {
    crate::settings::get(project, "app.text_selection", "false") == "true"
}

fn color(c: &ColorRef) -> String {
    match c {
        ColorRef::Theme(n) => format!("FlutterFlowTheme.of(context).{}", camel(n)),
        ColorRef::Custom(v) => format!("Color(0x{:02X}{:02X}{:02X}{:02X})", v[3], v[0], v[1], v[2]),
        ColorRef::None => "Colors.transparent".into(),
    }
}

/// Dart Curves for a curve label of the specs (None for "Unset").
fn curve_dart(label: &str) -> Option<&'static str> {
    Some(match label {
        "Linear" => "Curves.linear", "Ease" => "Curves.ease", "Ease In" => "Curves.easeIn", "Ease Out" => "Curves.easeOut",
        "Ease In Out" => "Curves.easeInOut", "Fast Out Slow In" => "Curves.fastOutSlowIn", "Bounce In" => "Curves.bounceIn",
        "Bounce Out" => "Curves.bounceOut", "Elastic In" => "Curves.elasticIn", "Elastic Out" => "Curves.elasticOut",
        _ => return None,
    })
}

/// MainAxisAlignment names for the six alignment labels.
fn main_axis_name(label: &str) -> &'static str {
    match label { "Center" => "center", "End" => "end", "Space Evenly" => "spaceEvenly", "Space Around" => "spaceAround", "Space Between" => "spaceBetween", _ => "start" }
}

/// BoxFit names for the specs' fit labels.
fn fit_dart(label: &str) -> &'static str {
    match label { "Contain" => "contain", "Fill" => "fill", "Fit Width" => "fitWidth", "Fit Height" => "fitHeight", "None" => "none", "Scale Down" => "scaleDown", _ => "cover" }
}

/// A URL component, percent-encoded (Mapbox marker URLs).
fn percent_encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// A Switch's colours through WidgetStateProperty when a disabled colour is set (round13/switch,
/// swlt): disabled states take the "Disabled …" colours, the others the usual ones.
fn switch_state_colors(f: &crate::model::FormExtras, active: &str) -> Option<String> {
    if !f.disable_options || f.disabled_colors.iter().all(|c| *c == ColorRef::None) { return None; }
    let opt = |c: &ColorRef| if *c == ColorRef::None { "null".to_string() } else { color(c) };
    let [d_thumb, d_track, d_itrack, d_ithumb] = &f.disabled_colors;
    Some(format!("thumbColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? {} : {}) : (states.contains(WidgetState.selected) ? {active} : {})), trackColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? (states.contains(WidgetState.selected) ? {} : {}) : (states.contains(WidgetState.selected) ? {} : {}))",
        opt(d_thumb), opt(d_ithumb), opt(&f.inactive_thumb_color), opt(d_track), opt(d_itrack), opt(&f.active_track_color), opt(&f.inactive_track_color)))
}

/// A TextLook's style expression alone (chip labels).
fn text_look_style(look: &crate::model::TextLook) -> String {
    let full = text_look_widget("''", look);
    let inner = &full["Text('', style: ".len()..full.len() - 1];
    // Drop the Text's own arguments that follow the style.
    let mut depth = 0i32;
    for (i, c) in inner.char_indices() {
        match c { '(' => depth += 1, ')' => depth -= 1, ',' if depth == 0 => return inner[..i].to_string(), _ => {} }
    }
    inner.to_string()
}

/// A Text with a full TextLook (the list tiles' Title and Subtitle).
fn text_look_widget(text: &str, look: &crate::model::TextLook) -> String {
    let mut extra = String::new();
    if look.color != ColorRef::None { extra.push_str(&format!("color: {}, ", color(&look.color))); }
    if look.size > 0.0 { extra.push_str(&format!("fontSize: {:.1}, ", look.size)); }
    if look.weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", look.weight)); }
    if !look.family.is_empty() && !matches!(look.family.as_str(), "Primary Family" | "Secondary Family") { extra.push_str(&format!("fontFamily: '{}', ", look.family.replace('\'', ""))); }
    if look.italic { extra.push_str("fontStyle: FontStyle.italic, "); }
    match (look.underline, look.strike) {
        (true, true) => extra.push_str("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), "),
        (true, false) => extra.push_str("decoration: TextDecoration.underline, "),
        (false, true) => extra.push_str("decoration: TextDecoration.lineThrough, "),
        _ => {}
    }
    if look.letter_spacing != 0.0 { extra.push_str(&format!("letterSpacing: {:.1}, ", look.letter_spacing)); }
    if look.line_height > 0.0 { extra.push_str(&format!("lineHeight: {:.2}, ", look.line_height)); }
    if !look.shadows.is_empty() {
        let shadows: Vec<String> = look.shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
        extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
    }
    let style = if extra.is_empty() { style(&look.style) } else { format!("{}.override({})", style(&look.style), extra.trim_end_matches(", ")) };
    let mut rest = String::new();
    match look.align {
        TextAlignment::Center => rest.push_str(", textAlign: TextAlign.center"),
        TextAlignment::End => rest.push_str(", textAlign: TextAlign.end"),
        TextAlignment::Justify => rest.push_str(", textAlign: TextAlign.justify"),
        TextAlignment::Start => {}
    }
    if let Some(mode) = look.overflow { rest.push_str(&format!(", overflow: {}", mode.dart())); }
    format!("Text({text}, style: {style}{rest})")
}

fn style(name: &str) -> String {
    format!("FlutterFlowTheme.of(context).{}", camel(name))
}

pub fn dart_str(s: &str) -> String {
    // {{var}} becomes FFAppState().var
    let mut out = String::from("'");
    let mut rest = s;
    while let Some(i) = rest.find("{{") {
        out.push_str(&esc(&rest[..i]));
        if let Some(j) = rest[i..].find("}}") {
            let key = rest[i + 2..i + j].trim();
            out.push_str(&format!("${{FFAppState().{}}}", camel(key)));
            rest = &rest[i + j + 2..];
        } else {
            out.push_str(&esc(&rest[i..]));
            rest = "";
        }
    }
    out.push_str(&esc(rest));
    out.push('\'');
    out
}

fn image_source(project: &Project, p: &Props) -> String {
    if let Some(source) = crate::bindings::dart_value(project, p, "image_path") {
        return format!("Image(image: ({source}).startsWith('http') ? NetworkImage({source}) : AssetImage({source}) as ImageProvider");
    }
    let source = p.image_path.trim();
    // Mem Width / Mem Height (right/strips/image): the decode size.
    let mut mem = String::new();
    for (key, arg) in [("mem_w", "cacheWidth"), ("mem_h", "cacheHeight")] {
        if let Some(v) = p.spec.get(key).and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 0.0) { mem.push_str(&format!(", {arg}: {}", v.round() as i64)); }
    }
    if source.is_empty() { format!("Image.network('https://picsum.photos/seed/{}/600'{mem}",p.image_seed) }
    else if crate::media::is_remote(source) { format!("Image.network({}{mem}",dart_str(source)) }
    else { format!("Image.asset('{}'{mem}",esc(&crate::media::export_path(source))) }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'").replace('$', "\\$").replace('\n', "\\n")
}

fn icon(name: &str) -> String {
    crate::icon_picker::dart(name)
}

/// Whether any image keeps network pictures in the cache (the export then depends on
/// cached_network_image).
/// Whether an image shows a Blur Hash placeholder (Use Blur Hash on or set from a variable).
fn uses_blur(p: &Props) -> bool {
    p.spec.get("blur_hash").is_some_and(|v| v == "true") || p.bindings.contains_key("use_blur_hash")
}

/// Whether any image uses Blur Hash (the export then depends on octo_image and flutter_blurhash).
pub fn uses_blur_hash(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { (n.kind == Kind::Image && uses_blur(&n.props)) || n.children.iter().any(walk) }
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(walk)
}

pub fn uses_cached_images(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { (matches!(n.kind, Kind::Image | Kind::CircleImage) && n.props.form.cached && crate::media::is_remote(n.props.image_path.trim())) || n.children.iter().any(walk) }
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(walk)
}

/// Whether any widget shows a Font Awesome icon (the export then depends on font_awesome_flutter).
pub fn uses_font_awesome(project: &Project) -> bool {
    fn walk(n: &Node) -> bool { crate::icon_picker::is_font_awesome(&n.props.icon) || n.children.iter().any(walk) }
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(walk)
}

fn edge(p: &[f32; 4]) -> String {
    if p.iter().all(|v| *v == p[0]) {
        format!("EdgeInsets.all({:.1})", p[0])
    } else {
        format!("EdgeInsetsDirectional.fromSTEB({:.1}, {:.1}, {:.1}, {:.1})", p[0], p[1], p[2], p[3])
    }
}

fn dim(mode: SizeMode, v: f32) -> Option<String> {
    match mode {
        SizeMode::Auto => None,
        SizeMode::Fixed => Some(format!("{v:.1}")),
        SizeMode::Fill => Some("double.infinity".into()),
    }
}

fn main_axis(m: MainAxis) -> &'static str {
    match m {
        MainAxis::Start => "MainAxisAlignment.start",
        MainAxis::Center => "MainAxisAlignment.center",
        MainAxis::End => "MainAxisAlignment.end",
        MainAxis::SpaceBetween => "MainAxisAlignment.spaceBetween",
        MainAxis::SpaceAround => "MainAxisAlignment.spaceAround",
        MainAxis::SpaceEvenly => "MainAxisAlignment.spaceEvenly",
    }
}

fn cross_axis(c: CrossAxis) -> &'static str {
    match c {
        CrossAxis::Start => "CrossAxisAlignment.start",
        CrossAxis::Center => "CrossAxisAlignment.center",
        CrossAxis::End => "CrossAxisAlignment.end",
        CrossAxis::Stretch => "CrossAxisAlignment.stretch",
    }
}

struct Gen<'a> {
    project: &'a Project,
    out: String,
    uses_state: bool,
}

impl<'a> Gen<'a> {
    fn text(&self, value: &str) -> String { crate::localization::expression(self.project, value) }

    /// An icon's IconData: its binding when that gives one, else the icon set. An icon passed to a
    /// component by name (an imported widget-property parameter, typed String) can't become
    /// IconData in Dart, so the generated widget keeps the icon set on it.
    fn icon_code(&self, p: &Props) -> String {
        if p.bindings.get("icon").is_some_and(|b| b.ty == Some(VarType::String)) { return icon(&p.icon); }
        crate::bindings::dart_value(self.project, p, "icon").unwrap_or_else(|| icon(&p.icon))
    }

    fn bound_text(&self, p: &Props, key: &str, value: &str) -> String {
        match crate::bindings::dart_value(self.project, p, key) {
            // A text showing a value that isn't text (a date, a number) writes it as text.
            Some(v) if p.bindings.get(key).and_then(|b| b.ty).is_some_and(|t| t != VarType::String) => format!("({v}).toString()"),
            Some(v) => v,
            None => self.text(value),
        }
    }

    /// A widget's Border Radius: each corner (spec "radii", or a corner set from a variable) as
    /// BorderRadius.only, else BorderRadius.circular of the radius or its variable.
    fn radius_code(&self, p: &Props) -> String {
        let corners: Option<Vec<f32>> = p.spec.get("radii").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).filter(|v: &Vec<f32>| v.len() == 4);
        let corner_bound = crate::right::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k));
        if corners.is_some() || corner_bound {
            let v = corners.unwrap_or_else(|| vec![p.radius; 4]);
            let names = ["topLeft", "topRight", "bottomLeft", "bottomRight"];
            let parts: Vec<String> = (0..4).map(|i| format!("{}: Radius.circular({:.1})", names[i], self.number(p, crate::right::RADIUS_KEYS[i], v[i]))).collect();
            format!("BorderRadius.only({})", parts.join(", "))
        } else {
            format!("BorderRadius.circular({:.1})", self.number(p, "radius", p.radius))
        }
    }

    /// "Define Options" set from a list variable (its ⚙), else the written options.
    fn options_code(&self, p: &Props, written: &[String]) -> String {
        crate::bindings::dart_value(self.project, p, "options").unwrap_or_else(|| format!("[{}]", written.join(", ")))
    }

    fn bound_color(&self, p: &Props, key: &str, value: &ColorRef) -> String {
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| color(value))
    }

    fn number<T: std::fmt::Display>(&self, p: &Props, key: &str, value: T) -> crate::bindings::Number<T> {
        crate::bindings::number(self.project, p, key, value)
    }

    fn integer<T: std::fmt::Display>(&self, p: &Props, key: &str, value: T) -> String {
        crate::bindings::dart_value(self.project, p, key).map(|v| format!("({v}).toInt()")).unwrap_or_else(|| value.to_string())
    }

    /// A list tile's Title / Subtitle with the variables set on its Font Size, Text Color, Line
    /// Height and Letter Spacing.
    fn bound_look(&self, p: &Props, text: &str, look: &crate::model::TextLook, text_key: &str) -> String {
        let keys = crate::right::look_keys(text_key);
        let names = ["fontSize", "color", "lineHeight", "letterSpacing"];
        let extra: Vec<String> = keys.iter().zip(names).filter_map(|(k, n)| crate::bindings::dart_value(self.project, p, k).map(|v| format!("{n}: {v}"))).collect();
        let base = text_look_widget(text, look);
        if extra.is_empty() { return base; }
        // Bound values join the style's override (or start one).
        let style = style(&look.style);
        if let Some(at) = base.find(&format!("{style}.override(")) {
            let open = at + style.len() + ".override(".len();
            format!("{}{}, {}", &base[..open], extra.join(", "), &base[open..])
        } else {
            base.replacen(&style, &format!("{style}.override({})", extra.join(", ")), 1)
        }
    }

    fn dimension(&self, p: &Props, key: &str, mode: SizeMode, value: f32) -> Option<String> {
        if p.bindings.contains_key(key) { Some(self.number(p, key, value).to_string()) }
        // The size pair's % mode (right panel): a share of the screen.
        else if mode == SizeMode::Fixed && p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
            Some(format!("MediaQuery.sizeOf(context).{key} * {:.2}", value / 100.0))
        }
        else { dim(mode, value) }
    }

    fn line(&mut self, ind: usize, s: &str) {
        for _ in 0..ind {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    /// The bar of a TabBar: `Align(alignment: Alignment(x, 0), child: TabBar(...))` or a
    /// FlutterFlowButtonTabBar for the button styles (0x47ab14).
    fn tab_bar_widget(&mut self, n: &Node, ind: usize) {
        let p = &n.props;
        let t = &p.tab_bar;
        let (tabs, _) = crate::model::tab_bar_parts(n);
        let button = t.style != TabBarStyle::Indicator;
        self.line(ind, "Align(");
        self.line(ind + 1, &format!("alignment: Alignment({:.1}, 0),", t.alignment));
        self.line(ind + 1, if button { "child: FlutterFlowButtonTabBar(" } else { "child: TabBar(" });
        let a = ind + 2;
        if button {
            self.line(a, &format!("useToggleButtonStyle: {},", t.style == TabBarStyle::ToggleButton));
        }
        // round18/tabbar-code.dart, round19/code/TabBar-button.dart: isScrollable only when on.
        if t.scrollable { self.line(a, "isScrollable: true,"); }
        if t.scrollable && !button {
            self.line(a, &format!("tabAlignment: TabAlignment.{},", if t.alignment <= -1.0 { "start" } else { "center" }));
        }
        self.line(a, &format!("labelColor: {},", self.bound_color(p, "color", &p.color)));
        self.line(a, &format!("unselectedLabelColor: {},", self.bound_color(p, "unselected_color", &t.unselected_label_color)));
        if let Some(pad) = &t.label_padding {
            self.line(a, &format!("labelPadding: {},", edge(pad)));
        }
        // The colours come from labelColor / unselectedLabelColor; the styles keep their overrides.
        let mut label = p.clone();
        label.color = ColorRef::None;
        label.bindings.remove("color");
        let label_style = self.text_style_code(&label, &p.style);
        self.line(a, &format!("labelStyle: {label_style},"));
        let unselected = if t.custom_unselected_style {
            let mut extra = String::new();
            if !t.unselected_family.is_empty() { extra.push_str(&format!("fontFamily: '{}', ", t.unselected_family.replace('\'', ""))); }
            if t.unselected_weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", t.unselected_weight)); }
            // Each possibly a variable (⚙: right/strips/tabbar).
            if t.unselected_size > 0.0 || p.bindings.contains_key("unselected_size") { extra.push_str(&format!("fontSize: {:.1}, ", self.number(p, "unselected_size", t.unselected_size))); }
            if t.unselected_letter_spacing != 0.0 || p.bindings.contains_key("unselected_letter_spacing") { extra.push_str(&format!("letterSpacing: {:.1}, ", self.number(p, "unselected_letter_spacing", t.unselected_letter_spacing))); }
            if t.unselected_line_height > 0.0 || p.bindings.contains_key("unselected_line_height") { extra.push_str(&format!("lineHeight: {:.2}, ", self.number(p, "unselected_line_height", t.unselected_line_height))); }
            if !t.unselected_shadows.is_empty() {
                let shadows: Vec<String> = t.unselected_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
                extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
            }
            if extra.is_empty() { style(&t.unselected_style) } else { format!("{}.override({})", style(&t.unselected_style), extra.trim_end_matches(", ")) }
        } else { label_style };
        self.line(a, &format!("unselectedLabelStyle: {unselected},"));
        if button {
            self.line(a, &format!("backgroundColor: {},", color(&t.fill_color)));
            self.line(a, &format!("unselectedBackgroundColor: {},", color(&t.idle_fill_color)));
            self.line(a, &format!("borderColor: {},", color(&t.border_color)));
            self.line(a, &format!("unselectedBorderColor: {},", color(&t.idle_border_color)));
            self.line(a, &format!("borderWidth: {:.1},", t.border_width));
            self.line(a, &format!("borderRadius: {:.1},", t.border_radius));
            self.line(a, &format!("elevation: {:.1},", t.elevation));
            self.line(a, &format!("buttonMargin: {},", edge(&t.button_margin)));
        } else {
            self.line(a, &format!("indicatorColor: {},", self.bound_color(&n.props, "indicator_color", &t.indicator_color)));
            if let Some(w) = crate::bindings::dart_value(self.project, &n.props, "indicator_weight") {
                self.line(a, &format!("indicatorWeight: ({w}).toDouble(),"));
            } else if t.indicator_weight > 0.0 {
                self.line(a, &format!("indicatorWeight: {:.1},", t.indicator_weight));
            }
        }
        // The Tab Bar margin, only when set (round18/tabbar-code.dart writes none at 0).
        if t.padding != [0.0; 4] { self.line(a, &format!("padding: {},", edge(&t.padding))); }
        self.line(a, "tabs: [");
        for tab in &tabs {
            self.tab_code(tab, a + 1);
        }
        self.line(a, "],");
        let actions: Vec<Vec<Action>> = tabs.iter().map(|tab| tab.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect()).collect();
        // The original writes onTap with one closure per tab even when they're empty.
        {
            self.line(a, "onTap: (i) async {");
            self.line(a + 1, "[");
            for list in &actions {
                self.line(a + 2, "() async {");
                self.actions(a + 3, list);
                self.line(a + 2, "},");
            }
            self.line(a + 1, "][i]();");
            self.line(a, "},");
        }
        self.line(ind + 1, "),");
        self.line(ind, "),");
    }

    /// TabCodeGen.internalGenerateCode (0x47a544): `Tab(text, icon, iconMargin)`, or with
    /// "Align Horizontally" a centred Row of the icon (in Padding when it has a margin)
    /// and a text-only Tab.
    fn tab_code(&mut self, tab: &Node, ind: usize) {
        let p = &tab.props;
        let text = format!("text: {},", self.bound_text(p, "text", &p.text));
        let icon = (!p.icon.is_empty()).then(|| {
            let tint = if p.color == ColorRef::None { String::new() } else { format!(", color: {}", color(&p.color)) };
            format!("Icon({}{tint}, size: {:.1})", icon(&p.icon), p.icon_size)
        });
        let margin = (p.padding != [0.0; 4]).then(|| edge(&p.padding));
        match icon {
            Some(icon) if p.icon_inline => {
                self.line(ind, "Row(");
                self.line(ind + 1, "mainAxisAlignment: MainAxisAlignment.center,");
                self.line(ind + 1, "children: [");
                match margin {
                    Some(m) => self.line(ind + 2, &format!("Padding(padding: {m}, child: {icon}),")),
                    None => self.line(ind + 2, &format!("{icon},")),
                }
                self.line(ind + 2, &format!("Tab({text}),"));
                self.line(ind + 1, "],");
                self.line(ind, "),");
            }
            icon => {
                self.line(ind, "Tab(");
                self.line(ind + 1, &text);
                if let Some(icon) = icon {
                    self.line(ind + 1, &format!("icon: {icon},"));
                    if let Some(m) = margin {
                        self.line(ind + 1, &format!("iconMargin: {m},"));
                    }
                }
                self.line(ind, "),");
            }
        }
    }

    /// A span's own text style: its theme style, overridden by what the span changes
    /// (the default "bold" span is FontWeight.w700, 0xee9eb4).
    fn span_style(&self, sp: &Props) -> String {
        let mut extra = Vec::new();
        if sp.color != ColorRef::None || sp.bindings.contains_key("color") {
            extra.push(format!("color: {}", self.bound_color(sp, "color", &sp.color)));
        }
        if sp.font_size > 0.0 || sp.bindings.contains_key("font_size") {
            extra.push(format!("fontSize: {:.1}", self.number(sp, "font_size", sp.font_size)));
        }
        if sp.bold {
            extra.push("fontWeight: FontWeight.w700".into());
        }
        if sp.italic {
            extra.push("fontStyle: FontStyle.italic".into());
        }
        if sp.underline {
            extra.push("decoration: TextDecoration.underline".into());
        }
        if extra.is_empty() {
            style(&sp.style)
        } else {
            format!("{}.override({})", style(&sp.style), extra.join(", "))
        }
    }

    fn actions(&mut self, ind: usize, actions: &[Action]) {
        for a in actions {
            match a {
                Action::NavigateTo { page } => {
                    let name = self.project.page(*page).map(|p| p.name.clone()).unwrap_or("HomePage".into());
                    self.line(ind, &format!("context.pushNamed({}Widget.routeName);", pascal(&name)));
                }
                Action::NavigateBack => self.line(ind, "context.safePop();"),
                Action::ShowSnackBar { message, millis } => {
                    self.line(ind, "ScaffoldMessenger.of(context).hideCurrentSnackBar();");
                    self.line(ind, "ScaffoldMessenger.of(context).showSnackBar(");
                    self.line(ind + 1, &format!("SnackBar(content: Text({}), duration: Duration(milliseconds: {millis})),", self.text(message)));
                    self.line(ind, ");");
                }
                Action::UpdateAppState { variable, .. } if variable.trim().is_empty() => {
                    self.line(ind, "// Update App State: no field selected");
                }
                Action::UpdateAppState { variable, op, value } => {
                    self.uses_state = true;
                    let v = camel(variable);
                    let ty = self.project.app_state.iter().find(|x| &x.name == variable).map(|x| x.ty).unwrap_or(VarType::String);
                    let lit = if let Some(binding) = crate::custom::decode(value) { crate::custom::function_dart(&binding, self.project) } else { literal(ty, value) };
                    let stmt = match op {
                        StateOp::Set => format!("FFAppState().{v} = {lit};"),
                        StateOp::Toggle => format!("FFAppState().{v} = !FFAppState().{v};"),
                        StateOp::Increment => format!("FFAppState().{v} = FFAppState().{v} + {lit};"),
                        StateOp::Decrement => format!("FFAppState().{v} = FFAppState().{v} - {lit};"),
                        StateOp::Clear => format!("FFAppState().{v} = {};", literal(ty, &self.project.app_state.iter().find(|x| &x.name == variable).map(|x| x.default.clone()).unwrap_or_default())),
                    };
                    self.line(ind, &stmt);
                    self.line(ind, "safeSetState(() {});");
                }
                Action::LaunchUrl { url } => self.line(ind, &format!("await launchURL({});", self.text(url))),
                Action::Wait { millis } => self.line(ind, &format!("await Future.delayed(const Duration(milliseconds: {millis}));")),
                Action::CopyToClipboard { text } => self.line(ind, &format!("await Clipboard.setData(ClipboardData(text: {}));", self.text(text))),
                Action::ShowAlertDialog { title, message } => {
                    self.line(ind, "await showDialog(");
                    self.line(ind + 1, "context: context,");
                    self.line(ind + 1, "builder: (alertDialogContext) => AlertDialog(");
                    self.line(ind + 2, &format!("title: Text({}),", self.text(title)));
                    self.line(ind + 2, &format!("content: Text({}),", self.text(message)));
                    self.line(ind + 2, "actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],");
                    self.line(ind + 1, "),");
                    self.line(ind, ");");
                }
                Action::Do(call) => {
                    let title = a.title();
                    if call.disabled {
                        self.line(ind, &format!("// {title} (disabled)"));
                    } else if let Some(old) = crate::actions::to_legacy(call).filter(|_| call.kind != "navigate_to") {
                        self.actions(ind, &[old]);
                    } else {
                        for l in crate::actions::dart_lines(call, self.project) {
                            self.line(ind, &l);
                        }
                    }
                }
                Action::Conditional { condition, then, else_ifs, otherwise } => {
                    self.line(ind, &format!("if ({}) {{", crate::actions::cond_dart(condition, self.project)));
                    self.actions(ind + 1, then);
                    for e in else_ifs {
                        self.line(ind, &format!("}} else if ({}) {{", crate::actions::cond_dart(&e.condition, self.project)));
                        self.actions(ind + 1, &e.actions);
                    }
                    if !otherwise.is_empty() {
                        self.line(ind, "} else {");
                        self.actions(ind + 1, otherwise);
                    }
                    self.line(ind, "}");
                }
                Action::Loop { condition, body } => {
                    self.line(ind, &format!("while ({}) {{", crate::actions::cond_dart(condition, self.project)));
                    self.actions(ind + 1, body);
                    self.line(ind, "}");
                }
                Action::Parallel { branches } => {
                    self.line(ind, "await Future.wait([");
                    for b in branches {
                        self.line(ind + 1, "Future(() async {");
                        self.actions(ind + 2, b);
                        self.line(ind + 1, "}),");
                    }
                    self.line(ind, "]);");
                }
                Action::TryCatch { body, catch } => {
                    self.line(ind, "try {");
                    self.actions(ind + 1, body);
                    self.line(ind, "} catch (e) {");
                    self.actions(ind + 1, catch);
                    self.line(ind, "}");
                }
                Action::Terminate => self.line(ind, "return;"),
                Action::LoopBreak => self.line(ind, "break;"),
                Action::ToggleDarkMode => {
                    self.line(ind, "setDarkModeSetting(context, Theme.of(context).brightness == Brightness.dark ? ThemeMode.light : ThemeMode.dark);")
                }
            }
        }
    }

    fn node(&mut self, n: &Node, ind: usize) {
        self.node_inner(n, ind, true);
    }

    fn visibility_condition(&self, n: &Node) -> Option<String> {
        let mut conditions = vec![];
        if let Some(value) = crate::bindings::dart_value(self.project, &n.props, "visible") { conditions.push(value); }
        else if !n.props.visible { return Some("false".into()); }
        if !n.props.visible_if.is_empty() {
            conditions.push(crate::custom::value_dart(&format!("{{{{{}}}}}", n.props.visible_if), &Default::default(), self.project));
        }
        if !n.props.responsive_visibility.all() {
            conditions.push(n.props.responsive_visibility.dart());
        }
        (!conditions.is_empty()).then(|| conditions.join(" && "))
    }

    fn collection_node(&mut self, n: &Node, ind: usize) {
        // Filter before divide(): hidden children must not leave empty spacing.
        if let Some(condition) = self.visibility_condition(n) {
            self.line(ind, &format!("if ({condition})"));
        }
        self.node_inner(n, ind, false);
    }

    fn node_inner(&mut self, n: &Node, ind: usize, check_visibility: bool) {
        let callback_tap = n.kind == Kind::CustomWidget && crate::custom::find(self.project, "Widgets", &n.props.custom_name).is_some_and(|file| file.parameters.iter().any(|p| p.ty == "Action" && n.props.custom_args.get(&p.name).is_some_and(|v| v == Trigger::OnTap.label())));
        let tap: Option<Vec<Action>> = n
            .flows
            .iter()
            .find(|f| f.trigger == Trigger::OnTap && !callback_tap && !f.actions.is_empty() && !matches!(n.kind, Kind::Button | Kind::IconButton))
            .map(|f| f.actions.clone());
        let base = ind;
        let mut ind = ind;
        if let Some(query) = &n.inspector.backend {
            let values = crate::inspector_export::query_values(query, self.project);
            let cache_name=if query.cache.enabled&&!query.cache.name.is_empty(){format!("{:?}:{}:{}",query.kind,query.source,query.cache.name)}else{format!("{}:{:?}:{}",n.id,query.kind,query.source)};
            self.line(ind, &format!("FFBackendQuery(requestKey: ffQueryRequestKey({}, {values}, this, {}),",state_literal(VarType::String,&cache_name),query.cache.scope == "App Level"));
            self.line(ind + 1, &format!("stream: (limit) => ffBackendStream('{}', {values}, limit),", n.id));
            self.line(ind + 1, &format!("cache: {}, overrideCache: {} == true, hideIfEmpty: {}, pageSize: {}, maxItems: {},", query.cache.enabled, crate::inspector::input_dart(&query.cache.override_cache, self.project), query.hide_if_empty,
                if query.infinite_scroll { query.effective_page_size() } else { 0 }, query.limit));
            self.line(ind + 1, &format!("loading: {},", crate::inspector_export::query_widget(&query.loading,self.project,true)));
            if query.show_empty { self.line(ind + 1, &format!("empty: {},", crate::inspector_export::query_widget(&query.empty,self.project,false))); }
            self.line(ind + 1, &format!("builder: (context, query{}) =>",n.id));
            ind += 1;
        }
        if !n.animations.is_empty() {
            self.line(ind, &format!("FFAnimatedWidget(id: '{}', {} child:", n.id, crate::inspector_export::animation_groups(n,self.project)));
            ind += 1;
        }
        for line in n.inspector.documentation.lines() { self.line(ind, &format!("// {line}")); }
        if let Some(open) = crate::opacity::dart_open(&n.props.opacity, self.project) {
            self.line(ind, &open);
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
        if let Some(cond) = check_visibility.then(|| self.visibility_condition(n)).flatten() {
            self.line(ind, &format!("Visibility(visible: {cond}, child:"));
            ind += 1;
        }
        if (n.props.flex > 0 || n.props.bindings.contains_key("flex")) && n.kind != Kind::Spacer {
            let wrapper = if n.props.flexible { "Flexible" } else { "Expanded" };
            self.line(ind, &format!("{wrapper}(flex: {}, child:", self.integer(&n.props, "flex", n.props.flex)));
            ind += 1;
        }
        if n.props.bindings.contains_key("width") || n.props.bindings.contains_key("height") {
            let width = n.props.bindings.contains_key("width").then(|| self.number(&n.props, "width", n.props.width).to_string()).unwrap_or_else(|| "null".into());
            let height = n.props.bindings.contains_key("height").then(|| self.number(&n.props, "height", n.props.height).to_string()).unwrap_or_else(|| "null".into());
            self.line(ind, &format!("SizedBox(width: {width}, height: {height}, child:"));
            ind += 1;
        }
        // wrapInDisabledState (0x18b50c): "Exclude Focus" takes the widget out of keyboard focus
        // and disables its semantics while the condition holds.
        if crate::inspector::allow_focus_border(n) {
            let exclude = crate::bindings::dart_value(self.project, &n.props, "exclude_focus")
                .or_else(|| n.inspector.exclude_focus.then(|| "true".to_string()));
            if let Some(cond) = exclude {
                self.line(ind, &format!("ExcludeFocus(excluding: {cond}, child: Semantics(enabled: !({cond}), child:"));
                ind += 2;
            }
            // wrapInFocusTraversalWidget (0x1faad4): an order above 0, then the traversal group.
            if let Some(order) = n.inspector.focus_order.filter(|o| *o > 0.0) {
                self.line(ind, &format!("FocusTraversalOrder(order: NumericFocusOrder({}), child:", crate::shaders::dart_double(order as f64)));
                ind += 1;
            }
            if n.inspector.focus_traversal_group {
                self.line(ind, "FocusTraversalGroup(policy: OrderedTraversalPolicy(), child:");
                ind += 1;
            }
        }
        let has_other_gestures=n.flows.iter().any(|f|matches!(f.trigger,Trigger::OnDoubleTap|Trigger::OnLongPress)&&!f.actions.is_empty());
        // wrapWithFocusIndicator (0x1fb460): with a focus border the tap wrapper is an FFFocusIndicator.
        let focus = (crate::inspector::shows_focus_border(n) && !matches!(n.kind, Kind::TextField | Kind::RadioButton)).then(|| n.inspector.focus_border.clone()).flatten();
        if tap.is_some()||has_other_gestures {
            self.line(ind, if focus.is_some() { "FFFocusIndicator(" } else { "InkWell(" });
            if let Some(acts)=&tap {
                self.line(ind + 1, "onTap: () async {");
                self.actions(ind + 2, acts);
                self.line(ind + 1, "},");
            }
            for (trigger, callback) in [(Trigger::OnDoubleTap,"onDoubleTap"),(Trigger::OnLongPress,"onLongPress")] {
                if let Some(flow)=n.flows.iter().find(|f| f.trigger==trigger && !f.actions.is_empty()) {
                    self.line(ind+1,&format!("{callback}: () async {{")); self.actions(ind+2,&flow.actions); self.line(ind+1,"},");
                }
            }
            if let Some(f) = &focus {
                for line in focus_border_props(f) {
                    self.line(ind + 1, &line);
                }
            }
            self.line(ind + 1, "child:");
            ind += 1;
        } else if let Some(f) = focus.as_ref().filter(|_| n.kind == Kind::Button) {
            // ButtonCodeGen (0x41f93c): the button keeps its onPressed; the indicator only draws the
            // border while the button has keyboard focus.
            self.line(ind, "FFFocusIndicator(");
            for line in focus_border_props(f) {
                self.line(ind + 1, &line);
            }
            self.line(ind + 1, "child:");
            ind += 1;
        }
        // The widget's own alignment: an Align around it, outside its padding (as FlutterFlow writes it).
        if let Some((x, y)) = crate::render::align_self(n) {
            self.line(ind, &format!("Align(alignment: AlignmentDirectional({x:.1}, {y:.1}), child:"));
            ind += 1;
        }
        if n.props.padding != [0.0; 4] && !matches!(n.kind, Kind::Container | Kind::Card | Kind::Button) {
            self.line(ind, &format!("Padding(padding: {}, child:", edge(&n.props.padding)));
            ind += 1;
        }
        // A Button's padding around it (its `padding` is FFButtonOptions' own).
        if let Some(outer) = n.props.spec.get("outer_padding").filter(|_| n.kind == Kind::Button) {
            let v: Vec<f32> = outer.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if v.len() == 4 {
                self.line(ind, &format!("Padding(padding: {}, child:", edge(&[v[0], v[1], v[2], v[3]])));
                ind += 1;
            }
        }
        // Original custom-widget inspector help at 0x41afec0 specifies this wrapper.
        if n.kind == Kind::CustomWidget && n.props.enforce_custom_widget_dimensions {
            let width = dim(n.props.width_mode, n.props.width).unwrap_or("null".into());
            let height = dim(n.props.height_mode, n.props.height).unwrap_or("null".into());
            self.line(ind, &format!("Container(width: {width}, height: {height}, child:"));
            ind += 1;
        }
        let widget_start = self.out.len();
        self.widget(n, ind);
        let generated = self.out.split_off(widget_start);
        self.out.push_str(&crate::inspector::apply_advanced(&self.widget_callbacks(n,&generated),n,self.project));
        if !n.inspector.additional_properties.trim().is_empty() && crate::inspector::additional_errors(n.kind, &n.inspector.additional_properties).is_empty() {
            let original = self.out.split_off(widget_start);
            self.out.push_str(&crate::inspector::insert_additional(&original,n.kind,&n.inspector.additional_properties));
        }
        while ind > base {
            ind -= 1;
            self.line(ind, "),");
        }
    }

    fn callback_body(&self, n:&Node, triggers:&[Trigger], variable:&str) -> String {
        let mut g=Gen{project:self.project,out:String::new(),uses_state:false};
        if !variable.is_empty() {g.line(0,&format!("safeSetState(() {{ _ffValues['{}'] = {variable}; }});",n.id));}
        for flow in &n.flows {if triggers.contains(&flow.trigger) {
            let conditional=match flow.trigger {Trigger::OnToggledOn=>Some(format!("{variable} == true")),Trigger::OnToggledOff=>Some(format!("{variable} == false")),_=>None};
            if let Some(condition)=conditional.as_ref(){g.line(0,&format!("if ({condition}) {{"));}
            g.actions(usize::from(conditional.is_some()),&flow.actions);
            if conditional.is_some(){g.line(0,"}");}
        }}
        g.out
    }

    fn widget_callbacks(&self,n:&Node,code:&str)->String {
        let mut code=code.to_string();
        for variable in ["v","val","c"] {
            let old=format!("({variable}) => safeSetState(() {{ _ffValues['{}'] = {variable}; }})",n.id);
            if code.contains(&old) {
                let body=self.callback_body(n,&[Trigger::OnChanged,Trigger::OnSelected,Trigger::OnToggledOn,Trigger::OnToggledOff],variable);
                code=code.replace(&old,&format!("({variable}) async {{\n{body}}}"));
            }
        }
        if n.kind==Kind::TextField && n.flows.iter().any(|f|f.trigger==Trigger::OnSubmit) {
            let body=self.callback_body(n,&[Trigger::OnSubmit],"value");
            code=code.replacen("TextFormField(",&format!("TextFormField(onFieldSubmitted: (value) async {{\n{body}}},"),1);
        }
        if n.kind==Kind::PinCode && n.flows.iter().any(|f|f.trigger==Trigger::OnCompleted) {
            let body=self.callback_body(n,&[Trigger::OnCompleted],"value");
            code=code.replacen("PinCodeTextField(",&format!("PinCodeTextField(onCompleted: (value) async {{\n{body}}},"),1);
        }
        if n.kind==Kind::PageView && n.flows.iter().any(|f|f.trigger==Trigger::OnPageSwipe) {
            let body=self.callback_body(n,&[Trigger::OnPageSwipe],"value");
            code=code.replacen("PageView(",&format!("PageView(onPageChanged: (value) async {{\n{body}}},"),1);
        }
        if n.flows.iter().any(|f|f.trigger==Trigger::OnFocusChange) {
            let body=self.callback_body(n,&[Trigger::OnFocusChange],"");
            let expression=code.trim_end().trim_end_matches(',');
            code=format!("Focus(onFocusChange: (focused) async {{\n{body}}}, child: {expression}),\n");
        }
        code
    }

    fn children(&mut self, n: &Node, ind: usize) {
        self.children_sep(n, ind, None);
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

    /// A generated list's items expression and item variable name.
    /// One table column (DataColumn2, 0x4672c4): the header's label, its fixed width and sort.
    fn data_column(&mut self, header: &Node, ind: usize, prefix: &str) {
        self.line(ind, &format!("{prefix}DataColumn2("));
        self.line(ind + 1, "label: DefaultTextStyle.merge(");
        self.line(ind + 2, "softWrap: true,");
        self.line(ind + 2, "child:");
        match header.children.first() {
            Some(label) => self.node(label, ind + 3),
            None => self.line(ind + 3, "const SizedBox(),"),
        }
        self.line(ind + 1, "),");
        if header.props.width_mode == SizeMode::Fixed {
            self.line(ind + 1, &format!("fixedWidth: {:.1},", header.props.width));
        }
        if header.props.sortable {
            self.line(ind + 1, "onSort: onSortChanged,");
        }
        self.line(ind, "),");
    }

    /// A spec colour (widget_specs.rs) as Dart, or None while Unset.
    fn spec_color(&self, p: &Props, kind: Kind, key: &str) -> Option<String> {
        // A colour row set from a variable (its ⚙ in the panel) exports the variable.
        if let Some(v) = crate::bindings::dart_value(self.project, p, key) { return Some(v); }
        let c = crate::widget_specs::color(p, kind, key);
        (c != ColorRef::None).then(|| color(&c))
    }

    /// A switch row of a widget's table, or the variable set on it.
    fn spec_on(&self, p: &Props, kind: Kind, key: &str) -> String {
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| crate::widget_specs::on(p, kind, key).to_string())
    }

    /// A text row of a widget's table as a Dart string, or the variable set on it.
    fn spec_text(&self, p: &Props, kind: Kind, key: &str) -> String {
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| dart_str(&crate::widget_specs::text(p, kind, key)))
    }

    /// A short custom style (Theme Text Style, Font Size, Text Color) kept under `prefix` in the spec.
    fn spec_style(&self, p: &Props, kind: Kind, prefix: &str) -> String {
        use crate::widget_specs as ws;
        let mut extra = vec![];
        if let Some(size) = ws::opt(p, kind, &format!("{prefix}.size")) { extra.push(format!("fontSize: {size:.1}")); }
        if let Some(c) = self.spec_color(p, kind, &format!("{prefix}.color")) { extra.push(format!("color: {c}")); }
        let base = style(&ws::text(p, kind, &format!("{prefix}.style")));
        if extra.is_empty() { base } else { format!("{base}.override({})", extra.join(", ")) }
    }

    /// The radio button's text styles, sizes, colours and layout (right/radiobutton).
    fn radio_extras(&self, p: &Props, kind: Kind) -> String {
        use crate::widget_specs as ws;
        let mut out = format!(" textStyle: {},", self.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style }));
        if ws::on(p, kind, "selected.custom") { out.push_str(&format!(" selectedTextStyle: {},", self.spec_style(p, kind, "selected"))); }
        if let Some(c) = self.spec_color(p, kind, "unselected_color") { out.push_str(&format!(" inactiveRadioButtonColor: {c},")); }
        out.push_str(&format!(" optionHeight: {:.1},", ws::num(p, kind, "height")));
        if let Some(w) = ws::opt(p, kind, "width") { out.push_str(&format!(" optionWidth: {w:.1},")); }
        if let Some(s) = ws::opt(p, kind, "spacing") { out.push_str(&format!(" spacing: {s:.1},")); }
        out.push_str(&format!(" margin: {},", edge(&ws::pad(p, kind, "margin"))));
        out.push_str(&format!(" alignment: WrapAlignment.{},", match ws::text(p, kind, "align").as_str() { "Center" => "center", "End" => "end", _ => "start" }));
        out.push_str(&format!(" buttonOnRight: {},", ws::text(p, kind, "position") == "Right"));
        // Allow Unselected and Disable (right/strips/radiobutton).
        if ws::on(p, kind, "allow_unselected") { out.push_str(" toggleable: true,"); }
        if ws::on(p, kind, "disable") { out.push_str(" isDisabled: true,"); }
        out
    }

    /// A text style with the Text block's settings (colour, size, weight, family, styling, letter
    /// spacing, line height, shadows) over a theme style, as the Text arm writes it.
    fn text_style_code(&self, p: &Props, base: &str) -> String {
        let mut extra = String::new();
        if p.color != ColorRef::None || p.bindings.contains_key("color") { extra.push_str(&format!("color: {}, ", self.bound_color(p, "color", &p.color))); }
        if p.font_size > 0.0 || p.bindings.contains_key("font_size") { extra.push_str(&format!("fontSize: {:.1}, ", self.number(p, "font_size", p.font_size))); }
        let b = &p.button;
        if p.bold { extra.push_str("fontWeight: FontWeight.w600, "); } else if b.font_weight != 400 && b.font_weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", b.font_weight)); }
        if !b.font_family.is_empty() { extra.push_str(&format!("fontFamily: '{}', ", b.font_family.replace('\'', ""))); }
        if p.italic { extra.push_str("fontStyle: FontStyle.italic, "); }
        match (p.underline, b.strikethrough) {
            (true, true) => extra.push_str("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), "),
            (true, false) => extra.push_str("decoration: TextDecoration.underline, "),
            (false, true) => extra.push_str("decoration: TextDecoration.lineThrough, "),
            _ => {}
        }
        if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!("letterSpacing: {:.1}, ", self.number(p, "letter_spacing", b.letter_spacing))); }
        if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!("lineHeight: {:.2}, ", self.number(p, "line_height", b.line_height))); }
        if !b.text_shadows.is_empty() {
            let shadows: Vec<String> = b.text_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
            extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
        }
        if extra.is_empty() { style(base) } else { format!("{}.override({})", style(base), extra.trim_end_matches(", ")) }
    }

    /// `onChanged` of a Switch / Checkbox: null while its disabled condition (… Disable Options,
    /// the "disabled" binding) holds.
    fn disabled_or(&self, p: &Props, on_changed: &str) -> String {
        if !p.form.disable_options { return on_changed.to_string(); }
        match crate::bindings::dart_value(self.project, p, "disabled") {
            Some(condition) => format!("({condition}) ? null : {on_changed}"),
            None => on_changed.to_string(),
        }
    }

    /// The ListView's Empty List Widget as code, with the generated list it watches.
    fn list_empty_widget(&mut self, n: &Node) -> Option<(String, String)> {
        let lv = &n.props.list_view;
        if !lv.show_empty { return None; }
        let (list, _) = self.dynamic_items(n)?;
        let mut widget = if lv.empty_kind == "Image" {
            let source = lv.empty_image.trim();
            if source.is_empty() { return None; }
            if crate::media::is_remote(source) { format!("Image.network({})", dart_str(source)) } else { format!("Image.asset('{}')", esc(&crate::media::export_path(source))) }
        } else {
            self.project.component(lv.empty_component)?;
            let mut node = Node::new(Kind::ComponentRef);
            node.props.component = lv.empty_component;
            let start = self.out.len();
            self.node(&node, 0);
            self.out.split_off(start).trim().trim_end_matches(',').to_string()
        };
        if lv.empty_width.is_some() || lv.empty_height.is_some() {
            let dim = |v: Option<f32>| v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into());
            widget = format!("SizedBox(width: {}, height: {}, child: {widget})", dim(lv.empty_width), dim(lv.empty_height));
        }
        if lv.empty_center { widget = format!("Center(child: {widget})"); }
        Some((list, widget))
    }

    fn dynamic_items(&self, n: &Node) -> Option<(String, String)> {
        let dynamic = n.inspector.dynamic.as_ref().filter(|d| crate::inspector::dynamic_supported(n.kind) && crate::inspector::dynamic_name_error(&d.variable).is_none())?;
        let source = dynamic.value.as_ref()?;
        n.children.first()?;
        let value = crate::variable_sources::dart(source, self.project);
        let value = if source.source == crate::bindings::Source::BackendQuery {
            let path = source.args.get("path").map(|v| v.value.as_str()).unwrap_or("$");
            format!("ffQueryPath({value}, {})", state_literal(VarType::String, path))
        } else { value };
        let list = if dynamic.max_items > 0 { format!("(({value}) as List? ?? const []).take({}).toList()", dynamic.max_items) }
            else { format!("(({value}) as List? ?? const [])") };
        Some((list, camel(&dynamic.variable)))
    }

    fn dynamic_list(&mut self, n: &Node, ind: usize, prefix: &str, sep: Option<String>) -> bool {
        let Some((list, variable)) = self.dynamic_items(n) else { return false };
        let template = &n.children[0];
        self.line(ind, &format!("{prefix}(() {{"));
        self.line(ind + 1, &format!("final items{} = {list};", n.id));
        self.line(ind + 1, &format!("return List<Widget>.generate(items{}.length, ({variable}Index) {{", n.id));
        self.line(ind + 2, &format!("final {variable} = items{}[{variable}Index];", n.id));
        self.line(ind + 2, "return [");
        self.collection_node(template, ind + 3);
        self.line(ind + 2, "].first;");
        self.line(ind + 1, "});");
        self.line(ind, &format!("}})(){},", sep.map(|s| format!(".divide({s})")).unwrap_or_default()));
        true
    }

    /// _generatePositionedListViewCode (0x45cb04): a generated ListView moved by Scroll To Index
    /// is a `ScrollablePositionedList.builder` (`.separated` with spacing) with an item scroll
    /// controller and an item positions listener, built item by item.
    fn positioned_list(&mut self, n: &Node, ind: usize) {
        let Some((list, variable)) = self.dynamic_items(n) else { return };
        let separator = self.list_separator_code(n);
        self.line(ind, "Builder(builder: (context) {");
        self.line(ind + 1, &format!("final items{} = {list};", n.id));
        self.line(ind + 1, &format!("return ScrollablePositionedList.{}(", if separator.is_some() { "separated" } else { "builder" }));
        self.line(ind + 2, &format!("itemScrollController: _ffItemScrollControllers['{}'] ??= ItemScrollController(),", n.id));
        self.line(ind + 2, &format!("itemPositionsListener: _ffItemPositionsListeners['{}'] ??= ItemPositionsListener.create(),", n.id));
        self.line(ind + 2, &format!("padding: {},", self.list_padding_code(n)));
        self.line(ind + 2, "shrinkWrap: true,");
        self.line(ind + 2, "scrollDirection: Axis.vertical,");
        self.line(ind + 2, &format!("itemCount: items{}.length,", n.id));
        if let Some(separator) = separator {
            self.line(ind + 2, &format!("separatorBuilder: (_, __) => {separator},"));
        }
        self.line(ind + 2, &format!("itemBuilder: (context, {variable}Index) {{"));
        self.line(ind + 3, &format!("final {variable} = items{}[{variable}Index];", n.id));
        self.line(ind + 3, "return [");
        self.collection_node(&n.children[0], ind + 4);
        self.line(ind + 3, "].first;");
        self.line(ind + 2, "},");
        self.line(ind + 1, ");");
        self.line(ind, "}),");
    }

    /// The list's padding (0x45bbd4-0x45bd2c): `EdgeInsets.symmetric(<axis>: <spacing>)` with
    /// Apply to Start & End and no component separator, else `EdgeInsets.fromLTRB(...)` with
    /// Start / End Spacing on the list's axis, or `EdgeInsets.zero` when none is set.
    fn list_padding_code(&self, n: &Node) -> String {
        let p = &n.props;
        let lv = &p.list_view;
        let horizontal = crate::model::list_horizontal(n);
        if lv.apply_to_start_end && crate::model::list_separator_component(self.project, n).is_none() {
            if p.spacing <= 0.0 && !p.bindings.contains_key("spacing") {
                return "EdgeInsets.zero".into();
            }
            return format!("EdgeInsets.symmetric({}: {:.1})", if horizontal { "horizontal" } else { "vertical" }, self.number(p, "spacing", p.spacing));
        }
        let (start_var, end_var) = (crate::bindings::dart_value(self.project, p, "start_spacing"), crate::bindings::dart_value(self.project, p, "end_spacing"));
        if lv.start_spacing.is_none() && lv.end_spacing.is_none() && start_var.is_none() && end_var.is_none() {
            return "EdgeInsets.zero".into();
        }
        // A spacing set from a variable (its ⚙) is the variable.
        let value = |var: &Option<String>, v: Option<f32>, on: bool| if !on { "0".to_string() } else if let Some(e) = var { e.clone() } else { v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "0".into()) };
        format!("EdgeInsets.fromLTRB({}, {}, {}, {})", value(&start_var, lv.start_spacing, horizontal), value(&start_var, lv.start_spacing, !horizontal), value(&end_var, lv.end_spacing, horizontal), value(&end_var, lv.end_spacing, !horizontal))
    }

    /// What separates the items (_isSeparated 0x45e0f0): the component, as
    /// `SizedBox(width: <w|null>, height: <h|null>, child: <Component>Widget())`
    /// (_generateSeparatorComponentCode 0x45e210), else the spacing as `SizedBox(height: …)`
    /// (`width:` on a horizontal list); none without spacing. Reorderable lists have none.
    fn list_separator_code(&self, n: &Node) -> Option<String> {
        let p = &n.props;
        if p.list_view.reorderable {
            return None;
        }
        if let Some(component) = crate::model::list_separator_component(self.project, n) {
            let dimension = |v: Option<f32>| v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "null".into());
            return Some(format!("SizedBox(width: {}, height: {}, child: {}Widget({}))", dimension(p.list_view.separator_width), dimension(p.list_view.separator_height), pascal(&component.name), component_default_args(component)));
        }
        (p.spacing > 0.0 || p.bindings.contains_key("spacing"))
            .then(|| format!("SizedBox({}: {:.1})", if crate::model::list_horizontal(n) { "width" } else { "height" }, self.number(p, "spacing", p.spacing)))
    }

    fn plain_list(&mut self, n: &Node, ind: usize) {
        let p = &n.props;
        self.line(ind, "ListView(");
        if starts_at_end_as_plain_list(self.project, n) || crate::actions::scroll_targets(self.project).contains(&n.id.to_string()) {
            self.line(ind + 1, &format!("controller: {},", scroll_controller(n.id)));
        }
        self.line(ind + 1, &format!("padding: {},", self.list_padding_code(n)));
        // ListViewCodeGen.internalGenerateCode (0x45bb00): `primary: false,` unless Primary is on.
        if !list_primary(n) {
            self.line(ind + 1, "primary: false,");
        }
        self.line(ind + 1, "shrinkWrap: true,");
        self.line(ind + 1, "scrollDirection: Axis.vertical,");
        let _ = p;
        let sep = self.list_separator_code(n);
        self.children_sep(n, ind + 1, sep);
        self.line(ind, "),");
    }

    /// _wrapInScrollNotificationListener (0x45d174): the list (after wrapInStartAtEnd) inside a
    /// `NotificationListener<ScrollNotification>` running On Scrolled To End when a scroll ends
    /// at the end, On Scrolled To Start when it ends at the start, and On Scroll Direction Changed
    /// when the user's scroll direction changes; each in `(() async { ... })();`.
    fn scroll_listener(&mut self, n: &Node, ind: usize, build: fn(&mut Self, &Node, usize)) {
        let has = |trigger: Trigger| n.flows.iter().any(|f| f.trigger == trigger && !f.actions.is_empty());
        let wrap = |g: &mut Self, at: usize| {
            if starts_at_end_as_plain_list(g.project, n) { g.start_at_end(n, at, build) } else { build(g, n, at) }
        };
        let positioned = crate::actions::uses_positioned_list(self.project, n);
        // Bindings on the list's scroll offset (not on a positioned list) and direction.
        let reads_pixels = !positioned && crate::variable_sources::list_reads(self.project, n.id, &crate::variable_sources::PIXEL_STATES);
        let reads_direction = crate::variable_sources::list_reads(self.project, n.id, &["_ScrollDirection_"]);
        // _wrapInScrollMetricsListener (0x45cfc0) goes outside, around the notification listener.
        let (offset, max_extent, rebuilt) = (format!("_ffScrollOffsets['{}']", n.id), format!("_ffScrollMaxExtents['{}']", n.id), format!("_ffScrollOffsetsRebuilt['{}']", n.id));
        let mut ind = ind;
        let outer = ind;
        if reads_pixels {
            self.line(ind, "NotificationListener<ScrollMetricsNotification>(");
            self.line(ind + 1, "onNotification: (notification) {");
            self.line(ind + 2, &format!("if (notification.depth == 0 && (({offset} ?? 0.0) != notification.metrics.pixels || ({max_extent} ?? 0.0) != notification.metrics.maxScrollExtent)) {{"));
            self.line(ind + 3, &format!("{offset} = notification.metrics.pixels;"));
            self.line(ind + 3, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
            self.line(ind + 3, &format!("{rebuilt} = {offset} ?? 0.0;"));
            self.line(ind + 3, "safeSetState(() {});");
            self.line(ind + 2, "}");
            self.line(ind + 2, "return false;");
            self.line(ind + 1, "},");
            self.line(ind + 1, "child:");
            ind += 2;
        }
        let close_outer = |g: &mut Self| if reads_pixels { g.line(outer, "),"); };
        if !has(Trigger::OnScrolledToEnd) && !has(Trigger::OnScrolledToStart) && !has(Trigger::OnScrollDirectionChanged) && !reads_pixels && !reads_direction {
            wrap(self, ind);
            return close_outer(self);
        }
        let locals = |body: &str| {
            let mut lines = vec![];
            if body.contains("scrollPixels") {
                lines.push(format!("final scrollPixels = {};", if positioned { "0.0" } else { "notification.metrics.pixels" }));
            }
            if body.contains("scrollMaxExtent") {
                lines.push(format!("final scrollMaxExtent = {};", if positioned { "0.0" } else { "notification.metrics.maxScrollExtent" }));
            }
            lines
        };
        self.line(ind, "NotificationListener<ScrollNotification>(");
        self.line(ind + 1, "onNotification: (notification) {");
        // 0x45d344-0x45d408: the scroll offset follows updates (rebuilding past a threshold) and
        // settles at the end of a scroll.
        if reads_pixels {
            self.line(ind + 2, "if (notification is ScrollUpdateNotification && notification.depth == 0) {");
            self.line(ind + 3, &format!("{offset} = notification.metrics.pixels;"));
            self.line(ind + 3, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
            self.line(ind + 3, &format!("if ((({offset} ?? 0.0) - ({rebuilt} ?? 0.0)).abs() >= {SCROLL_OFFSET_REBUILD_THRESHOLD}) {{"));
            self.line(ind + 4, &format!("{rebuilt} = {offset} ?? 0.0;"));
            self.line(ind + 4, "safeSetState(() {});");
            self.line(ind + 3, "}");
            self.line(ind + 2, "}");
            self.line(ind + 2, "if (notification is ScrollEndNotification && notification.depth == 0) {");
            self.line(ind + 3, &format!("{offset} = notification.metrics.pixels;"));
            self.line(ind + 3, &format!("{max_extent} = notification.metrics.maxScrollExtent;"));
            self.line(ind + 3, &format!("{rebuilt} = {offset} ?? 0.0;"));
            self.line(ind + 3, "safeSetState(() {});");
            self.line(ind + 2, "}");
        }
        // 0x45d454: the direction value, when a binding reads it.
        if reads_direction {
            let field = format!("_ffScrollDirections['{}']", n.id);
            self.line(ind + 2, &format!("if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction.ffScrollDirection != {field}) {{"));
            self.line(ind + 3, &format!("safeSetState(() => {field} = notification.direction.ffScrollDirection);"));
            self.line(ind + 2, "}");
        }
        let threshold = SCROLL_EDGE_THRESHOLD;
        for (trigger, condition) in [
            (Trigger::OnScrolledToEnd, format!("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= {threshold} && notification.metrics.extentAfter <= notification.metrics.extentBefore")),
            (Trigger::OnScrolledToStart, format!("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentBefore <= {threshold} && notification.metrics.extentBefore < notification.metrics.extentAfter")),
        ] {
            if !has(trigger) {
                continue;
            }
            let body = self.callback_body(n, &[trigger], "");
            self.line(ind + 2, &format!("if ({condition}) {{"));
            for local in locals(&body) {
                self.line(ind + 3, &local);
            }
            self.line(ind + 3, "(() async {");
            self.out.push_str(&body);
            self.line(ind + 3, "})();");
            self.line(ind + 2, "}");
        }
        if has(Trigger::OnScrollDirectionChanged) {
            let last = format!("_ffScrollLastDirections['{}']", n.id);
            let body = self.callback_body(n, &[Trigger::OnScrollDirectionChanged], "");
            self.line(ind + 2, &format!("if (notification is UserScrollNotification && notification.depth == 0 && notification.direction != ScrollDirection.idle && notification.direction != {last}) {{"));
            self.line(ind + 3, &format!("{last} = notification.direction;"));
            // 0x45d6b0: the actions may read the direction as FFScrollDirection.
            if body.contains("scrollDirection") {
                self.line(ind + 3, "final scrollDirection = notification.direction.ffScrollDirection;");
            }
            self.line(ind + 3, "(() async {");
            self.out.push_str(&body);
            self.line(ind + 3, "})();");
            self.line(ind + 2, "}");
        }
        self.line(ind + 2, "return false;");
        self.line(ind + 1, "},");
        self.line(ind + 1, "child:");
        wrap(self, ind + 2);
        self.line(ind, "),");
        close_outer(self);
    }

    /// _wrapInItemPositionsListener (0x45c818): a positioned list whose visible items a binding
    /// reads listens to its item positions once, keeping the first, last and visible indexes.
    fn positioned_with_positions(&mut self, n: &Node, ind: usize) {
        if !crate::variable_sources::list_reads(self.project, n.id, &crate::variable_sources::ITEM_STATES) {
            return self.positioned_list(n, ind);
        }
        let id = n.id;
        let (attached, listener) = (format!("_ffItemPositionsAttached['{id}']"), format!("_ffItemPositionsListeners['{id}']"));
        let (first, last, visible) = (format!("_ffFirstVisibleIndexes['{id}']"), format!("_ffLastVisibleIndexes['{id}']"), format!("_ffVisibleIndexes['{id}']"));
        self.line(ind, "Builder(");
        self.line(ind + 1, "builder: (context) {");
        self.line(ind + 2, &format!("if (!({attached} ?? false)) {{"));
        self.line(ind + 3, &format!("{attached} = true;"));
        self.line(ind + 3, &format!("({listener} ??= ItemPositionsListener.create()).itemPositions.addListener(() {{"));
        self.line(ind + 4, &format!("final positions = {listener}!.itemPositions.value;"));
        self.line(ind + 4, "if (positions.isEmpty) {");
        self.line(ind + 5, &format!("if (({visible} ?? <int>[]).isNotEmpty) {{"));
        self.line(ind + 6, "safeSetState(() {");
        self.line(ind + 7, &format!("{first} = 0;"));
        self.line(ind + 7, &format!("{last} = 0;"));
        self.line(ind + 7, &format!("{visible} = [];"));
        self.line(ind + 6, "});");
        self.line(ind + 5, "}");
        self.line(ind + 5, "return;");
        self.line(ind + 4, "}");
        self.line(ind + 4, "final indexes = positions.map((position) => position.index).toList()..sort();");
        self.line(ind + 4, &format!("if (indexes.length == ({visible} ?? <int>[]).length && indexes.first == ({first} ?? 0) && indexes.last == ({last} ?? 0)) {{"));
        self.line(ind + 5, "return;");
        self.line(ind + 4, "}");
        self.line(ind + 4, "safeSetState(() {");
        self.line(ind + 5, &format!("{first} = indexes.first;"));
        self.line(ind + 5, &format!("{last} = indexes.last;"));
        self.line(ind + 5, &format!("{visible} = indexes;"));
        self.line(ind + 4, "});");
        self.line(ind + 3, "});");
        self.line(ind + 2, "}");
        self.line(ind + 2, "return");
        self.positioned_list(n, ind + 3);
        self.out.truncate(self.out.trim_end().len() - 1);
        self.out.push_str(";\n");
        self.line(ind + 1, "},");
        self.line(ind, "),");
    }

    /// wrapInStartAtEnd (0x45c628): after the first frame, jump once to the end of the list.
    fn start_at_end(&mut self, n: &Node, ind: usize, build: fn(&mut Self, &Node, usize)) {
        if !starts_at_end_as_plain_list(self.project, n) {
            return build(self, n, ind);
        }
        let controller = format!("_ffScrollControllers['{}']", n.id);
        let applied = format!("_ffStartAtEndApplied['{}']", n.id);
        self.line(ind, "Builder(");
        self.line(ind + 1, "builder: (context) {");
        self.line(ind + 2, "WidgetsBinding.instance.addPostFrameCallback((_) {");
        self.line(ind + 3, &format!("if (true && !({applied} ?? false) && ({controller}?.hasClients ?? false)) {{"));
        self.line(ind + 4, &format!("{applied} = true;"));
        self.line(ind + 4, &format!("{controller}!.jumpTo({controller}!.position.maxScrollExtent);"));
        self.line(ind + 3, "}");
        self.line(ind + 2, "});");
        self.line(ind + 2, "return");
        build(self, n, ind + 3);
        self.out.truncate(self.out.trim_end().len() - 1);
        self.out.push_str(";\n");
        self.line(ind + 1, "},");
        self.line(ind, "),");
    }

    /// ListViewCodeGen.internalGenerateCode (0x45b400) for a reorderable list: a
    /// `ReorderableListView.builder` with `proxyDecorator`, `buildDefaultDragHandles: false`
    /// unless the default handles are kept, and `onReorder`; each item gets a key and, by drag
    /// handle, a drag listener on the whole item or on a component at its end
    /// (internalGeneratedChildCode 0x423b5c).
    fn reorderable_list(&mut self, n: &Node, ind: usize) {
        let Some((list, variable)) = self.dynamic_items(n) else { return };
        let lv = n.props.list_view.clone();
        let template = &n.children[0];
        let index = format!("{variable}Index");
        self.line(ind, "Builder(builder: (context) {");
        self.line(ind + 1, &format!("final items{} = {list};", n.id));
        self.line(ind + 1, "return ReorderableListView.builder(");
        self.line(ind + 2, &format!("padding: {},", self.list_padding_code(n)));
        if !list_primary(n) {
            self.line(ind + 2, "primary: false,");
        }
        self.line(ind + 2, "shrinkWrap: true,");
        self.line(ind + 2, "scrollDirection: Axis.vertical,");
        if starts_at_end_as_plain_list(self.project, n) || crate::actions::scroll_targets(self.project).contains(&n.id.to_string()) {
            self.line(ind + 2, &format!("scrollController: {},", scroll_controller(n.id)));
        }
        self.line(ind + 2, "proxyDecorator: (Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child),");
        if lv.drag_handle != crate::model::DragHandle::Default {
            self.line(ind + 2, "buildDefaultDragHandles: false,");
        }
        self.line(ind + 2, &format!("itemCount: items{}.length,", n.id));
        self.line(ind + 2, &format!("itemBuilder: (context, {index}) {{"));
        self.line(ind + 3, &format!("final {variable} = items{}[{index}];", n.id));
        let key = format!("ValueKey(\"{}\" + '_' + {index}.toString())", template.id);
        let handle = self.project.component(lv.drag_component).filter(|_| lv.drag_handle == crate::model::DragHandle::Custom).cloned();
        if let Some(component) = handle {
            self.line(ind + 3, "return Stack(");
            self.line(ind + 4, &format!("key: {key},"));
            self.line(ind + 4, "children: [");
            self.node(template, ind + 5);
            self.line(ind + 5, "Positioned.fill(");
            self.line(ind + 6, "child: Align(");
            self.line(ind + 7, "alignment: AlignmentDirectional.centerEnd,");
            self.line(ind + 7, "child: MouseRegion(");
            self.line(ind + 8, "cursor: SystemMouseCursors.grab,");
            self.line(ind + 8, "child: ReorderableDragStartListener(");
            self.line(ind + 9, &format!("index: {index},"));
            self.line(ind + 9, &format!("child: {}Widget({}),", pascal(&component.name), component_default_args(&component)));
            self.line(ind + 8, "),");
            self.line(ind + 7, "),");
            self.line(ind + 6, "),");
            self.line(ind + 5, "),");
            self.line(ind + 4, "],");
            self.line(ind + 3, ");");
        } else if lv.drag_handle == crate::model::DragHandle::EntireItem {
            self.line(ind + 3, "return MouseRegion(");
            self.line(ind + 4, &format!("key: {key},"));
            self.line(ind + 4, "cursor: SystemMouseCursors.grab,");
            self.line(ind + 4, "child: ReorderableDragStartListener(");
            self.line(ind + 5, &format!("index: {index},"));
            self.line(ind + 5, "child:");
            self.node(template, ind + 6);
            self.line(ind + 4, "),");
            self.line(ind + 3, ");");
        } else {
            self.line(ind + 3, "return Container(");
            self.line(ind + 4, &format!("key: {key},"));
            self.line(ind + 4, "child:");
            self.node(template, ind + 5);
            self.line(ind + 3, ");");
        }
        self.line(ind + 2, "},");
        // onReorder comes last (0x45c05c, the final argument of the list).
        let body = self.callback_body(n, &[Trigger::OnReorder], "");
        self.line(ind + 2, "onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {");
        self.out.push_str(&body);
        self.line(ind + 2, "},");
        self.line(ind + 1, ");");
        self.line(ind, "}),");
    }

    fn widget(&mut self, n: &Node, ind: usize) {
        let p = &n.props;
        let widget_id = n.id;
        match n.kind {
            // textCodeBuild (0x41c35c): a selectable text sits in a SelectionArea unless the whole
            // app already is one (projectHasAppWideTextSelection 0x41d0a4).
            Kind::Text if p.selectable && !app_text_selection(self.project) => {
                self.line(ind, "SelectionArea(child:");
                let mut plain = n.clone();
                plain.props.selectable = false;
                self.node(&plain, ind + 1);
                self.line(ind, "),");
            }
            // textCodeBuild (0x41ccc4-0x41cea4): "Animate Changes" puts the text style in an
            // AnimatedDefaultTextStyle with the duration and, when set, the curve.
            Kind::Text if p.text_animation.is_some() && p.text_gradient.is_none() && !p.auto_size => {
                let animation = p.text_animation.clone().unwrap_or_default();
                let mut plain = n.clone();
                plain.props.text_animation = None;
                let inner = {
                    let mut g = Gen { project: self.project, out: String::new(), uses_state: false };
                    g.node(&plain, 0);
                    self.uses_state |= g.uses_state;
                    g.out
                };
                let style_line = inner.lines().find(|l| l.trim_start().starts_with("style: ")).map(|l| l.trim().to_string());
                self.line(ind, "AnimatedDefaultTextStyle(");
                if let Some(style) = &style_line {
                    self.line(ind + 1, style);
                }
                self.line(ind + 1, &format!("duration: Duration(milliseconds: {}),", animation.duration_ms.round() as i64));
                if let Some(curve) = &animation.curve {
                    self.line(ind + 1, &format!("curve: Curves.{},", crate::actions::curve_name(curve)));
                }
                self.line(ind + 1, "child:");
                for line in inner.lines().filter(|l| !l.trim_start().starts_with("style: ")) {
                    self.line(ind + 2, line);
                }
                self.line(ind, "),");
            }
            Kind::Text => {
                // textCodeBuild (0x41c35c): GradientText, else AutoSizeText, else Text.
                let widget = if p.text_gradient.is_some() { "GradientText" } else if p.auto_size { "AutoSizeText" } else { "Text" };
                self.line(ind, &format!("{widget}({},", self.bound_text(p, "text", &p.text)));
                if p.text_align != TextAlignment::Start {
                    self.line(ind + 1, &format!("textAlign: TextAlign.{},", match p.text_align { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }));
                }
                // A gradient doesn't allow Max Lines (0xe28730); Max Lines can be a variable.
                if (p.max_lines > 0 || p.bindings.contains_key("max_lines")) && p.text_gradient.is_none() {
                    self.line(ind + 1, &format!("maxLines: {},", self.integer(p, "max_lines", p.max_lines as i32)));
                }
                // _maybeOverflowReplacementCode (0x41d310): only when set.
                if let Some(mode) = p.text_overflow {
                    self.line(ind + 1, &format!("overflow: {},", mode.dart()));
                }
                if let Some(min) = p.min_font_size.filter(|_| p.auto_size && p.text_gradient.is_none()) {
                    self.line(ind + 1, &format!("minFontSize: {min:.1},"));
                }
                if let Some(gradient) = &p.text_gradient {
                    self.line(ind + 1, &format!("colors: [{}],", gradient.colors.iter().map(color).collect::<Vec<_>>().join(",")));
                    if !gradient.radial {
                        self.line(ind + 1, &format!("gradientDirection: {},", gradient.direction.dart()));
                    }
                    self.line(ind + 1, &format!("gradientType: {},", if gradient.radial { "GradientType.radial" } else { "GradientType.linear" }));
                    if gradient.radial {
                        // The radius as Dart prints the double (0x41c8b0).
                        self.line(ind + 1, &format!("radius: {},", crate::shaders::dart_double(gradient.radius as f64)));
                    }
                }
                let mut extra = String::new();
                if p.color != ColorRef::None || p.bindings.contains_key("color") {
                    extra.push_str(&format!("color: {}, ", self.bound_color(p, "color", &p.color)));
                }
                if p.font_size > 0.0 || p.bindings.contains_key("font_size") {
                    extra.push_str(&format!("fontSize: {:.1}, ", self.number(p, "font_size", p.font_size)));
                }
                let b = &p.button;
                if p.bold {
                    extra.push_str("fontWeight: FontWeight.w600, ");
                } else if b.font_weight != 400 {
                    extra.push_str(&format!("fontWeight: FontWeight.w{}, ", b.font_weight));
                }
                if !b.font_family.is_empty() { extra.push_str(&format!("fontFamily: '{}', ", b.font_family.replace('\'', ""))); }
                if p.italic { extra.push_str("fontStyle: FontStyle.italic, "); }
                match (p.underline, b.strikethrough) {
                    (true, true) => extra.push_str("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), "),
                    (true, false) => extra.push_str("decoration: TextDecoration.underline, "),
                    (false, true) => extra.push_str("decoration: TextDecoration.lineThrough, "),
                    _ => {}
                }
                if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!("letterSpacing: {:.1}, ", self.number(p, "letter_spacing", b.letter_spacing))); }
                if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!("lineHeight: {:.2}, ", self.number(p, "line_height", b.line_height))); }
                if !b.text_shadows.is_empty() {
                    let shadows: Vec<String> = b.text_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
                    extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
                }
                if extra.is_empty() {
                    self.line(ind + 1, &format!("style: {},", style(&p.style)));
                } else {
                    self.line(ind + 1, &format!("style: {}.override({}),", style(&p.style), extra.trim_end_matches(", ")));
                }
                self.line(ind, "),");
            }
            Kind::Timer => {
                let f = &p.form;
                self.line(ind, &format!("FlutterFlowTimer(initialTime: {}, style: {}, countUp: {}, format: {}, updateInterval: {}),", (p.value * 1000.0) as i64,
                    self.text_style_code(p, if p.style.is_empty() { "Headline Small" } else { &p.style }), f.count_up, dart_str(&f.timer_format), f.update_interval_ms.max(16.0) as i64));
            }
            Kind::Container | Kind::Card | Kind::Tooltip => {
                let x = &p.container;
                let name = match n.kind {
                    Kind::Card => "Card",
                    Kind::Tooltip => "AlignedTooltip",
                    _ if x.implicit_animated => "AnimatedContainer",
                    _ => "Container",
                };
                let safe = n.kind == Kind::Container && x.safe_area;
                if safe {
                    // Each edge of the Safe Area (spec "safe_edges": top, left, right, bottom).
                    match p.spec.get("safe_edges") {
                        Some(e) => {
                            let on: Vec<bool> = e.split(',').map(|x| x.trim() == "1").collect();
                            let at = |i: usize| on.get(i).copied().unwrap_or(true);
                            self.line(ind, &format!("SafeArea(top: {}, left: {}, right: {}, bottom: {}, child:", at(0), at(1), at(2), at(3)));
                        }
                        None => self.line(ind, "SafeArea(child:"),
                    }
                }
                // Show Tooltip on Focus: the tooltip's controller follows its child's focus.
                let on_focus = n.kind == Kind::Tooltip && crate::widget_specs::on(p, n.kind, "focus");
                if on_focus { self.line(ind, "FFTooltipOnFocus(builder: (tooltipController) =>"); }
                self.line(ind, &format!("{name}("));
                if on_focus { self.line(ind + 1, "controller: tooltipController,"); }
                if name == "AnimatedContainer" { self.line(ind + 1, "duration: const Duration(milliseconds: 100),"); self.line(ind + 1, "curve: Curves.easeInOut,"); }
                if n.kind == Kind::Tooltip {
                    // AlignedTooltip settings (right/tooltip): the message as content, the tail,
                    // the bubble's colour, radius, elevation and offset, direction and timings.
                    self.line(ind + 1, &format!("content: Padding(padding: const EdgeInsets.all(4.0), child: Text({}, style: {})),",
                        self.bound_text(p, "text", &p.text), self.text_style_code(p, if p.style.is_empty() { "Body Large" } else { &p.style })));
                    self.line(ind + 1, &format!("triggerMode: TooltipTriggerMode.{},", match p.form.tooltip_trigger.as_str() { "Long Press" => "longPress", "Manual" => "manual", _ => "tap" }));
                    self.line(ind + 1, &format!("preferredDirection: AxisDirection.{},", if p.form.prefer_above { "up" } else { "down" }));
                    {
                        use crate::widget_specs as ws;
                        let k = n.kind;
                        self.line(ind + 1, &format!("backgroundColor: {},", self.spec_color(p, k, "background").unwrap_or_else(|| "Colors.black87".into())));
                        self.line(ind + 1, &format!("elevation: {:.1},", self.number(p, "elevation", ws::num(p, k, "elevation"))));
                        self.line(ind + 1, &format!("borderRadius: BorderRadius.circular({:.1}),", self.number(p, "radius", ws::num(p, k, "radius"))));
                        self.line(ind + 1, &format!("offset: {:.1},", self.number(p, "offset", ws::num(p, k, "offset"))));
                        self.line(ind + 1, &format!("tailBaseWidth: {:.1},", self.number(p, "tail_w", ws::num(p, k, "tail_w"))));
                        self.line(ind + 1, &format!("tailLength: {:.1},", self.number(p, "tail_l", ws::num(p, k, "tail_l"))));
                        // round19/code/Tooltip.dart: 100 ms and 1500 ms written when unset.
                        self.line(ind + 1, &format!("waitDuration: const Duration(milliseconds: {}),", ws::opt(p, k, "wait").unwrap_or(100.0) as i64));
                        self.line(ind + 1, &format!("showDuration: const Duration(milliseconds: {}),", ws::opt(p, k, "show").unwrap_or(1500.0) as i64));
                    }
                } else if n.kind == Kind::Card {
                    // round19/code/Card.dart: clipBehavior Clip.antiAliasWithSaveLayer.
                    self.line(ind + 1, "clipBehavior: Clip.antiAliasWithSaveLayer,");
                    self.line(ind + 1, &format!("color: {},", self.bound_color(p, "fill", &p.fill)));
                    self.line(ind + 1, &format!("elevation: {:.1},", self.number(p, "elevation", p.elevation)));
                    self.line(ind + 1, &format!("shape: RoundedRectangleBorder(borderRadius: {}),", self.radius_code(p)));
                } else {
                    if let Some(w) = self.dimension(p, "width", p.width_mode, p.width) {
                        self.line(ind + 1, &format!("width: {w},"));
                    }
                    if let Some(h) = self.dimension(p, "height", p.height_mode, p.height) {
                        self.line(ind + 1, &format!("height: {h},"));
                    }
                    // Min / Max W and H: a number, ∞, a share of the screen (%) or a variable.
                    let limits = [("minWidth", "min_width", x.min_width), ("minHeight", "min_height", x.min_height), ("maxWidth", "max_width", x.max_width), ("maxHeight", "max_height", x.max_height)];
                    let parts: Vec<String> = limits.iter().filter_map(|(arg, key, v)| {
                        let value = if let Some(var) = crate::bindings::dart_value(self.project, p, key) { var }
                            else if *v == 0.0 { return None }
                            else if v.is_infinite() { "double.infinity".into() }
                            else if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") {
                                format!("MediaQuery.sizeOf(context).{} * {:.2}", if key.ends_with("width") { "width" } else { "height" }, v / 100.0)
                            } else { format!("{v:.1}") };
                        Some(format!("{arg}: {value}"))
                    }).collect();
                    if !parts.is_empty() { self.line(ind + 1, &format!("constraints: BoxConstraints({}),", parts.join(", "))); }
                    if x.clip { self.line(ind + 1, "clipBehavior: Clip.antiAlias,"); }
                    self.line(ind + 1, "decoration: BoxDecoration(");
                    if !x.background_image.is_empty() {
                        self.line(ind + 2, &format!("image: DecorationImage(fit: BoxFit.cover, image: Image.asset('assets/images/{}').image),", crate::media::name(&x.background_image).replace('\'', "")));
                    }
                    if p.circular { self.line(ind + 2, "shape: BoxShape.circle,"); }
                    if p.gradient {
                        self.line(ind + 2, &format!("gradient: LinearGradient(colors: [{}, {}], begin: AlignmentDirectional(0.0, -1.0), end: AlignmentDirectional(0, 1.0)),", self.bound_color(p, "fill", &p.fill), self.bound_color(p, "gradient_to", &p.gradient_to)));
                    } else {
                        self.line(ind + 2, &format!("color: {},", self.bound_color(p, "fill", &p.fill)));
                    }
                    if p.elevation > 0.0 || p.bindings.contains_key("elevation") || x.box_shadow {
                        let elevation = if p.elevation > 0.0 { p.elevation } else { 2.0 };
                        self.line(ind + 2, &format!("boxShadow: [BoxShadow(blurRadius: {:.1}, color: Color(0x33000000), offset: Offset(0.0, {:.1}))],", elevation * 3.0, self.number(p, "elevation", elevation)));
                    }
                    // Each corner (spec "radii") or its variable, else all of them.
                    if !p.circular && (p.radius > 0.0 || p.bindings.contains_key("radius") || p.spec.contains_key("radii") || crate::right::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k))) {
                        self.line(ind + 2, &format!("borderRadius: {},", self.radius_code(p)));
                    }
                    if p.border_width > 0.0 || p.bindings.contains_key("border_width") {
                        let side = format!("BorderSide(color: {}, width: {:.1})", self.bound_color(p, "border_color", &p.border_color), self.number(p, "border_width", p.border_width));
                        if x.border_sides == [true; 4] {
                            self.line(ind + 2, &format!("border: Border.fromBorderSide({side}),"));
                        } else {
                            let parts: Vec<String> = ["top", "right", "bottom", "left"].iter().zip(x.border_sides).filter(|(_, on)| *on).map(|(k, _)| format!("{k}: {side}")).collect();
                            self.line(ind + 2, &format!("border: Border({}),", parts.join(", ")));
                        }
                    }
                    self.line(ind + 1, "),");
                    if p.padding != [0.0; 4] {
                        self.line(ind + 1, &format!("padding: {},", edge(&p.padding)));
                    }
                    if !n.children.is_empty() {
                        self.line(ind + 1, &format!("alignment: {},", p.align.dart()));
                    }
                }
                if let Some(c) = n.children.first() {
                    self.line(ind + 1, "child:");
                    if n.kind == Kind::Card && p.padding != [0.0; 4] {
                        self.line(ind + 2, &format!("Padding(padding: {}, child:", edge(&p.padding)));
                        self.node(c, ind + 3);
                        self.line(ind + 2, "),");
                    } else {
                        self.node(c, ind + 2);
                    }
                } else if n.kind == Kind::Tooltip {
                    // AlignedTooltip needs something to point at.
                    self.line(ind + 1, "child: const SizedBox(),");
                }
                self.line(ind, "),");
                if on_focus { self.line(ind, "),"); }
                if safe { self.line(ind, "),"); }
            }
            // FlexCodeGen.internalGenerateCode 0x44485c: `direction: <cond> ? Axis.horizontal : Axis.vertical`
            // when bound, else the literal axis, then the same body as Row/Column.
            Kind::Flex | Kind::Row | Kind::Column if n.props.scroll.scrollable || (n.props.scroll.intrinsic && n.kind != Kind::Flex) => {
                // generateInternalCodeFlex (0x4449f8): the flex in IntrinsicWidth (Column) or
                // IntrinsicHeight (Row), then in a SingleChildScrollView when scrollable.
                let sc = n.props.scroll.clone();
                let mut inner = n.clone();
                inner.props.scroll = ScrollSettings { scrollable: false, intrinsic: false, ..sc.clone() };
                let mut at = ind;
                if sc.scrollable {
                    self.line(at, "SingleChildScrollView(");
                    if crate::model::lays_out_horizontally(n) {
                        self.line(at + 1, "scrollDirection: Axis.horizontal,");
                    }
                    if n.kind == Kind::Column && !sc.primary {
                        self.line(at + 1, "primary: false,");
                    }
                    if let Some(physics) = sc.physics.dart() {
                        self.line(at + 1, &format!("physics: const {physics}(),"));
                    }
                    if crate::actions::scroll_targets(self.project).contains(&n.id.to_string()) {
                        self.line(at + 1, &format!("controller: {},", scroll_controller(n.id)));
                    }
                    self.line(at + 1, "child:");
                    at += 2;
                }
                let intrinsic = sc.intrinsic && n.kind != Kind::Flex;
                if intrinsic {
                    self.line(at, &format!("{}(child:", if n.kind == Kind::Row { "IntrinsicHeight" } else { "IntrinsicWidth" }));
                }
                // The bare widget: the node's own wrappers (padding, visibility...) stay outside.
                self.widget(&inner, at + usize::from(intrinsic));
                if intrinsic {
                    self.line(at, "),");
                }
                if sc.scrollable {
                    self.line(ind, "),");
                }
            }
            Kind::Flex => {
                let horizontal = crate::model::lays_out_horizontally(n);
                let direction = match crate::bindings::dart_value(self.project, p, "flex_horizontal") {
                    Some(condition) => format!("({condition}) ? Axis.horizontal : Axis.vertical"),
                    None => if horizontal { "Axis.horizontal".into() } else { "Axis.vertical".into() },
                };
                self.line(ind, "Flex(");
                self.line(ind + 1, &format!("direction: {direction},"));
                self.line(ind + 1, &format!("mainAxisSize: {},", crate::bindings::dart_value(self.project, p, "main_axis_size").unwrap_or_else(|| if n.inspector.widget_fields.get("mainAxisSize").is_some_and(|i| i.value == "min") { "MainAxisSize.min".into() } else { "MainAxisSize.max".into() })));
                self.line(ind + 1, &format!("mainAxisAlignment: {},", crate::bindings::dart_value(self.project, p, "main_axis").unwrap_or_else(|| main_axis(p.main_axis).to_string())));
                self.line(ind + 1, &format!("crossAxisAlignment: {},", crate::bindings::dart_value(self.project, p, "cross_axis").unwrap_or_else(|| cross_axis(p.cross_axis).to_string())));
                let sep = (p.spacing > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox({}: {:.1})", if horizontal { "width" } else { "height" }, self.number(p, "spacing", p.spacing)));
                self.children_sep(n, ind + 1, sep);
                self.line(ind, "),");
            }
            Kind::Row | Kind::Column => {
                self.line(ind, &format!("{}(", if n.kind == Kind::Row { "Row" } else { "Column" }));
                self.line(ind + 1, &format!("mainAxisSize: {},", crate::bindings::dart_value(self.project, p, "main_axis_size").unwrap_or_else(|| if n.inspector.widget_fields.get("mainAxisSize").is_some_and(|i| i.value == "min") { "MainAxisSize.min".into() } else { "MainAxisSize.max".into() })));
                self.line(ind + 1, &format!("mainAxisAlignment: {},", crate::bindings::dart_value(self.project, p, "main_axis").unwrap_or_else(|| main_axis(p.main_axis).to_string())));
                self.line(ind + 1, &format!("crossAxisAlignment: {},", crate::bindings::dart_value(self.project, p, "cross_axis").unwrap_or_else(|| cross_axis(p.cross_axis).to_string())));
                let axis = if n.kind == Kind::Row { "width" } else { "height" };
                let sep = (p.spacing > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox({axis}: {:.1})", self.number(p, "spacing", p.spacing)));
                // Apply to Start & End / Start Spacing / End Spacing.
                let (lead, trail) = crate::model::list_padding(self.project, n);
                let mut edges = String::new();
                // Start / End Spacing can come from variables (their ⚙: right/strips/row).
                let lead_var = crate::bindings::dart_value(self.project, p, "start_spacing").filter(|_| !p.list_view.apply_to_start_end);
                let trail_var = crate::bindings::dart_value(self.project, p, "end_spacing").filter(|_| !p.list_view.apply_to_start_end);
                if let Some(v) = lead_var { edges.push_str(&format!(".addToStart(SizedBox({axis}: {v}))")); } else if lead > 0.0 { edges.push_str(&format!(".addToStart(SizedBox({axis}: {lead:.1}))")); }
                if let Some(v) = trail_var { edges.push_str(&format!(".addToEnd(SizedBox({axis}: {v}))")); } else if trail > 0.0 { edges.push_str(&format!(".addToEnd(SizedBox({axis}: {trail:.1}))")); }
                if edges.is_empty() || n.inspector.dynamic.is_some() {
                    self.children_sep(n, ind + 1, sep);
                } else {
                    self.line(ind + 1, "children: <Widget>[");
                    for c in &n.children { self.collection_node(c, ind + 2); }
                    self.line(ind + 1, &format!("]{}{edges},", sep.map(|s| format!(".divide({s})")).unwrap_or_default()));
                }
                self.line(ind, "),");
            }
            Kind::Stack => {
                self.line(ind, "Stack(");
                self.line(ind + 1, &format!("alignment: {},", p.align.dart()));
                self.children(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::ListView if crate::actions::uses_positioned_list(self.project, n) && self.dynamic_items(n).is_some() => {
                self.scroll_listener(n, ind, Self::positioned_with_positions);
            }
            Kind::ListView if n.props.list_view.reorderable && self.dynamic_items(n).is_some() => self.scroll_listener(n, ind, Self::reorderable_list),
            Kind::ListView => match self.list_empty_widget(n) {
                // Empty List Widget: a Builder returns it while the generated list is empty.
                Some((list, widget)) => {
                    let start = self.out.len();
                    self.scroll_listener(n, ind + 1, Self::plain_list);
                    let body = self.out.split_off(start);
                    self.line(ind, "Builder(builder: (context) {");
                    self.line(ind + 1, &format!("if (({list}).isEmpty) {{"));
                    self.line(ind + 2, &format!("return {widget};"));
                    self.line(ind + 1, "}");
                    self.line(ind + 1, "return");
                    self.out.push_str(body.trim_end().trim_end_matches(','));
                    self.out.push_str(";\n");
                    self.line(ind, "}),");
                }
                None => self.scroll_listener(n, ind, Self::plain_list),
            },
            Kind::GridView => {
                self.line(ind, "GridView(");
                if crate::actions::scroll_targets(self.project).contains(&n.id.to_string()) {
                    self.line(ind + 1, &format!("controller: {},", scroll_controller(n.id)));
                }
                let (lead_v, trail_v) = (p.list_view.start_spacing.unwrap_or(0.0), p.list_view.end_spacing.unwrap_or(0.0));
                let horizontal = n.inspector.widget_fields.get("scrollDirection").is_some_and(|i| i.value == "horizontal");
                // Start / End Spacing or their variables (⚙: right/strips/gridview).
                let lead = crate::bindings::dart_value(self.project, p, "start_spacing").unwrap_or_else(|| format!("{lead_v:.1}"));
                let trail = crate::bindings::dart_value(self.project, p, "end_spacing").unwrap_or_else(|| format!("{trail_v:.1}"));
                if lead_v > 0.0 || trail_v > 0.0 || p.bindings.contains_key("start_spacing") || p.bindings.contains_key("end_spacing") {
                    if horizontal { self.line(ind + 1, &format!("padding: EdgeInsets.fromLTRB({lead}, 0, {trail}, 0),")); } else { self.line(ind + 1, &format!("padding: EdgeInsets.fromLTRB(0, {lead}, 0, {trail}),")); }
                } else {
                    self.line(ind + 1, "padding: EdgeInsets.zero,");
                }
                self.line(ind + 1, &format!("gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: {}, crossAxisSpacing: {:.1}, mainAxisSpacing: {:.1}, childAspectRatio: {:.2}),", self.number(p, "columns", p.columns), self.number(p, "spacing", p.spacing), self.number(p, "main_spacing", p.form.main_spacing.unwrap_or(p.spacing)), self.number(p, "aspect", p.aspect)));
                // Is Horizontal, Shrink Wrap, Primary (each possibly a variable) and Scroll Physics.
                let fields = &n.inspector.widget_fields;
                let field = |key: &str, default: bool| match fields.get(key) {
                    Some(i) => i.variable.as_ref().map(|b| b.dart(self.project)).unwrap_or_else(|| (i.value == "true").to_string()),
                    None => default.to_string(),
                };
                if let Some(v) = crate::bindings::dart_value(self.project, p, "scroll_horizontal") { self.line(ind + 1, &format!("scrollDirection: ({v}) ? Axis.horizontal : Axis.vertical,")); }
                else if horizontal { self.line(ind + 1, "scrollDirection: Axis.horizontal,"); }
                self.line(ind + 1, &format!("shrinkWrap: {},", field("shrinkWrap", true)));
                let primary = field("primary", false);
                if primary != "false" { self.line(ind + 1, &format!("primary: {primary},")); }
                if let Some(physics) = fields.get("physics").map(|i| i.value.clone()).filter(|v| !v.is_empty() && v != "Default") { self.line(ind + 1, &format!("physics: const {physics}(),")); }
                self.children(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::Wrap => {
                let f = &p.form;
                let wrap = |s: &str| match s { "End" => "end", "Center" => "center", "Space Between" => "spaceBetween", "Space Around" => "spaceAround", "Space Evenly" => "spaceEvenly", _ => "start" };
                let clip = match f.clip.as_str() { "Hard Edge" => "hardEdge", "Anti Alias" => "antiAlias", "Anti Alias With Save Layer" => "antiAliasWithSaveLayer", _ => "none" };
                self.line(ind, &format!("Wrap(spacing: {:.1}, runSpacing: {:.1}, direction: Axis.{}, alignment: WrapAlignment.{}, runAlignment: WrapAlignment.{}, crossAxisAlignment: WrapCrossAlignment.{}, verticalDirection: VerticalDirection.{}, clipBehavior: Clip.{clip},",
                    self.number(p, "spacing", p.spacing), f.run_spacing, if f.wrap_vertical { "vertical" } else { "horizontal" }, wrap(&f.wrap_alignment), wrap(&f.run_alignment),
                    match f.wrap_cross.as_str() { "End" => "end", "Center" => "center", _ => "start" }, if f.vertical_up { "up" } else { "down" }));
                self.children(n, ind + 1);
                self.line(ind, "),");
            }
            // PageViewCodeGen.internalGenerateCode (0x463644): a Container sized like the
            // widget holding a Stack of the PageView (in Padding for its margin) and the
            // smooth_page_indicator dots in an Align.
            Kind::PageView => {
                let v = &p.page_view;
                let count = n.children.len().max(1);
                let controller = format!("_ffPageControllers['{}']", n.id);
                let initial = (v.initial_index as usize).min(count - 1);
                self.line(ind, "Container(");
                if let Some(w) = self.dimension(p, "width", p.width_mode, p.width) {
                    self.line(ind + 1, &format!("width: {w},"));
                }
                if let Some(h) = self.dimension(p, "height", p.height_mode, p.height) {
                    self.line(ind + 1, &format!("height: {h},"));
                }
                self.line(ind + 1, "child: Stack(");
                self.line(ind + 2, "children: [");
                let margin = v.margin != [0.0; 4];
                if margin {
                    self.line(ind + 3, &format!("Padding(padding: {}, child:", edge(&v.margin)));
                }
                let pv = ind + if margin { 4 } else { 3 };
                self.line(pv, "PageView(");
                self.line(pv + 1, &format!("controller: {controller} ??= PageController(initialPage: {initial}),"));
                // With "On Page Swipe" actions the callback is added below (async, with them).
                if v.update_on_swipe && !n.flows.iter().any(|f| f.trigger == Trigger::OnPageSwipe) {
                    self.line(pv + 1, "onPageChanged: (_) => safeSetState(() {}),");
                }
                self.line(pv + 1, &format!("scrollDirection: {},", if v.vertical { "Axis.vertical" } else { "Axis.horizontal" }));
                if !v.allow_swipe {
                    self.line(pv + 1, "physics: const NeverScrollableScrollPhysics(),");
                }
                self.line(pv + 1, "children: [");
                for page in &n.children {
                    if v.keep_alive {
                        // shouldWrapInKeepAliveWidget (0x18d9e8) covers PageView pages too.
                        self.line(pv + 2, "KeepAliveWidgetWrapper(");
                        self.line(pv + 3, "builder: (context) =>");
                        self.node(page, pv + 4);
                        self.line(pv + 2, "),");
                    } else {
                        self.node(page, pv + 2);
                    }
                }
                self.line(pv + 1, "],");
                self.line(pv, "),");
                if margin {
                    self.line(ind + 3, "),");
                }
                if v.show_indicator {
                    self.line(ind + 3, &format!("Align(alignment: AlignmentDirectional({:.1}, {:.1}), child: Padding(padding: {}, child:", v.indicator_x, v.indicator_y, edge(&v.indicator_padding)));
                    self.line(ind + 4, "smooth_page_indicator.SmoothPageIndicator(");
                    self.line(ind + 5, &format!("controller: {controller} ??= PageController(initialPage: {initial}),"));
                    self.line(ind + 5, &format!("count: {},", n.children.len()));
                    self.line(ind + 5, &format!("axisDirection: {},", if v.vertical { "Axis.vertical" } else { "Axis.horizontal" }));
                    self.line(ind + 5, "onDotClicked: (i) async {");
                    self.line(ind + 6, &format!("await {controller}!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);"));
                    self.line(ind + 6, "safeSetState(() {});");
                    self.line(ind + 5, "},");
                    // An expansion factor above 1.0 gives ExpandingDotsEffect, else SlideEffect.
                    let expanding = v.expansion_factor > 1.0;
                    self.line(ind + 5, if expanding { "effect: smooth_page_indicator.ExpandingDotsEffect(" } else { "effect: smooth_page_indicator.SlideEffect(" });
                    if expanding {
                        self.line(ind + 6, &format!("expansionFactor: {:.1},", v.expansion_factor));
                    }
                    self.line(ind + 6, &format!("spacing: {:.1},", v.spacing));
                    self.line(ind + 6, &format!("radius: {:.1},", v.radius));
                    self.line(ind + 6, &format!("dotWidth: {:.1},", v.dot_width));
                    self.line(ind + 6, &format!("dotHeight: {:.1},", v.dot_height));
                    self.line(ind + 6, &format!("dotColor: {},", color(&v.inactive_color)));
                    self.line(ind + 6, &format!("activeDotColor: {},", color(&v.active_color)));
                    self.line(ind + 6, &format!("paintStyle: {},", if v.outline { "PaintingStyle.stroke" } else { "PaintingStyle.fill" }));
                    self.line(ind + 5, "),");
                    self.line(ind + 4, "),");
                    self.line(ind + 3, ")),");
                }
                self.line(ind + 2, "],");
                self.line(ind + 1, "),");
                self.line(ind, "),");
            }
            // TabBarCodeGen.internalGenerateCode (0x47ab14): Column(children: [bar,
            // Expanded(child: TabBarView(...)), ...]) with the bar above or below. The
            // original keeps a TabController in the page model; this export lets a
            // DefaultTabController hold it.
            Kind::TabBar => {
                let t = &p.tab_bar;
                let (tabs, pages) = crate::model::tab_bar_parts(n);
                self.line(ind, "DefaultTabController(");
                self.line(ind + 1, &format!("length: {},", tabs.len()));
                match crate::bindings::dart_value(self.project, p, "initial_tab_index") {
                    Some(v) => self.line(ind + 1, &format!("initialIndex: ({v}).toInt(),")),
                    None => self.line(ind + 1, &format!("initialIndex: {},", (t.initial_index as usize).min(tabs.len().saturating_sub(1)))),
                }
                self.line(ind + 1, "child: Column(");
                self.line(ind + 2, "children: [");
                if !t.at_bottom {
                    self.tab_bar_widget(n, ind + 3);
                }
                self.line(ind + 3, "Expanded(");
                self.line(ind + 4, "child: TabBarView(");
                if let Some(v) = crate::bindings::dart_value(self.project, p, "prevent_swipe") {
                    self.line(ind + 5, &format!("physics: ({v}) ? const NeverScrollableScrollPhysics() : null,"));
                } else if t.prevent_swipe {
                    self.line(ind + 5, "physics: const NeverScrollableScrollPhysics(),");
                }
                self.line(ind + 5, "children: [");
                for i in 0..tabs.len() {
                    // shouldWrapInKeepAliveWidget (0x18d9e8): with "Keep Tab State Alive" each
                    // page is built by a KeepAliveWidgetWrapper (wrapInKeepAliveWidget 0x18d980).
                    let page_ind = if t.keep_alive {
                        self.line(ind + 6, "KeepAliveWidgetWrapper(");
                        self.line(ind + 7, "builder: (context) =>");
                        ind + 8
                    } else {
                        ind + 6
                    };
                    match pages.get(i) {
                        Some(page) => self.node(page, page_ind),
                        None => self.line(page_ind, "Container(),"),
                    }
                    if t.keep_alive {
                        self.line(ind + 6, "),");
                    }
                }
                self.line(ind + 5, "],");
                self.line(ind + 4, "),");
                self.line(ind + 3, "),");
                if t.at_bottom {
                    self.tab_bar_widget(n, ind + 3);
                }
                self.line(ind + 2, "],");
                self.line(ind + 1, "),");
                self.line(ind, "),");
            }
            // A page slot shows its child, or Container() (PlaceholderWidgetCodeGen 0x46b140).
            Kind::PlaceholderWidget => match n.children.first() {
                Some(c) => self.node(c, ind),
                None => self.line(ind, "Container(),"),
            },
            Kind::Expandable => {
                // right/expandable: ExpansionTile with the expandable's settings.
                use crate::widget_specs as ws;
                let k = n.kind;
                self.line(ind, "ExpansionTile(");
                self.line(ind + 1, &format!("title: Text({}, style: {}),", self.bound_text(p, "text", &p.text), style("Title Medium")));
                self.line(ind + 1, &format!("initiallyExpanded: {},", self.spec_on(p, k, "initial")));
                self.line(ind + 1, &format!("showTrailingIcon: {},", self.spec_on(p, k, "has_icon")));
                if let Some(c) = self.spec_color(p, k, "background") { self.line(ind + 1, &format!("backgroundColor: {c}, collapsedBackgroundColor: {c},")); }
                if let Some(c) = self.spec_color(p, k, "icon_color") { self.line(ind + 1, &format!("iconColor: {c}, collapsedIconColor: {c},")); }
                self.line(ind + 1, &format!("expandedAlignment: Alignment.{},", match ws::text(p, k, "header_align").as_str() { "Start" => "centerLeft", "End" => "centerRight", _ => "center" }));
                self.children(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::Spacer => self.line(ind, &format!("Spacer(flex: {}),", self.integer(p, "flex", p.flex.max(1)))),
            Kind::Image => {
                // Hero and Make Expandable wrap the image (right/image).
                let f = &p.form;
                let mut close = 0;
                if f.expandable {
                    self.line(ind, "InkWell(splashColor: Colors.transparent, onTap: () => Navigator.push(context, MaterialPageRoute(builder: (context) => Scaffold(backgroundColor: Colors.black, body: GestureDetector(onTap: () => Navigator.pop(context), child: Center(child: InteractiveViewer(child:");
                    self.line(ind + 1, &format!("{}, fit: BoxFit.contain))))))),", image_source(self.project, p)));
                    self.line(ind + 1, "child:");
                    close += 1;
                }
                if f.hero {
                    self.line(ind, &format!("Hero(tag: 'image{}', transitionOnUserGestures: true, child:", n.id));
                    close += 1;
                }
                let start = self.out.len();
                self.line(ind, &format!("ClipRRect(borderRadius: {}, child: {},", self.radius_code(p), image_source(self.project, p)));
                if let Some(w) = self.dimension(p, "width", p.width_mode, p.width) {
                    self.line(ind + 1, &format!("width: {w},"));
                }
                if let Some(h) = self.dimension(p, "height", p.height_mode, p.height) {
                    self.line(ind + 1, &format!("height: {h},"));
                }
                self.line(ind + 1, &format!("fit: BoxFit.{},",p.image_fit.dart()));
                let a = p.form.image_align;
                if a.x != 0 || a.y != 0 { self.line(ind + 1, &format!("alignment: Alignment({:.1}, {:.1}),", a.x as f32, a.y as f32)); }
                if let Some(v) = crate::bindings::dart_value(self.project, p, "error_image") {
                    self.line(ind + 1, &format!("errorBuilder: ({v}) ? (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)) : null,"));
                } else if p.form.error_image {
                    self.line(ind + 1, "errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)),");
                }
                self.line(ind, ")),");
                // Use Blur Hash (right/strips/image; the App's placeholder template): OctoImage with a
                // BlurHashImage placeholder over the network image (cached or not).
                let network = !p.bindings.contains_key("image_path") && (p.image_path.trim().is_empty() || crate::media::is_remote(p.image_path.trim()));
                if uses_blur(p) && network {
                    let body = self.out.split_off(start);
                    let url = if p.image_path.trim().is_empty() { format!("'https://picsum.photos/seed/{}/600'", p.image_seed) } else { dart_str(p.image_path.trim()) };
                    let hash = crate::bindings::dart_value(self.project, p, "blur_hash_string").unwrap_or_else(|| dart_str(p.spec.get("blur_hash_string").map(|s| s.trim()).unwrap_or("")));
                    let provider = if f.cached { "CachedNetworkImageProvider" } else { "NetworkImage" };
                    let placeholder = format!("placeholderBuilder: (context) => {hash}.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage({hash}), fit: BoxFit.cover)), image: {provider}({url})");
                    self.out.push_str(&body.replacen(&format!("Image.network({url}"), &format!("OctoImage({placeholder}"), 1).replace("cacheWidth:", "memCacheWidth:").replace("cacheHeight:", "memCacheHeight:"));
                } else if f.cached && crate::media::is_remote(p.image_path.trim()) {
                    let body = self.out.split_off(start);
                    let url = dart_str(p.image_path.trim());
                    self.out.push_str(&body.replacen(&format!("Image.network({url}"), &format!("CachedNetworkImage(fadeInDuration: Duration.zero, fadeOutDuration: Duration.zero, imageUrl: {url}"), 1)
                        .replace("errorBuilder: (context, error, stackTrace) =>", "errorWidget: (context, error, stackTrace) =>"));
                }
                for _ in 0..close { self.line(ind, "),"); }
            }
            Kind::CircleImage => {
                self.line(ind, &format!("Container(width: {:.1}, height: {:.1}, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),", self.number(p, "width", p.width), self.number(p, "width", p.width)));
                self.line(ind + 1, &format!("child: {}, width: double.infinity, height: double.infinity, fit: BoxFit.{}, errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),", image_source(self.project, p),p.image_fit.dart()));
                self.line(ind, "),");
            }
            Kind::Icon => self.line(ind, &format!("Icon({}, color: {}, size: {:.1}),", self.icon_code(p), self.bound_color(p, "color", &p.color), self.number(p, "icon_size", p.icon_size))),
            Kind::ToggleIcon => {
                self.line(ind, "ToggleIcon(");
                self.line(ind + 1, &format!("value: {},", crate::bindings::dart_value(self.project, p, "checked").unwrap_or_else(|| format!("(_ffValues['{}'] as bool? ?? {})", n.id, p.checked))));
                self.line(ind + 1, "onPressed: () async {");
                self.line(ind + 2,&format!("safeSetState(() {{ _ffValues['{}'] = !(_ffValues['{}'] as bool? ?? {}); }});",n.id,n.id,p.checked));
                let actions=n.flows.iter().filter(|f|f.trigger==Trigger::OnToggle).flat_map(|f|f.actions.clone()).collect::<Vec<_>>();
                self.actions(ind+2,&actions);self.line(ind+1,"},");
                // On / Off Icon Properties, each icon, size and colour possibly from a variable.
                let on_icon = self.icon_code(p);
                self.line(ind + 1, &format!("onIcon: Icon({on_icon}, color: {}, size: {:.1}),", self.bound_color(p, "color", &p.color), self.number(p, "icon_size", p.icon_size)));
                let f = &p.form;
                let off = if f.off_icon.is_empty() { crate::render::toggle_off_icon(&p.icon) } else { f.off_icon.clone() };
                let off_icon = crate::bindings::dart_value(self.project, p, "off_icon").unwrap_or_else(|| icon(&off));
                self.line(ind + 1, &format!("offIcon: Icon({off_icon}, color: {}, size: {:.1}),", self.bound_color(p, "off_icon_color", &f.off_icon_color), self.number(p, "off_icon_size", f.off_icon_size.unwrap_or(p.icon_size))));
                self.line(ind, "),");
            }
            Kind::Button | Kind::IconButton => {
                let acts: Vec<Action> = n.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
                if n.kind == Kind::Button {
                    self.line(ind, "FFButtonWidget(");
                    // Button Disable Options: no onPressed while the condition holds.
                    let condition = if p.button.disable_options { crate::bindings::dart_value(self.project, p, "disabled") } else { None };
                    match &condition {
                        Some(c) => self.line(ind + 1, &format!("onPressed: ({c}) ? null : () async {{")),
                        None => self.line(ind + 1, "onPressed: () async {"),
                    }
                    self.actions(ind + 2, &acts);
                    self.line(ind + 1, "},");
                    self.line(ind + 1, &format!("text: {},", self.bound_text(p, "text", &p.text)));
                    if !p.icon.is_empty() {
                        self.line(ind + 1, &format!("icon: Icon({}, size: {:.1}),", self.icon_code(p), self.number(p, "icon_size", p.icon_size)));
                    }
                    if let Some(v) = crate::bindings::dart_value(self.project, p, "show_loading") { self.line(ind + 1, &format!("showLoadingIndicator: {v},")); } else if !p.button.show_loading { self.line(ind + 1, "showLoadingIndicator: false,"); }
                    self.line(ind + 1, "options: FFButtonOptions(");
                    let b = &p.button;
                    if b.icon_color != ColorRef::None || p.bindings.contains_key("icon_color") { self.line(ind + 2, &format!("iconColor: {},", self.bound_color(p, "icon_color", &b.icon_color))); }
                    // round20/code/Button.dart: iconPadding is always written (0 / 0 / 0 / 0 on a new button).
                    self.line(ind + 2, &format!("iconPadding: {},", edge(&b.icon_padding)));
                    if b.icon_trailing { self.line(ind + 2, "iconAlignment: IconAlignment.end,"); }
                    if b.disable_options {
                        if b.disabled_color != ColorRef::None { self.line(ind + 2, &format!("disabledColor: {},", color(&b.disabled_color))); }
                        if b.disabled_text_color != ColorRef::None { self.line(ind + 2, &format!("disabledTextColor: {},", color(&b.disabled_text_color))); }
                    }
                    if b.hover_style {
                        if b.hover_color != ColorRef::None { self.line(ind + 2, &format!("hoverColor: {},", color(&b.hover_color))); }
                        if b.hover_text_color != ColorRef::None { self.line(ind + 2, &format!("hoverTextColor: {},", color(&b.hover_text_color))); }
                        if b.hover_border_color != ColorRef::None { self.line(ind + 2, &format!("hoverBorderSide: BorderSide(color: {}, width: 1.0),", color(&b.hover_border_color))); }
                        if let Some(e) = b.hover_elevation { self.line(ind + 2, &format!("hoverElevation: {e:.1},")); }
                    }
                    if let Some(w) = self.dimension(p, "width", p.width_mode, p.width) {
                        self.line(ind + 2, &format!("width: {w},"));
                    }
                    self.line(ind + 2, &format!("height: {:.1},", self.number(p, "height", p.height)));
                    self.line(ind + 2, &format!("padding: {},", edge(&p.padding)));
                    self.line(ind + 2, &format!("color: {},", self.bound_color(p, "fill", &p.fill)));
                    let mut extra = String::new();
                    if !b.font_family.is_empty() { extra.push_str(&format!(", fontFamily: '{}'", b.font_family.replace('\'', ""))); }
                    if b.font_weight != 400 { extra.push_str(&format!(", fontWeight: FontWeight.w{}", b.font_weight)); }
                    if p.font_size > 0.0 || p.bindings.contains_key("font_size") { extra.push_str(&format!(", fontSize: {:.1}", self.number(p, "font_size", p.font_size))); }
                    if p.italic { extra.push_str(", fontStyle: FontStyle.italic"); }
                    match (p.underline, b.strikethrough) {
                        (true, true) => extra.push_str(", decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough])"),
                        (true, false) => extra.push_str(", decoration: TextDecoration.underline"),
                        (false, true) => extra.push_str(", decoration: TextDecoration.lineThrough"),
                        _ => {}
                    }
                    if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!(", letterSpacing: {:.1}", self.number(p, "letter_spacing", b.letter_spacing))); }
                    if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!(", lineHeight: {:.2}", self.number(p, "line_height", b.line_height))); }
                    if !b.text_shadows.is_empty() {
                        let shadows: Vec<String> = b.text_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
                        extra.push_str(&format!(", shadows: [{}]", shadows.join(", ")));
                    }
                    self.line(ind + 2, &format!("textStyle: {}.override(color: {}{extra}),", style(&p.style), self.bound_color(p, "color", &p.color)));
                    self.line(ind + 2, &format!("elevation: {:.1},", self.number(p, "elevation", p.elevation)));
                    if p.border_width > 0.0 || p.bindings.contains_key("border_width") {
                        self.line(ind + 2, &format!("borderSide: BorderSide(color: {}, width: {:.1}),", self.bound_color(p, "border_color", &p.border_color), self.number(p, "border_width", p.border_width)));
                    }
                    self.line(ind + 2, &format!("borderRadius: {},", self.radius_code(p)));
                    self.line(ind + 1, "),");
                    self.line(ind, "),");
                } else {
                    self.line(ind, "FlutterFlowIconButton(");
                    if p.border_color != ColorRef::None { self.line(ind + 1, &format!("borderColor: {},", self.bound_color(p, "border_color", &p.border_color))); }
                    if p.border_width > 0.0 { self.line(ind + 1, &format!("borderWidth: {:.1},", self.number(p, "border_width", p.border_width))); }
                    if p.button.disable_options && p.button.disabled_color != ColorRef::None { self.line(ind + 1, &format!("disabledColor: {},", color(&p.button.disabled_color))); }
                    if p.button.disable_options && p.button.disabled_text_color != ColorRef::None { self.line(ind + 1, &format!("disabledIconColor: {},", color(&p.button.disabled_text_color))); }
                    if p.button.hover_style && p.button.hover_color != ColorRef::None { self.line(ind + 1, &format!("hoverColor: {},", color(&p.button.hover_color))); }
                    if p.button.hover_style && p.button.hover_text_color != ColorRef::None { self.line(ind + 1, &format!("hoverIconColor: {},", color(&p.button.hover_text_color))); }
                    if let Some(v) = crate::bindings::dart_value(self.project, p, "show_loading") { self.line(ind + 1, &format!("showLoadingIndicator: {v},")); } else if p.form.loading { self.line(ind + 1, "showLoadingIndicator: true,"); }
                    if p.button.disable_options { self.line(ind + 1, "disabled: true,"); }
                    self.line(ind + 1, &format!("borderRadius: {:.1},", self.number(p, "radius", p.radius)));
                    self.line(ind + 1, &format!("buttonSize: {:.1},", self.number(p, "width", p.width)));
                    self.line(ind + 1, &format!("fillColor: {},", self.bound_color(p, "fill", &p.fill)));
                    self.line(ind + 1, &format!("icon: Icon({}, color: {}, size: {:.1}),", self.icon_code(p), self.bound_color(p, "color", &p.color), self.number(p, "icon_size", p.icon_size)));
                    self.line(ind + 1, "onPressed: () async {");
                    self.actions(ind + 2, &acts);
                    self.line(ind + 1, "},");
                    self.line(ind, "),");
                }
            }
            Kind::Divider => {
                let f = &p.form;
                let mut extra = String::new();
                if let Some(v) = f.indent { extra.push_str(&format!(" indent: {v:.1},")); }
                if let Some(v) = f.end_indent { extra.push_str(&format!(" endIndent: {v:.1},")); }
                // round19/code/Divider.dart: no height while it equals the thickness.
                let height = if p.bindings.contains_key("height") || p.height != p.border_width { format!("height: {:.1}, ", self.number(p, "height", p.height)) } else { String::new() };
                let divider = format!("Divider({height}thickness: {:.1},{extra} color: {})", self.number(p, "border_width", p.border_width), self.bound_color(p, "color", &p.color));
                match f.line_width {
                    Some(w) => self.line(ind, &format!("SizedBox(width: {w:.1}, child: {divider}),")),
                    None => self.line(ind, &format!("{divider},")),
                }
            }
            Kind::VerticalDivider => {
                let f = &p.form;
                let mut extra = String::new();
                if let Some(w) = f.line_width { extra.push_str(&format!(" width: {w:.1},")); }
                if let Some(v) = f.indent { extra.push_str(&format!(" indent: {v:.1},")); }
                if let Some(v) = f.end_indent { extra.push_str(&format!(" endIndent: {v:.1},")); }
                self.line(ind, &format!("SizedBox(height: {:.1}, child: VerticalDivider({extra} thickness: {:.1}, color: {})),", self.number(p, "height", p.height), self.number(p, "border_width", p.border_width), self.bound_color(p, "color", &p.color)));
            }
            Kind::ProgressBar => {
                // right/progressbar: diameter, thickness, start angle, animation and centre text.
                let f = &p.form;
                // round19/code/ProgressBar.dart: the centre text keeps its theme style's colour.
                let mut text_props = p.clone();
                text_props.color = ColorRef::None;
                text_props.bindings.remove("color");
                let center = if p.text.is_empty() && !p.bindings.contains_key("text") { String::new() } else { format!(" center: Text({}, style: {}),", self.bound_text(p, "text", &p.text), self.text_style_code(&text_props, if p.style.is_empty() { "Headline Small" } else { &p.style })) };
                // Animate Progress, Diameter and Start Angle can come from variables (their ⚙).
                let animate = crate::bindings::dart_value(self.project, p, "animate").unwrap_or_else(|| f.animate.to_string());
                let from_last = if f.animate || p.bindings.contains_key("animate") { " animateFromLastPercent: true," } else { "" };
                if p.circular {
                    let angle = crate::bindings::dart_value(self.project, p, "start_angle").or_else(|| f.start_angle.map(|a| format!("{a:.1}"))).map(|a| format!(" startAngle: {a},")).unwrap_or_default();
                    self.line(ind, &format!("CircularPercentIndicator(percent: {:.2}, radius: {}, lineWidth: {:.1}, animation: {animate},{from_last}{angle}{center} progressColor: {}, backgroundColor: {}),", self.number(p, "value", p.value),
                        // Diameter in % of the screen width (its PX | % switch), or its variable.
                        if let Some(d) = crate::bindings::dart_value(self.project, p, "diameter") { format!("({d}) / 2") }
                        else if p.spec.get("diameter_unit").is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).width * {:.4}", f.diameter / 200.0) } else { format!("{:.1}", f.diameter / 2.0) },
                        self.number(p, "height", p.height), self.bound_color(p, "color", &p.color), self.bound_color(p, "fill", &p.fill)));
                } else {
                    self.line(ind, &format!("LinearPercentIndicator(percent: {:.2}, lineHeight: {:.1}, animation: {animate},{from_last}{center} progressColor: {}, backgroundColor: {}, barRadius: Radius.circular({:.1}), padding: EdgeInsets.zero),", self.number(p, "value", p.value), self.number(p, "height", p.height), self.bound_color(p, "color", &p.color), self.bound_color(p, "fill", &p.fill), p.height / 2.0));
                }
            }
            Kind::Badge => {
                // right/badge: text style, Show Badge, padding (elevation and position as the
                // badge package draws them: estimated with Material's Badge).
                let f = &p.form;
                let label = format!("Text({}, style: {})", self.bound_text(p, "text", &p.text), self.text_style_code(p, if p.style.is_empty() { "Title Small" } else { &p.style }));
                self.line(ind, &format!("Badge(isLabelVisible: {}, label: {label}, backgroundColor: {}, textColor: {}, padding: {}, alignment: {}),", f.show_badge,
                    self.bound_color(p, "fill", &p.fill), self.bound_color(p, "color", &p.color), edge(&f.badge_padding), if f.badge_start { "AlignmentDirectional.topStart" } else { "AlignmentDirectional.topEnd" }));
            }
            Kind::TextField => {
                let ctrl = format!("_model.{}TextController", camel(&n.display_name()));
                let _ = ctrl;
                self.line(ind, "TextFormField(");
                self.line(ind + 1, &format!("initialValue: (_ffValues['{}'] ?? {}).toString(),", n.id, dart_str(&p.text_field.initial_value)));
                self.line(ind + 1, &format!("focusNode: _ffFocus['{}'],", n.id));
                self.line(ind + 1, &format!("onChanged: (v) => safeSetState(() {{ _ffValues['{}'] = v; }}),", n.id));
                // decorationFromProp (0x47f494): the eye icon flips a visibility flag.
                let visible = format!("(_ffValues['{}_visibility'] as bool? ?? false)", n.id);
                if p.obscure && p.password_toggle {
                    self.line(ind + 1, &format!("obscureText: !{visible},"));
                } else {
                    self.line(ind + 1, &format!("obscureText: {},", p.obscure));
                }
                self.line(ind + 1, "decoration: InputDecoration(");
                if p.obscure && p.password_toggle {
                    let flip = format!("onTap: () async {{ safeSetState(() => _ffValues['{}_visibility'] = !{visible}); }},", n.id);
                    let eye = format!("child: Icon({visible} ? Icons.visibility_outlined : Icons.visibility_off_outlined,),");
                    match n.inspector.focus_border.as_ref().filter(|_| crate::inspector::shows_focus_border(n)) {
                        // wrapWithFocusIndicator at 0x4805f8.
                        Some(focus) => {
                            self.line(ind + 2, "suffixIcon: FFFocusIndicator(");
                            self.line(ind + 3, &flip);
                            for line in focus_border_props(focus) { self.line(ind + 3, &line); }
                            self.line(ind + 3, &eye);
                            self.line(ind + 2, "),");
                        }
                        None => {
                            self.line(ind + 2, "suffixIcon: InkWell(");
                            self.line(ind + 3, &flip);
                            self.line(ind + 3, &format!("focusNode: FocusNode(skipTraversal: !({})),", p.password_icon_traversal));
                            self.line(ind + 3, &eye);
                            self.line(ind + 2, "),");
                        }
                    }
                }
                self.line(ind + 2, &format!("labelText: {},", self.bound_text(p, "label", &p.label)));
                // Custom Label / Hint / Error Style (right/textfield).
                let label_style = if crate::widget_specs::on(p, n.kind, "label.custom") { self.spec_style(p, n.kind, "label") } else { style("Label Medium") };
                self.line(ind + 2, &format!("labelStyle: {label_style},"));
                if crate::widget_specs::on(p, n.kind, "hint.custom") { self.line(ind + 2, &format!("hintStyle: {},", self.spec_style(p, n.kind, "hint"))); }
                if crate::widget_specs::on(p, n.kind, "error.custom") { self.line(ind + 2, &format!("errorStyle: {},", self.spec_style(p, n.kind, "error"))); }
                if !p.hint.is_empty() || p.bindings.contains_key("hint") {
                    self.line(ind + 2, &format!("hintText: {},", self.bound_text(p, "hint", &p.hint)));
                }
                // Input Decoration Properties (right/textfield): border type, the enabled, focused
                // and error borders, filled, hover colour, content padding, dense.
                let tf = &p.text_field;
                let width = self.number(p, "border_width", p.border_width);
                let radius = self.number(p, "radius", p.radius);
                let border = |color: String| match tf.border_type.as_str() {
                    "None" => "InputBorder.none".to_string(),
                    "Underline" => format!("UnderlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: BorderRadius.circular({radius:.1}))"),
                    _ => format!("OutlineInputBorder(borderSide: BorderSide(color: {color}, width: {width:.1}), borderRadius: BorderRadius.circular({radius:.1}))"),
                };
                let focus = if tf.focus_border_color == ColorRef::None { "FlutterFlowTheme.of(context).primary".to_string() } else { self.bound_color(p, "focus_border_color", &tf.focus_border_color) };
                self.line(ind + 2, &format!("enabledBorder: {},", border(self.bound_color(p, "border_color", &p.border_color))));
                self.line(ind + 2, &format!("focusedBorder: {},", border(focus)));
                if tf.error_border_color != ColorRef::None {
                    let error = self.bound_color(p, "error_border_color", &tf.error_border_color);
                    self.line(ind + 2, &format!("errorBorder: {},", border(error.clone())));
                    self.line(ind + 2, &format!("focusedErrorBorder: {},", border(error)));
                }
                if tf.hover_color != ColorRef::None { self.line(ind + 2, &format!("hoverColor: {},", self.bound_color(p, "hover_color", &tf.hover_color))); }
                if tf.content_padding.iter().any(|v| *v > 0.0) { self.line(ind + 2, &format!("contentPadding: {},", edge(&tf.content_padding))); }
                if tf.dense { self.line(ind + 2, "isDense: true,"); }
                if tf.align_label_with_hint { self.line(ind + 2, "alignLabelWithHint: true,"); }
                self.line(ind + 2, &format!("filled: {},", !tf.not_filled));
                self.line(ind + 2, &format!("fillColor: {},", self.bound_color(p, "fill", &p.fill)));
                if !p.icon.is_empty() && p.icon != "star" {
                    self.line(ind + 2, &format!("prefixIcon: Icon({}),", icon(&p.icon)));
                }
                self.line(ind + 1, "),");
                let base = if p.style.is_empty() { "Body Medium".to_string() } else { p.style.clone() };
                self.line(ind + 1, &format!("style: {},", self.text_style_code(p, &base)));
                match p.text_align {
                    TextAlignment::Center => self.line(ind + 1, "textAlign: TextAlign.center,"),
                    TextAlignment::End => self.line(ind + 1, "textAlign: TextAlign.end,"),
                    TextAlignment::Justify => self.line(ind + 1, "textAlign: TextAlign.justify,"),
                    TextAlignment::Start => {}
                }
                self.line(ind, "),");
            }
            Kind::Checkbox => {
                // right/checkbox: colours, border radius or circular check, density.
                let f = &p.form;
                let shape = if f.circular_check { "const CircleBorder()".to_string() } else { format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", self.number(p, "radius", f.check_radius)) };
                let density = if f.density == "Standard" { "VisualDensity.standard" } else { "VisualDensity.compact" };
                // round13/checkbox: Checkbox Disable Options (condition, Disabled Check Color).
                let on_changed = self.disabled_or(p, &format!("(v) => safeSetState(() {{ _ffValues['{widget_id}'] = v; }})"));
                let active = self.bound_color(p, "color", &p.color);
                let fill = if f.disable_options && f.disabled_colors[0] != ColorRef::None {
                    format!(" fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? {} : states.contains(WidgetState.selected) ? {active} : null),", color(&f.disabled_colors[0]))
                } else { String::new() };
                self.line(ind, &format!("Checkbox(value: {}, onChanged: {on_changed}, activeColor: {active},{fill} checkColor: {}, side: BorderSide(width: 2, color: {}), shape: {shape}, visualDensity: {density}, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),",
                    crate::bindings::dart_value(self.project, p, "checked").unwrap_or_else(|| format!("(_ffValues['{}'] as bool? ?? {})", n.id, p.checked)),
                    self.bound_color(p, "check_color", &f.check_color), self.bound_color(p, "check_border", &f.check_border_color)));
            }
            Kind::Switch => {
                let f = &p.form;
                let on_changed = self.disabled_or(p, &format!("(v) => safeSetState(() {{ _ffValues['{widget_id}'] = v; }})"));
                let active = self.bound_color(p, "color", &p.color);
                let colors = switch_state_colors(f, &active).unwrap_or_else(|| format!("activeColor: {active}, activeTrackColor: {}, inactiveTrackColor: {}, inactiveThumbColor: {}",
                    self.bound_color(p, "active_track", &f.active_track_color), self.bound_color(p, "inactive_track", &f.inactive_track_color), self.bound_color(p, "inactive_thumb", &f.inactive_thumb_color)));
                self.line(ind, &format!("Switch{}(value: {}, onChanged: {on_changed}, {colors}),", if f.platform_android { "" } else { ".adaptive" },
                    crate::bindings::dart_value(self.project, p, "checked").unwrap_or_else(|| format!("(_ffValues['{}'] as bool? ?? {})", n.id, p.checked))));
            }
            Kind::CheckboxListTile | Kind::SwitchListTile => {
                // round13/swlt and right/checkboxlisttile.
                let f = &p.form;
                let lt = &p.list_tile;
                let w = if n.kind == Kind::CheckboxListTile { "CheckboxListTile" } else if f.platform_android { "SwitchListTile" } else { "SwitchListTile.adaptive" };
                // round19/code: list tiles sit in a transparent Material.
                self.line(ind, "Material(color: Colors.transparent, child:");
                self.line(ind, &format!("{w}("));
                self.line(ind + 1, &format!("value: {},", crate::bindings::dart_value(self.project, p, "checked").unwrap_or_else(|| format!("(_ffValues['{}'] as bool? ?? {})", n.id, p.checked))));
                let on_changed = self.disabled_or(p, &format!("(v) => safeSetState(() {{ _ffValues['{}'] = v; }})", n.id));
                self.line(ind + 1, &format!("onChanged: {on_changed},"));
                // Title and Subtitle with their size, colour and spacing variables (right/strips/switchlisttile).
                self.line(ind + 1, &format!("title: {},", self.bound_look(p, &self.bound_text(p, "text", &p.text), &lt.title, "text")));
                if !p.label.is_empty() || p.bindings.contains_key("label") {
                    self.line(ind + 1, &format!("subtitle: {},", self.bound_look(p, &self.bound_text(p, "label", &p.label), &lt.subtitle, "label")));
                }
                if p.fill != ColorRef::None || p.bindings.contains_key("fill") { self.line(ind + 1, &format!("tileColor: {},", self.bound_color(p, "fill", &p.fill))); }
                let active = self.bound_color(p, "color", &p.color);
                if n.kind == Kind::SwitchListTile {
                    match switch_state_colors(f, &active) {
                        Some(colors) => self.line(ind + 1, &format!("{colors},")),
                        None => {
                            self.line(ind + 1, &format!("activeThumbColor: {active},"));
                            self.line(ind + 1, &format!("activeTrackColor: {},", self.bound_color(p, "active_track", &f.active_track_color)));
                            if f.inactive_thumb_color != ColorRef::None || p.bindings.contains_key("inactive_thumb") { self.line(ind + 1, &format!("inactiveThumbColor: {},", self.bound_color(p, "inactive_thumb", &f.inactive_thumb_color))); }
                            if f.inactive_track_color != ColorRef::None || p.bindings.contains_key("inactive_track") { self.line(ind + 1, &format!("inactiveTrackColor: {},", self.bound_color(p, "inactive_track", &f.inactive_track_color))); }
                        }
                    }
                } else {
                    self.line(ind + 1, &format!("activeColor: {active},"));
                    self.line(ind + 1, &format!("checkColor: {},", self.bound_color(p, "check_color", &f.check_color)));
                    self.line(ind + 1, &format!("side: BorderSide(width: 2, color: {}),", self.bound_color(p, "check_border", &f.check_border_color)));
                    let shape = if f.circular_check { "const CircleBorder()".to_string() } else { format!("RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1}))", f.check_radius) };
                    self.line(ind + 1, &format!("checkboxShape: {shape},"));
                    self.line(ind + 1, &format!("visualDensity: {},", if f.density == "Standard" { "VisualDensity.standard" } else { "VisualDensity.compact" }));
                    if f.disable_options && f.disabled_colors[0] != ColorRef::None {
                        self.line(ind + 1, &format!("fillColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.disabled) ? {} : states.contains(WidgetState.selected) ? {active} : null),", color(&f.disabled_colors[0])));
                    }
                }
                self.line(ind + 1, &format!("dense: {},", lt.dense));
                self.line(ind + 1, &format!("controlAffinity: ListTileControlAffinity.{},", if lt.leading { "leading" } else { "trailing" }));
                if let Some(pad) = &lt.content_padding { self.line(ind + 1, &format!("contentPadding: {},", edge(pad))); }
                // Each corner, or its variable (⚙ in the corner editor).
                let corner_bound = crate::right::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k));
                if lt.radius.is_some() || corner_bound {
                    let r = lt.radius.unwrap_or([0.0; 4]);
                    let k = crate::right::RADIUS_KEYS;
                    self.line(ind + 1, &format!("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1}))),",
                        self.number(p, k[0], r[0]), self.number(p, k[1], r[1]), self.number(p, k[2], r[2]), self.number(p, k[3], r[3])));
                }
                self.line(ind, ")),");
            }
            Kind::ListTile => {
                // round19/code/ListTile.dart: in Material, dense, 12 / 0 / 12 / 0 padding.
                let lt = &p.list_tile;
                self.line(ind, "Material(color: Colors.transparent, child: ListTile(");
                self.line(ind + 1, &format!("title: {},", self.bound_look(p, &self.bound_text(p, "text", &p.text), &lt.title, "text")));
                if !p.label.is_empty() || p.bindings.contains_key("label") {
                    self.line(ind + 1, &format!("subtitle: {},", self.bound_look(p, &self.bound_text(p, "label", &p.label), &lt.subtitle, "label")));
                }
                if let Some(leading) = crate::bindings::dart_value(self.project, p, "leading_icon") {
                    self.line(ind + 1, &format!("leading: Icon({leading}),"));
                } else if let Some(leading) = p.spec.get("leading_icon").filter(|i| !i.is_empty()) {
                    self.line(ind + 1, &format!("leading: Icon({}),", icon(leading)));
                }
                if !p.icon.is_empty() {
                    let size = if p.icon_size > 0.0 { p.icon_size } else { 24.0 };
                    let colour = if p.color == ColorRef::None { color(&ColorRef::theme("Secondary Text")) } else { self.bound_color(p, "color", &p.color) };
                    self.line(ind + 1, &format!("trailing: Icon({}, color: {colour}, size: {size:.1}),", icon(&p.icon)));
                }
                self.line(ind + 1, &format!("tileColor: {},", self.bound_color(p, "fill", &p.fill)));
                self.line(ind + 1, &format!("dense: {},", lt.dense));
                self.line(ind + 1, &format!("contentPadding: {},", edge(&lt.content_padding.unwrap_or([12.0, 0.0, 12.0, 0.0]))));
                let corner_bound = crate::right::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k));
                match lt.radius {
                    Some(r) if r.iter().any(|v| *v != r[0]) || corner_bound => {
                        let k = crate::right::RADIUS_KEYS;
                        self.line(ind + 1, &format!("shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular({:.1}), topRight: Radius.circular({:.1}), bottomLeft: Radius.circular({:.1}), bottomRight: Radius.circular({:.1}))),",
                            self.number(p, k[0], r[0]), self.number(p, k[1], r[1]), self.number(p, k[2], r[2]), self.number(p, k[3], r[3])));
                    }
                    _ => self.line(ind + 1, &format!("shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1})),", self.number(p, "radius", p.radius))),
                }
                self.line(ind, ")),");
            }
            Kind::Slider => {
                // right/slider: step (divisions), inactive colour, value label, rounding, disable.
                let f = &p.form;
                let value = crate::bindings::dart_value(self.project, p, "value").unwrap_or_else(|| format!("((_ffValues['{widget_id}'] as num?)?.toDouble() ?? {})", p.value));
                let divisions = f.step.filter(|s| *s > 0.0).map(|s| format!(" divisions: {},", (((p.max - p.min) / s).round() as i64).max(1))).unwrap_or_default();
                let label = if f.show_value { format!(" label: ({value}).toStringAsFixed({}),", f.decimals) } else { String::new() };
                let set = if f.round_value { format!("double.parse(v.toStringAsFixed({}))", f.decimals) } else { "v".into() };
                let on_changed = if f.disabled { "null".to_string() } else { format!("(v) => safeSetState(() {{ _ffValues['{widget_id}'] = {set}; }})") };
                let slider = format!("Slider{}(min: {:.1}, max: {:.1}, value: {value}, activeColor: {}, inactiveColor: {},{divisions}{label} onChanged: {on_changed})", if f.platform_android { "" } else { ".adaptive" }, self.number(p, "min", p.min), self.number(p, "max", p.max), self.bound_color(p, "color", &p.color), self.bound_color(p, "inactive_color", &f.inactive_color));
                match self.dimension(p, "width", p.width_mode, p.width) {
                    Some(w) if p.width_mode == SizeMode::Fixed => self.line(ind, &format!("SizedBox(width: {w}, child: {slider}),")),
                    _ => self.line(ind, &format!("{slider},")),
                }
            }
            Kind::DropDown => {
                let opts: Vec<String> = p.options.iter().map(|o| self.text(o)).collect();
                self.line(ind, "FlutterFlowDropDown<String>(");
                self.line(ind + 1, &format!("options: {},", self.options_code(p, &opts)));
                self.line(ind + 1, &format!("onChanged: (val) => safeSetState(() {{ _ffValues['{}'] = val; }}),", n.id));
                self.line(ind + 1, &format!("width: {:.1},", self.number(p, "width", p.width)));
                self.line(ind + 1, &format!("hintText: {},", self.bound_text(p, "hint", &p.hint)));
                let fill = if p.spec.contains_key("fill") { self.spec_color(p, n.kind, "fill").unwrap_or_else(|| "Colors.transparent".into()) } else { self.bound_color(p, "fill", &p.fill) };
                self.line(ind + 1, &format!("fillColor: {fill},"));
                self.line(ind + 1, &format!("borderColor: {},", self.bound_color(p, "border_color", &p.border_color)));
                self.line(ind + 1, &format!("borderRadius: {:.1},", self.number(p, "radius", p.radius)));
                if !p.form.initial_option.trim().is_empty() { self.line(ind + 1, &format!("initialOption: {},", dart_str(p.form.initial_option.trim()))); }
                if p.form.disabled { self.line(ind + 1, "disabled: true,"); }
                {
                    use crate::widget_specs as ws;
                    let k = n.kind;
                    if ws::on(p, k, "multi") {
                        self.line(ind + 1, "multiSelect: true,");
                        self.line(ind + 1, &format!("onMultiChanged: (vals) => safeSetState(() {{ _ffValues['{}'] = vals; }}),", n.id));
                    }
                    if ws::on(p, k, "search") { self.line(ind + 1, &format!("searchable: true, searchHintText: {},", self.spec_text(p, k, "search_hint"))); }
                    if let Some(h) = ws::opt(p, k, "max_h") { self.line(ind + 1, &format!("maxHeight: {h:.1},")); }
                    self.line(ind + 1, &format!("elevation: {:.1},", self.number(p, "elevation", ws::num(p, k, "elevation"))));
                    // right/strips/dropdown: Border Width, Margin, Hides Underline, Icon, option labels.
                    self.line(ind + 1, &format!("borderWidth: {:.1},", self.number(p, "border_w", ws::num(p, k, "border_w"))));
                    let margin = if p.spec.contains_key("margin") { ws::pad(p, k, "margin") } else { [12.0, 0.0, 12.0, 0.0] };
                    self.line(ind + 1, &format!("margin: {},", edge(&margin)));
                    if ws::on(p, k, "hides_underline") { self.line(ind + 1, "hidesUnderline: true,"); }
                    if ws::on(p, k, "fix_position") { self.line(ind + 1, "isOverButton: false,"); }
                    if let Some(c) = self.spec_color(p, k, "focus_border") { self.line(ind + 1, &format!("focusBorderColor: {c},")); }
                    if ws::opt(p, k, "offset_x").is_some() || ws::opt(p, k, "offset_y").is_some() {
                        self.line(ind + 1, &format!("menuOffset: const Offset({:.1}, {:.1}),", ws::opt(p, k, "offset_x").unwrap_or(0.0), ws::opt(p, k, "offset_y").unwrap_or(0.0)));
                    }
                    let icon_name = ws::text(p, k, "icon");
                    if !icon_name.is_empty() {
                        self.line(ind + 1, &format!("icon: Icon({}, color: {}, size: {:.1}),", icon(&icon_name), self.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Secondary Text"))), self.number(p, "icon_size", ws::num(p, k, "icon_size"))));
                    }
                    if p.spec.get("option_labels").is_some_and(|v| v == "true") {
                        let labels: Vec<String> = p.spec.get("option_label_list").map(|s| s.split('\n').map(|l| self.text(l)).collect()).unwrap_or_default();
                        self.line(ind + 1, &format!("optionLabels: [{}],", labels.join(", ")));
                    }
                    self.line(ind + 1, &format!("textStyle: {},", self.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style })));
                }
                self.line(ind, "),");
            }
            Kind::RadioButton => {
                let opts: Vec<String> = p.options.iter().map(|o| self.text(o)).collect();
                // 0x46ca64: the focus border goes to the radio button's own focus parameters.
                let mut focus = String::new();
                if let Some(f) = n.inspector.focus_border.as_ref().filter(|_| crate::inspector::shows_focus_border(n)) {
                    for line in focus_border_props_named(f, "focusBorder", "focusBorderRadius", "focusBorderPadding") { focus.push_str(&format!(" {line}")); }
                    if !f.border_text { focus.push_str(" showBorderAroundRadioButtonAndText: false,"); }
                }
                self.line(ind, &format!("FlutterFlowRadioButton(options: {}.toList(), onChanged: (val) => safeSetState(() {{ _ffValues['{widget_id}'] = val; }}), radioButtonColor: {}, direction: Axis.{},{}{focus}{}),", self.options_code(p, &opts),
                    self.spec_color(p, n.kind, "selected_color").unwrap_or_else(|| "null".into()),
                    if crate::widget_specs::text(p, n.kind, "axis") == "Horizontal" { "horizontal" } else { "vertical" },
                    if p.form.initial_option.trim().is_empty() { String::new() } else { format!(" initialValue: {},", dart_str(p.form.initial_option.trim())) },
                    self.radio_extras(p, n.kind)));
            }
            Kind::ChoiceChips => {
                // Each option's text (or its variable) and icon (right/strips/choicechips).
                let icons: Vec<String> = p.spec.get("option_icons").map(|s| s.split('\n').map(str::to_string).collect()).unwrap_or_default();
                let opts: Vec<String> = p.options.iter().enumerate().map(|(i, o)| {
                    let label = crate::bindings::dart_value(self.project, p, &format!("option_{i}")).unwrap_or_else(|| self.text(o));
                    match icons.get(i).filter(|g| !g.is_empty()) { Some(g) => format!("ChipData({label}, {})", icon(g)), None => format!("ChipData({label})") }
                }).collect();
                let c = &p.chips;
                let look = |g: &Self, l: &ChipLook, bg: String, selected: bool| {
                    let [_, ki, ks, ke, kb, kw] = crate::right::chip_keys(selected);
                    let bound = |key: &str| crate::bindings::dart_value(g.project, p, key);
                    let mut parts = vec![format!("backgroundColor: {bg}")];
                    if let Some(v) = bound(ki).or_else(|| (l.icon_color != ColorRef::None).then(|| color(&l.icon_color))) { parts.push(format!("iconColor: {v}")); }
                    if let Some(v) = bound(ks).or_else(|| l.icon_size.map(|s| format!("{s:.1}"))) { parts.push(format!("iconSize: {v}")); }
                    parts.push(format!("elevation: {}", bound(ke).unwrap_or_else(|| format!("{:.1}", l.elevation))));
                    if let Some(v) = bound(kb).or_else(|| (l.border_color != ColorRef::None).then(|| color(&l.border_color))) { parts.push(format!("borderColor: {v}")); }
                    if let Some(v) = bound(kw).or_else(|| l.border_width.map(|w| format!("{w:.1}"))) { parts.push(format!("borderWidth: {v}")); }
                    parts.push(format!("borderRadius: BorderRadius.circular({:.1})", l.radius));
                    parts.push(format!("labelPadding: {}", edge(&l.padding)));
                    // The label's text look (Selected / Unselected Text Style).
                    parts.push(format!("textStyle: {}", text_look_style(&l.text)));
                    format!("ChipStyle({})", parts.join(", "))
                };
                let selected = look(self, &c.selected, self.bound_color(p, "fill", &p.fill), true);
                let unselected_color = if c.unselected.color == ColorRef::None { "FlutterFlowTheme.of(context).secondaryBackground".to_string() } else { self.bound_color(p, "chip_unselected", &c.unselected.color) };
                let unselected = look(self, &c.unselected, unselected_color, false);
                let alignment = match c.alignment.as_str() { "Center" => "center", "End" => "end", "Space Between" => "spaceBetween", "Space Around" => "spaceAround", "Space Evenly" => "spaceEvenly", _ => "start" };
                let initial = match crate::bindings::dart_value(self.project, p, "initial_option") {
                    Some(v) => format!("[{v}]"),
                    None if c.initial_option.trim().is_empty() => "null".to_string(),
                    None => format!("[{}]", dart_str(c.initial_option.trim())),
                };
                // Options from a list variable become chips of its values.
                let chip_options = crate::bindings::dart_value(self.project, p, "options").map(|v| format!("{v}.map((label) => ChipData(label)).toList()")).unwrap_or_else(|| format!("[{}]", opts.join(", ")));
                self.line(ind, &format!("FlutterFlowChoiceChips(options: {}, onChanged: {}, chipSpacing: {:.1}, rowSpacing: {:.1}, multiselect: {}, requireSelection: {}, initiallySelected: {initial}, alignment: WrapAlignment.{alignment}, selectedChipStyle: {selected}, unselectedChipStyle: {unselected}),",
                    chip_options, if c.disabled { "null".to_string() } else { format!("(val) => safeSetState(() {{ _ffValues['{widget_id}'] = val; }})") },
                    self.number(p, "spacing", p.spacing), self.number(p, "row_spacing", c.row_spacing.unwrap_or(p.spacing)), c.multiselect,
                    crate::bindings::dart_value(self.project, p, "require_selection").unwrap_or_else(|| c.require_selection.to_string())));
            }
            Kind::RatingBar => {
                // right/ratingbar: icon, rated / unrated colours, size, count, padding, axis, interactive.
                let f = &p.form;
                let glyph = if p.icon.is_empty() { "Icons.star_rounded".to_string() } else { icon(&p.icon) };
                let padding = if f.icon_padding.iter().any(|v| *v > 0.0) { format!(" itemPadding: {},", edge(&f.icon_padding)) } else { String::new() };
                // round19/code/RatingBar.dart: glowColor the rated colour; ignoreGestures only when
                // not interactive; no half ratings.
                let rated = self.bound_color(p, "color", &p.color);
                let ignore = if f.interactive { String::new() } else { " ignoreGestures: true,".into() };
                self.line(ind, &format!("RatingBar.builder(onRatingUpdate: (v) => safeSetState(() {{ _ffValues['{widget_id}'] = v; }}), itemBuilder: (context, index) => Icon({glyph}, color: {rated}), direction: Axis.{}, initialRating: {}, unratedColor: {}, itemCount: {}, itemSize: {:.1}, glowColor: {rated},{ignore}{padding}),",
                    if f.vertical { "vertical" } else { "horizontal" }, crate::bindings::dart_value(self.project, p, "value").unwrap_or_else(|| format!("((_ffValues['{widget_id}'] as num?)?.toDouble() ?? {})", p.value)),
                    self.bound_color(p, "unrated_color", &f.unrated_color), self.integer(p, "max", p.max as i32), self.number(p, "icon_size", p.icon_size)));
            }
            Kind::CountController => {
                // right/counterbutton: limits, icons, colours, text style, content padding.
                let f = &p.form;
                let mut limits = String::new();
                // Minimum / Maximum, or their variables (⚙: right/strips/counterbutton).
                if let Some(v) = crate::bindings::dart_value(self.project, p, "count_min").or_else(|| f.count_min.or(p.limit.then_some(p.min)).map(|v| (v as i64).to_string())) { limits.push_str(&format!(", minimum: {v}")); }
                if let Some(v) = crate::bindings::dart_value(self.project, p, "count_max").or_else(|| f.count_max.or(p.limit.then_some(p.max)).map(|v| (v as i64).to_string())) { limits.push_str(&format!(", maximum: {v}")); }
                let count = crate::bindings::dart_value(self.project, p, "value").map(|v| format!("({v}).toInt()")).unwrap_or_else(|| format!("(_ffValues['{widget_id}'] as int?) ?? {}", p.value as i64));
                let text_style = self.text_style_code(p, if p.style.is_empty() { "Title Large" } else { &p.style });
                // Container Properties (right/strips/counterbutton): the box around the controller.
                let fill = if p.fill == ColorRef::None { color(&ColorRef::theme("Secondary Background")) } else { self.bound_color(p, "fill", &p.fill) };
                let border = if p.border_color == ColorRef::None { "Colors.transparent".to_string() } else { color(&p.border_color) };
                let shadow = if p.elevation > 0.0 { format!(", boxShadow: [BoxShadow(blurRadius: {:.1}, color: Color(0x33000000), offset: Offset(0, {:.1}))]", p.elevation * 2.0, p.elevation) } else { String::new() };
                self.line(ind, &format!("Container(width: {}, height: {}, decoration: BoxDecoration(color: {fill}, borderRadius: BorderRadius.circular({:.1}), border: Border.all(color: {border}, width: {:.1}){shadow}), child:",
                    self.dimension(p, "width", p.width_mode, p.width).unwrap_or("120.0".into()), self.dimension(p, "height", p.height_mode, p.height).unwrap_or("40.0".into()), p.radius, p.border_width));
                self.line(ind + 1, &format!("FlutterFlowCountController(count: {count}, updateCount: (c) => safeSetState(() {{ _ffValues['{widget_id}'] = c; }}), stepSize: {}{limits}, decrementIcon: {}, incrementIcon: {}, iconSize: {:.1}, decrementColor: {}, incrementColor: {}, disabledColor: {}, textStyle: {text_style}, contentPadding: {}),",
                    p.step.max(1.0) as i64,
                    crate::bindings::dart_value(self.project, p, "decrement_icon").unwrap_or_else(|| icon(&f.decrement_icon)), crate::bindings::dart_value(self.project, p, "increment_icon").unwrap_or_else(|| icon(&f.increment_icon)),
                    self.number(p, "control_icon_size", f.control_icon_size), self.bound_color(p, "decrement_color", &f.decrement_color), self.bound_color(p, "increment_color", &f.increment_color), self.bound_color(p, "disabled_icon_color", &f.disabled_icon_color), edge(&f.content_padding)));
                self.line(ind, "),");
            }
            Kind::PinCode => {
                // right/pincode: every Pin Code Properties row.
                use crate::widget_specs as ws;
                let k = n.kind;
                let s = |key: &str| ws::text(p, k, key);
                let keyboard = match s("keyboard").as_str() { "Text" => "TextInputType.text", "Phone" => "TextInputType.phone", "Email" => "TextInputType.emailAddress", _ => "TextInputType.number" };
                let animation = match s("animation").as_str() { "Fade" => "fade", "Scale" => "scale", "None" => "none", _ => "slide" };
                let shape = match s("shape").as_str() { "Underline" => "underline", "Circle" => "circle", _ => "box" };
                self.line(ind, "PinCodeTextField(");
                self.line(ind + 1, "appContext: context,");
                self.line(ind + 1, &format!("focusNode: _ffFocus['{widget_id}'],"));
                self.line(ind + 1, &format!("length: {},", self.number(p, "columns", p.columns)));
                self.line(ind + 1, &format!("keyboardType: {keyboard},"));
                self.line(ind + 1, &format!("animationType: AnimationType.{animation},"));
                if let Some(curve) = curve_dart(&s("curve")) { self.line(ind + 1, &format!("animationCurve: {curve},")); }
                if let Some(ms) = ws::opt(p, k, "duration") { self.line(ind + 1, &format!("animationDuration: const Duration(milliseconds: {}),", ms as i64)); }
                self.line(ind + 1, &format!("obscureText: {},", self.spec_on(p, k, "obscure")));
                self.line(ind + 1, &format!("obscuringCharacter: {},", dart_str(&s("obscuring"))));
                self.line(ind + 1, &format!("blinkWhenObscuring: {},", self.spec_on(p, k, "blink")));
                self.line(ind + 1, &format!("blinkDuration: const Duration(milliseconds: {}),", ws::num(p, k, "blink_ms") as i64));
                if ws::on(p, k, "hint") { self.line(ind + 1, &format!("hintCharacter: {},", dart_str(&s("hint_char")))); }
                self.line(ind + 1, &format!("autoFocus: {},", self.spec_on(p, k, "autofocus")));
                self.line(ind + 1, &format!("enablePinAutofill: {},", self.spec_on(p, k, "autofill")));
                self.line(ind + 1, &format!("mainAxisAlignment: MainAxisAlignment.{},", main_axis_name(&s("align"))));
                self.line(ind + 1, &format!("readOnly: {},", self.spec_on(p, k, "read_only")));
                self.line(ind + 1, &format!("useHapticFeedback: {},", self.spec_on(p, k, "haptic")));
                self.line(ind + 1, &format!("enableActiveFill: {},", self.spec_on(p, k, "active_fill")));
                self.line(ind + 1, &format!("showCursor: {},", self.spec_on(p, k, "cursor")));
                if let Some(c) = self.spec_color(p, k, "cursor_color") { self.line(ind + 1, &format!("cursorColor: {c},")); }
                self.line(ind + 1, &format!("errorTextSpace: {:.1},", self.number(p, "error_h", ws::num(p, k, "error_h"))));
                let mut theme = format!("shape: PinCodeFieldShape.{shape}, fieldHeight: {:.1}, fieldWidth: {:.1}, borderRadius: BorderRadius.circular({:.1}), borderWidth: {:.1}",
                    self.number(p, "field_h", ws::num(p, k, "field_h")), self.number(p, "field_w", ws::num(p, k, "field_w")), self.number(p, "radius", ws::num(p, k, "radius")), self.number(p, "border_w", ws::num(p, k, "border_w")));
                for (key, arg) in [("active", "activeColor"), ("inactive", "inactiveColor"), ("selected", "selectedColor"), ("error_color", "errorBorderColor")] {
                    if let Some(c) = self.spec_color(p, k, key) { theme.push_str(&format!(", {arg}: {c}")); }
                }
                if let Some(bg) = self.spec_color(p, k, "background") { theme.push_str(&format!(", activeFillColor: {bg}, inactiveFillColor: {bg}, selectedFillColor: {bg}")); }
                if let Some(w) = ws::opt(p, k, "error_w") { theme.push_str(&format!(", errorBorderWidth: {w:.1}")); }
                self.line(ind + 1, &format!("pinTheme: PinTheme({theme}),"));
                self.line(ind + 1, &format!("onChanged: (v) => safeSetState(() {{ _ffValues['{widget_id}'] = v; }}),"));
                self.line(ind, "),");
            }
            Kind::CustomWidget => {
                // A widget left out of compilation can't be called: it keeps its place, empty.
                if let Some(file) = crate::custom::find(self.project, "Widgets", &p.custom_name).filter(|f| !f.exclude) {
                    let args = file.parameters.iter().filter(|arg| arg.ty != "Action").map(|arg| format!("{}: {}", arg.name, crate::custom::value_dart(p.custom_args.get(&arg.name).map(String::as_str).unwrap_or(""), arg, self.project))).collect::<Vec<_>>();
                    let callbacks: Vec<_> = file.parameters.iter().filter(|arg| arg.ty == "Action").cloned().collect();
                    let width = self.dimension(p, "width", p.width_mode, p.width).unwrap_or("null".into());
                    let height = self.dimension(p, "height", p.height_mode, p.height).unwrap_or("null".into());
                    let head = format!("custom_widgets.{}(width: {width}, height: {height}{}{}", pascal(&file.name), if args.is_empty() { "" } else { ", " }, args.join(", "));
                    if callbacks.is_empty() { self.line(ind, &format!("{head}),")); }
                    else {
                        self.line(ind, &format!("{head},"));
                        for arg in callbacks {
                            let trigger = p.custom_args.get(&arg.name).and_then(|v| Trigger::ALL.iter().find(|t| t.label() == v));
                            if let Some(trigger) = trigger {
                                self.line(ind + 1, &format!("{}: () async {{", arg.name));
                                if let Some(flow) = n.flows.iter().find(|f| f.trigger == *trigger) { self.actions(ind + 2, &flow.actions); }
                                self.line(ind + 1, "},");
                            } else { self.line(ind + 1, &format!("{}: null,", arg.name)); }
                        }
                        self.line(ind, "),");
                    }
                } else { self.line(ind, "const SizedBox.shrink(), // Missing custom widget definition"); }
            }
            Kind::ComponentRef => {
                let name = self.project.component(p.component).map(|c| c.name.clone()).unwrap_or("Missing".into());
                // _generateChildSlotParamsCode (0x188e10): each Child Widget parameter gets
                // what fills its slot, or `const SizedBox.shrink()`.
                let mut filled = std::collections::HashMap::new();
                for slot in n.children.iter().filter(|c| c.kind == Kind::PlaceholderWidget) {
                    if let Some(content) = slot.children.first() {
                        let start = self.out.len();
                        self.node(content, 0);
                        let code = self.out.split_off(start);
                        filled.insert(slot.name.clone(), code.trim().trim_end_matches(',').to_string());
                    }
                }
                let args = self.project.component(p.component).map(|component| component.root.inspector.component_parameters.iter().map(|v| {
                    if v.ty == VarType::ChildWidget {
                        return format!("{}: {}", camel(&v.name), filled.get(&v.name).cloned().unwrap_or_else(|| "const SizedBox.shrink()".into()));
                    }
                    if let Some(input)=n.inspector.component_arguments.get(&v.name) {return format!("{}: {}",camel(&v.name),crate::inspector::input_dart(input,self.project));}
                    let input = p.custom_args.get(&v.name).map(String::as_str).unwrap_or(&v.default);
                    format!("{}: {}", camel(&v.name), if v.is_list { list_literal(v.ty, input) } else { state_literal(v.ty, input) })
                }).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                self.line(ind, &format!("{}Widget({args}),", pascal(&name)));
            }
            _ => self.extra_widget(n, ind),
        }
    }

    /// One child as a single expression: `[child][0]` keeps every generated widget ending in `,`.
    fn one(&mut self, n: Option<&Node>, ind: usize, fallback: &str) {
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

    fn list(&mut self, kids: &[Node], ind: usize) {
        self.line(ind, "[");
        for c in kids {
            self.collection_node(c, ind + 1);
        }
        self.line(ind, "],");
    }

    /// FFVideoPlayer (video_player + chewie) for Video Player and video Media Display.
    fn video(&mut self, n: &Node, ind: usize) {
        use crate::widget_specs as ws;
        let p = &n.props;
        let k = n.kind;
        let w = self.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
        let h = self.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
        let aspect = ws::opt(p, k, "aspect").map(|a| format!("{a:.3}")).unwrap_or_else(|| "null".into());
        let source = if k == Kind::VideoPlayer { ws::text(p, k, "source") } else { "Network".into() };
        self.line(ind, &format!("FFVideoPlayer(path: {}, isAsset: {}, width: {w}, height: {h}, aspectRatio: {aspect}, autoPlay: {}, looping: {}, showControls: {}, allowFullScreen: {}, allowPlaybackSpeedChanging: {}),",
            self.spec_text(p, k, "path"), source == "Asset", self.spec_on(p, k, "autoplay"), self.spec_on(p, k, "loop"), self.spec_on(p, k, "controls"), self.spec_on(p, k, "fullscreen"), self.spec_on(p, k, "speed")));
    }

    fn embed(&mut self, ind: usize, kind: &str, url: &str, height: f32) {
        self.line(ind, &format!("FFEmbed(kind: '{kind}', url: {}, height: {height:.1}),", self.text(url)));
    }

    /// The rest of the original's palette.
    fn extra_widget(&mut self, n: &Node, ind: usize) {
        let p = &n.props;
        let widget_id = n.id;
        match n.kind {
            // ShaderWrapperCodeGen._generatePresetCode (0x47421c): the preset's class with the
            // shader settings and the child (`Container()` when empty).
            // ShaderWrapperCodeGen._generateCustomCode (0x473f74).
            Kind::ShaderWrapper if p.shader.custom && !p.shader.asset.trim().is_empty() => {
                let s = &p.shader;
                let running = crate::actions::shader_animation_targets(self.project).contains(&n.id.to_string()).then(|| format!("(_ffShaderAnimRunning['{}'] ?? false)", n.id));
                self.line(ind, "ShaderWrap(");
                self.line(ind + 1, &format!("shaderPath: '{}',", esc(&crate::media::export_path(s.asset.trim()))));
                self.line(ind + 1, "uniformsCallback: (uniforms, size, time) {");
                self.line(ind + 2, "uniforms");
                self.line(ind + 3, "..setSize(size)");
                let uniforms = crate::shaders::custom_uniform_lines(s, false);
                if uniforms.is_empty() {
                    self.line(ind + 3, "..setFloat(time);");
                } else {
                    self.line(ind + 3, "..setFloat(time)");
                    for (i, line) in uniforms.iter().enumerate() {
                        self.line(ind + 3, &if i + 1 == uniforms.len() { format!("{line};") } else { line.clone() });
                    }
                }
                self.line(ind + 1, "},");
                for line in crate::shaders::custom_property_lines(s, &color, running.as_deref()) {
                    self.line(ind + 1, &line);
                }
                match n.children.first() {
                    Some(child) => {
                        self.line(ind + 1, "child:");
                        self.node(child, ind + 2);
                    }
                    None => self.line(ind + 1, "child: Container(),"),
                }
                self.line(ind, "),");
            }
            Kind::ShaderWrapper => {
                let s = &p.shader;
                let preset = crate::shaders::preset(&s.preset).filter(|p| !p.fill).unwrap_or(&crate::shaders::PRESETS[0]);
                self.line(ind, &format!("{}(", preset.class));
                let running = crate::actions::shader_animation_targets(self.project).contains(&n.id.to_string()).then(|| format!("(_ffShaderAnimRunning['{}'] ?? false)", n.id));
                for line in crate::shaders::property_lines(s, preset, &color, running.as_deref()) {
                    self.line(ind + 1, &line);
                }
                match n.children.first() {
                    Some(child) => {
                        self.line(ind + 1, "child:");
                        self.node(child, ind + 2);
                    }
                    None => self.line(ind + 1, "child: Container(),"),
                }
                self.line(ind, "),");
            }
            // ShaderFillCodeGen._generatePresetCode (0x47175c) in a LayoutBuilder for its size
            // (_shaderDimensionsCode 0x471434).
            // ShaderFillCodeGen._generateCustomCode (0x46ffd8).
            Kind::ShaderFill if p.shader.custom && !p.shader.asset.trim().is_empty() => {
                let s = &p.shader;
                let running = crate::actions::shader_animation_targets(self.project).contains(&n.id.to_string()).then(|| format!("(_ffShaderAnimRunning['{}'] ?? false)", n.id));
                let fixed = |mode: SizeMode, v: f32| (mode == SizeMode::Fixed).then_some(v);
                self.line(ind, "LayoutBuilder(");
                self.line(ind + 1, "builder: (context, constraints) {");
                self.line(ind + 2, "return ShaderFill(");
                self.line(ind + 3, &format!("width: {},", crate::shaders::fill_dimension(fixed(p.width_mode, p.width), true)));
                self.line(ind + 3, &format!("height: {},", crate::shaders::fill_dimension(fixed(p.height_mode, p.height), false)));
                self.line(ind + 3, &format!("shaderPath: '{}',", esc(&crate::media::export_path(s.asset.trim()))));
                self.line(ind + 3, "uniformsCallback: (shader, size, time) {");
                self.line(ind + 4, "var idx = 0;");
                self.line(ind + 4, "shader.setFloat(idx++, size.width);");
                self.line(ind + 4, "shader.setFloat(idx++, size.height);");
                self.line(ind + 4, "shader.setFloat(idx++, time);");
                for line in crate::shaders::custom_uniform_lines(s, true) {
                    self.line(ind + 4, &line);
                }
                self.line(ind + 3, "},");
                for line in crate::shaders::custom_property_lines(s, &color, running.as_deref()) {
                    self.line(ind + 3, &line);
                }
                self.line(ind + 2, ");");
                self.line(ind + 1, "},");
                self.line(ind, "),");
            }
            Kind::ShaderFill => {
                let s = &p.shader;
                let preset = crate::shaders::preset(&s.preset).filter(|p| p.fill).unwrap_or(&crate::shaders::PRESETS[2]);
                let fixed = |mode: SizeMode, v: f32| (mode == SizeMode::Fixed).then_some(v);
                self.line(ind, "LayoutBuilder(");
                self.line(ind + 1, "builder: (context, constraints) {");
                self.line(ind + 2, &format!("return {}(", preset.class));
                self.line(ind + 3, &format!("width: {},", crate::shaders::fill_dimension(fixed(p.width_mode, p.width), true)));
                self.line(ind + 3, &format!("height: {},", crate::shaders::fill_dimension(fixed(p.height_mode, p.height), false)));
                let running = crate::actions::shader_animation_targets(self.project).contains(&n.id.to_string()).then(|| format!("(_ffShaderAnimRunning['{}'] ?? false)", n.id));
                for line in crate::shaders::property_lines(s, preset, &color, running.as_deref()) {
                    self.line(ind + 3, &line);
                }
                self.line(ind + 2, ");");
                self.line(ind + 1, "},");
                self.line(ind, "),");
            }
            Kind::AspectRatio => {
                self.line(ind, &format!("AspectRatio(aspectRatio: {:.3},", self.number(p, "aspect", p.aspect)));
                self.child_of(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::Transform => {
                // right/transform: rotate, scale or translate, implicitly animated if asked.
                use crate::widget_specs as ws;
                let k = n.kind;
                let kind = if !p.spec.contains_key("type") && p.value != 1.0 && p.value != 0.0 { "Scale".to_string() } else { ws::text(p, k, "type") };
                let animate = ws::on(p, k, "animate");
                let open = match kind.as_str() {
                    "Scale" => {
                        let scale = if p.spec.contains_key("scale") || p.value == 0.0 { ws::num(p, k, "scale") } else { p.value };
                        if animate { format!("AnimatedScale(scale: {scale:.2}, duration: const Duration(milliseconds: 300),") } else { format!("Transform.scale(scale: {scale:.2},") }
                    }
                    "Translate" => format!("Transform.translate(offset: const Offset({:.1}, {:.1}),", self.number(p, "dx", ws::num(p, k, "dx")), self.number(p, "dy", ws::num(p, k, "dy"))),
                    _ => {
                        let deg = ws::num(p, k, "rotate");
                        if animate { format!("AnimatedRotation(turns: {:.4}, duration: const Duration(milliseconds: 300),", deg / 360.0) } else { format!("Transform.rotate(angle: {:.5},", deg.to_radians()) }
                    }
                };
                // Transform Origin and Alignment (right/strips/transform).
                let origin = match ws::text(p, k, "origin").as_str() {
                    "Top Left" => "topLeft", "Top Center" => "topCenter", "Top Right" => "topRight", "Center Left" => "centerLeft",
                    "Center Right" => "centerRight", "Bottom Left" => "bottomLeft", "Bottom Center" => "bottomCenter", "Bottom Right" => "bottomRight", _ => "",
                };
                let open = if origin.is_empty() || kind == "Translate" { open } else { format!("{open} alignment: Alignment.{origin},") };
                self.line(ind, &open);
                self.child_of(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::Blur if !p.form.apply_blur => {
                self.line(ind, "Builder(builder: (context) => ");
                self.child_of(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::Blur if !p.form.backdrop => {
                // Should Apply Blur without Backdrop: the child itself is blurred.
                self.line(ind, &format!("ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: {:.1}, sigmaY: {:.1}),", self.number(p, "value", p.value), p.form.sigma_y.unwrap_or(p.value)));
                self.child_of(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::Blur => {
                self.line(ind, &format!("ClipRRect(borderRadius: BorderRadius.circular({:.1}), child: BackdropFilter(", self.number(p, "radius", p.radius)));
                self.line(ind + 1, &format!("filter: ImageFilter.blur(sigmaX: {:.1}, sigmaY: {:.1}),", self.number(p, "value", p.value), p.form.sigma_y.unwrap_or(p.value)));
                self.line(ind + 1, &format!("child: Container(color: {},", self.bound_color(p, "fill", &p.fill)));
                self.child_of(n, ind + 2);
                self.line(ind + 1, "),");
                self.line(ind, ")),");
            }
            Kind::MouseRegion => {
                {
                    use crate::widget_specs as ws;
                    let cursor = match ws::text(p, n.kind, "cursor").as_str() {
                        "Basic" => "SystemMouseCursors.basic", "Click" => "SystemMouseCursors.click", "Text" => "SystemMouseCursors.text", "Forbidden" => "SystemMouseCursors.forbidden",
                        "Grab" => "SystemMouseCursors.grab", "Grabbing" => "SystemMouseCursors.grabbing", "Move" => "SystemMouseCursors.move", "Help" => "SystemMouseCursors.help",
                        "Wait" => "SystemMouseCursors.wait", "Precise" => "SystemMouseCursors.precise", "None" => "SystemMouseCursors.none", _ => "MouseCursor.defer",
                    };
                    self.line(ind, &format!("MouseRegion(cursor: {cursor}, opaque: {},", ws::on(p, n.kind, "opaque")));
                }
                self.child_of(n, ind + 1);
                self.line(ind, "),");
            }
            Kind::Draggable => {
                {
                    use crate::widget_specs as ws;
                    let value = ws::text(p, n.kind, "value");
                    let (ty, data) = match ws::text(p, n.kind, "type").as_str() {
                        "Integer" => ("int", value.trim().parse::<i64>().unwrap_or(0).to_string()),
                        "Double" => ("double", format!("{:.2}", value.trim().parse::<f64>().unwrap_or(0.0))),
                        "Boolean" => ("bool", (value.trim() == "true").to_string()),
                        _ => ("String", dart_str(&value)),
                    };
                    // Feedback shows the child unless "Use Custom Feedback" picks the third child;
                    // "Child When Dragging › Enable" puts the second child in place (right/live/draggable-*).
                    let k = n.kind;
                    let render = |this: &mut Self, c: &Node| { let start = this.out.len(); this.node(c, ind + 2); this.out.split_off(start) };
                    let child = n.children.first().map(|c| render(self, c));
                    let when = if ws::on(p, k, "child_when_dragging") { n.children.get(1).map(|c| render(self, c)) } else { None };
                    let custom = if ws::on(p, k, "custom_feedback") { n.children.get(2).map(|c| render(self, c)) } else { None };
                    let feedback = custom.or_else(|| child.clone());
                    self.line(ind, &format!("Draggable<{ty}>(data: {data},"));
                    match feedback {
                        Some(code) => { self.line(ind + 1, "feedback: Material(color: Colors.transparent, child:"); self.out.push_str(&code); self.line(ind + 1, "),"); }
                        None => self.line(ind + 1, "feedback: const SizedBox(),"),
                    }
                    if let Some(code) = when { self.line(ind + 1, "childWhenDragging:"); self.out.push_str(&code); }
                    match child {
                        Some(code) => { self.line(ind + 1, "child:"); self.out.push_str(&code); }
                        None => self.line(ind + 1, "child: const SizedBox(),"),
                    }
                }
                self.line(ind, "),");
            }
            Kind::DragTarget => {
                self.line(ind, "DragTarget<String>(");
                self.line(ind + 1, "onAcceptWithDetails: (details) {},");
                self.line(ind + 1, "builder: (context, candidates, rejected) =>");
                let fallback = format!("Container(height: {:.1}, decoration: BoxDecoration(border: Border.all(color: {}), borderRadius: BorderRadius.circular({:.1})))", self.number(p, "height", p.height), self.bound_color(p, "border_color", &p.border_color), self.number(p, "radius", p.radius));
                self.one(n.children.first(), ind + 2, &fallback);
                self.line(ind, "),");
            }
            Kind::Form => {
                self.line(ind, "Form(");
                self.line(ind + 1, "autovalidateMode: AutovalidateMode.disabled,");
                self.line(ind + 1, "child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,");
                let sep = (p.spacing > 0.0 || p.bindings.contains_key("spacing")).then(|| format!("SizedBox(height: {:.1})", self.number(p, "spacing", p.spacing)));
                self.children_sep(n, ind + 2, sep);
                self.line(ind + 1, "),");
                self.line(ind, "),");
            }
            Kind::ConditionalBuilder => {
                // IF … THEN, Else If …, ELSE: one branch per condition, the last child for ELSE.
                let conditions: Vec<String> = std::iter::once(p.label.clone()).chain(p.spec.get("else_if").into_iter().flat_map(|s| s.split('\n').map(str::to_string))).collect();
                let branches = conditions.len() + 1;
                self.line(ind, "[");
                for i in 0..branches {
                    match n.children.get(i) {
                        Some(c) => self.node(c, ind + 1),
                        None => self.line(ind + 1, "const SizedBox(),"),
                    }
                }
                let mut pick = format!("{}", conditions.len());
                for (i, c) in conditions.iter().enumerate().rev() {
                    let test = if c.is_empty() { "true".to_string() } else { format!("FFAppState().{}", camel(c)) };
                    pick = format!("{test} ? {i} : {pick}");
                }
                self.line(ind, &format!("][{pick}],"));
            }
            Kind::StickyHeader => {
                self.line(ind, &format!("StickyHeader(overlapHeaders: {},", crate::widget_specs::on(p, n.kind, "overlap")));
                self.line(ind + 1, "header:");
                self.one(n.children.first(), ind + 2, "const SizedBox()");
                self.line(ind + 1, "content: Column(mainAxisSize: MainAxisSize.min, children:");
                let rest: Vec<Node> = n.children.iter().skip(1).cloned().collect();
                self.list(&rest, ind + 2);
                self.line(ind + 1, "),");
                self.line(ind, "),");
            }
            // CarouselCodeGen.internalGenerateCode (0x422410): a sized Container holding a
            // CarouselSlider with its controller and CarouselOptions.
            Kind::Carousel => {
                let c = &p.carousel;
                let count = n.children.len().max(1);
                self.line(ind, "Container(");
                if let Some(w) = self.dimension(p, "width", p.width_mode, p.width) {
                    self.line(ind + 1, &format!("width: {w},"));
                }
                if let Some(h) = self.dimension(p, "height", p.height_mode, p.height) {
                    self.line(ind + 1, &format!("height: {h},"));
                }
                self.line(ind + 1, "child: CarouselSlider(");
                self.line(ind + 2, "items:");
                if !self.dynamic_list(n, ind + 3, "", None) { self.list(&n.children, ind + 3); }
                self.line(ind + 2, &format!("carouselController: _ffCarouselControllers['{}'] ??= CarouselSliderController(),", n.id));
                self.line(ind + 2, "options: CarouselOptions(");
                self.line(ind + 3, &format!("initialPage: {},", (c.initial_index as usize).min(count - 1)));
                self.line(ind + 3, &format!("viewportFraction: {},", c.viewport_fraction));
                self.line(ind + 3, &format!("disableCenter: {},", !c.center_items));
                self.line(ind + 3, &format!("enlargeCenterPage: {},", c.shrink_factor != 0.0));
                self.line(ind + 3, &format!("enlargeFactor: {},", c.shrink_factor));
                self.line(ind + 3, &format!("enableInfiniteScroll: {},", c.loop_items));
                self.line(ind + 3, &format!("scrollDirection: {},", if c.vertical { "Axis.vertical" } else { "Axis.horizontal" }));
                self.line(ind + 3, &format!("autoPlay: {},", c.auto_play));
                // The replay switch is written negated (0x422c80: `^ 16` on the boolean).
                if c.auto_play {
                    self.line(ind + 3, &format!("autoPlayAnimationDuration: Duration(milliseconds: {}), autoPlayInterval: Duration(milliseconds: ({} + {})), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: {},", c.auto_play_duration_ms, c.auto_play_duration_ms, c.auto_play_delay_ms, !c.replay));
                }
                self.line(ind + 2, "),");
                self.line(ind + 1, "),");
                self.line(ind, "),");
            }
            Kind::StaggeredView => {
                self.line(ind, "Builder(builder: (context) {");
                self.line(ind + 1, "final children =");
                if !self.dynamic_list(n, ind + 2, "", None) { self.list(&n.children, ind + 2); }
                self.out.truncate(self.out.trim_end().len() - 1);
                self.out.push_str(";\n");
                // right/strips/staggeredview: main spacing of its own, Shrink Wrap, Scrollable, Start / End Spacing.
                let main = p.form.main_spacing.unwrap_or(p.spacing);
                let shrink = p.spec.get("shrink_wrap").is_some_and(|v| v == "true");
                let scroll = p.spec.get("scrollable").map(|v| v != "false").unwrap_or(true);
                let physics = if scroll { "" } else { " physics: const NeverScrollableScrollPhysics()," };
                let lv = &p.list_view;
                let pad = if lv.start_spacing.is_some() || lv.end_spacing.is_some() { format!(" padding: EdgeInsets.fromLTRB(0, {:.1}, 0, {:.1}),", lv.start_spacing.unwrap_or(0.0), lv.end_spacing.unwrap_or(0.0)) } else { String::new() };
                self.line(ind + 1, &format!("return MasonryGridView.count(crossAxisCount: {c}, mainAxisSpacing: {main:.1}, crossAxisSpacing: {sp:.1}, shrinkWrap: {shrink},{physics}{pad} itemCount: children.length, itemBuilder: (context,index) => children[index]);", c = p.columns.max(1), sp = self.number(p, "spacing", p.spacing)));
                self.line(ind, "}),");
            }
            Kind::SwipeableStack => {
                {
                    use crate::widget_specs as ws;
                    let k = n.kind;
                    self.line(ind, &format!("FFSwipeableStack(height: {:.1}, loop: {}, direction: {}, displayCount: {}, nextCardScale: {:.2}, maxAngle: {:.1}, threshold: {:.2}, backCardOffset: const Offset({:.1}, {:.1}), children:",
                        self.number(p, "height", p.height), self.spec_on(p, k, "loop"), self.spec_text(p, k, "direction"), (ws::num(p, k, "count").round() as i64).max(1),
                        self.number(p, "scale", ws::num(p, k, "scale")), ws::opt(p, k, "max_angle").unwrap_or(30.0), ws::opt(p, k, "threshold").unwrap_or(0.5), ws::opt(p, k, "offset_x").unwrap_or(0.0), ws::opt(p, k, "offset_y").unwrap_or(40.0)));
                }
                if !self.dynamic_list(n, ind + 1, "", None) { self.list(&n.children, ind + 1); }
                self.line(ind, "),");
            }
            Kind::FlippableCard => {
                self.line(ind, &format!("FlipCard(flipOnTouch: {}, direction: FlipDirection.{}, speed: {},", crate::widget_specs::on(p, n.kind, "flip_tap"),
                    if crate::widget_specs::text(p, n.kind, "direction") == "Vertical" { "VERTICAL" } else { "HORIZONTAL" }, crate::widget_specs::num(p, n.kind, "duration") as i64));
                self.line(ind + 1, "front:");
                self.one(n.children.first(), ind + 2, "const SizedBox()");
                self.line(ind + 1, "back:");
                self.one(n.children.get(1), ind + 2, "const SizedBox()");
                self.line(ind, "),");
            }
            Kind::RichText => {
                // RichTextCodeGen.textWidgetCode (0x46e078) and textSpanCodeBuild (0x46e2b4).
                // With "Enable Text Selection" (0x46df44, projectHasAppWideTextSelection 0x41d0a4) the
                // RichText joins the page's SelectionArea through a Builder.
                let selectable = app_text_selection(self.project);
                let b = if selectable { ind + 1 } else { ind };
                if selectable {
                    self.line(ind, "Builder(builder: (context) {");
                    self.line(b, "final selectionRegistrar = SelectionContainer.maybeOf(context);");
                    self.line(b, "final richText = RichText(");
                } else {
                    self.line(b, "RichText(");
                }
                self.line(b + 1, "textScaler: MediaQuery.of(context).textScaler,");
                if selectable {
                    self.line(b + 1, "selectionRegistrar: selectionRegistrar,");
                    self.line(b + 1, "selectionColor: DefaultSelectionStyle.of(context).selectionColor ?? DefaultSelectionStyle.defaultColor,");
                }
                self.line(b + 1, "text: TextSpan(");
                self.line(b + 2, "children: [");
                for span in n.children.iter().filter(|c| c.kind == Kind::RichTextSpan) {
                    let sp = &span.props;
                    // textSpanCodeBuild (0x46e2b4): a span with a focus border is a WidgetSpan
                    // holding a Text in an FFFocusIndicator (wrapWithFocusIndicator 0x1fb460).
                    if let Some(focus) = crate::inspector::shows_focus_border(span).then(|| span.inspector.focus_border.clone()).flatten() {
                        let acts: Vec<Action> = span.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
                        self.line(b + 3, "WidgetSpan(");
                        self.line(b + 4, "alignment: PlaceholderAlignment.baseline,");
                        self.line(b + 4, "baseline: TextBaseline.alphabetic,");
                        self.line(b + 4, "child: FFFocusIndicator(");
                        if !acts.is_empty() {
                            self.line(b + 5, "onTap: () async {");
                            self.actions(b + 6, &acts);
                            self.line(b + 5, "},");
                        }
                        for line in focus_border_props(&focus) {
                            self.line(b + 5, &line);
                        }
                        self.line(b + 5, &format!("child: Text({}, style: {},),", self.bound_text(sp, "text", &sp.text), self.span_style(sp)));
                        self.line(b + 4, "),");
                        self.line(b + 3, "),");
                        continue;
                    }
                    self.line(b + 3, "TextSpan(");
                    self.line(b + 4, &format!("text: {},", self.bound_text(sp, "text", &sp.text)));
                    self.line(b + 4, &format!("style: {},", self.span_style(sp)));
                    let acts: Vec<Action> = span.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
                    if !acts.is_empty() {
                        self.line(b + 4, "mouseCursor: SystemMouseCursors.click,");
                        self.line(b + 4, "recognizer: TapGestureRecognizer()..onTap = () async {");
                        self.actions(b + 5, &acts);
                        self.line(b + 4, "},");
                    }
                    self.line(b + 3, "),");
                }
                self.line(b + 2, "],");
                self.line(b + 2, &format!("style: {},", style(&p.style)));
                self.line(b + 1, "),");
                if p.text_align != TextAlignment::Start {
                    self.line(b + 1, &format!("textAlign: TextAlign.{},", match p.text_align { TextAlignment::Center => "center", TextAlignment::Justify => "justify", _ => "end" }));
                }
                if p.max_lines > 0 {
                    self.line(b + 1, &format!("maxLines: {},", p.max_lines));
                }
                if selectable {
                    self.line(b, ");");
                    self.line(b, "if (selectionRegistrar == null) {");
                    self.line(b + 1, "return richText;");
                    self.line(b, "}");
                    self.line(b, "return MouseRegion(");
                    self.line(b + 1, "cursor: DefaultSelectionStyle.of(context).mouseCursor ?? SystemMouseCursors.text,");
                    self.line(b + 1, "child: richText,");
                    self.line(b, ");");
                    self.line(ind, "}),");
                } else {
                    self.line(b, "),");
                }
            }
            Kind::Markdown => self.line(ind, &format!("MarkdownBody(data: {}, selectable: {}),", self.bound_text(p, "text", &p.text), p.form.selectable)),
            Kind::HtmlView => self.line(ind, &format!("HtmlWidget({}),", self.bound_text(p, "text", &p.text))),
            Kind::Chart => {
                // right/chart: fl_chart line, bar or pie chart with the Line / Chart properties.
                use crate::widget_specs as ws;
                let k = n.kind;
                let kind = if p.spec.contains_key("type") || p.hint.is_empty() { ws::text(p, k, "type") } else { p.hint.clone() };
                let raw_values = if p.spec.contains_key("values") || p.options.is_empty() { ws::text(p, k, "values") } else { p.options.join(",") };
                let values: Vec<f64> = raw_values.split(',').filter_map(|v| v.trim().parse::<f64>().ok()).collect();
                let line_color = self.spec_color(p, k, "color").unwrap_or_else(|| "Colors.indigo".into());
                let grid = ws::on(p, k, "grid");
                let border = ws::on(p, k, "border");
                let background = self.spec_color(p, k, "background").map(|c| format!("backgroundColor: {c}, ")).unwrap_or_default();
                // X / Y Axis Properties (right/live/chart-xaxis-open): titles and labels.
                let axis = |a: &str| -> String {
                    let key = |s: &str| format!("{a}_{s}");
                    let look = |prefix: &str| {
                        // The Font Size row shows 14 until edited; a theme style alone keeps its own size.
                        let mut extra = vec![];
                        if p.spec.contains_key(&key(&format!("{prefix}_size"))) { extra.push(format!("fontSize: {:.1}", ws::num(p, k, &key(&format!("{prefix}_size"))))); }
                        if let Some(c) = self.spec_color(p, k, &key(&format!("{prefix}_color"))) { extra.push(format!("color: {c}")); }
                        let weight = ws::text(p, k, &key(&format!("{prefix}_weight")));
                        if let Some(w) = weight.split(' ').next().filter(|w| *w != "400" && w.len() == 3) { extra.push(format!("fontWeight: FontWeight.w{w}")); }
                        // Shadows ("x,y,blur;...": right/live/chart-xaxis-open).
                        let shadows: Vec<String> = ws::text(p, k, &key(&format!("{prefix}_shadows"))).split(';').filter_map(|s| {
                            let v: Vec<f32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            (v.len() == 3).then(|| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", v[0], v[1], v[2]))
                        }).collect();
                        if !shadows.is_empty() { extra.push(format!("shadows: [{}]", shadows.join(", "))); }
                        format!("{}.override({})", style(&ws::text(p, k, &key(&format!("{prefix}_style")))), extra.join(", "))
                    };
                    let title = ws::text(p, k, &key("title"));
                    let align = match ws::text(p, k, &key("title_align")).as_str() { "Center" => ", textAlign: TextAlign.center", "Right" => ", textAlign: TextAlign.end", "Justify" => ", textAlign: TextAlign.justify", _ => "" };
                    let overflow = |prefix: &str| match ws::text(p, k, &key(&format!("{prefix}_overflow"))).as_str() { "Clip" => ", overflow: TextOverflow.clip", "Ellipsis" => ", overflow: TextOverflow.ellipsis", "Fade" => ", overflow: TextOverflow.fade", "Visible" => ", overflow: TextOverflow.visible", _ => "" };
                    // flutterflow_charts.dart: the name's band is its font size + 12.
                    let name_size = if p.spec.contains_key(&key("title_size")) { ws::num(p, k, &key("title_size")) } else { self.project.theme.style(&ws::text(p, k, &key("title_style"))).size } + 12.0;
                    let name = if title.trim().is_empty() { String::new() } else { format!("axisNameWidget: Text({}, style: {}{align}{}), axisNameSize: {name_size:.1}, ", dart_str(title.trim()), look("title"), overflow("title")) };
                    let labels = ws::on(p, k, &key("labels"));
                    let side = if labels {
                        format!("sideTitles: SideTitles(showTitles: true, interval: {:.1}, reservedSize: {:.1}, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: {}{}))", ws::num(p, k, &key("interval")), ws::num(p, k, &key("reserved")), look("label"), overflow("label"))
                    } else { "sideTitles: const SideTitles(showTitles: false)".into() };
                    format!("AxisTitles({name}{side})")
                };
                let titles = if ws::text(p, k, "x_title").trim().is_empty() && ws::text(p, k, "y_title").trim().is_empty() && !ws::on(p, k, "x_labels") && !ws::on(p, k, "y_labels") {
                    "const FlTitlesData(show: false)".to_string()
                } else {
                    format!("FlTitlesData(bottomTitles: {}, leftTitles: {}, topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)), rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)))", axis("x"), axis("y"))
                };
                let chart = match kind.as_str() {
                    "Bar" => format!("BarChart(BarChartData({background}gridData: FlGridData(show: {grid}), borderData: FlBorderData(show: {border}), titlesData: {titles}, barGroups: [{}]))",
                        match crate::bindings::dart_value(self.project, p, "values") {
                            Some(list) => format!("...List.generate(({list}).length, (i) => BarChartGroupData(x: i, barRods: [BarChartRodData(toY: ({list})[i].toDouble(), color: {line_color}, width: {:.1})]))", (ws::num(p, k, "thickness") * 6.0).max(4.0)),
                            None => values.iter().enumerate().map(|(i, v)| format!("BarChartGroupData(x: {i}, barRods: [BarChartRodData(toY: {v:.2}, color: {line_color}, width: {:.1})])", (ws::num(p, k, "thickness") * 6.0).max(4.0))).collect::<Vec<_>>().join(", "),
                        }),
                    "Pie" => format!("PieChart(PieChartData(sections: [{}]))",
                        match crate::bindings::dart_value(self.project, p, "values") {
                            Some(list) => format!("...List.generate(({list}).length, (i) => PieChartSectionData(value: ({list})[i].toDouble(), color: {line_color}.withAlpha(255 - (i * 30).clamp(0, 200)), title: ''))"),
                            None => values.iter().enumerate().map(|(i, v)| format!("PieChartSectionData(value: {v:.2}, color: {line_color}.withAlpha({}), title: '')", 255 - (i as i64 * 30).min(200))).collect::<Vec<_>>().join(", "),
                        }),
                    _ => {
                        // Every series of "Chart Data" (Add Data): series i keeps its settings under "key@i".
                        let series = p.spec.get("series").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1);
                        let skey = |base: &str, i: usize| if i == 0 { base.to_string() } else { format!("{base}@{i}") };
                        let bars: Vec<String> = (0..series).map(|i| {
                            // A series whose Data Source is Unset reuses the first series' points.
                            let typed: Vec<f64> = if i == 0 { vec![] } else { ws::text(p, k, &skey("values", i)).split(',').filter_map(|v| v.trim().parse::<f64>().ok()).collect() };
                            let vals: Vec<f64> = if i == 0 || typed.is_empty() { values.clone() } else { typed };
                            // A Data Source set to a list variable: one spot per item.
                            let spots = match crate::bindings::dart_value(self.project, p, &skey("values", i)) {
                                Some(list) => format!("...List.generate(({list}).length, (i) => FlSpot(i.toDouble(), ({list})[i].toDouble()))"),
                                None => vals.iter().enumerate().map(|(x, v)| format!("FlSpot({x}, {v:.2})")).collect::<Vec<_>>().join(", "),
                            };
                            let colour = if i == 0 { line_color.clone() } else { self.spec_color(p, k, &skey("color", i)).unwrap_or_else(|| "Colors.indigo".into()) };
                            let fill = self.spec_color(p, k, &skey("fill", i)).unwrap_or_else(|| "Colors.transparent".into());
                            format!("LineChartBarData(spots: [{spots}], isCurved: {}, preventCurveOverShooting: {}, color: {colour}, barWidth: {:.1}, dashArray: {}, dotData: FlDotData(show: {}), belowBarData: BarAreaData(show: {}, color: {fill}))",
                                ws::on(p, k, &skey("curved", i)), ws::on(p, k, &skey("overshoot", i)), ws::num(p, k, &skey("thickness", i)),
                                if ws::on(p, k, &skey("dashed", i)) { "[6, 4]" } else { "null" }, ws::on(p, k, &skey("dots", i)), ws::on(p, k, &skey("fill_below", i)))
                        }).collect();
                        let mut bounds = String::new();
                        // Axis Bounds and Enable Tooltip (right/strips/chart).
                        for (key, arg) in [("min_x", "minX"), ("max_x", "maxX"), ("min_y", "minY"), ("max_y", "maxY")] {
                            if let Some(v) = ws::opt(p, k, key) { bounds.push_str(&format!("{arg}: {v:.1}, ")); }
                        }
                        if !ws::on(p, k, "tooltip") { bounds.push_str("lineTouchData: const LineTouchData(enabled: false), "); }
                        format!("LineChart(LineChartData({bounds}{background}gridData: FlGridData(show: {grid}), borderData: FlBorderData(show: {border}), titlesData: {titles}, lineBarsData: [{}]))", bars.join(", "))
                    }
                };
                // Show Legend: FlutterFlowChartLegendWidget's box (100 × 50, black border, a 10 px
                // swatch and the Legend Name per series) over the chart's top-right corner.
                let body = if ws::on(p, k, "legend_on") {
                    let series = p.spec.get("series").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).max(1);
                    let entries: Vec<String> = (0..series).map(|i| {
                        let skey = |base: &str| if i == 0 { base.to_string() } else { format!("{base}@{i}") };
                        let colour = if i == 0 { line_color.clone() } else { self.spec_color(p, k, &skey("color")).unwrap_or_else(|| "Colors.indigo".into()) };
                        format!("Row(children: [Container(width: 10.0, height: 10.0, color: {colour}), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text({}))])", dart_str(ws::text(p, k, &skey("legend")).trim()))
                    }).collect();
                    format!("Stack(children: [{chart}, Align(alignment: const AlignmentDirectional(1.0, -1.0), child: Container(width: 100.0, height: 50.0, padding: const EdgeInsets.all(5.0), decoration: BoxDecoration(border: Border.all(color: Colors.black, width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [{}])))])", entries.join(", "))
                } else { chart };
                // The Background Color fills the plot area (fl_chart's backgroundColor); a pie has none, so its box takes it.
                let box_colour = if kind == "Pie" { self.spec_color(p, k, "background").unwrap_or_else(|| "null".into()) } else { "null".into() };
                self.line(ind, &format!("Container(width: {}, height: {}, color: {box_colour}, child: {body}),", ws::dim(p, k, "w"), ws::dim(p, k, "h")));
            }
            Kind::Calendar => {
                // right/calendar: FFCalendar (no table_calendar package offline).
                use crate::widget_specs as ws;
                let k = n.kind;
                let initial = ws::text(p, k, "initial");
                let mut args = vec![format!("rangeSelection: {}", ws::text(p, k, "selection") == "Date Range"), format!("weekView: {}", self.spec_on(p, k, "week")),
                    format!("startOnMonday: {}", self.spec_on(p, k, "monday")), format!("rowHeight: {:.1}", self.number(p, "row_h", ws::num(p, k, "row_h"))),
                    format!("showHeader: {}", ws::text(p, k, "header") != "Hidden"), format!("monthsShown: {}", (ws::num(p, k, "months").round() as i64).max(1)),
                    format!("cellRadius: {:.1}", self.number(p, "cell_radius", ws::num(p, k, "cell_radius"))), format!("showOutsideDays: {}", self.spec_on(p, k, "outside")),
                    format!("fixedWeeks: {}", self.spec_on(p, k, "fixed")), format!("showNavigation: {}", self.spec_on(p, k, "nav")),
                    format!("showWeekNumbers: {}", self.spec_on(p, k, "week_numbers")),
                    format!("bookedDates: [{}]", ws::text(p, k, "booked").split(['\n', ',']).map(str::trim).filter(|d| !d.is_empty()).map(|d| format!("DateTime.parse({})", dart_str(d))).collect::<Vec<_>>().join(", ")),
                    format!("titleStyle: {}", style(&ws::text(p, k, "title_style"))), format!("dayOfWeekStyle: {}", style(&ws::text(p, k, "dow_style"))),
                    format!("dateStyle: {}", style(&ws::text(p, k, "date_style"))), format!("selectedDateStyle: {}.override(color: Colors.white)", style(&ws::text(p, k, "selected_style"))),
                    format!("todayDateStyle: {}", style(&ws::text(p, k, "today_style"))), format!("bookedDateStyle: {}", style(&ws::text(p, k, "booked_style"))),
                    format!("inactiveDateStyle: {}", style(&ws::text(p, k, "inactive_style")))];
                if let Some(c) = self.spec_color(p, k, "color") { args.push(format!("color: {c}")); }
                if let Some(c) = self.spec_color(p, k, "icon_color") { args.push(format!("iconColor: {c}")); }
                if !initial.trim().is_empty() { args.push(format!("initialDate: DateTime.tryParse({})", dart_str(initial.trim()))); }
                if ws::text(p, k, "style") == "Classic" { args.push("classic: true".into()); }
                args.push(format!("onChange: (range) => safeSetState(() {{ _ffValues['{widget_id}'] = range; }})"));
                self.line(ind, &format!("FFCalendar({}),", args.join(", ")));
            }
            Kind::DataTable => {
                self.line(ind, "DataTable(");
                let cols: Vec<String> = p.options.iter().map(|c| format!("DataColumn(label: Text({}))", self.text(c))).collect();
                self.line(ind + 1, &format!("columns: [{}],", cols.join(", ")));
                self.line(ind + 1, &format!("rows: List.generate({}, (i) => DataRow(cells: List.generate({}, (j) => DataCell(Text(j == 0 ? 'Row ${{i + 1}}' : 'Value $j'))))),", p.columns.max(1), p.options.len().max(1)));
                self.line(ind, "),");
            }
            // PaginatedDataTableCodeGen.internalGenerateCode (0x464bc0): FlutterFlowDataTable with
            // its controller, the rows, `columnsBuilder` (DataColumn2 per header, 0x4672c4) and
            // `dataRowBuilder` (the cell widgets, alternating row colours), then the settings.
            Kind::PaginatedDataTable => {
                let t = p.data_table.clone();
                let (headers, cells) = crate::model::data_table_parts(n);
                let rows = t.num_rows.unwrap_or(t.builder_rows).max(1);
                let optional = |c: &ColorRef| if *c == ColorRef::None { "null".to_string() } else { color(c) };
                // Rows generated from a list: `data: <list>` and the item / index names
                // (dynamicVariableName 0x18788c); otherwise the builder's row count.
                let generated = self.dynamic_items(n);
                let (item, index) = match &generated {
                    Some((_, variable)) => (variable.clone(), format!("{variable}Index")),
                    None => ("item".to_string(), "index".to_string()),
                };
                self.line(ind, "FlutterFlowDataTable<dynamic>(");
                self.line(ind + 1, &format!("controller: _ffDataTableControllers['{}'] ??= FlutterFlowDataTableController<dynamic>(),", n.id));
                match &generated {
                    Some((list, _)) => self.line(ind + 1, &format!("data: {list},")),
                    None => self.line(ind + 1, &format!("data: List.generate({rows}, (index) => index),")),
                }
                // 0x464bc0: with the column count from a variable and a header and a cell, the
                // first of each is repeated with List.generate and `columnIndex`.
                let dynamic_columns = crate::model::data_table_columns_dynamic(n) && !headers.is_empty() && !cells.is_empty();
                let column_count = self.number(p, "num_columns", headers.len()).to_string();
                if dynamic_columns {
                    self.line(ind + 1, "columnsBuilder: (onSortChanged) => List.generate(");
                    self.line(ind + 2, &format!("{column_count},"));
                    self.data_column(headers[0], ind + 2, "(columnIndex) => ");
                    self.line(ind + 1, "),");
                } else {
                    self.line(ind + 1, "columnsBuilder: (onSortChanged) => [");
                    for header in &headers {
                        self.data_column(header, ind + 2, "");
                    }
                    self.line(ind + 1, "],");
                }
                self.line(ind + 1, &format!("dataRowBuilder: ({item}, {index}, selected, onSelectChanged) => DataRow("));
                let alternate = if t.alternate_row_color == ColorRef::None { color(&t.row_color) } else { color(&t.alternate_row_color) };
                self.line(ind + 2, &format!("color: MaterialStateProperty.all({index} % 2 == 0 ? {} : {alternate},),", color(&t.row_color)));
                self.line(ind + 2, "selected: selected,");
                if t.rebuild_on_select {
                    self.line(ind + 2, "onSelectChanged: onSelectChanged != null ? (val) { onSelectChanged(val); safeSetState(() {}); } : null,");
                } else {
                    self.line(ind + 2, "onSelectChanged: onSelectChanged,");
                }
                if dynamic_columns {
                    self.line(ind + 2, "cells: List.generate(");
                    self.line(ind + 3, &format!("{column_count},"));
                    self.line(ind + 3, "(columnIndex) => DataCell(");
                    self.node(cells[0], ind + 4);
                    self.line(ind + 3, "),");
                    self.line(ind + 2, "),");
                } else {
                    self.line(ind + 2, "cells: [");
                    for cell in cells.iter().take(headers.len()) {
                        self.node(cell, ind + 3);
                    }
                    self.line(ind + 2, "].map((c) => DataCell(c)).toList(),");
                }
                self.line(ind + 1, "),");
                self.line(ind + 1, &format!("paginated: {},", t.paginated));
                self.line(ind + 1, &format!("selectable: {},", t.selectable));
                self.line(ind + 1, &format!("hidePaginator: {},", t.hide_paginator));
                self.line(ind + 1, &format!("showFirstLastButtons: {},", t.show_first_last));
                let size = |key: &str, axis: &str, v: f32| if p.spec.get(&format!("{key}_unit")).is_some_and(|u| u == "%") { format!("MediaQuery.sizeOf(context).{axis} * {:.4}", v / 100.0) } else if v.is_infinite() { "double.infinity".into() } else { format!("{v:.1}") };
                if let Some(w) = t.table_width { self.line(ind + 1, &format!("width: {},", size("table_width", "width", w))); }
                if let Some(h) = t.table_height { self.line(ind + 1, &format!("height: {},", size("table_height", "height", h))); }
                if let Some(w) = t.min_width { self.line(ind + 1, &format!("minWidth: {},", size("min_width", "width", w))); }
                self.line(ind + 1, &format!("headingRowHeight: {:.1},", t.heading_row_height));
                self.line(ind + 1, &format!("dataRowHeight: {:.1},", t.data_row_height));
                self.line(ind + 1, &format!("columnSpacing: {:.1},", t.column_spacing));
                self.line(ind + 1, &format!("headingRowColor: {},", optional(&t.heading_row_color)));
                // round20/code/DataTable.dart: the sort icon, vertical divider and checkbox colours are
                // left out of a new table (no sortable column, no vertical divider, not selectable).
                if headers.iter().any(|h| h.props.sortable) { self.line(ind + 1, &format!("sortIconColor: {},", optional(&t.sort_icon_color))); }
                self.line(ind + 1, &format!("borderRadius: BorderRadius.circular({:.1}),", t.border_radius));
                self.line(ind + 1, &format!("addHorizontalDivider: {},", t.add_horizontal_dividers));
                self.line(ind + 1, &format!("addTopAndBottomDivider: {},", t.add_bottom_divider));
                self.line(ind + 1, &format!("hideDefaultHorizontalDivider: {},", t.hide_default_dividers));
                self.line(ind + 1, &format!("horizontalDividerColor: {},", optional(&t.horizontal_divider_color)));
                self.line(ind + 1, &format!("horizontalDividerThickness: {:.1},", t.horizontal_divider_thickness));
                self.line(ind + 1, &format!("addVerticalDivider: {},", t.add_vertical_dividers));
                if t.add_vertical_dividers {
                    self.line(ind + 1, &format!("verticalDividerColor: {},", optional(&t.vertical_divider_color)));
                    self.line(ind + 1, &format!("verticalDividerThickness: {:.1},", t.vertical_divider_thickness));
                }
                if t.selectable {
                    self.line(ind + 1, &format!("checkboxUnselectedFillColor: {},", optional(&t.checkbox_unselected_fill)));
                    self.line(ind + 1, &format!("checkboxSelectedFillColor: {},", optional(&t.checkbox_selected_fill)));
                    self.line(ind + 1, &format!("checkboxCheckColor: {},", optional(&t.checkbox_check)));
                    self.line(ind + 1, &format!("checkboxUnselectedBorderColor: {},", optional(&t.checkbox_unselected_border)));
                    self.line(ind + 1, &format!("checkboxSelectedBorderColor: {},", optional(&t.checkbox_selected_border)));
                }
                self.line(ind, "),");
            }
            Kind::Barcode => {
                use crate::widget_specs as ws;
                let k = n.kind;
                let kind = if ws::text(p, k, "dims") == "1D Barcode" { ws::text(p, k, "type1") } else { ws::text(p, k, "type") };
                let barcode = match kind.as_str() { "Data Matrix" => "dataMatrix", "PDF417" => "pdf417", "Aztec" => "aztec", "Code 128" => "code128", "Code 39" => "code39",
                    "Code 93" => "code93", "EAN-13" => "ean13", "EAN-8" => "ean8", "UPC-A" => "upcA", "ITF" => "itf", _ => "qrCode" };
                let value = if !p.spec.contains_key("value") && !p.text.is_empty() { self.bound_text(p, "text", &p.text) } else { self.spec_text(p, k, "value") };
                self.line(ind, &format!("BarcodeWidget(barcode: Barcode.{barcode}(), data: {value}, width: {}, height: {}, color: {}, backgroundColor: {}, drawText: {}),",
                    ws::dim(p, k, "w"), ws::dim(p, k, "h"), self.spec_color(p, k, "fg").unwrap_or_else(|| "Colors.black".into()),
                    self.spec_color(p, k, "bg").unwrap_or_else(|| "Colors.transparent".into()), self.spec_on(p, k, "show_text")));
            }
            Kind::LottieAnimation => {
                use crate::widget_specs as ws;
                let k = n.kind;
                let path = if !p.spec.contains_key("path") && !p.label.is_empty() { p.label.clone() } else { ws::text(p, k, "path") };
                let ctor = if ws::text(p, k, "source") == "Asset" { "asset" } else { "network" };
                let frame = ws::opt(p, k, "frame_rate").map(|f| format!(", frameRate: FrameRate({f:.1})")).unwrap_or_default();
                // round19/code/LottieAnimation.dart: repeat left to the package (true) while looping.
                let repeat = if ws::text(p, k, "type") == "Loop" { String::new() } else { ", repeat: false".into() };
                self.line(ind, &format!("Lottie.{ctor}({}, width: {}, height: {}, fit: BoxFit.{}, animate: {}{repeat}{frame}),",
                    dart_str(&path), ws::dim(p, k, "w"), ws::dim(p, k, "h"), fit_dart(&ws::text(p, k, "fit")), self.spec_on(p, k, "auto")));
            }
            Kind::RiveAnimation => {
                use crate::widget_specs as ws;
                let k = n.kind;
                let path = if !p.spec.contains_key("path") && !p.label.is_empty() { p.label.clone() } else { ws::text(p, k, "path") };
                let ctor = if ws::text(p, k, "source") == "Asset" { "asset" } else { "network" };
                let animations: Vec<String> = ws::text(p, k, "animations").split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).map(dart_str).collect();
                let artboard = ws::text(p, k, "artboard");
                // round19/code/RiveAnimation.dart: Container(width, height, RiveAnimation(path, artboard, fit)).
                let mut args = dart_str(&path);
                if !artboard.trim().is_empty() { args.push_str(&format!(", artboard: {}", dart_str(artboard.trim()))); }
                args.push_str(&format!(", fit: BoxFit.{}", fit_dart(&ws::text(p, k, "fit"))));
                if !animations.is_empty() { args.push_str(&format!(", animations: [{}]", animations.join(", "))); }
                self.line(ind, &format!("Container(width: {}, height: {}, child: RiveAnimation.{ctor}({args})),", ws::dim(p, k, "w"), ws::dim(p, k, "h")));
            }
            Kind::MediaDisplay => {
                // right/mediadisplay: a video player for video paths, else an image.
                use crate::widget_specs as ws;
                let k = n.kind;
                let path = ws::text(p, k, "path");
                let lower = path.to_lowercase();
                let file = lower.split('?').next().unwrap_or("").to_string();
                if [".mp4", ".mov", ".webm", ".m3u8"].iter().any(|e| file.ends_with(e)) {
                    self.video(n, ind);
                } else {
                    let source = if path.trim().is_empty() { format!("'https://picsum.photos/seed/{}/600'", p.image_seed) } else { dart_str(path.trim()) };
                    self.line(ind, &format!("ClipRRect(borderRadius: BorderRadius.circular({:.1}), child: Image.network({source}, width: {:.1}, height: {:.1}, fit: BoxFit.{})),",
                        self.number(p, "radius", ws::num(p, k, "radius")), self.number(p, "width", p.width), self.number(p, "height", p.height), fit_dart(&ws::text(p, k, "fit"))));
                }
            }
            // ListTileCodeGen.internalGenerateCode (0x45ab84) with Slidable on, and
            // SlidableActionWidgetCodeGen (0x474864) for each action.
            Kind::SlidableListTile => {
                let actions: Vec<&Node> = n.children.iter().filter(|c| c.kind == Kind::SlidableActionWidget).collect();
                self.line(ind, "Slidable(");
                self.line(ind + 1, "endActionPane: ActionPane(");
                self.line(ind + 2, "motion: const ScrollMotion(),");
                self.line(ind + 2, &format!("extentRatio: {},", actions.len() as f64 * 0.25));
                self.line(ind + 2, "children: [");
                for action in &actions {
                    let ap = &action.props;
                    self.line(ind + 3, "SlidableAction(");
                    self.line(ind + 4, &format!("label: {},", self.bound_text(ap, "text", &ap.text)));
                    self.line(ind + 4, &format!("backgroundColor: {},", self.bound_color(ap, "color", &ap.color)));
                    if !ap.icon.is_empty() {
                        self.line(ind + 4, &format!("icon: {},", icon(&ap.icon)));
                    }
                    let acts: Vec<Action> = action.flows.iter().filter(|f| f.trigger == Trigger::OnTap).flat_map(|f| f.actions.clone()).collect();
                    if acts.is_empty() {
                        self.line(ind + 4, &format!("onPressed: (_) {{ print('{} pressed ...'); }},", esc(&action.display_name())));
                    } else {
                        self.line(ind + 4, "onPressed: (_) async {");
                        self.actions(ind + 5, &acts);
                        self.line(ind + 4, "},");
                    }
                    self.line(ind + 3, "),");
                }
                self.line(ind + 2, "],");
                self.line(ind + 1, "),");
                self.line(ind + 1, "child: Material(");
                self.line(ind + 2, "color: Colors.transparent,");
                self.line(ind + 2, "child: ListTile(");
                self.line(ind + 3, &format!("title: Text({}, style: {}),", self.bound_text(p, "text", &p.text), style(&p.style)));
                if !p.label.is_empty() || p.bindings.contains_key("label") {
                    self.line(ind + 3, &format!("subtitle: Text({}, style: {}),", self.bound_text(p, "label", &p.label), style(&p.subtitle_style)));
                }
                if !p.icon.is_empty() {
                    self.line(ind + 3, &format!("trailing: Icon({}),", icon(&p.icon)));
                }
                self.line(ind + 3, &format!("tileColor: {},", self.bound_color(p, "fill", &p.fill)));
                self.line(ind + 3, &format!("shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular({:.1})),", self.number(p, "radius", p.radius)));
                self.line(ind + 2, "),");
                self.line(ind + 1, "),");
                self.line(ind, "),");
            }
            Kind::SlidableActionWidget => {}
            // ChildSlotCodeGen.internalGenerateCode (0x430ae4): a nullable parameter without a
            // default child is `widget.<name> ?? const SizedBox.shrink()`.
            Kind::ChildSlot => self.line(ind, &format!("widget.{} ?? const SizedBox.shrink(),", camel(&p.label))),
            Kind::CheckboxGroup => {
                use crate::widget_specs as ws;
                let k = n.kind;
                let options: Vec<String> = p.options.iter().map(|s| self.text(s)).collect();
                let initial: Vec<String> = ws::text(p, k, "initial").split('\n').filter(|s| !s.is_empty()).map(dart_str).collect();
                let mut args = vec![format!("options: {}", self.options_code(p, &options)), format!("initiallySelected: [{}]", initial.join(", ")),
                    format!("disabled: {}", self.spec_on(p, k, "disabled")), format!("itemPadding: {}", edge(&ws::pad(p, k, "item_pad"))),
                    format!("labelPadding: {}", edge(&ws::pad(p, k, "label_pad"))), format!("borderRadius: {:.1}", self.number(p, "radius", ws::num(p, k, "radius"))),
                    format!("textStyle: {}", self.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style })),
                    format!("uncheckedTextStyle: {}", self.spec_style(p, k, "unchecked"))];
                for (key, arg) in [("checked", "activeColor"), ("border", "checkboxBorderColor"), ("check", "checkColor")] {
                    if let Some(c) = self.spec_color(p, k, key) { args.push(format!("{arg}: {c}")); }
                }
                args.push(format!("onChanged: (vals) => safeSetState(() {{ _ffValues['{widget_id}'] = vals; }})"));
                self.line(ind, &format!("FFCheckboxGroup({}),", args.join(", ")));
            }
            // SignatureCodeGen.internalGenerateCode 0x4744ec: ClipRect(child: Signature(controller:
            // <controller> ??= SignatureController(penStrokeWidth, penColor, exportBackgroundColor),
            // backgroundColor, dimensions)); the controller is a state field (0x49ef68).
            Kind::Signature => self.line(ind, &format!("ClipRect(child: Signature(controller: _ffSignatures['{}'] ??= SignatureController(penStrokeWidth: {:.1}, penColor: {}, exportBackgroundColor: {},), backgroundColor: {}, height: {:.1},),),", n.id, crate::model::signature_pen_width(p), self.bound_color(p, "color", &p.color), color(&p.export_background), self.bound_color(p, "fill", &p.fill), self.number(p, "height", p.height))),
            Kind::CreditCardForm => {
                use crate::widget_specs as ws;
                let k = n.kind;
                let mut args = vec![format!("obscureNumber: {}", self.spec_on(p, k, "obscure_number")), format!("obscureCvv: {}", self.spec_on(p, k, "obscure_cvv")),
                    format!("spacing: {:.1}", self.number(p, "spacing", ws::num(p, k, "spacing"))), format!("textStyle: {}", self.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style })),
                    format!("borderType: {}", self.spec_text(p, k, "border_type")), format!("filled: {}", self.spec_on(p, k, "filled"))];
                if let Some(c) = self.spec_color(p, k, "border") { args.push(format!("borderColor: {c}")); }
                if let Some(c) = self.spec_color(p, k, "fill") { args.push(format!("fillColor: {c}")); }
                args.push(format!("borderWidth: {:.1}", self.number(p, "border_w", ws::num(p, k, "border_w"))));
                args.push(format!("borderRadius: {:.1}", self.number(p, "radius", ws::num(p, k, "radius"))));
                args.push(format!("contentPadding: {}", edge(&ws::pad(p, k, "content_pad"))));
                args.push(format!("dense: {}", self.spec_on(p, k, "dense")));
                self.line(ind, &format!("FFCreditCardForm({}),", args.join(", ")));
            }
            Kind::LanguageSelector => {
                // right/languageselector: size, colours, radius, border, text style; with Hide
                // Flags off, each language shows its country's flag emoji (Flag Size, Flag & Text Gap).
                use crate::widget_specs as ws;
                let k = n.kind;
                let w = self.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
                let h = self.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
                let bg = self.spec_color(p, k, "background").unwrap_or_else(|| "null".into());
                let border = self.spec_color(p, k, "border").unwrap_or_else(|| "Colors.transparent".into());
                let items = self.spec_color(p, k, "items").map(|c| format!(" dropdownColor: {c},")).unwrap_or_default();
                let icon_color = self.spec_color(p, k, "icon").map(|c| format!(" iconEnabledColor: {c},")).unwrap_or_default();
                let text_style = self.text_style_code(p, if p.style.is_empty() { "Body Medium" } else { &p.style });
                let item = if ws::on(p, k, "hide_flags") {
                    "(locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString()))".to_string()
                } else {
                    // emoji_flag_converter's conversion: each letter of the country code to its
                    // regional indicator symbol.
                    format!("(locale) {{ final region = (locale.countryCode ?? '').toUpperCase(); final flag = region.length == 2 ? String.fromCharCodes(region.codeUnits.map((c) => c + 127397)) : ''; return DropdownMenuItem(value: locale.toString(), child: Row(mainAxisSize: MainAxisSize.min, children: [if (flag.isNotEmpty) ...[Text(flag, style: const TextStyle(fontSize: {:.1})), const SizedBox(width: {:.1})], Text(locale.toString())])); }}",
                        self.number(p, "flag", ws::num(p, k, "flag")), ws::opt(p, k, "gap").unwrap_or(8.0))
                };
                self.line(ind, &format!("Container(width: {w}, height: {h}, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: {bg}, borderRadius: BorderRadius.circular({:.1}), border: Border.all(color: {border})), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true,{items}{icon_color} style: {text_style}, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) {{ if (v != null) setAppLanguage(context, v); }}, items: FFLocalizations.supportedLocales.map({item}).toList()))),", self.number(p, "radius", ws::num(p, k, "radius"))));
            }
            Kind::PlacePicker => {
                // right/placepicker: Button Default Style and Button Text.
                use crate::widget_specs as ws;
                let k = n.kind;
                let fill = self.spec_color(p, k, "fill").unwrap_or_else(|| "Colors.transparent".into());
                let border = self.spec_color(p, k, "border").unwrap_or_else(|| "Colors.transparent".into());
                let text_style = self.text_style_code(p, if p.style.is_empty() { "Title Small" } else { &p.style });
                // Max Lines beside Text Align (right/strips/placepicker), or its variable.
                let max_lines = crate::bindings::dart_value(self.project, p, "max_lines").or_else(|| ws::opt(p, k, "max_lines").filter(|v| *v >= 1.0).map(|v| format!("{}", v as i64)))
                    .map(|v| format!(", maxLines: {v}")).unwrap_or_default();
                // The icon can be cleared (Place ×) or come from a variable.
                let glyph = crate::bindings::dart_value(self.project, p, "icon").or_else(|| Some(ws::text(p, k, "icon")).filter(|g| !g.is_empty()).map(|g| icon(&g)));
                let icon_arg = match glyph {
                    Some(g) => format!("Icon({g}, color: {}, size: {:.1})", self.spec_color(p, k, "icon_color").unwrap_or_else(|| color(&ColorRef::theme("Info"))), self.number(p, "icon_size", ws::num(p, k, "icon_size"))),
                    None => "null".into(),
                };
                self.line(ind, &format!("FFButtonWidget(onPressed: () async {{}}, text: {}, icon: {icon_arg}, options: FFButtonOptions(width: {}, height: {}, color: {fill}, textStyle: {text_style}, elevation: {:.1}, borderSide: BorderSide(color: {border}, width: {:.1}), borderRadius: BorderRadius.circular({:.1}), iconPadding: {}{max_lines})),",
                    self.bound_text(p, "text", &p.text),
                    ws::dim(p, k, "w"), ws::dim(p, k, "h"), self.number(p, "elevation", ws::num(p, k, "elevation")), self.number(p, "border_w", ws::num(p, k, "border_w")), self.number(p, "radius", ws::num(p, k, "radius")), edge(&ws::pad(p, k, "btn_pad"))));
            }
            Kind::VideoPlayer => self.video(n, ind),
            Kind::AudioPlayer => {
                // right/audioplayer: FFAudioPlayer (assets_audio_player, FlutterFlow's fork).
                use crate::widget_specs as ws;
                let k = n.kind;
                let mut args = vec![format!("url: {}", self.spec_text(p, k, "path")), format!("isAsset: {}", ws::text(p, k, "source") == "Asset"),
                    format!("title: {}", self.spec_text(p, k, "title")), format!("titleStyle: {}", self.text_style_code(p, if p.style.is_empty() { "Title Large" } else { &p.style })),
                    format!("elevation: {:.1}", self.number(p, "elevation", ws::num(p, k, "elevation"))),
                    format!("durationTextStyle: {}", self.spec_style(p, k, "duration"))];
                for (key, arg) in [("fill", "fillColor"), ("button", "playbackButtonColor"), ("active", "activeTrackColor"), ("inactive", "inactiveTrackColor")] {
                    if let Some(c) = self.spec_color(p, k, key) { args.push(format!("{arg}: {c}")); }
                }
                self.line(ind, &format!("FFAudioPlayer({}),", args.join(", ")));
            }
            Kind::YoutubePlayer => {
                // right/youtubeplayer: FFYoutubePlayer (youtube_player_iframe).
                use crate::widget_specs as ws;
                let k = n.kind;
                let w = self.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
                let h = self.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
                self.line(ind, &format!("FFYoutubePlayer(url: {}, width: {w}, height: {h}, mute: {}, showControls: {}, showFullScreen: {}, strictRelatedVideos: {}),",
                    self.spec_text(p, k, "url"), self.spec_on(p, k, "mute"), self.spec_on(p, k, "controls"), self.spec_on(p, k, "fullscreen"), self.spec_on(p, k, "strict")));
            }
            Kind::WebView => {
                // right/webview: FFWebView (webview_flutter).
                use crate::widget_specs as ws;
                let k = n.kind;
                let w = self.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
                let h = self.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "500.0".into());
                let html = if ws::on(p, k, "html_on") { self.spec_text(p, k, "html") } else { "null".into() };
                self.line(ind, &format!("FFWebView(url: {}, html: {html}, width: {w}, height: {h}, verticalScroll: {}, horizontalScroll: {}),",
                    self.spec_text(p, k, "url"), self.spec_on(p, k, "vertical"), self.spec_on(p, k, "horizontal")));
            }
            Kind::PdfViewer => {
                // right/pdfviewer: FFPdfViewer (pdfx, internet_file).
                use crate::widget_specs as ws;
                let k = n.kind;
                let w = self.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
                let h = self.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
                // FlutterFlow's regional proxies (App strings); the region picker isn't found.
                let proxy = if ws::on(p, k, "custom_proxy") && !ws::text(p, k, "proxy_url").trim().is_empty() { dart_str(ws::text(p, k, "proxy_url").trim()) } else { dart_str(FF_CORS_PROXIES[proxy_region(&local_time_zone())].1) };
                self.line(ind, &format!("FFPdfViewer(path: {}, isAsset: {}, width: {w}, height: {h}, horizontal: {}, proxyUrl: {proxy}),",
                    self.spec_text(p, k, "path"), ws::text(p, k, "source") == "Asset", self.spec_on(p, k, "horizontal")));
            }
            Kind::GoogleMap => {
                // right/googlemap: FFGoogleMap (google_maps_flutter) with the panel's settings.
                use crate::widget_specs as ws;
                let k = n.kind;
                let num = |key: &str, d: f64| ws::text(p, k, key).trim().parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(d);
                let map_type = match ws::text(p, k, "map_type").as_str() { "Satellite" => "satellite", "Terrain" => "terrain", "Hybrid" => "hybrid", _ => "normal" };
                let style = match ws::text(p, k, "map_style").as_str() { "Standard" | "" => "null".to_string(), s => dart_str(s) };
                let w = self.dimension(p, "width", p.width_mode, p.width).unwrap_or_else(|| "null".into());
                let h = self.dimension(p, "height", p.height_mode, p.height).unwrap_or_else(|| "null".into());
                // Markers: the LatLng ones, coloured with the marker colour's hue.
                let markers = map_markers_code(self.project, p, k);
                let hue = match ws::text(p, k, "marker_color").as_str() {
                    "Red" => "hueRed", "Orange" => "hueOrange", "Yellow" => "hueYellow", "Green" => "hueGreen", "Cyan" => "hueCyan",
                    "Azure" => "hueAzure", "Blue" => "hueBlue", "Magenta" => "hueMagenta", "Rose" => "hueRose", _ => "hueViolet",
                };
                self.line(ind, &format!("FFGoogleMap(lat: {:?}, lng: {:?}, zoom: {:?}, mapType: MapType.{map_type}, style: {style}, width: {w}, height: {h}, interactive: {}, zooming: {}, zoomButtons: {}, gesturePreference: {}, myLocation: {}, compass: {}, toolbar: {}, traffic: {}, markers: {markers}, markerHue: BitmapDescriptor.{hue}, centerOnMarkerTap: {}),",
                    num("lat", 13.106061), num("lng", -59.613158), ws::num(p, k, "zoom") as f64,
                    ws::on(p, k, "interact"), self.spec_on(p, k, "zooming"), self.spec_on(p, k, "zoom_buttons"), self.spec_on(p, k, "gestures"), self.spec_on(p, k, "user_location"),
                    ws::on(p, k, "compass"), self.spec_on(p, k, "toolbar"), self.spec_on(p, k, "traffic"), self.spec_on(p, k, "center_tap")));
            }
            Kind::StaticMap => {
                // right/staticmap: the Mapbox Static Images URL for the settings.
                use crate::widget_specs as ws;
                let k = n.kind;
                let style_id = match ws::text(p, k, "style").as_str() { "Dark" => "dark-v11", "Streets" => "streets-v12", "Outdoors" => "outdoors-v12", "Satellite" => "satellite-v9", _ => "light-v11" };
                let (lat, lng) = (ws::text(p, k, "lat").trim().to_string(), ws::text(p, k, "lng").trim().to_string());
                let marker_url = ws::text(p, k, "marker_url");
                let marker = if !marker_url.trim().is_empty() {
                    format!("url-{}({lng},{lat})/", percent_encode(marker_url.trim()))
                } else {
                    match ws::color(p, k, "marker_color") {
                        ColorRef::None => String::new(),
                        c => {
                            let v = match &c { ColorRef::Custom(v) => *v, ColorRef::Theme(name) => self.project.theme.color(name, false), ColorRef::None => [0, 0, 0, 255] };
                            format!("pin-s+{:02x}{:02x}{:02x}({lng},{lat})/", v[0], v[1], v[2])
                        }
                    }
                };
                let (w, h) = (p.width.clamp(1.0, 1280.0) as i64, p.height.clamp(1.0, 1280.0) as i64);
                let url = format!("https://api.mapbox.com/styles/v1/mapbox/{style_id}/static/{marker}{lng},{lat},{},{},{}/{w}x{h}@2x?access_token={}",
                    self.number(p, "zoom", ws::num(p, k, "zoom")), self.number(p, "rotation", ws::num(p, k, "rotation")), self.number(p, "tilt", ws::num(p, k, "tilt")), ws::text(p, k, "key").trim());
                self.line(ind, &format!("ClipRRect(borderRadius: BorderRadius.circular({:.1}), child: Image.network({}, width: {:.1}, height: {:.1}, fit: BoxFit.{})),",
                    self.number(p, "radius", ws::num(p, k, "radius")), dart_str(&url), p.width, p.height, fit_dart(&ws::text(p, k, "fit"))));
            }
            Kind::MuxBroadcast => self.embed(ind, "Live broadcast", "", p.height),
            Kind::AdBanner => self.embed(ind, "Ad banner", "", 50.0),
            Kind::ChatPage => self.embed(ind, "Chat", "", p.height),
            Kind::GenUIChat => self.embed(ind, "AI chat", "", p.height),
            Kind::ChatPreview => {
                self.line(ind, &format!("ListTile(leading: CircleAvatar(child: Text({})), title: Text({}, style: {}), subtitle: Text({}), trailing: const Text('12:30'), tileColor: {}),",
                    self.text(&p.text.chars().next().map(|c| c.to_string()).unwrap_or_default()), self.bound_text(p, "text", &p.text), style("Title Medium"), self.bound_text(p, "label", &p.label), self.bound_color(p, "fill", &p.fill)));
            }
            _ => self.line(ind, "const SizedBox(),"),
        }
    }
}

fn literal(ty: VarType, v: &str) -> String {
    match ty {
        VarType::String | VarType::ImagePath | VarType::Enum => format!("'{}'", esc(v)),
        VarType::Integer => v.trim().parse::<i64>().unwrap_or(0).to_string(),
        VarType::Double => format!("{:.1}", v.trim().parse::<f64>().unwrap_or(0.0)),
        VarType::Boolean => (v.trim() == "true").to_string(),
        VarType::Color => "Color(0xFF000000)".into(),
        VarType::DateTime => "DateTime.now()".into(),
        VarType::DataType | VarType::CustomClass | VarType::Action => "null".into(),
        VarType::LatLng => {
            let parts: Vec<f64> = v.split(',').filter_map(|s| s.trim().parse::<f64>().ok()).filter(|f| f.is_finite()).collect();
            match parts.as_slice() { [lat, lng] => format!("LatLng({lat:?}, {lng:?})"), _ => "LatLng(0.0, 0.0)".into() }
        }
        // An empty child slot (_generateChildSlotParamsCode 0x188e10).
        VarType::ChildWidget => "const SizedBox.shrink()".into(),
        VarType::VideoPath | VarType::AudioPath => format!("'{}'", esc(v)),
        VarType::TimestampRange | VarType::DocumentReference | VarType::Document | VarType::Json | VarType::GooglePlace
            | VarType::SqliteRow | VarType::UploadedFile | VarType::CustomEnum | VarType::BuiltInEnum => "null".into(),
    }
}

/// The Google Map's markers as a List<LatLng> expression: typed coordinates, an app state LatLng
/// variable, or an app state data type variable's first LatLng field.
fn map_markers_code(project: &Project, p: &Props, k: Kind) -> String {
    use crate::widget_specs as ws;
    let literal = || format!("[{}]", ws::map_markers(p, k).iter().map(|(lat, lng)| format!("LatLng({lat:?}, {lng:?})")).collect::<Vec<_>>().join(", "));
    let multiple = ws::text(p, k, "markers") == "Multiple";
    let source = match (ws::text(p, k, "marker_type").as_str(), multiple) {
        ("LatLng", false) => ws::text(p, k, "marker_latlng"),
        ("LatLng", true) => ws::text(p, k, "marker_latlngs"),
        ("Data Type", false) => ws::text(p, k, "marker_data"),
        ("Data Type", true) => ws::text(p, k, "marker_datas"),
        _ => return "<LatLng>[]".into(),
    };
    if ws::text(p, k, "markers") == "None" { return "<LatLng>[]".into(); }
    let Some(var) = project.app_state.iter().find(|v| v.name == source.trim()) else { return literal() };
    let name = camel(&var.name);
    match var.ty {
        VarType::LatLng if var.is_list => format!("FFAppState().{name}"),
        VarType::LatLng => format!("[FFAppState().{name}]"),
        VarType::DataType => {
            let Some(field) = project.data_types.iter().find(|d| d.name == var.data_type).and_then(|d| d.fields.iter().find(|f| f.ty == VarType::LatLng && !f.is_list)) else { return "<LatLng>[]".into() };
            let read = format!("ffLatLngOf(e is Map ? e[{}] : e.{})", crate::localization::dart_string(&field.name), camel(&field.name));
            if var.is_list { format!("(FFAppState().{name} as List).map((e) => {read}).whereType<LatLng>().toList()") }
            else { format!("[FFAppState().{name}].map((e) => {read}).whereType<LatLng>().toList()") }
        }
        _ => literal(),
    }
}

fn hex(c: [u8; 4]) -> String {
    format!("Color(0x{:02X}{:02X}{:02X}{:02X})", c[3], c[0], c[1], c[2])
}

pub fn page_file(project: &Project, page: &Page) -> CodeFile {
    let mut g = Gen { project, out: String::new(), uses_state: false };
    let class = pascal(&page.name);
    let body_start = g.out.len();
    g.node(&page.root, 4);
    let body = g.out.split_off(body_start);
    let mut t = String::new();
    t.push_str("import '/flutter_flow/flutter_flow_theme.dart';\n");
    t.push_str("import '/flutter_flow/flutter_flow_util.dart';\n");
    t.push_str("import '/flutter_flow/flutter_flow_widgets.dart';\n");
    t.push_str("import '/app_state.dart';\n");
    t.push_str("import '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\nimport '/custom_code/widgets/index.dart' as custom_widgets;\nimport '/actions/action_blocks.dart' as action_blocks;\n");
    // requiredImports 0x112d8ec: the files declaring the custom classes the actions use.
    let mut used: Vec<Action> = page.on_load.clone();
    page.root.walk(&mut |n| for f in &n.flows { used.extend(f.actions.iter().cloned()); });
    for import in crate::custom_classes::imports(project, &[&used]) {
        t.push_str(&format!("{import}\n"));
    }
    for c in &project.components {
        t.push_str(&format!("import '/components/{}_widget.dart';\n", snake(&c.name)));
    }
    for other in project.pages.iter().filter(|o| o.id != page.id) {
        t.push_str(&format!("import '/pages/{s}/{s}_widget.dart';\n", s = snake(&other.name)));
    }
    if uses_kind(&page.root, Kind::RichText) {
        t.push_str("import 'package:flutter/gestures.dart';\n");
    }
    if uses_button_tab_bar(&page.root) {
        t.push_str("import '/flutter_flow/flutter_flow_button_tabbar.dart';\n");
    }
    if uses_focus_border(&page.root) {
        t.push_str("import '/flutter_flow/flutter_flow_focusable_action_detector.dart';\nimport '/flutter_flow/flutter_flow_styled_border.dart';\n");
    }
    // TextCodeGen.requiredImportsInternal (0x40a73c).
    if uses_text(&page.root, |p| p.auto_size && p.text_gradient.is_none()) {
        t.push_str("import 'package:auto_size_text/auto_size_text.dart';\n");
    }
    if uses_text(&page.root, |p| p.text_gradient.is_some()) {
        t.push_str("import 'package:simple_gradient_text/simple_gradient_text.dart';\n");
    }
    // ShaderWrapperCodeGen.requiredImportsInternal (0x40a0dc).
    if uses_kind(&page.root, Kind::ShaderWrapper) || uses_kind(&page.root, Kind::ShaderFill) {
        t.push_str("import 'package:material_palette/material_palette.dart';\n");
    }
    // PaginatedDataTableCodeGen.requiredImportsInternal (0x409aa8).
    if uses_kind(&page.root, Kind::PaginatedDataTable) {
        t.push_str("import '/flutter_flow/flutter_flow_data_table.dart';\n");
    }
    if uses_page_indicator(&page.root) {
        t.push_str("import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;\n");
    }
    t.push_str("import 'package:flutter/material.dart';\n");
    // ScrollDirection (On Scroll Direction Changed) comes from the rendering library.
    if imports_scroll_direction(&page.root) {
        t.push_str("import 'package:flutter/rendering.dart';\nimport '/flutter_flow/ff_builtin_enums.dart';\n");
    }
    fn masked(n: &Node) -> bool { n.inspector.widget_fields.get("mask").is_some_and(|i| !i.value.is_empty() && i.value != "custom") || n.children.iter().any(masked) }
    if masked(&page.root) { t.push_str("import 'package:mask_text_input_formatter/mask_text_input_formatter.dart';\n"); }
    t.push_str("import 'package:flutter/scheduler.dart';\nimport 'package:flutter/semantics.dart';\nimport 'package:flutter/services.dart';\nimport 'package:provider/provider.dart';\n\n");
    if !page.description.is_empty() {
        t.push_str(&format!("/// {}\n", page.description));
    }
    let parameter_args = page.params.iter().map(|v| format!(", this.{}", camel(&v.name))).collect::<String>();
    let parameter_fields = page.params.iter().map(|v| {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() };
        format!("  final {ty}? {};\n", camel(&v.name))
    }).collect::<String>();
    t.push_str(&format!("class {class}Widget extends StatefulWidget {{\n  const {class}Widget({{super.key{parameter_args}}});\n{parameter_fields}\n\n  static String routeName = '{class}';\n  static String routePath = '{}';\n\n  @override\n  State<{class}Widget> createState() => _{class}WidgetState();\n}}\n\n", page.route));
    t.push_str(&format!("class _{class}WidgetState extends State<{class}Widget> {{\n  final scaffoldKey = GlobalKey<ScaffoldState>();\n\n"));
    t.push_str(&crate::variable_sources::widget_fields(&page.root, project));
    for v in &page.state {
        let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
        let init = if v.is_list { list_literal(v.ty, &v.default) } else { literal(v.ty, &v.default) };
        t.push_str(&format!("  {ty} {} = {init};\n", camel(&v.name)));
    }
    if !page.state.is_empty() {
        t.push('\n');
    }
    {
        let mut lg = Gen { project, out: String::new(), uses_state: false };
        lg.actions(3, &page.on_load);
        t.push_str("  @override\n  void initState() {\n    super.initState();\n    ffVariableServices.addListener(_ffVariableChanged);\n    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }\n    SchedulerBinding.instance.addPostFrameCallback((_) async {\n");
        t.push_str(&lg.out);
        t.push_str("    });\n  }\n\n");
    }
    t.push_str("  @override\n  Widget build(BuildContext context) {\n    context.watch<FFAppState>();\n\n    return ");
    let opacity = crate::opacity::dart_open(&page.opacity, project);
    if let Some(open) = &opacity { t.push_str(open); t.push('\n'); }
    t.push_str("GestureDetector(\n");
    if page.hide_keyboard_on_tap {
        t.push_str("      onTap: () {\n        FocusScope.of(context).unfocus();\n        FocusManager.instance.primaryFocus?.unfocus();\n      },\n");
    }
    if page.exclude_background_dismiss_from_accessibility {
        t.push_str("      excludeFromSemantics: true,\n");
    }
    if page.disable_android_back_button {
        t.push_str("      child: PopScope(\n        canPop: false,\n        child: Scaffold(\n");
    } else {
        t.push_str("      child: Scaffold(\n");
    }
    t.push_str("        key: scaffoldKey,\n");
    if page.disable_resize_to_avoid_bottom_inset {
        t.push_str("        resizeToAvoidBottomInset: false,\n");
    }
    let background = page.bindings.get("background").map(|b| b.dart(project)).unwrap_or_else(|| color(&page.background));
    t.push_str(&format!("        backgroundColor: {background},\n"));
    if let Some(ab) = &page.app_bar {
        let back = crate::settings::get(project, "appbar.back", "Arrow");
        let leading = if ab.back_button && back != "Hidden" {
            format!("IconButton(icon: Icon(Icons.{}), onPressed: () => context.safePop())", if back == "Chevron" {"chevron_left"} else {"arrow_back"})
        } else { "null".into() };
        let button_color = (ab.button_color != ColorRef::None).then(|| color(&ab.button_color));
        let icon_color = project.settings.get("appbar.icon_color").map(|_| color(&ColorRef::Custom(crate::settings_visual::color(project,"appbar.icon_color","#FFFFFF").to_srgba_unmultiplied()))).unwrap_or_else(|| color(&ab.text_color));
        let icon_color = button_color.unwrap_or(icon_color);
        // round20/code/AppBar.dart: no leading, iconTheme or toolbarHeight on a new bar.
        let has_back = ab.back_button && back != "Hidden";
        let leading_lines = if has_back {
            format!("          leading: {leading},\n          iconTheme: IconThemeData(color: {icon_color}),\n")
        } else { String::new() };
        let height = ab.toolbar_height.or_else(|| project.settings.contains_key("appbar.height").then(|| crate::settings_visual::number(project, "appbar.height", 56.0, 40.0, 120.0)));
        let height_line = height.map(|h| format!("          toolbarHeight: {h:.1},\n")).unwrap_or_default();
        t.push_str(&format!(
            "        appBar: AppBar(\n          backgroundColor: {},\n          automaticallyImplyLeading: {},\n{leading_lines}          title: Text({}, style: {}),\n          actions: [],\n          centerTitle: {},\n          elevation: {:.1},\n{height_line}        ),\n",
            color(&ab.fill),
            has_back,
            crate::localization::expression(project, &ab.title),
            // The title's own theme style (imported bars), else Headline Medium at the App Bar size.
            if ab.title_style.is_empty() {
                format!("FlutterFlowTheme.of(context).headlineMedium.override(color: {}, fontSize: {:.1})", color(&ab.text_color), crate::settings_visual::number(project, "appbar.title_size", 22.0, 10.0, 48.0))
            } else {
                format!("{}.override(color: {})", style(&ab.title_style), color(&ab.text_color))
            },
            ab.center_title,
            ab.elevation,
        ));
        // AppBar Height: the bar inside a PreferredSize of that height.
        if let Some(height) = ab.appbar_height {
            let start = t.rfind("        appBar: AppBar(").unwrap();
            t.replace_range(start..start + "        appBar: AppBar(".len(), &format!("        appBar: PreferredSize(preferredSize: Size.fromHeight({height:.1}), child: AppBar("));
            let end = t.rfind("        ),\n").unwrap();
            t.replace_range(end..end + "        ),\n".len(), "        )),\n");
        }
    }
    for (on, field) in [(page.drawer, "drawer"), (page.end_drawer, "endDrawer")] {
        if on {
            t.push_str(&format!("        {field}: Drawer(child: ListView(children: [\n"));
            for other in &project.pages {
                t.push_str(&format!(
                    "          ListTile(title: Text({}), onTap: () => context.pushNamed({}Widget.routeName)),\n",
                    crate::localization::expression(project,&other.name),
                    pascal(&other.name)
                ));
            }
            t.push_str("        ])),\n");
        }
    }
    if let Some(icon) = &page.fab {
        t.push_str(&format!("        floatingActionButton: FloatingActionButton(onPressed: () {{}}, backgroundColor: FlutterFlowTheme.of(context).primary, child: Icon(Icons.{icon})),\n"));
    }
    // Original ScaffoldCodeGen.generateBodyCode 0x46facc: an independent mask
    // takes precedence over the uniform flag, including an all-false mask.
    if let Some(edges) = page.safe_area_edges {
        t.push_str(&format!("        body: SafeArea(\n          left: {},\n          top: {},\n          right: {},\n          bottom: {},\n          child:\n", edges.left, edges.top, edges.right, edges.bottom));
    } else {
        t.push_str(if page.safe_area { "        body: SafeArea(\n          top: true,\n          child:\n" } else { "        body: Container(\n          child:\n" });
    }
    t.push_str(&body);
    t.push_str("        ),\n      ),\n");
    if page.disable_android_back_button { t.push_str("      ),\n"); }
    t.push_str("    )");
    if opacity.is_some() { t.push_str(",\n    )"); }
    t.push_str(";\n  }\n}\n");
    CodeFile { path: format!("lib/pages/{}/{}_widget.dart", snake(&page.name), snake(&page.name)), text: t }
}

/// Whether a tree holds a TabBar drawn as buttons, which needs
/// flutter_flow_button_tabbar.dart (TabBarCodeGen.requiredImportsInternal 0x40a5cc).
fn uses_button_tab_bar(root: &Node) -> bool {
    let mut found = false;
    root.walk(&mut |n| found |= n.kind == Kind::TabBar && n.props.tab_bar.style != TabBarStyle::Indicator);
    found
}

/// Whether a tree holds a PageView showing its indicator (package smooth_page_indicator).
fn uses_page_indicator(root: &Node) -> bool {
    let mut found = false;
    root.walk(&mut |n| found |= n.kind == Kind::PageView && n.props.page_view.show_indicator);
    found
}

/// A scrollable's controller kept in the page state: its own ScrollController, disposed
/// with the page (scrollableInitStateCode 0x496a74 / scrollableDisposeCode 0x496990; the
/// page's PrimaryScrollController is only used when an app bar needs it, not modelled).
fn scroll_controller(id: u64) -> String {
    format!("_ffScrollControllers['{id}'] ??= ScrollController()")
}

/// How close to an end a finished scroll must stop for On Scrolled To End / Start
/// (_wrapInScrollNotificationListener 0x45d174, pool double PP+0x537c8): 50.0, read in the
/// original's own generated code ("Copy Widget Code", round19/code/ListView-scroll-end.dart).
const SCROLL_EDGE_THRESHOLD: &str = "50.0";

/// How far the scroll offset moves before the page rebuilds with it (0x45d390, pool double
/// PP+0x67f68): 120.0, read in round19/code/ListView-scroll-offset.dart.
const SCROLL_OFFSET_REBUILD_THRESHOLD: &str = "120.0";

/// Whether a tree needs FlutterFlow's built-in scroll direction (ListViewCodeGen
/// .requiredImportsInternal 0x408650): an On Scroll Direction Changed action, or a binding on a
/// list's Scroll Direction (nodeReadsScrollDirectionState 0x304084).
pub fn imports_scroll_direction(root: &Node) -> bool {
    let mut found = uses_scroll_direction_trigger(root);
    root.walk(&mut |n| found |= n.kind == Kind::ListView && crate::variable_sources::root_reads(root, n.id, &["_ScrollDirection_"]));
    found
}

/// Whether a widget tree holds a ListView with an On Scroll Direction Changed action
/// (_hasScrollDirectionChangedAction 0x40892c: the trigger is set, empty or not). Such a list
/// imports package:flutter/rendering.dart and /flutter_flow/ff_builtin_enums.dart
/// (ListViewCodeGen.requiredImportsInternal 0x408650).
pub fn uses_scroll_direction_trigger(root: &Node) -> bool {
    let mut found = false;
    root.walk(&mut |n| found |= n.kind == Kind::ListView && n.flows.iter().any(|f| f.trigger == Trigger::OnScrollDirectionChanged));
    found
}

/// _startsAtEndAsPlainList (0x445d70): a ListView with Start at End, not paginated and not a
/// positioned list, gets the jump to its end (wrapInStartAtEnd 0x45c628).
pub fn starts_at_end_as_plain_list(project: &Project, n: &Node) -> bool {
    n.kind == Kind::ListView
        && n.props.list_view.start_at_end
        && !n.inspector.backend.as_ref().is_some_and(|q| q.infinite_scroll)
        && !crate::actions::uses_positioned_list(project, n)
}

/// The ListView's Primary switch (Additional Properties "primary", off by default).
fn list_primary(n: &Node) -> bool {
    n.inspector.widget_fields.get("primary").is_some_and(|input| input.variable.is_some() || input.value == "true")
}

/// A component's arguments from its parameters' defaults (empty Child Widget slots get
/// `const SizedBox.shrink()`), for a component placed by the generator itself.
fn component_default_args(component: &Component) -> String {
    component.root.inspector.component_parameters.iter().map(|v| {
        if v.ty == VarType::ChildWidget {
            return format!("{}: const SizedBox.shrink()", camel(&v.name));
        }
        format!("{}: {}", camel(&v.name), if v.is_list { list_literal(v.ty, &v.default) } else { state_literal(v.ty, &v.default) })
    }).collect::<Vec<_>>().join(", ")
}

/// Whether a widget tree holds a widget of this kind.
/// Whether a Text under `root` has one of these settings.
pub fn uses_text(root: &Node, test: impl Fn(&Props) -> bool) -> bool {
    let mut found = false;
    root.walk(&mut |n| found |= n.kind == Kind::Text && test(&n.props));
    found
}

/// Whether any page or component has a Text with one of these settings.
pub fn project_uses_text(project: &Project, test: impl Fn(&Props) -> bool) -> bool {
    project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(|root| uses_text(root, &test))
}

fn uses_kind(root: &Node, kind: Kind) -> bool {
    let mut found = false;
    root.walk(&mut |n| found |= n.kind == kind);
    found
}

thread_local! {
    /// The component being generated (Execute Callback calls its Action parameters).
    static CURRENT_COMPONENT: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// The component whose code is being generated, if any.
pub fn current_component() -> Option<u64> { CURRENT_COMPONENT.with(|c| c.get()) }

pub fn component_file(project: &Project, c: &Component) -> CodeFile {
    let mut g = Gen { project, out: String::new(), uses_state: false };
    CURRENT_COMPONENT.with(|cell| cell.set(Some(c.id)));
    g.node(&c.root, 2);
    CURRENT_COMPONENT.with(|cell| cell.set(None));
    let class = pascal(&c.name);
    let text = format!(
        "import '/flutter_flow/flutter_flow_theme.dart';\nimport '/flutter_flow/flutter_flow_util.dart';\nimport '/flutter_flow/flutter_flow_widgets.dart';\nimport '/app_state.dart';\nimport '/custom_code/actions/index.dart' as actions;\nimport '/custom_code/functions/index.dart' as functions;\nimport '/custom_code/widgets/index.dart' as custom_widgets;\nimport '/actions/action_blocks.dart' as action_blocks;\nimport 'package:flutter/material.dart';\nimport 'package:flutter/services.dart';\n\nclass {class}Widget extends StatefulWidget {{\n  const {class}Widget({{super.key}});\n\n  @override\n  State<{class}Widget> createState() => _{class}WidgetState();\n}}\n\nclass _{class}WidgetState extends State<{class}Widget> {{\n  @override\n  Widget build(BuildContext context) {{\n    return\n{};\n  }}\n}}\n",
        g.out.trim_end().trim_end_matches(',')
    );
    let text = if uses_kind(&c.root, Kind::RichText) {
        text.replacen("import 'package:flutter/material.dart';", "import 'package:flutter/gestures.dart';\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let text = if uses_page_indicator(&c.root) {
        text.replacen("import 'package:flutter/material.dart';", "import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let text = if imports_scroll_direction(&c.root) {
        text.replacen("import 'package:flutter/material.dart';", "import 'package:flutter/material.dart';\nimport 'package:flutter/rendering.dart';\nimport '/flutter_flow/ff_builtin_enums.dart';", 1)
    } else {
        text
    };
    let text = if uses_focus_border(&c.root) {
        text.replacen("import 'package:flutter/material.dart';", "import '/flutter_flow/flutter_flow_focusable_action_detector.dart';\nimport '/flutter_flow/flutter_flow_styled_border.dart';\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let text = if uses_text(&c.root, |p| p.auto_size && p.text_gradient.is_none()) {
        text.replacen("import 'package:flutter/material.dart';", "import 'package:auto_size_text/auto_size_text.dart';\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let text = if uses_text(&c.root, |p| p.text_gradient.is_some()) {
        text.replacen("import 'package:flutter/material.dart';", "import 'package:simple_gradient_text/simple_gradient_text.dart';\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let text = if uses_kind(&c.root, Kind::ShaderWrapper) || uses_kind(&c.root, Kind::ShaderFill) {
        text.replacen("import 'package:flutter/material.dart';", "import 'package:material_palette/material_palette.dart';\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let text = if uses_kind(&c.root, Kind::PaginatedDataTable) {
        text.replacen("import 'package:flutter/material.dart';", "import '/flutter_flow/flutter_flow_data_table.dart';\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let text = if uses_button_tab_bar(&c.root) {
        text.replacen("import 'package:flutter/material.dart';", "import '/flutter_flow/flutter_flow_button_tabbar.dart';\nimport 'package:flutter/material.dart';", 1)
    } else {
        text
    };
    let marker = format!("class _{class}WidgetState extends State<{class}Widget> {{\n");
    let replacement = format!("{marker}{}  @override\n  void initState() {{ super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) {{ node.addListener(_ffVariableChanged); }} }}\n", crate::variable_sources::widget_fields(&c.root, project));
    let mut text = text.replace(&marker, &replacement);
    let parameters = &c.root.inspector.component_parameters;
    // "Required" parameters are required named arguments (their fields stay nullable).
    let args = parameters.iter().map(|v| format!(", {}this.{}", if v.required { "required " } else { "" }, camel(&v.name))).collect::<String>();
    text = text.replace("({super.key})", &format!("({{super.key{args}}})"));
    let fields = parameters.iter().map(|v| format!("  final {}? {};\n", if v.ty == VarType::Action { v.action_dart() } else if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() }, camel(&v.name))).collect::<String>();
    text = text.replace("  @override\n  State<", &format!("{fields}\n  @override\n  State<"));
    let state = c.root.inspector.component_state.iter().map(|v| format!("  {} {} = {};\n", if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().into() }, camel(&v.name), if v.is_list { list_literal(v.ty, &v.default) } else { state_literal(v.ty, &v.default) })).collect::<String>();
    text = text.replace(&marker, &format!("{marker}{state}"));
    let mut referenced = std::collections::HashSet::new();
    c.root.walk(&mut |node| {
        if node.kind == Kind::ComponentRef { referenced.insert(node.props.component); }
        if node.kind == Kind::ListView && node.props.list_view.show_empty { referenced.insert(node.props.list_view.empty_component); }
    });
    let imports = project.components.iter().filter(|other| other.id != c.id && referenced.contains(&other.id))
        .map(|other|format!("import '/components/{}_widget.dart';\n",snake(&other.name))).collect::<String>();
    text.insert_str(0,&imports);
    CodeFile { path: format!("lib/components/{}_widget.dart", snake(&c.name)), text }
}

pub fn theme_file(project: &Project) -> CodeFile {
    let th = &project.theme;
    let mut t = String::from("import 'package:flutter/material.dart';\nimport 'package:google_fonts/google_fonts.dart';\n\n");
    t.push_str("abstract class FlutterFlowTheme {\n  static FlutterFlowTheme of(BuildContext context) =>\n      Theme.of(context).brightness == Brightness.dark ? DarkModeTheme() : LightModeTheme();\n\n");
    for c in &th.colors {
        t.push_str(&format!("  late Color {};\n", camel(&c.name)));
    }
    t.push('\n');
    for s in &th.styles {
        t.push_str(&format!(
            "  TextStyle get {} => GoogleFonts.{}(color: primaryText, fontSize: {:.1}, fontWeight: FontWeight.{});\n",
            camel(&s.name),
            camel(if s.heading_font { &th.heading_font } else { &th.body_font }),
            s.size,
            if s.bold { "w600" } else { "normal" }
        ));
        // FlutterFlow's theme also names each style's font (custom code reads bodyMediumFamily).
        t.push_str(&format!("  String get {}Family => '{}';\n", camel(&s.name), (if s.heading_font { &th.heading_font } else { &th.body_font }).replace('\'', "")));
    }
    t.push_str("}\n\n");
    for (cls, dark) in [("LightModeTheme", false), ("DarkModeTheme", true)] {
        t.push_str(&format!("class {cls} extends FlutterFlowTheme {{\n"));
        for c in &th.colors {
            t.push_str(&format!("  late Color {} = const {};\n", camel(&c.name), hex(if dark { c.dark } else { c.light })));
        }
        t.push_str("}\n\n");
    }
    t.push_str("extension TextStyleHelper on TextStyle {\n  TextStyle override({Color? color, String? fontFamily, double? fontSize, FontWeight? fontWeight, FontStyle? fontStyle, TextDecoration? decoration, double? letterSpacing, double? lineHeight, List<Shadow>? shadows, bool useGoogleFonts = true}) =>\n      copyWith(color: color, fontFamily: fontFamily, fontSize: fontSize, fontWeight: fontWeight, fontStyle: fontStyle, decoration: decoration, letterSpacing: letterSpacing, height: lineHeight, shadows: shadows);\n}\n");
    CodeFile { path: "lib/flutter_flow/flutter_flow_theme.dart".into(), text: t }
}

fn state_decode(ty: VarType, value: &str) -> String {
    match ty {
        VarType::Integer => format!("({value} as num).toInt()"),
        VarType::Double => format!("({value} as num).toDouble()"),
        VarType::Boolean => format!("{value} as bool"),
        VarType::Color => format!("Color(({value} as num).toInt())"),
        VarType::DateTime => format!("DateTime.parse({value} as String)"),
        VarType::DataType => value.into(),
        VarType::LatLng => format!("ffLatLngOf({value}) ?? const LatLng(0.0, 0.0)"),
        _ => format!("{value} as String"),
    }
}

fn state_encode(ty: VarType, value: &str) -> String {
    match ty {
        VarType::Color => format!("{value}.toARGB32()"),
        VarType::DateTime => format!("{value}.toIso8601String()"),
        VarType::DataType => format!("({value} == null || {value} is Map ? {value} : {value}.toMap())"),
        VarType::LatLng => format!("'${{{value}.latitude}},${{{value}.longitude}}'"),
        _ => value.into(),
    }
}

/// Theme › Scrollbar as ScrollbarThemeData (None when nothing is set); a theme colour is written in
/// the mode's own value.
fn scrollbar_theme(project: &Project, dark: bool) -> Option<String> {
    let get = |k: &str| crate::settings::get(project, &format!("theme.scrollbar.{k}"), "");
    let keys = ["thumb", "thickness", "radius", "min_thumb", "main_margin", "cross_margin", "always", "interactive"];
    if keys.iter().all(|k| get(k).is_empty() || get(k) == "false") { return None; }
    let mut parts = Vec::new();
    let thumb = get("thumb");
    if let Some(c) = project.theme.colors.iter().find(|c| c.name == thumb) {
        parts.push(format!("thumbColor: WidgetStatePropertyAll({})", hex(if dark { c.dark } else { c.light })));
    }
    let number = |k: &str| get(k).trim().parse::<f64>().ok().filter(|v| v.is_finite());
    if let Some(v) = number("thickness") { parts.push(format!("thickness: WidgetStatePropertyAll({v:?})")); }
    if let Some(v) = number("radius") { parts.push(format!("radius: Radius.circular({v:?})")); }
    if let Some(v) = number("min_thumb") { parts.push(format!("minThumbLength: {v:?}")); }
    if let Some(v) = number("main_margin") { parts.push(format!("mainAxisMargin: {v:?}")); }
    if let Some(v) = number("cross_margin") { parts.push(format!("crossAxisMargin: {v:?}")); }
    if get("always") == "true" { parts.push("thumbVisibility: WidgetStatePropertyAll(true)".into()); }
    if get("interactive") == "true" { parts.push("interactive: true".into()); }
    Some(format!("ScrollbarThemeData({})", parts.join(", ")))
}

pub(crate) fn state_literal(ty: VarType, value: &str) -> String {
    match ty {
        VarType::Double => {
            let value = value.trim().parse::<f64>().ok().filter(|value| value.is_finite()).unwrap_or(0.0);
            format!("{value:?}")
        }
        VarType::Color => {
            let hex = value.trim().trim_start_matches('#').trim_start_matches("0x");
            let hex = if hex.len() == 6 { format!("FF{hex}") } else { hex.into() };
            let color = u32::from_str_radix(&hex, 16).unwrap_or(0xFF000000);
            format!("Color(0x{color:08X})")
        }
        VarType::DateTime if !value.is_empty() => format!("(DateTime.tryParse({}) ?? DateTime.now())", crate::localization::dart_string(value)),
        VarType::DataType if serde_json::from_str::<serde_json::Value>(value).is_ok() => format!("jsonDecode({})", crate::localization::dart_string(value)),
        _ => literal(ty, value),
    }
}

pub(crate) fn list_literal(ty: VarType, value: &str) -> String {
    let items: Vec<serde_json::Value> = serde_json::from_str(value).unwrap_or_default();
    format!("<{}>[{}]", ty.dart(), items.iter().map(|v| state_literal(ty, &crate::inspector::json_text(v))).collect::<Vec<_>>().join(", "))
}

pub fn app_state_file(project: &Project) -> CodeFile {
    let secure = crate::settings::get(project, "state.secure_persisted", "false") == "true";
    let mut t = String::from("import 'dart:convert';\nimport 'package:flutter/material.dart';\nimport 'package:shared_preferences/shared_preferences.dart';\n");
    if secure {
        t.push_str("import 'package:flutter_secure_storage/flutter_secure_storage.dart';\n");
    }
    if project.app_state.iter().chain(project.constants.iter()).any(|v| v.ty == VarType::LatLng) {
        t.push_str("import 'flutter_flow/lat_lng.dart';\n");
    }
    t.push_str("\nclass FFAppState extends ChangeNotifier {\n  static FFAppState _instance = FFAppState._internal();\n  factory FFAppState() => _instance;\n  FFAppState._internal();\n\n  late SharedPreferences prefs;\n");
    if secure {
        t.push_str("  final _secureStorage = const FlutterSecureStorage();\n  Future<void> _persistQueue = Future<void>.value();\n\n  void _persistSecure(String key, String value) {\n    _persistQueue = _persistQueue.then((_) => _secureStorage.write(key: key, value: value)).catchError((Object error, StackTrace stack) {\n      FlutterError.reportError(FlutterErrorDetails(exception: error, stack: stack, library: 'app state persistence'));\n    });\n  }\n");
    }
    t.push_str("\n  Future initializePersistedState() async {\n    prefs = await SharedPreferences.getInstance();\n");
    for v in project.app_state.iter().filter(|v| v.persisted) {
        let name = camel(&v.name);
        let structured = v.is_list || matches!(v.ty, VarType::Color | VarType::DateTime | VarType::DataType);
        let read = if secure {
            format!("await _secureStorage.read(key: 'ff_{name}')")
        } else {
            format!("prefs.get('ff_{name}')")
        };
        let decoded = if v.is_list {
            format!("(value as List).map((item) => {}).toList()", state_decode(v.ty, "item"))
        } else { state_decode(v.ty, "value") };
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
                t.push_str(&format!("    _persistSecure('ff_{n}', jsonEncode({encoded}));\n"));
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
                t.push_str(&format!("    prefs.{setter}('ff_{n}', {encoded});\n"));
            }
        }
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

pub fn struct_file(dt: &DataType) -> CodeFile {
    let class = format!("{}Struct", pascal(&dt.name));
    let mut t = String::from("import 'package:flutter/material.dart';\n");
    if dt.fields.iter().any(|f| f.ty == VarType::LatLng) { t.push_str("import '/flutter_flow/lat_lng.dart';\n"); }
    t.push('\n');
    t.push_str(&format!("class {class} {{\n"));
    // FlutterFlow's struct API (the code written against it, e.g. VocoStar's custom widgets,
    // reads `vocal.id` as a String): private nullable fields, getters with a default, setters
    // taking null, and hasX().
    let ty_of = |f: &Variable| if f.is_list { format!("List<{}>", f.ty.dart()) } else { f.ty.dart().to_string() };
    let default_of = |f: &Variable| -> Option<&'static str> {
        if f.is_list { return Some("const []"); }
        match f.ty { VarType::String | VarType::ImagePath | VarType::VideoPath | VarType::AudioPath => Some("''"), VarType::Integer => Some("0"), VarType::Double => Some("0.0"), VarType::Boolean => Some("false"), _ => None }
    };
    if dt.fields.is_empty() {
        t.push_str(&format!("  {class}();\n\n"));
    } else {
        let params: Vec<String> = dt.fields.iter().map(|f| format!("{}? {}", ty_of(f), camel(&f.name))).collect();
        let inits: Vec<String> = dt.fields.iter().map(|f| format!("_{n} = {n}", n = camel(&f.name))).collect();
        t.push_str(&format!("  {class}({{\n    {},\n  }}) : {};\n\n", params.join(",\n    "), inits.join(",\n        ")));
    }
    for f in &dt.fields {
        let ty = ty_of(f);
        let n = camel(&f.name);
        let has = format!("has{}{}", n[..1].to_uppercase(), &n[1..]);
        t.push_str(&format!("  {ty}? _{n};\n"));
        match default_of(f) {
            Some(d) => t.push_str(&format!("  {ty} get {n} => _{n} ?? {d};\n")),
            None => t.push_str(&format!("  {ty}? get {n} => _{n};\n")),
        }
        t.push_str(&format!("  set {n}({ty}? val) => _{n} = val;\n  bool {has}() => _{n} != null;\n\n"));
    }
    t.push_str(&format!("\n  static {class} fromMap(Map<String, dynamic> data) => {class}(\n"));
    for f in &dt.fields {
        if f.ty == VarType::LatLng && !f.is_list {
            t.push_str(&format!("        {n}: ffLatLngOf(data[{key}]),\n", n = camel(&f.name),key=crate::localization::dart_string(&f.name)));
            continue;
        }
        t.push_str(&format!("        {n}: data[{key}],\n", n = camel(&f.name),key=crate::localization::dart_string(&f.name)));
    }
    t.push_str("      );\n\n  Map<String, dynamic> toMap() => {\n");
    for f in &dt.fields {
        if f.ty == VarType::LatLng && !f.is_list {
            t.push_str(&format!("        {key}: _{n} == null ? null : '${{_{n}!.latitude}},${{_{n}!.longitude}}',\n", n = camel(&f.name),key=crate::localization::dart_string(&f.name)));
            continue;
        }
        t.push_str(&format!("        {key}: _{n},\n", n = camel(&f.name),key=crate::localization::dart_string(&f.name)));
    }
    t.push_str("      };\n}\n");
    CodeFile { path: format!("lib/backend/schema/structs/{}_struct.dart", snake(&dt.name)), text: t }
}

pub fn main_file(project: &Project) -> CodeFile {
    let mut t = String::from("import 'package:flutter/material.dart';\nimport 'package:provider/provider.dart';\nimport 'app_state.dart';\nimport 'flutter_flow/flutter_flow_theme.dart';\nimport 'flutter_flow/flutter_flow_util.dart';\n");
    for p in &project.pages {
        t.push_str(&format!("import 'pages/{s}/{s}_widget.dart';\n", s = snake(&p.name)));
    }
    // The Custom Nav Bar Component the nav bar shows.
    if let Some(component) = crate::general_settings::nav_bar_component(project) {
        t.push_str(&format!("import 'components/{}_widget.dart';\n", snake(&component.name)));
    }
    t.push_str("import 'package:flutter_localizations/flutter_localizations.dart';\nimport 'flutter_flow/internationalization.dart';\n");
    if crate::settings::get(project,"supabase.enabled","false")=="true" {t.push_str("import 'backend/supabase/supabase.dart';\n");}
    let initial = project.page(project.initial_page).or(project.pages.first()).map(|p| pascal(&p.name)).unwrap_or("HomePage".into());
    t.push_str("\nvoid main() async {\n  WidgetsFlutterBinding.ensureInitialized();\n  final appState = FFAppState();\n  await appState.initializePersistedState();\n  runApp(ChangeNotifierProvider(create: (context) => appState, child: MyApp()));\n}\n\n");
    t = t.replace("  final appState = FFAppState();", "  await FFLocalizations.initialize();\n  await ffVariableServices.initialize();\n  final appState = FFAppState();");
    if crate::settings::get(project,"supabase.enabled","false")=="true" {t=t.replace("  await FFLocalizations.initialize();","  await SupaFlow.initialize();\n  await FFLocalizations.initialize();");}
    t.push_str("class MyApp extends StatefulWidget {\n  @override\n  State<MyApp> createState() => _MyAppState();\n}\n\n");
    t.push_str("class _MyAppState extends State<MyApp> {\n  @override\n  Widget build(BuildContext context) {\n    return ValueListenableBuilder<ThemeMode>(\n      valueListenable: themeModeNotifier,\n      builder: (context, mode, _) => ValueListenableBuilder<Locale?>(\n      valueListenable: FFLocalizations.localeNotifier,\n      builder: (context, locale, _) => MaterialApp(\n      locale: locale,\n      navigatorObservers: [ffRouteObserver],\n      supportedLocales: FFLocalizations.supportedLocales,\n      localeResolutionCallback: (device, supported) => FFLocalizations.parseLocale(FFLocalizations.resolveCode(device)),\n      localizationsDelegates: [FFLocalizations.delegate, FFMaterialDelegate(), FFCupertinoDelegate(), FFWidgetsDelegate()],\n");
    t.push_str(&format!("      title: '{}',\n", esc(&project.name)));
    t.push_str(&format!("      themeMode: {},\n", if project.theme.dark_mode_supported { "mode" } else { "ThemeMode.light" }));
    match (scrollbar_theme(project, false), scrollbar_theme(project, true)) {
        (Some(light), Some(dark)) => t.push_str(&format!("      theme: ThemeData(brightness: Brightness.light, scrollbarTheme: {light}),\n      darkTheme: ThemeData(brightness: Brightness.dark, scrollbarTheme: {dark}),\n")),
        _ => t.push_str("      theme: ThemeData(brightness: Brightness.light),\n      darkTheme: ThemeData(brightness: Brightness.dark),\n"),
    }
    t.push_str(&format!("      initialRoute: {initial}Widget.routeName,\n      routes: {{\n"));
    let nav = crate::settings_visual::nav_pages(project);
    let uses_nav = project.show_nav_bar && nav.len() >= 2;
    let home_uses_nav = uses_nav && project.page(project.initial_page).map(|p| p.nav_item.is_some()).unwrap_or(false);
    if home_uses_nav {
        let resize = if project.page(project.initial_page).is_some_and(|p| p.disable_resize_to_avoid_bottom_inset) { ", disableResizeToAvoidBottomInset: true" } else { "" };
        t.push_str(&format!("        '/': (context) => NavBarPage(initialPage: '{initial}'{resize}),\n"));
    } else if app_text_selection(project) {
        // _wrapPageInSelectionAreaCode (0xf81834).
        t.push_str(&format!("        '/': (context) => SelectionArea(child: {initial}Widget()),\n"));
    } else {
        t.push_str(&format!("        '/': (context) => {initial}Widget(),\n"));
    }
    for p in &project.pages {
        let c = pascal(&p.name);
        if uses_nav && p.nav_item.is_some() {
            let resize = if p.disable_resize_to_avoid_bottom_inset { ", disableResizeToAvoidBottomInset: true" } else { "" };
            t.push_str(&format!("        {c}Widget.routeName: (context) => NavBarPage(initialPage: '{c}'{resize}),\n"));
        } else if app_text_selection(project) {
            t.push_str(&format!("        {c}Widget.routeName: (context) => SelectionArea(child: {c}Widget()),\n"));
        } else {
            t.push_str(&format!("        {c}Widget.routeName: (context) => {c}Widget(),\n"));
        }
    }
    t.push_str("      },\n      ),\n      ),\n    );\n  }\n}\n");
    if uses_nav {
        t.push_str("\nclass NavBarPage extends StatefulWidget {\n  NavBarPage({Key? key, this.initialPage, this.disableResizeToAvoidBottomInset = false}) : super(key: key);\n  final String? initialPage;\n  final bool disableResizeToAvoidBottomInset;\n\n  @override\n  _NavBarPageState createState() => _NavBarPageState();\n}\n\n");
        t.push_str("class _NavBarPageState extends State<NavBarPage> {\n  late String _currentPageName = widget.initialPage ?? '");
        t.push_str(&pascal(&nav[0].name));
        t.push_str("';\n\n  @override\n  Widget build(BuildContext context) {\n    final tabs = {\n");
        for p in &nav {
            t.push_str(&format!("      '{c}': {c}Widget(),\n", c = pascal(&p.name)));
        }
        // A custom nav bar component floats over the page body (extendBody).
        let extend = if crate::general_settings::nav_bar_component(project).is_some() { "\n      extendBody: true," } else { "" };
        t.push_str(&format!("    }};\n    return Scaffold(\n      resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,{extend}\n      body: tabs[_currentPageName],\n      bottomNavigationBar: "));
        let bar = match crate::general_settings::nav_bar_component(project) {
            // The original's custom nav bar template: the component in a Container, given the
            // current tab's index and a bounds-checked callback that switches tabs.
            Some(component) => {
                // CONTAINER STYLING: margin, padding, background and radius around the component.
                let sides = |key: &str| crate::general_settings::nav_component_sides(project, key);
                let background = crate::settings::get(project, "navbar.component_background", "");
                let background = if background.trim().is_empty() { "null".to_string() } else { color(&ColorRef::Custom(crate::settings_visual::color(project, "navbar.component_background", "").to_srgba_unmultiplied())) };
                let radius = crate::settings::get(project, "navbar.component_radius", "").trim().parse::<f32>().ok().filter(|r| r.is_finite() && *r > 0.0);
                let radius = radius.map(|r| format!(", borderRadius: BorderRadius.circular({r:.1})")).unwrap_or_default();
                format!("Container(margin: {}, padding: {}, decoration: BoxDecoration(color: {background}{radius}), child: {}Widget(selectedIndex: tabs.keys.toList().indexOf(_currentPageName), onItemTapped: (i) async {{ if (i < 0 || i >= tabs.length) return; safeSetState(() {{ _currentPageName = tabs.keys.toList()[i]; }}); }}))",
                    edge(&sides("navbar.component_margin")), edge(&sides("navbar.component_padding")), pascal(&component.name))
            }
            None => navigation_bar_code(project, &nav),
        };
        t.push_str(&format!("{} ? {} : null", crate::general_settings::nav_visibility(project).dart(), bar));
        t.push_str(",\n    );\n  }\n}\n");
    }
    CodeFile { path: "lib/main.dart".into(), text: crate::file_editor::decorate_main(project, t) }
}

fn navigation_bar_code(project: &Project, pages: &[&Page]) -> String {
    use crate::settings_visual::{color as c, number};
    let dart_color = |key, default| color(&ColorRef::Custom(c(project, key, default).to_srgba_unmultiplied()));
    let style = crate::settings::get(project, "navbar.style", "Flutter Default Nav Bar");
    let labels = crate::settings::get(project, "navbar.labels", "false") == "true";
    let floating = matches!(style.as_str(), "Floating" | "Floating Nav Bar");
    let background = dart_color("navbar.background", "Primary Background");
    let selected = dart_color("navbar.selected", "Primary");
    let unselected = dart_color("navbar.unselected", "Secondary Text");
    let indicator = dart_color("navbar.indicator", "#E8E4FF");
    let border = dart_color("navbar.border", "#EEEEEE");
    let height = number(project,"navbar.height",60.0,48.0,120.0);
    let icon_size = number(project,"navbar.icon_size",24.0,10.0,48.0);
    let font_size = number(project,"navbar.label_size",12.0,8.0,24.0);
    let elevation = number(project,"navbar.elevation",0.0,0.0,24.0);
    // A custom nav bar whose component is missing or breaks the contract falls back to the default bar.
    if matches!(style.as_str(), "Flutter Default Nav Bar" | "Custom Nav Bar Component") {
        let selected_labels = crate::settings::get(project, "navbar.labels_selected", if labels { "true" } else { "false" });
        let unselected_labels = crate::settings::get(project, "navbar.labels_unselected", if labels { "true" } else { "false" });
        let names = pages.iter().map(|p| format!("'{}'", esc(&pascal(&p.name)))).collect::<Vec<_>>().join(", ");
        let items = pages.iter().map(|p| {
            let item = p.nav_item.as_ref().unwrap();
            format!("BottomNavigationBarItem(icon: Icon(Icons.{}), label: {})", item.icon, crate::localization::expression(project, &item.label))
        }).collect::<Vec<_>>().join(", ");
        return format!("BottomNavigationBar(type: BottomNavigationBarType.fixed, currentIndex: [{names}].indexOf(_currentPageName).clamp(0, {}), onTap: (index) => safeSetState(() => _currentPageName = [{names}][index]), backgroundColor: {background}, selectedItemColor: {selected}, unselectedItemColor: {unselected}, showSelectedLabels: {selected_labels}, showUnselectedLabels: {unselected_labels}, iconSize: {icon_size:.1}, selectedFontSize: {font_size:.1}, unselectedFontSize: {font_size:.1}, elevation: {elevation:.1}, items: [{items}])", pages.len() - 1);
    }
    let google = style == "Google Nav Bar";
    let radius = if floating { number(project, "navbar.radius", 22.0, 0.0, 100.0) } else { 0.0 };
    let button_radius = number(project, "navbar.button_radius", if google { 10.0 } else { 16.0 }, 0.0, 100.0);
    let padding = number(project, "navbar.button_padding", if google { 8.0 } else { 0.0 }, 0.0, 32.0);
    let margin = number(project, "navbar.button_margin", 5.0, 0.0, 20.0);
    let gap = number(project, "navbar.gap", 8.0, 0.0, 32.0);
    let duration = number(project, "navbar.animation_ms", 50.0, 0.0, 5000.0) as u32;
    let feedback = crate::settings::get(project, "navbar.haptic", "false") == "true";
    let border_width = number(project, "navbar.border_width", 2.0, 0.0, 8.0);
    let alignment = match crate::settings::get(project, "navbar.alignment", "Space Between").as_str() {
        "Start" => "start", "End" => "end", "Center" => "center", "Space Around" => "spaceAround", "Space Evenly" => "spaceEvenly", _ => "spaceBetween",
    };
    let width = crate::settings::get(project, "navbar.width", "").parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| format!("width: {v:.1}, ")).unwrap_or_default();
    let mut text = format!("SafeArea(top: false, child: Container(\n        {width}height: {height:.1},\n        margin: EdgeInsets.symmetric(horizontal: {}, vertical: {}),\n        decoration: BoxDecoration(color: {background}, borderRadius: BorderRadius.circular({radius:.1}), border: Border.all(color: {border}), boxShadow: [BoxShadow(color: Colors.black.withValues(alpha: 0.18), blurRadius: {:.1}, offset: Offset(0, -{elevation:.1}))]),\n        child: Row(mainAxisAlignment: MainAxisAlignment.{alignment}, children: [\n", if floating {12} else {0}, if floating {5} else {0}, elevation * 3.0);
    for page in pages {
        let item = page.nav_item.as_ref().unwrap();
        let name = pascal(&page.name);
        let active = format!("_currentPageName == '{}'", esc(&name));
        let tint = format!("({active} ? {selected} : {unselected})");
        let fill = if matches!(style.as_str(), "Cupertino" | "Material 3") { "Colors.transparent".into() }
            else { format!("({active} ? {indicator} : Colors.transparent)") };
        let icon_fill = if style == "Material 3" { format!("({active} ? {indicator} : Colors.transparent)") } else { "Colors.transparent".into() };
        let border_visible = crate::settings::get(project, "navbar.unselected_border", "true") == "true";
        let border_color = if border_visible { border.clone() } else { format!("({active} ? {border} : Colors.transparent)") };
        let border_decoration = if google { format!(", border: Border.all(color: {border_color}, width: {border_width:.1})") } else { String::new() };
        text.push_str(&format!("Expanded(child: InkWell(enableFeedback: {feedback}, onTap: () => safeSetState(() => _currentPageName = '{}'), child: AnimatedContainer(duration: Duration(milliseconds: {duration}), margin: EdgeInsets.all({margin:.1}), padding: EdgeInsets.all({padding:.1}), decoration: BoxDecoration(color: {fill}, borderRadius: BorderRadius.circular({button_radius:.1}){border_decoration}), child: {}(mainAxisAlignment: MainAxisAlignment.center, children: [Container(padding: EdgeInsets.symmetric(horizontal: {}, vertical: 2), decoration: BoxDecoration(color: {icon_fill}, borderRadius: BorderRadius.circular(16)), child: Icon(Icons.{}, size: {icon_size:.1}, color: {tint})),", esc(&name), if google { "Row" } else { "Column" }, if google { 0 } else { 16 }, item.icon));
        if labels || google {
            let label = crate::localization::expression(project, &item.label);
            let widget = format!("Text({label}, overflow: TextOverflow.ellipsis, style: TextStyle(color: {tint}, fontSize: {font_size:.1}))");
            if google { text.push_str(&format!("if ({active}) SizedBox(width: {gap:.1}), if ({active}) Flexible(child: {widget}),")); }
            else { text.push_str(&format!("{widget},")); }
        }
        text.push_str("]))),),\n");
    }
    text.push_str("        ]),\n      ))");
    text
}

/// FlutterFlow's regional CORS proxies (FFProxyRegion), each a prefix for the encoded file URL.
pub const FF_CORS_PROXIES: [(&str, &str); 3] = [
    ("americas", "https://us-central1-flutterflowcors.cloudfunctions.net/corsAmericas?url="),
    ("emea", "https://europe-west1-flutterflowcors.cloudfunctions.net/corsEMEA?url="),
    ("asia", "https://asia-southeast1-flutterflowcors.cloudfunctions.net/corsAsia?url="),
];

/// The original's continent → region map (Americas, Asia + Oceania, the rest EMEA), from an IANA
/// time zone name ("Europe/Zurich" → EMEA).
pub fn proxy_region(zone: &str) -> usize {
    match zone.split('/').next().unwrap_or("") {
        "America" => 0,
        "Asia" | "Australia" | "Pacific" | "Indian" => 2,
        _ => 1,
    }
}

/// The computer's IANA time zone: TZ, else the target of /etc/localtime.
fn local_time_zone() -> String {
    if let Ok(tz) = std::env::var("TZ") { if tz.contains('/') { return tz.trim_start_matches(':').to_string(); } }
    std::fs::read_link("/etc/localtime").ok()
        .and_then(|p| p.to_str().and_then(|s| s.split("zoneinfo/").nth(1).map(str::to_string)))
        .unwrap_or_default()
}

fn valid_package(name:&str) -> bool {name.chars().next().is_some_and(|c|c.is_ascii_lowercase()) && name.chars().all(|c|c.is_ascii_lowercase() || c.is_ascii_digit() || c=='_')}
fn yaml_version(version:&str) -> String {
    let version=version.trim();
    // A range like ">=0.13.4 <2.0.0" must be quoted: YAML reads a leading '>' as a folded block.
    if version.is_empty() {"any".into()} else if version=="*" {"'any'".into()} else if version.starts_with(['>','<','=']) || version.contains(' ') {format!("'{version}'")} else if version.chars().all(|c|c.is_ascii_alphanumeric() || "^.+<>= -_*".contains(c)) {version.into()} else {serde_json::to_string(version).unwrap()}
}
pub fn pubspec(project: &Project) -> CodeFile {
    let mut deps = String::from("  flutter:\n    sdk: flutter\n  flutter_localizations:\n    sdk: flutter\n");
    for dependency in crate::project_settings::detected_dependencies(project) {
        if matches!(dependency.name.as_str(), "flutter" | "flutter_localizations") {continue;}
        // A Git dependency ("git <url> <ref>", the original's FlutterFlow forks) as a git block.
        if let Some(spec) = dependency.version.strip_prefix("git ") {
            let (url, git_ref) = spec.split_once(' ').unwrap_or((spec, ""));
            deps.push_str(&format!("  {}:\n    git:\n      url: {url}\n", dependency.name));
            if !git_ref.is_empty() { deps.push_str(&format!("      ref: {git_ref}\n")); }
            continue;
        }
        deps.push_str(&format!("  {}: {}\n",dependency.name,yaml_version(&dependency.version)));
    }
    for row in crate::settings::rows(project,"deps.paths") {if row.len()>=2 && valid_package(&row[0]) && !row[1].trim().is_empty() {let prefix=format!("  {}:",row[0]);deps=deps.lines().filter(|line|!line.starts_with(&prefix)).collect::<Vec<_>>().join("\n")+"\n";deps.push_str(&format!("  {}:\n    path: {}\n",row[0],serde_json::to_string(&row[1]).unwrap()));}}
    let mut dev=String::new();
    if project.test_groups.iter().any(|g| !g.tests.is_empty()) {dev.push_str("  flutter_test:\n    sdk: flutter\n  integration_test:\n    sdk: flutter\n");}
    for row in crate::settings::rows(project,"deps.dev") {if row.len()>=2 && valid_package(&row[0]) && !dev.contains(&format!("  {}:",row[0])) {dev.push_str(&format!("  {}: {}\n",row[0],yaml_version(&row[1])));}}
    let mut overrides=String::new();for row in crate::settings::rows(project,"deps.overrides") {if row.len()>=2 && valid_package(&row[0]) {overrides.push_str(&format!("  {}: {}\n",row[0],yaml_version(&row[1])));}}
    // internet_file 1.2.0 needs http 0.13.x while the other pins need 1.x: override http.
    if deps.contains("\n  internet_file:") && !overrides.contains("  http:") { overrides.push_str("  http: ^1.2.2\n"); }
    let mut text = format!("name: {}\ndescription: A new Flutter project.\npublish_to: 'none'\nversion: 1.0.0+1\n\nenvironment:\n  sdk: {}\n\ndependencies:\n{deps}",project.package_name,serde_json::to_string(&crate::settings::get(project,"dev.dart_sdk",">=3.0.0 <4.0.0")).unwrap());
    if !dev.is_empty() {text.push_str(&format!("\ndev_dependencies:\n{dev}"));}
    if !overrides.is_empty() {text.push_str(&format!("\ndependency_overrides:\n{overrides}"));}
    text.push_str("\nflutter:\n  uses-material-design: true\n");
    text.push_str(&format!("  config:\n    enable-swift-package-manager: {}\n", crate::settings::get(project, "ios.disable_spm", "false") != "true"));
    let assets = crate::media::sources(project);
    let sqlite = crate::inspector_export::uses_query(project, crate::inspector::QueryKind::Sqlite);
    if !assets.is_empty() || sqlite {
        text.push_str("  assets:\n");
        // Fragment shaders are declared under `shaders:`, not `assets:`.
        for source in assets.iter().filter(|s| !s.to_ascii_lowercase().ends_with(".frag")) { text.push_str(&format!("    - {}\n",crate::media::export_path(source))); }
        let shaders: Vec<_> = assets.iter().filter(|s| s.to_ascii_lowercase().ends_with(".frag")).collect();
        if !shaders.is_empty() {
            text.push_str("  shaders:\n");
            for source in shaders { text.push_str(&format!("    - {}\n",crate::media::export_path(source))); }
        }
        if sqlite { text.push_str("    - assets/database.db\n"); }
    }
    CodeFile { path: "pubspec.yaml".into(), text }
}

pub fn util_file(project: &Project) -> CodeFile {
    let mut file = CodeFile {
        path: "lib/flutter_flow/flutter_flow_util.dart".into(),
        text: "import 'dart:async';\nimport 'package:flutter/foundation.dart';\nimport 'package:flutter/material.dart';\nimport 'package:url_launcher/url_launcher.dart';\nimport 'flutter_flow_widgets.dart';\nexport 'package:url_launcher/url_launcher.dart' show launchUrl;\n\n// Local Run passes --dart-define=FF_BRIGHTNESS=light|dark.
const _ffBrightness = String.fromEnvironment('FF_BRIGHTNESS');\n\nfinal themeModeNotifier = ValueNotifier<ThemeMode>(_ffBrightness == 'dark' ? ThemeMode.dark : _ffBrightness == 'light' ? ThemeMode.light : ThemeMode.system);\n\nvoid setDarkModeSetting(BuildContext context, ThemeMode mode) => themeModeNotifier.value = mode;\n\nFuture launchURL(String url) async {\n  var uri = Uri.parse(url);\n  try {\n    await launchUrl(uri);\n  } catch (e) {\n    throw 'Could not launch $uri: $e';\n  }\n}\n\nDateTime get getCurrentTimestamp => DateTime.now();\n\nbool get isiOS => !kIsWeb && defaultTargetPlatform == TargetPlatform.iOS;\n\n/// A periodic timer that can also fire once right away (Start Periodic Action).\nclass InstantTimer implements Timer {\n  InstantTimer._(this._inner, this._firedEarly);\n\n  static InstantTimer periodic({required Duration duration, required void Function(Timer timer) callback, bool startImmediately = true}) {\n    final inner = Timer.periodic(duration, callback);\n    final timer = InstantTimer._(inner, startImmediately);\n    if (startImmediately) {\n      scheduleMicrotask(() => callback(timer));\n    }\n    return timer;\n  }\n\n  final Timer _inner;\n  final bool _firedEarly;\n\n  @override\n  void cancel() => _inner.cancel();\n\n  @override\n  bool get isActive => _inner.isActive;\n\n  @override\n  int get tick => _inner.tick + (_firedEarly ? 1 : 0);\n}\n\nfinal Map<String, Timer> ffPeriodicTimers = {};\n\n/// Keeps a page's state while another tab or page is shown (Keep Tab State Alive).\nclass KeepAliveWidgetWrapper extends StatefulWidget {\n  const KeepAliveWidgetWrapper({super.key, required this.builder});\n\n  final WidgetBuilder builder;\n\n  @override\n  State<KeepAliveWidgetWrapper> createState() => _KeepAliveWidgetWrapperState();\n}\n\nclass _KeepAliveWidgetWrapperState extends State<KeepAliveWidgetWrapper> with AutomaticKeepAliveClientMixin {\n  @override\n  bool get wantKeepAlive => true;\n\n  @override\n  Widget build(BuildContext context) {\n    super.build(context);\n    return widget.builder(context);\n  }\n}\n\ndynamic soundPlayer;\n\nvoid showSnackbar(BuildContext context, String message, {int duration = 4}) {\n  ScaffoldMessenger.of(context).hideCurrentSnackBar();\n  ScaffoldMessenger.of(context).showSnackBar(\n    SnackBar(content: Text(message), duration: Duration(seconds: duration)),\n  );\n}\n\nextension StatefulWidgetExtensions on State<StatefulWidget> {\n  void safeSetState(VoidCallback fn) {\n    if (mounted) {\n      // ignore: invalid_use_of_protected_member\n      setState(fn);\n    }\n  }\n}\n\nextension NavigationExtensions on BuildContext {\n  void safePop() {\n    // If there is only one route on the stack, go to the initial page instead of popping.\n    if (Navigator.of(this).canPop()) {\n      Navigator.of(this).pop();\n    } else {\n      Navigator.of(this).pushNamedAndRemoveUntil('/', (_) => false);\n    }\n  }\n\n  Future pushNamed(String name, {TransitionInfo? transition}) => Navigator.of(this).pushNamed(name);

  Future goNamed(String name, {TransitionInfo? transition}) => Navigator.of(this).pushNamedAndRemoveUntil(name, (_) => false);\n}\n\nextension ListDivideExt<T extends Widget> on Iterable<T> {\n  List<Widget> divide(Widget t) => isEmpty ? [] : (enumerate.map((e) => [e.value, t]).expand((i) => i).toList()..removeLast());\n  List<Widget> addToStart(Widget t) => [t, ...this];\n  List<Widget> addToEnd(Widget t) => [...this, t];\n  Iterable<MapEntry<int, T>> get enumerate => toList().asMap().entries;\n}\n".into(),
    };
    file.text.push_str(&crate::responsive::dart_helpers(project.theme.breakpoints));
    file
}

/// A package the generated app adds only when the project uses it (like the original's pubspec).
struct Pkg {
    name: &'static str,
    version: &'static str,
    export: &'static str,
    kinds: &'static [Kind],
    actions: &'static [&'static str],
}

const PACKAGES: &[Pkg] = &[
    Pkg { name: "permission_handler", version: "^12.0.1", export: "export 'package:permission_handler/permission_handler.dart' show Permission, PermissionActions;", kinds: &[], actions: &["request_permissions"] },
    Pkg { name: "flutter_rating_bar", version: "4.0.1", export: "export 'package:flutter_rating_bar/flutter_rating_bar.dart';", kinds: &[Kind::RatingBar], actions: &[] },
    Pkg { name: "percent_indicator", version: "4.2.2", export: "export 'package:percent_indicator/percent_indicator.dart';", kinds: &[Kind::ProgressBar], actions: &[] },
    Pkg { name: "pin_code_fields", version: "8.0.1", export: "export 'package:pin_code_fields/pin_code_fields.dart';", kinds: &[Kind::PinCode], actions: &[] },
    // PageViewCodeGen imports it with the `smooth_page_indicator` prefix; version estimated.
    Pkg { name: "smooth_page_indicator", version: "1.1.0", export: "", kinds: &[Kind::PageView], actions: &[] },
    Pkg { name: "carousel_slider", version: "5.0.0", export: "export 'package:carousel_slider/carousel_slider.dart';", kinds: &[Kind::Carousel], actions: &[] },
    Pkg { name: "flutter_staggered_grid_view", version: "0.7.0", export: "export 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';", kinds: &[Kind::StaggeredView], actions: &[] },
    Pkg { name: "flip_card", version: "0.7.0", export: "export 'package:flip_card/flip_card.dart';", kinds: &[Kind::FlippableCard], actions: &[] },
    Pkg { name: "sticky_headers", version: "0.3.0+2", export: "export 'package:sticky_headers/sticky_headers.dart';", kinds: &[Kind::StickyHeader], actions: &[] },
    Pkg { name: "flutter_markdown", version: "0.7.3+1", export: "export 'package:flutter_markdown/flutter_markdown.dart';", kinds: &[Kind::Markdown], actions: &[] },
    Pkg { name: "flutter_widget_from_html_core", version: "^0.16.0", export: "export 'package:flutter_widget_from_html_core/flutter_widget_from_html_core.dart' show HtmlWidget;", kinds: &[Kind::HtmlView], actions: &[] },
    Pkg { name: "barcode_widget", version: "2.0.3", export: "export 'package:barcode_widget/barcode_widget.dart';", kinds: &[Kind::Barcode], actions: &[] },
    Pkg { name: "lottie", version: "3.1.2", export: "export 'package:lottie/lottie.dart' show Lottie, FrameRate;", kinds: &[Kind::LottieAnimation], actions: &[] },
    Pkg { name: "rive", version: "0.13.20", export: "export 'package:rive/rive.dart' show RiveAnimation;", kinds: &[Kind::RiveAnimation], actions: &[] },
    Pkg { name: "data_table_2", version: "2.5.10", export: "", kinds: &[Kind::PaginatedDataTable], actions: &[] },
    // ShaderWrapperCodeGen.requiredPackagesInternal (0x40c124); 1.5.0 is the first release with
    // all 37 presets the original lists (version estimated).
    Pkg { name: "material_palette", version: "^1.5.0", export: "", kinds: &[Kind::ShaderWrapper, Kind::ShaderFill], actions: &[] },
    Pkg { name: "scrollable_positioned_list", version: "^0.3.8", export: "export 'package:scrollable_positioned_list/scrollable_positioned_list.dart';", kinds: &[], actions: &["scroll_to_index"] },
    Pkg { name: "flutter_slidable", version: "^3.1.1", export: "export 'package:flutter_slidable/flutter_slidable.dart';", kinds: &[Kind::SlidableListTile], actions: &[] },
    Pkg { name: "signature", version: "5.4.0", export: "export 'package:signature/signature.dart';", kinds: &[Kind::Signature], actions: &[] },
    Pkg { name: "share_plus", version: "^10.0.2", export: "export 'package:share_plus/share_plus.dart' show Share;", kinds: &[], actions: &["share"] },
    Pkg { name: "http", version: "^1.2.2", export: "", kinds: &[], actions: &["api_call"] },
    Pkg { name: "flutter_barcode_scanner", version: "git https://github.com/FlutterFlow/flutter_barcode_scanner 3b315cdeb48e06d1758c5110b3d2dbc3e922a7ce", export: "export 'package:flutter_barcode_scanner/flutter_barcode_scanner.dart';", kinds: &[], actions: &["scan_barcode"] },
    Pkg { name: "local_auth", version: "^2.3.0", export: "export 'package:local_auth/local_auth.dart' show LocalAuthentication, AuthenticationOptions;", kinds: &[], actions: &["biometric_verification"] },
    // StopSoundActionCodeGen::requiredPackages 0x290c4f4: "just_audio" (version estimated).
    Pkg { name: "just_audio", version: "^0.9.42", export: "export 'package:just_audio/just_audio.dart' show AudioPlayer;", kinds: &[], actions: &["play_sound", "stop_sound"] },
    // The Audio Player widget: FlutterFlow's forks (snapshot _Dependency@9caf7 and @9caf6).
    Pkg { name: "assets_audio_player", version: "git https://github.com/FlutterFlow/Flutter-AssetsAudioPlayer.git 243f9533279b73fa9dae345cc96e5d7d84cac0ac", export: "", kinds: &[Kind::AudioPlayer], actions: &[] },
    Pkg { name: "assets_audio_player_web", version: "git https://github.com/FlutterFlow/Flutter-AssetsAudioPlayerWeb.git cae7ceb6af99f4da1ec27136d312d0ef045c83d9", export: "", kinds: &[Kind::AudioPlayer], actions: &[] },
    // Packages of the specialised widgets (versions: the offline package cache).
    Pkg { name: "video_player", version: "2.10.0", export: "", kinds: &[Kind::VideoPlayer, Kind::MediaDisplay], actions: &[] },
    Pkg { name: "chewie", version: "1.11.3", export: "", kinds: &[Kind::VideoPlayer, Kind::MediaDisplay], actions: &[] },
    Pkg { name: "youtube_player_iframe", version: "5.2.1", export: "", kinds: &[Kind::YoutubePlayer], actions: &[] },
    Pkg { name: "webview_flutter", version: "4.13.0", export: "", kinds: &[Kind::WebView], actions: &[] },
    Pkg { name: "fl_chart", version: "1.0.0", export: "export 'package:fl_chart/fl_chart.dart';", kinds: &[Kind::Chart], actions: &[] },
    // Google Map and PDF Viewer (the original's packages; versions as resolved online 14/11/2026).
    Pkg { name: "google_maps_flutter", version: "2.12.2", export: "", kinds: &[Kind::GoogleMap], actions: &[] },
    Pkg { name: "pdfx", version: "2.9.2", export: "", kinds: &[Kind::PdfViewer], actions: &[] },
    Pkg { name: "internet_file", version: "1.2.0", export: "", kinds: &[Kind::PdfViewer], actions: &[] },
    // The original's Tooltip package and version (Project Dependencies, round16/deps).
    Pkg { name: "aligned_tooltip", version: "0.0.1", export: "export 'package:aligned_tooltip/aligned_tooltip.dart' show AlignedTooltip;", kinds: &[Kind::Tooltip], actions: &[] },
];

/// Widget kinds and action kinds the project uses.
fn usage(project: &Project) -> (std::collections::HashSet<Kind>, std::collections::HashSet<String>) {
    let mut kinds = std::collections::HashSet::new();
    let mut acts = std::collections::HashSet::new();
    let mut visit_node = |n: &Node, kinds: &mut std::collections::HashSet<Kind>, acts: &mut std::collections::HashSet<String>| {
        kinds.insert(n.kind);
        for f in &n.flows {
            crate::actions::walk(&f.actions, &mut |a| {
                if let Action::Do(c) = a {
                    acts.insert(c.kind.clone());
                }
            });
        }
    };
    for p in &project.pages {
        p.root.walk(&mut |n| visit_node(n, &mut kinds, &mut acts));
        crate::actions::walk(&p.on_load, &mut |a| {
            if let Action::Do(c) = a {
                acts.insert(c.kind.clone());
            }
        });
    }
    for c in &project.components {
        c.root.walk(&mut |n| visit_node(n, &mut kinds, &mut acts));
    }
    (kinds, acts)
}

/// Names of the packages the project adds (for App Settings › Project Dependencies).
pub fn used_package_names(project: &Project) -> Vec<String> {
    used_packages(project).iter().map(|p| p.name.to_string()).collect()
}

pub fn widget_dependencies(project: &Project) -> Vec<(String,String)> {
    used_packages(project).into_iter().map(|p|(p.name.into(),p.version.into())).collect()
}

fn used_packages(project: &Project) -> Vec<&'static Pkg> {
    let (kinds, acts) = usage(project);
    PACKAGES
        .iter()
        .filter(|p| p.kinds.iter().any(|k| kinds.contains(k)) || p.actions.iter().any(|a| acts.contains(*a)) || (p.name == "http" && !project.api_calls.is_empty()))
        .collect()
}

pub fn widgets_file(project: &Project) -> CodeFile {
    let pkgs = used_packages(project);
    let api = pkgs.iter().any(|p| p.name == "http");
    let mut head = String::from("import 'dart:async';\nimport 'dart:math' as math;\nimport 'package:flutter/material.dart';\nimport 'package:url_launcher/url_launcher.dart';\nexport 'dart:ui' show ImageFilter;\n");
    for p in &pkgs {
        if !p.export.is_empty() {
            head.push_str(p.export);
            head.push('\n');
        }
    }
    if pkgs.iter().any(|p| p.name == "permission_handler") {
        head.push_str("export 'package:flutter/foundation.dart' show kIsWeb, defaultTargetPlatform, TargetPlatform;\n");
    }
    if api {
        head.push_str("import 'dart:convert';\nimport 'package:http/http.dart' as http;\n");
    }
    let mut body = WIDGETS_BODY.to_string();
    body.push_str(crate::codegen_helpers::CALENDAR_HELPER);
    if api {
        body.push_str(API_HELPER);
    }
    // Helpers of the specialised widgets, with their packages, only when used.
    let (kinds, _) = usage(project);
    if kinds.contains(&Kind::VideoPlayer) || kinds.contains(&Kind::MediaDisplay) {
        head.push_str("import 'package:video_player/video_player.dart';\nimport 'package:chewie/chewie.dart';\n");
        body.push_str(crate::codegen_helpers::VIDEO_HELPER);
    }
    if kinds.contains(&Kind::AudioPlayer) {
        head.push_str("import 'package:assets_audio_player/assets_audio_player.dart';\n");
        body.push_str(crate::codegen_helpers::AUDIO_HELPER);
    }
    if kinds.contains(&Kind::YoutubePlayer) {
        head.push_str("import 'package:youtube_player_iframe/youtube_player_iframe.dart';\n");
        body.push_str(crate::codegen_helpers::YOUTUBE_HELPER);
    }
    if kinds.contains(&Kind::WebView) || kinds.contains(&Kind::GoogleMap) {
        head.push_str("import 'package:flutter/foundation.dart' show Factory;\nimport 'package:flutter/gestures.dart';\n");
    }
    if kinds.contains(&Kind::WebView) {
        head.push_str("import 'package:webview_flutter/webview_flutter.dart';\n");
        body.push_str(crate::codegen_helpers::WEBVIEW_HELPER);
    }
    if kinds.contains(&Kind::Tooltip) {
        head.push_str("import 'package:aligned_tooltip/aligned_tooltip.dart';\n");
        body.push_str(crate::codegen_helpers::TOOLTIP_FOCUS_HELPER);
    }
    if kinds.contains(&Kind::GoogleMap) {
        head.push_str("import 'package:google_maps_flutter/google_maps_flutter.dart' as gm;\nexport 'package:google_maps_flutter/google_maps_flutter.dart' show MapType, BitmapDescriptor;\nimport '/flutter_flow/lat_lng.dart';\n");
        body.push_str(crate::codegen_helpers::GOOGLE_MAP_HELPER);
    }
    if kinds.contains(&Kind::PdfViewer) {
        head.push_str("import 'package:flutter/foundation.dart' show kIsWeb;\nimport 'package:pdfx/pdfx.dart';\nimport 'package:internet_file/internet_file.dart';\n");
        body.push_str(crate::codegen_helpers::PDF_HELPER);
    }
    CodeFile { path: "lib/flutter_flow/flutter_flow_widgets.dart".into(), text: head + &body }
}

const WIDGETS_BODY: &str = r#"

class FFApiResponse {
  const FFApiResponse(this.jsonBody, this.statusCode);
  final dynamic jsonBody;
  final int statusCode;
  // Whether we received a 2xx status (which generally marks success).
  bool get succeeded => statusCode >= 200 && statusCode < 300;
}

class TransitionInfo {
  const TransitionInfo({required this.hasTransition, this.transitionType = PageTransitionType.fade, this.duration = const Duration(milliseconds: 300)});
  final bool hasTransition;
  final PageTransitionType transitionType;
  final Duration duration;
}

enum PageTransitionType { fade, rightToLeft, leftToRight, topToBottom, bottomToTop, scale }

/// Stand-in for media and online widgets (video, maps, web views, chat): shows what it is and opens its link.
class FFEmbed extends StatelessWidget {
  const FFEmbed({super.key, required this.kind, this.url = '', this.height = 200});
  final String kind;
  final String url;
  final double height;

  @override
  Widget build(BuildContext context) => Container(
        height: height,
        decoration: BoxDecoration(color: Colors.black87, borderRadius: BorderRadius.circular(8)),
        child: Center(
          child: Column(mainAxisSize: MainAxisSize.min, children: [
            Text(kind, style: const TextStyle(color: Colors.white, fontSize: 16)),
            if (url.isNotEmpty)
              TextButton(onPressed: () => launchUrl(Uri.parse(url)), child: const Text('Open')),
          ]),
        ),
      );
}

class FFSwipeableStack extends StatefulWidget {
  const FFSwipeableStack({super.key, required this.children, this.height = 280, this.loop = false, this.direction = 'All', this.displayCount = 3, this.nextCardScale = 0.9, this.maxAngle = 30, this.threshold = 0.5, this.backCardOffset = const Offset(0, 40)});
  final List<Widget> children;
  final double height;
  final bool loop;
  final String direction;
  final int displayCount;
  final double nextCardScale;
  final double maxAngle;
  final double threshold;
  final Offset backCardOffset;

  @override
  State<FFSwipeableStack> createState() => _FFSwipeableStackState();
}

class _FFSwipeableStackState extends State<FFSwipeableStack> {
  int top = 0;
  Offset drag = Offset.zero;

  @override
  Widget build(BuildContext context) {
    final n = widget.children.length;
    if (n == 0 || (!widget.loop && top >= n)) return SizedBox(height: widget.height);
    final remaining = widget.loop ? n : n - top;
    final shown = remaining < widget.displayCount ? remaining : widget.displayCount;
    final horizontal = widget.direction != 'Vertical';
    final vertical = widget.direction != 'Horizontal';
    return SizedBox(
      height: widget.height,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 25),
        child: LayoutBuilder(builder: (context, c) {
          final w = c.maxWidth;
          return Stack(children: [
            for (var k = shown - 1; k >= 0; k--)
              Positioned.fill(
                child: k > 0
                    ? Transform.translate(
                        offset: widget.backCardOffset * k.toDouble(),
                        child: Transform.scale(scale: math.pow(widget.nextCardScale, k).toDouble(), child: widget.children[(top + k) % n]),
                      )
                    : GestureDetector(
                        onPanUpdate: (d) => setState(() => drag += Offset(horizontal ? d.delta.dx : 0, vertical ? d.delta.dy : 0)),
                        onPanEnd: (_) => setState(() {
                          if (drag.distance > w * widget.threshold) top = widget.loop ? (top + 1) % n : top + 1;
                          drag = Offset.zero;
                        }),
                        child: Transform.translate(
                          offset: drag,
                          child: Transform.rotate(angle: (drag.dx / w).clamp(-1.0, 1.0) * widget.maxAngle * math.pi / 180, child: widget.children[top % n]),
                        ),
                      ),
              ),
          ]);
        }),
      ),
    );
  }
}

class FFChart extends StatelessWidget {
  const FFChart({super.key, this.type = 'Bar', required this.values, this.color = Colors.indigo, this.height = 220});
  final String type;
  final List<double> values;
  final Color color;
  final double height;

  @override
  Widget build(BuildContext context) {
    final max = values.fold<double>(1, (a, b) => a > b ? a : b);
    return SizedBox(
      height: height,
      child: Row(crossAxisAlignment: CrossAxisAlignment.end, children: [
        for (final v in values)
          Expanded(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 6),
              child: FractionallySizedBox(heightFactor: v / max, child: Container(decoration: BoxDecoration(color: color, borderRadius: BorderRadius.circular(4)))),
            ),
          ),
      ]),
    );
  }
}

class FFTableSource extends DataTableSource {
  FFTableSource({required this.rows, required this.cells, this.rowColor, this.alternateRowColor});
  final int rows;
  final List<Widget> Function(int index) cells;
  final Color? rowColor;
  final Color? alternateRowColor;

  @override
  DataRow? getRow(int i) => DataRow(
        color: WidgetStatePropertyAll(i.isOdd && alternateRowColor != null ? alternateRowColor : rowColor),
        cells: cells(i).map(DataCell.new).toList(),
      );
  @override
  bool get isRowCountApproximate => false;
  @override
  int get rowCount => rows;
  @override
  int get selectedRowCount => 0;
}

class FFCheckboxGroup extends StatefulWidget {
  const FFCheckboxGroup({super.key, required this.options, this.initiallySelected = const [], this.disabled = false, this.activeColor, this.checkColor, this.checkboxBorderColor, this.borderRadius = 4, this.itemPadding = EdgeInsets.zero, this.labelPadding = EdgeInsets.zero, this.textStyle, this.uncheckedTextStyle, this.onChanged});
  final TextStyle? uncheckedTextStyle;
  final List<String> options;
  final List<String> initiallySelected;
  final bool disabled;
  final Color? activeColor;
  final Color? checkColor;
  final Color? checkboxBorderColor;
  final double borderRadius;
  final EdgeInsetsGeometry itemPadding;
  final EdgeInsetsGeometry labelPadding;
  final TextStyle? textStyle;
  final void Function(List<String>)? onChanged;

  @override
  State<FFCheckboxGroup> createState() => _FFCheckboxGroupState();
}

class _FFCheckboxGroupState extends State<FFCheckboxGroup> {
  late final selected = <String>{...widget.initiallySelected};

  @override
  Widget build(BuildContext context) => Column(mainAxisSize: MainAxisSize.min, children: [
        for (final o in widget.options)
          Padding(
            padding: widget.itemPadding,
            child: Row(mainAxisSize: MainAxisSize.min, children: [
              Checkbox(
                value: selected.contains(o),
                activeColor: widget.activeColor,
                checkColor: widget.checkColor,
                side: widget.checkboxBorderColor == null ? null : BorderSide(width: 2, color: widget.checkboxBorderColor!),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(widget.borderRadius)),
                onChanged: widget.disabled
                    ? null
                    : (v) {
                        setState(() => v == true ? selected.add(o) : selected.remove(o));
                        widget.onChanged?.call(selected.toList());
                      },
              ),
              Padding(padding: widget.labelPadding, child: Text(o, style: selected.contains(o) || widget.uncheckedTextStyle == null ? widget.textStyle : widget.uncheckedTextStyle)),
            ]),
          ),
      ]);
}

class FFCreditCardForm extends StatelessWidget {
  const FFCreditCardForm({super.key, this.obscureNumber = true, this.obscureCvv = false, this.spacing = 12, this.textStyle, this.borderType = 'Outline', this.filled = true, this.borderColor, this.fillColor, this.borderWidth = 1, this.borderRadius = 8, this.contentPadding, this.dense = false});
  final bool obscureNumber;
  final bool obscureCvv;
  final double spacing;
  final TextStyle? textStyle;
  final String borderType;
  final bool filled;
  final Color? borderColor;
  final Color? fillColor;
  final double borderWidth;
  final double borderRadius;
  final EdgeInsetsGeometry? contentPadding;
  final bool dense;

  InputDecoration _decoration(String label) {
    final side = BorderSide(color: borderColor ?? Colors.grey, width: borderWidth);
    final InputBorder border = borderType == 'None' ? InputBorder.none : borderType == 'Underline' ? UnderlineInputBorder(borderSide: side) : OutlineInputBorder(borderSide: side, borderRadius: BorderRadius.circular(borderRadius));
    return InputDecoration(labelText: label, filled: filled, fillColor: fillColor, border: border, enabledBorder: border, contentPadding: contentPadding, isDense: dense);
  }

  @override
  Widget build(BuildContext context) => Column(mainAxisSize: MainAxisSize.min, children: [
        TextFormField(obscureText: obscureNumber, style: textStyle, keyboardType: TextInputType.number, decoration: _decoration('Card number')),
        SizedBox(height: spacing),
        Row(children: [
          Expanded(child: TextFormField(style: textStyle, keyboardType: TextInputType.datetime, decoration: _decoration('MM/YY'))),
          SizedBox(width: spacing),
          Expanded(child: TextFormField(obscureText: obscureCvv, style: textStyle, keyboardType: TextInputType.number, decoration: _decoration('CVV'))),
        ]),
      ]);
}

class FFButtonOptions {
  const FFButtonOptions({this.width, this.height, this.padding, this.color, this.textStyle, this.elevation, this.borderSide, this.borderRadius, this.iconColor, this.iconPadding, this.iconAlignment, this.disabledColor, this.disabledTextColor, this.hoverColor, this.hoverTextColor, this.hoverBorderSide, this.hoverElevation, this.maxLines});
  final BorderSide? hoverBorderSide;
  final double? hoverElevation;
  final Color? iconColor;
  final EdgeInsetsGeometry? iconPadding;
  final IconAlignment? iconAlignment;
  final Color? disabledColor;
  final Color? disabledTextColor;
  final Color? hoverColor;
  final Color? hoverTextColor;
  final double? width;
  final double? height;
  final EdgeInsetsGeometry? padding;
  final Color? color;
  final TextStyle? textStyle;
  final double? elevation;
  final BorderSide? borderSide;
  final BorderRadius? borderRadius;
  final int? maxLines;
}

class FFButtonWidget extends StatefulWidget {
  const FFButtonWidget({super.key, required this.text, required this.onPressed, this.icon, required this.options, this.showLoadingIndicator = true});
  final String text;
  final Future Function()? onPressed;
  final Widget? icon;
  final FFButtonOptions options;
  final bool showLoadingIndicator;

  @override
  State<FFButtonWidget> createState() => _FFButtonWidgetState();
}

class _FFButtonWidgetState extends State<FFButtonWidget> {
  bool loading = false;

  Future<void> _press() async {
    if (widget.onPressed == null) return;
    if (widget.showLoadingIndicator) setState(() => loading = true);
    try {
      await widget.onPressed!();
    } finally {
      if (mounted && widget.showLoadingIndicator) setState(() => loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final options = widget.options;
    final style = ElevatedButton.styleFrom(
      backgroundColor: options.color,
      foregroundColor: options.textStyle?.color,
      disabledBackgroundColor: options.disabledColor,
      disabledForegroundColor: options.disabledTextColor,
      elevation: options.elevation,
      padding: options.padding,
      shape: RoundedRectangleBorder(borderRadius: options.borderRadius ?? BorderRadius.circular(8), side: options.borderSide ?? BorderSide.none),
    ).copyWith(
      overlayColor: options.hoverColor == null ? null : WidgetStatePropertyAll(options.hoverColor),
      side: options.hoverBorderSide == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverBorderSide : options.borderSide),
      elevation: options.hoverElevation == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverElevation : options.elevation),
      foregroundColor: options.hoverTextColor == null ? null : WidgetStateProperty.resolveWith((states) =>
          states.contains(WidgetState.hovered) ? options.hoverTextColor : options.textStyle?.color),
    );
    final Widget label = loading
        ? SizedBox(width: 23, height: 23, child: CircularProgressIndicator(strokeWidth: 2, color: options.textStyle?.color))
        : Text(widget.text, style: options.textStyle, maxLines: options.maxLines);
    Widget? icon = widget.icon;
    if (icon != null && options.iconColor != null) icon = IconTheme.merge(data: IconThemeData(color: options.iconColor), child: icon);
    if (icon != null && options.iconPadding != null) icon = Padding(padding: options.iconPadding!, child: icon);
    return SizedBox(
      width: options.width,
      height: options.height,
      child: icon == null || loading
          ? ElevatedButton(onPressed: loading ? null : _press, style: style, child: label)
          : ElevatedButton.icon(onPressed: _press, style: style, icon: icon, label: label, iconAlignment: options.iconAlignment ?? IconAlignment.start),
    );
  }
}

class FlutterFlowIconButton extends StatefulWidget {
  const FlutterFlowIconButton({super.key, required this.icon, this.onPressed, this.borderRadius = 20, this.buttonSize = 40, this.fillColor, this.borderColor, this.borderWidth, this.disabled = false, this.disabledColor, this.disabledIconColor, this.hoverColor, this.hoverIconColor, this.showLoadingIndicator = false});
  final Widget icon;
  final Future Function()? onPressed;
  final double borderRadius;
  final double buttonSize;
  final Color? fillColor;
  final Color? borderColor;
  final double? borderWidth;
  final bool disabled;
  final Color? disabledColor;
  final Color? disabledIconColor;
  final Color? hoverColor;
  final Color? hoverIconColor;
  final bool showLoadingIndicator;

  @override
  State<FlutterFlowIconButton> createState() => _FlutterFlowIconButtonState();
}

class _FlutterFlowIconButtonState extends State<FlutterFlowIconButton> {
  bool loading = false;
  bool hovered = false;

  @override
  Widget build(BuildContext context) {
    final fill = widget.disabled ? (widget.disabledColor ?? widget.fillColor) : (hovered && widget.hoverColor != null ? widget.hoverColor : widget.fillColor);
    final iconColor = widget.disabled ? widget.disabledIconColor : (hovered ? widget.hoverIconColor : null);
    Widget icon = widget.icon;
    if (iconColor != null) icon = IconTheme.merge(data: IconThemeData(color: iconColor), child: icon);
    if (loading) icon = SizedBox(width: 20, height: 20, child: CircularProgressIndicator(strokeWidth: 2, color: iconColor ?? Theme.of(context).colorScheme.onPrimary));
    return Material(
      color: fill ?? Colors.transparent,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(widget.borderRadius), side: widget.borderColor == null ? BorderSide.none : BorderSide(color: widget.borderColor!, width: widget.borderWidth ?? 1)),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onHover: (v) => setState(() => hovered = v),
        onTap: widget.disabled || loading ? null : () async {
          if (widget.showLoadingIndicator) setState(() => loading = true);
          try {
            await widget.onPressed?.call();
          } finally {
            if (mounted && widget.showLoadingIndicator) setState(() => loading = false);
          }
        },
        child: SizedBox(width: widget.buttonSize, height: widget.buttonSize, child: Center(child: icon)),
      ),
    );
  }
}

class FlutterFlowDropDown<T> extends StatefulWidget {
  const FlutterFlowDropDown({super.key, required this.options, this.onChanged, this.width, this.hintText, this.fillColor, this.borderColor, this.borderRadius = 8, this.initialOption, this.disabled = false, this.multiSelect = false, this.onMultiChanged, this.searchable = false, this.searchHintText, this.maxHeight, this.elevation = 2, this.textStyle, this.borderWidth = 2, this.margin, this.hidesUnderline = false, this.isOverButton = true, this.icon, this.optionLabels, this.focusBorderColor, this.menuOffset = Offset.zero});
  final double borderWidth;
  final EdgeInsetsGeometry? margin;
  // The box is outlined, so there is no underline to hide; kept for the settings it's given.
  final bool hidesUnderline;
  final bool isOverButton;
  final Widget? icon;
  final List<String>? optionLabels;
  final Color? focusBorderColor;
  final Offset menuOffset;
  final List<T> options;
  final void Function(T?)? onChanged;
  final double? width;
  final String? hintText;
  final Color? fillColor;
  final Color? borderColor;
  final double borderRadius;
  final T? initialOption;
  final bool disabled;
  final bool multiSelect;
  final void Function(List<T>)? onMultiChanged;
  final bool searchable;
  final String? searchHintText;
  final double? maxHeight;
  final double elevation;
  final TextStyle? textStyle;

  @override
  State<FlutterFlowDropDown<T>> createState() => _FlutterFlowDropDownState<T>();
}

class _FlutterFlowDropDownState<T> extends State<FlutterFlowDropDown<T>> {
  late T? value = widget.initialOption;
  final selected = <T>[];

  String _label(int i) => widget.optionLabels != null && i < widget.optionLabels!.length ? widget.optionLabels![i] : '${widget.options[i]}';

  InputDecoration get _decoration => InputDecoration(
        filled: true,
        fillColor: widget.fillColor,
        contentPadding: widget.margin,
        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: widget.borderColor ?? Colors.grey, width: widget.borderWidth), borderRadius: BorderRadius.circular(widget.borderRadius)),
        focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: widget.focusBorderColor ?? widget.borderColor ?? Colors.grey, width: widget.borderWidth.clamp(1, 100).toDouble()), borderRadius: BorderRadius.circular(widget.borderRadius)),
      );

  @override
  Widget build(BuildContext context) {
    if (widget.multiSelect) {
      return SizedBox(
        width: widget.width,
        child: MenuAnchor(
          alignmentOffset: widget.menuOffset,
          menuChildren: [
            for (final o in widget.options)
              CheckboxMenuButton(
                value: selected.contains(o),
                onChanged: widget.disabled
                    ? null
                    : (v) {
                        setState(() => v == true ? selected.add(o) : selected.remove(o));
                        widget.onMultiChanged?.call(List.of(selected));
                      },
                child: Text(_label(widget.options.indexOf(o)), style: widget.textStyle),
              ),
          ],
          builder: (context, controller, child) => InkWell(
            onTap: widget.disabled ? null : () => controller.isOpen ? controller.close() : controller.open(),
            child: InputDecorator(decoration: _decoration, child: Text(selected.isEmpty ? (widget.hintText ?? '') : selected.join(', '), style: widget.textStyle)),
          ),
        ),
      );
    }
    if (widget.searchable) {
      return DropdownMenu<T>(
        width: widget.width,
        enabled: !widget.disabled,
        enableFilter: true,
        enableSearch: true,
        hintText: widget.searchHintText ?? widget.hintText,
        initialSelection: value,
        menuHeight: widget.maxHeight,
        textStyle: widget.textStyle,
        dropdownMenuEntries: [for (var i = 0; i < widget.options.length; i++) DropdownMenuEntry<T>(value: widget.options[i], label: _label(i))],
        onSelected: (v) {
          setState(() => value = v);
          widget.onChanged?.call(v);
        },
      );
    }
    return SizedBox(
      width: widget.width,
      child: DropdownButtonFormField<T>(
        initialValue: value,
        hint: widget.hintText == null ? null : Text(widget.hintText!),
        style: widget.textStyle,
        elevation: widget.elevation.round(),
        menuMaxHeight: widget.maxHeight,
        icon: widget.icon,
        items: [for (var i = 0; i < widget.options.length; i++) DropdownMenuItem<T>(value: widget.options[i], child: Text(_label(i)))],
        onChanged: widget.disabled
            ? null
            : (v) {
                setState(() => value = v);
                widget.onChanged?.call(v);
              },
        decoration: _decoration,
      ),
    );
  }
}

class FlutterFlowRadioButton extends StatefulWidget {
  const FlutterFlowRadioButton({super.key, required this.options, this.onChanged, this.radioButtonColor, this.direction = Axis.vertical, this.focusBorder, this.focusBorderRadius, this.focusBorderPadding, this.showBorderAroundRadioButtonAndText = true, this.initialValue, this.textStyle, this.selectedTextStyle, this.inactiveRadioButtonColor, this.optionHeight, this.optionWidth, this.spacing = 0, this.margin = EdgeInsets.zero, this.alignment = WrapAlignment.start, this.buttonOnRight = false, this.toggleable = false, this.isDisabled = false});
  final bool toggleable;
  final bool isDisabled;
  final String? initialValue;
  final TextStyle? textStyle;
  final TextStyle? selectedTextStyle;
  final Color? inactiveRadioButtonColor;
  final double? optionHeight;
  final double? optionWidth;
  final double spacing;
  final EdgeInsetsGeometry margin;
  final WrapAlignment alignment;
  final bool buttonOnRight;
  final List<String> options;
  final void Function(String?)? onChanged;
  final Color? radioButtonColor;
  final Axis direction;
  /// Drawn around a focused option (or only its radio) while it has keyboard focus.
  final BoxBorder? focusBorder;
  final BorderRadius? focusBorderRadius;
  final EdgeInsetsGeometry? focusBorderPadding;
  final bool showBorderAroundRadioButtonAndText;

  @override
  State<FlutterFlowRadioButton> createState() => _FlutterFlowRadioButtonState();
}

class _FlutterFlowRadioButtonState extends State<FlutterFlowRadioButton> {
  late String? value = widget.initialValue;

  @override
  Widget build(BuildContext context) => Padding(
        padding: widget.margin,
        child: Wrap(
          direction: widget.direction,
          alignment: widget.alignment,
          spacing: widget.spacing,
          runSpacing: widget.spacing,
          children: widget.options.map((o) {
            Widget radio = Radio<String>(
              value: o,
              groupValue: value,
              activeColor: widget.radioButtonColor,
              fillColor: widget.inactiveRadioButtonColor == null ? null : WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.selected) ? widget.radioButtonColor : widget.inactiveRadioButtonColor),
              toggleable: widget.toggleable,
              onChanged: widget.isDisabled ? null : (v) {
                setState(() => value = v);
                widget.onChanged?.call(v);
              },
            );
            final label = Text(o, style: o == value && widget.selectedTextStyle != null ? widget.selectedTextStyle : widget.textStyle);
            Widget row(Widget r) => SizedBox(
                  height: widget.optionHeight,
                  width: widget.optionWidth,
                  child: Row(mainAxisSize: MainAxisSize.min, children: widget.buttonOnRight ? [label, r] : [r, label]),
                );
            if (widget.focusBorder == null) return row(radio);
            Widget outline(Widget child) => _RadioFocusOutline(border: widget.focusBorder!, borderRadius: widget.focusBorderRadius, padding: widget.focusBorderPadding, child: child);
            return widget.showBorderAroundRadioButtonAndText ? outline(row(radio)) : row(outline(radio));
          }).toList(),
        ),
      );
}

/// Shows the focus border while the radio inside has keyboard focus.
class _RadioFocusOutline extends StatefulWidget {
  const _RadioFocusOutline({required this.border, this.borderRadius, this.padding, required this.child});
  final BoxBorder border;
  final BorderRadius? borderRadius;
  final EdgeInsetsGeometry? padding;
  final Widget child;

  @override
  State<_RadioFocusOutline> createState() => _RadioFocusOutlineState();
}

class _RadioFocusOutlineState extends State<_RadioFocusOutline> {
  bool _focused = false;

  @override
  Widget build(BuildContext context) => Focus(
        canRequestFocus: false,
        skipTraversal: true,
        onFocusChange: (focused) => setState(() => _focused = focused),
        child: Container(
          padding: widget.padding,
          foregroundDecoration: _focused ? BoxDecoration(border: widget.border, borderRadius: widget.borderRadius) : null,
          child: widget.child,
        ),
      );
}

class ChipData {
  const ChipData(this.label, [this.iconData]);
  final String label;
  final IconData? iconData;
}

class ChipStyle {
  const ChipStyle({this.backgroundColor, this.iconColor, this.iconSize, this.elevation, this.borderColor, this.borderWidth, this.borderRadius, this.labelPadding, this.textStyle});
  final TextStyle? textStyle;
  final Color? backgroundColor;
  final Color? iconColor;
  final double? iconSize;
  final double? elevation;
  final Color? borderColor;
  final double? borderWidth;
  final BorderRadius? borderRadius;
  final EdgeInsetsGeometry? labelPadding;
}

class FlutterFlowChoiceChips extends StatefulWidget {
  const FlutterFlowChoiceChips({super.key, required this.options, this.onChanged, this.chipSpacing = 8, this.rowSpacing = 8, this.multiselect = false, this.requireSelection = false, this.initiallySelected, this.alignment = WrapAlignment.start, this.selectedChipStyle = const ChipStyle(), this.unselectedChipStyle = const ChipStyle()});
  final List<ChipData> options;
  final void Function(List<String>?)? onChanged;
  final double chipSpacing;
  final double rowSpacing;
  final bool multiselect;
  final bool requireSelection;
  final List<String>? initiallySelected;
  final WrapAlignment alignment;
  final ChipStyle selectedChipStyle;
  final ChipStyle unselectedChipStyle;

  @override
  State<FlutterFlowChoiceChips> createState() => _FlutterFlowChoiceChipsState();
}

class _FlutterFlowChoiceChipsState extends State<FlutterFlowChoiceChips> {
  late List<String> selected = List.of(widget.initiallySelected ?? const []);

  void _toggle(String label) {
    setState(() {
      if (selected.contains(label)) {
        if (!widget.requireSelection || selected.length > 1) selected.remove(label);
      } else if (widget.multiselect) {
        selected.add(label);
      } else {
        selected = [label];
      }
    });
    widget.onChanged?.call(List.of(selected));
  }

  ChoiceChip _chip(ChipData c) {
    final on = selected.contains(c.label);
    final style = on ? widget.selectedChipStyle : widget.unselectedChipStyle;
    final side = style.borderColor == null ? BorderSide.none : BorderSide(color: style.borderColor!, width: style.borderWidth ?? 1);
    return ChoiceChip(
      avatar: c.iconData == null ? null : Icon(c.iconData, color: style.iconColor, size: style.iconSize),
      label: Text(c.label, style: style.textStyle),
      selected: on,
      showCheckmark: false,
      elevation: style.elevation,
      labelPadding: style.labelPadding,
      shape: RoundedRectangleBorder(borderRadius: style.borderRadius ?? BorderRadius.circular(8), side: side),
      selectedColor: widget.selectedChipStyle.backgroundColor,
      backgroundColor: widget.unselectedChipStyle.backgroundColor,
      onSelected: widget.onChanged == null ? null : (_) => _toggle(c.label),
    );
  }

  @override
  Widget build(BuildContext context) => Wrap(
        spacing: widget.chipSpacing,
        runSpacing: widget.rowSpacing,
        alignment: widget.alignment,
        children: widget.options.map(_chip).toList(),
      );
}

class FlutterFlowCountController extends StatefulWidget {
  const FlutterFlowCountController({super.key, required this.count, required this.updateCount, this.stepSize = 1, this.minimum, this.maximum, this.decrementIcon = Icons.remove_rounded, this.incrementIcon = Icons.add_rounded, this.iconSize = 24, this.decrementColor, this.incrementColor, this.disabledColor, this.textStyle, this.contentPadding = const EdgeInsets.symmetric(horizontal: 12.0)});
  final int count;
  final void Function(int) updateCount;
  final int stepSize;
  final int? minimum;
  final int? maximum;
  final IconData decrementIcon;
  final IconData incrementIcon;
  final double iconSize;
  final Color? decrementColor;
  final Color? incrementColor;
  final Color? disabledColor;
  final TextStyle? textStyle;
  final EdgeInsetsGeometry contentPadding;

  @override
  State<FlutterFlowCountController> createState() => _FlutterFlowCountControllerState();
}

class _FlutterFlowCountControllerState extends State<FlutterFlowCountController> {
  late int count = widget.count;

  bool get canDecrement => widget.minimum == null || count - widget.stepSize >= widget.minimum!;
  bool get canIncrement => widget.maximum == null || count + widget.stepSize <= widget.maximum!;

  void _set(int v) {
    setState(() => count = v);
    widget.updateCount(v);
  }

  @override
  Widget build(BuildContext context) => Padding(
        padding: widget.contentPadding,
        child: Row(mainAxisSize: MainAxisSize.min, children: [
          IconButton(icon: Icon(widget.decrementIcon, size: widget.iconSize, color: canDecrement ? widget.decrementColor : widget.disabledColor), onPressed: canDecrement ? () => _set(count - widget.stepSize) : null),
          Text('$count', style: widget.textStyle),
          IconButton(icon: Icon(widget.incrementIcon, size: widget.iconSize, color: canIncrement ? widget.incrementColor : widget.disabledColor), onPressed: canIncrement ? () => _set(count + widget.stepSize) : null),
        ]),
      );
}

class FlutterFlowTimer extends StatefulWidget {
  const FlutterFlowTimer({super.key, required this.initialTime, this.style, this.countUp = false, this.format = 'mm:ss', this.updateInterval = 1000});
  final int initialTime;
  final TextStyle? style;
  final bool countUp;
  final String format;
  final int updateInterval;

  @override
  State<FlutterFlowTimer> createState() => _FlutterFlowTimerState();
}

class _FlutterFlowTimerState extends State<FlutterFlowTimer> {
  late int ms = widget.initialTime;
  Timer? timer;

  @override
  void dispose() {
    timer?.cancel();
    super.dispose();
  }

  String _text() {
    final s = ms ~/ 1000;
    String two(int v) => v.toString().padLeft(2, '0');
    switch (widget.format) {
      case 'HH:mm:ss':
        return '${two(s ~/ 3600)}:${two((s ~/ 60) % 60)}:${two(s % 60)}';
      case 'ss':
        return '$s';
      default:
        return '${two(s ~/ 60)}:${two(s % 60)}';
    }
  }

  @override
  Widget build(BuildContext context) => GestureDetector(
        onTap: () => setState(() {
          if (timer?.isActive ?? false) {
            timer!.cancel();
          } else {
            timer = Timer.periodic(Duration(milliseconds: widget.updateInterval), (_) => setState(() {
              ms = widget.countUp ? ms + widget.updateInterval : (ms > widget.updateInterval ? ms - widget.updateInterval : 0);
            }));
          }
        }),
        child: Text(_text(), style: widget.style),
      );
}

class ToggleIcon extends StatelessWidget {
  const ToggleIcon({super.key, required this.value, required this.onPressed, required this.onIcon, required this.offIcon});
  final bool value;
  final Function() onPressed;
  final Widget onIcon;
  final Widget offIcon;

  @override
  Widget build(BuildContext context) => IconButton(onPressed: onPressed, icon: value ? onIcon : offIcon);
}
"#;

const API_HELPER: &str = r#"
/// API Call action: sends the request and returns status code and decoded JSON body.
class FFApi {
  static Future<FFApiResponse> call(String method, String url, {String body = ''}) async {
    final uri = Uri.parse(url);
    final headers = {'Content-Type': 'application/json'};
    late http.Response r;
    switch (method) {
      case 'POST':
        r = await http.post(uri, headers: headers, body: body);
        break;
      case 'PUT':
        r = await http.put(uri, headers: headers, body: body);
        break;
      case 'PATCH':
        r = await http.patch(uri, headers: headers, body: body);
        break;
      case 'DELETE':
        r = await http.delete(uri, headers: headers);
        break;
      default:
        r = await http.get(uri, headers: headers);
    }
    dynamic json;
    try {
      json = jsonDecode(r.body);
    } catch (_) {
      json = null;
    }
    return FFApiResponse(json, r.statusCode);
  }
}
"#;

/// A project holding every widget and every action (used to check the export with a real Flutter SDK).
pub fn kitchen_sink() -> Project {
    let mut p = Project::blank("All Widgets");
    let custom_demo = crate::custom::sample_project();
    p.custom_code = custom_demo.custom_code.clone();
    p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
    p.app_state.push(Variable::new("count", VarType::Integer, "0"));
    let comp = Component { id: new_id(), name: "SheetBody".into(), root: Node::new(Kind::Column).kids(vec![Node::new(Kind::Text)]) };
    let comp_id = comp.id;
    p.components.push(comp);
    let mut seen = std::collections::HashSet::new();
    let mut list = Node::new(Kind::Column);
    for cat in PALETTE {
        for k in cat.kinds {
            if seen.insert(*k) {
                let mut node = Node::new(*k);
                if *k == Kind::CustomWidget { node.props = custom_demo.pages[0].root.children[1].props.clone(); }
                list.children.push(node);
            }
        }
    }
    // The settings whose generated code only appears once set: a searchable multi-select menu
    // with a focus border and an offset, a Classic date-range calendar, a chart with axis names,
    // labels and a legend, and a bar chart.
    let with = |k: Kind, settings: &[(&str, &str)]| {
        let mut node = Node::new(k);
        for (key, value) in settings { node.props.spec.insert((*key).into(), (*value).into()); }
        node
    };
    list.children.push(with(Kind::DropDown, &[("multi", "true"), ("search", "true"), ("focus_border", "#e53935ff"), ("offset_x", "4"), ("offset_y", "8"), ("max_h", "240")]));
    list.children.push(with(Kind::DropDown, &[("focus_border", "#e53935ff"), ("offset_y", "8")]));
    list.children.push(with(Kind::Calendar, &[("style", "Classic"), ("selection", "Date Range"), ("months", "2"), ("fixed", "true")]));
    list.children.push(with(Kind::Chart, &[("x_title", "Month"), ("y_title", "Sales"), ("x_labels", "true"), ("y_labels", "true"), ("x_title_size", "16"), ("legend_on", "true"), ("legend", "2026"), ("grid", "true"), ("border", "true")]));
    list.children.push(with(Kind::Chart, &[("type", "Bar"), ("legend_on", "true"), ("legend", "Bars")]));
    let page_id = p.pages[0].id;
    let mut calls: Vec<Action> = crate::actions::CATALOG
        .iter()
        .map(|d| {
            let mut c = crate::actions::new_call(d);
            if c.params.contains_key("page") {
                c.params.insert("page".into(), page_id.to_string());
            }
            if c.params.contains_key("component") {
                c.params.insert("component".into(), comp_id.to_string());
            }
            if c.kind == "update_app_state" {
                c.params.insert("variable".into(), "count".into());
                c.params.insert("op".into(), "Increment Value".into());
            }
            if c.kind == "custom_action" {
                c.params.insert("name".into(), "uppercaseMessage".into());
                c.params.insert("arg:message".into(), "All widgets".into());
            }
            if c.kind == "custom_function" {
                c.params.insert("name".into(), "greeting".into());
                c.params.insert("arg:name".into(), "Ada".into());
            }
            if c.kind.starts_with("update_page_state") || c.kind.starts_with("update_component_state") {
                c.params.insert("variable".into(), "pageCount".into());
                c.params.insert("op".into(), "Increment Value".into());
            }
            Action::Do(c)
        })
        .collect();
    calls.push(Action::Conditional {
        condition: Condition { left: "flag".into(), op: CondOp::IsTrue, right: String::new(), extra: vec![Condition { left: "count".into(), op: CondOp::Greater, right: "1".into(), ..Default::default() }], any: true },
        then: vec![Action::NavigateBack],
        else_ifs: vec![ElseIf { condition: Condition { left: "count".into(), op: CondOp::Equal, right: "0".into(), ..Default::default() }, actions: vec![Action::Wait { millis: 10 }] }],
        otherwise: vec![Action::Terminate],
    });
    calls.push(Action::Loop { condition: Condition { left: "count".into(), op: CondOp::Less, right: "3".into(), ..Default::default() }, body: vec![Action::LoopBreak] });
    calls.push(Action::Parallel { branches: vec![vec![Action::Wait { millis: 1 }], vec![]] });
    calls.push(Action::TryCatch { body: vec![Action::Wait { millis: 1 }], catch: vec![] });
    let mut button = Node::new(Kind::Button);
    button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: calls });
    list.children.push(button);
    let pg = &mut p.pages[0];
    pg.state.push(Variable::new("pageCount", VarType::Integer, "0"));
    pg.drawer = true;
    pg.end_drawer = true;
    pg.fab = Some("add".into());
    pg.root = Node::new(Kind::ListView).kids(vec![list]);
    crate::schema::fill_sample(&mut p);
    p.test_parameters.push(crate::schema::KeyValue { key: "email".into(), value: "shared@example.com".into() });
    p
}

/// Every file of the exported project, in the order the code viewer lists them.
/// lib/app_events/app_events.dart: one class per app event and the event service, with
/// the names the original generates (generateAppEventsTemplate 0xf9dfbc, _generateAppEventClass
/// 0xf9e1ec, generateAppEventsHandlerTemplate 0xf9d01c). The service itself is the rebuild's own
/// code: the original imports it from its ff_commons package.
fn app_events_file(project: &Project) -> CodeFile {
    let mut t = String::from("// ignore_for_file: constant_identifier_names\nimport 'dart:async';\nimport 'package:flutter/material.dart';\nimport '/actions/action_blocks.dart' as action_blocks;\n");
    // Struct types the events carry ("import '/backend/schema/structs/index.dart';" in the
    // original); also exported so pages that trigger the events can build their data.
    for dt in project.data_types.iter().filter(|dt| project.app_events.iter().any(|e| e.data_type == dt.name)) {
        let path = format!("/backend/schema/structs/{}_struct.dart", snake(&dt.name));
        t.push_str(&format!("import '{path}';\nexport '{path}';\n"));
    }
    t.push('\n');
    t.push_str("/// Scope of where the event is being handled.\nenum FFAppEventScope { GLOBAL, LOCAL }\n\n");
    t.push_str("abstract class FFAppEvent {\n  const FFAppEvent({required this.scope, this.debugId, this.waitForCompletion = true, required this.timestamp});\n  final FFAppEventScope scope;\n  final String? debugId;\n  final bool waitForCompletion;\n  final DateTime timestamp;\n}\n\n");
    t.push_str("class FFAppEventService {\n  FFAppEventService._();\n  static final FFAppEventService instance = FFAppEventService._();\n  final StreamController<FFAppEvent> _localEvents = StreamController<FFAppEvent>.broadcast();\n  Stream<FFAppEvent> get localEventsStream => _localEvents.stream;\n\n  Future<void> triggerAppEvent(FFAppEvent event, {BuildContext? context}) async {\n    if (event.scope == FFAppEventScope.LOCAL) {\n      _localEvents.add(event);\n      return;\n    }\n    final handled = handleGlobalEvent(event, context);\n    if (event.waitForCompletion) {\n      await handled;\n    }\n  }\n}\n");
    let (_, blocks) = crate::actions::custom_code_names(project);
    let mut cases = String::new();
    for event in &project.app_events {
        let class = pascal(&event.name);
        let scope = if event.scope == "GLOBAL" { "GLOBAL" } else { "LOCAL" };
        // _generateAppEventClass 0xf9e1ec: optional description, typed data field
        // (nullable "T?" or "required this.data"), then the fixed super parameters.
        if !event.description.is_empty() { t.push_str(&format!("\n/// {}", event.description.replace('\n', " "))); }
        let (field, param) = if event.data_type.is_empty() { (String::new(), String::new()) } else {
            let ty = format!("{}Struct", pascal(&event.data_type));
            if event.nullable { (format!("  /// Structured data associated with {class}\n  final {ty}? data;\n"), "this.data, ".to_string()) }
            else { (format!("  /// Structured data associated with {class}\n  final {ty} data;\n"), "required this.data, ".to_string()) }
        };
        t.push_str(&format!("\nclass {class} extends FFAppEvent {{\n{field}  const {class}({{{param}super.debugId, super.waitForCompletion = true, required super.timestamp}}) : super(scope: FFAppEventScope.{scope});\n}}\n"));
        // _generateSingleEventHandler 0xf9d654: case, optional description comment, the
        // block call with `data: event.data` when the event has data, then return.
        if scope == "GLOBAL" {
            let handler = crate::actions::ident_public(&event.handler);
            let comment = if event.description.is_empty() { String::new() } else { format!("      // {}\n", event.description.replace('\n', " ")) };
            let call = if blocks.contains(&handler) && !event.handler.trim().is_empty() {
                let data = if event.data_type.is_empty() { "" } else { " data: event.data," };
                format!("      await action_blocks.{handler}(context,{data});\n")
            } else { String::new() };
            cases.push_str(&format!("    case {class}():\n{comment}{call}      return;\n"));
        }
    }
    t.push_str(&format!("\n/// Handles global events.\nFuture<void> handleGlobalEvent(FFAppEvent event, BuildContext? context) async {{\n  if (context == null) return;\n  switch (event) {{\n{cases}    default:\n      return;\n  }}\n}}\n"));
    CodeFile { path: "lib/app_events/app_events.dart".into(), text: t }
}

pub fn all_files(project: &Project) -> Vec<CodeFile> {
    let mut v = vec![main_file(project), app_state_file(project), theme_file(project), util_file(project), widgets_file(project)];
    if project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(uses_button_tab_bar) {
        v.push(CodeFile { path: "lib/flutter_flow/flutter_flow_button_tabbar.dart".into(), text: include_str!("flutter_flow_button_tabbar.dart").into() });
    }
    if project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(uses_focus_border) {
        v.push(CodeFile { path: "lib/flutter_flow/flutter_flow_focusable_action_detector.dart".into(), text: include_str!("flutter_flow_focusable_action_detector.dart").into() });
        v.push(CodeFile { path: "lib/flutter_flow/flutter_flow_styled_border.dart".into(), text: include_str!("flutter_flow_styled_border.dart").into() });
    }
    if project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(imports_scroll_direction) {
        v.push(CodeFile { path: "lib/flutter_flow/ff_builtin_enums.dart".into(), text: include_str!("ff_builtin_enums.dart").into() });
    }
    if project.pages.iter().map(|p| &p.root).chain(project.components.iter().map(|c| &c.root)).any(|root| uses_kind(root, Kind::PaginatedDataTable)) {
        v.push(CodeFile { path: "lib/flutter_flow/flutter_flow_data_table.dart".into(), text: include_str!("flutter_flow_data_table.dart").into() });
    }
    for p in &project.pages {
        v.push(page_file(project, p));
    }
    for c in &project.components {
        v.push(component_file(project, c));
    }
    for d in &project.data_types {
        v.push(struct_file(d));
    }
    // FlutterFlow's app constants (FFAppConstants.<name>), read by the project's custom code.
    if !project.constants.is_empty() {
        let mut c = String::from("import 'package:flutter/material.dart';\n\nabstract class FFAppConstants {\n");
        for k in &project.constants {
            let ty = if k.is_list { format!("List<{}>", k.ty.dart()) } else { k.ty.dart().to_string() };
            let value = if k.is_list {
                let items: Vec<String> = serde_json::from_str::<Vec<String>>(&k.default).unwrap_or_default().iter().map(|i| state_literal(k.ty, i)).collect();
                format!("[{}]", items.join(", "))
            } else { state_literal(k.ty, &k.default) };
            c.push_str(&format!("  static const {ty} {} = {value};\n", camel(&k.name)));
        }
        c.push_str("}\n");
        v.push(CodeFile { path: "lib/app_constants.dart".into(), text: c });
    }
    let (acts, blocks) = crate::actions::custom_code_names(project);
    let mut a = String::from("import 'package:flutter/material.dart';\n\n// Custom actions called from the action flows. Write their code here.\n");
    for file in project.custom_code.iter().filter(|f| f.category == "Actions" && crate::sources::source_error(f, &project.custom_code).is_none() && !f.exclude) {
        a.push_str(&format!("export '{}.dart';\n", snake(&file.name)));
    }
    for n in &acts {
        if project.custom_code.iter().any(|f| f.category == "Actions" && camel(&f.name) == *n) { continue; }
        a.push_str(&format!("\nFuture<dynamic> {n}(BuildContext context) async {{\n  // TODO: write this custom action\n  return null;\n}}\n"));
    }
    v.push(CodeFile { path: "lib/custom_code/actions/index.dart".into(), text: a });
    let mut b = String::from("import 'package:flutter/material.dart';\n\n// Action blocks: reusable groups of actions.\n");
    // Defined blocks: their parameters as named arguments and their actions as the body.
    for block in &project.action_blocks {
        let name = crate::actions::ident(&block.name);
        let params: String = block.params.iter().map(|v| {
            let ty = if v.is_list { format!("List<{}>", v.ty.dart()) } else { v.ty.dart().to_string() };
            format!("{ty}? {}, ", crate::actions::ident(&v.name))
        }).collect();
        let mut g = Gen { project, out: String::new(), uses_state: false };
        g.actions(1, &block.actions);
        if !block.description.trim().is_empty() { b.push_str(&format!("\n/// {}", block.description.trim().replace('\n', "\n/// "))); }
        b.push_str(&format!("\nFuture {name}(BuildContext context, {{{params}dynamic data}}) async {{\n{}}}\n", g.out));
    }
    for n in blocks.iter().filter(|n| !project.action_blocks.iter().any(|b| crate::actions::ident(&b.name) == **n)) {
        // Event handlers pass the event's data (addLocalAppEventHandlerCode 0x1134ec0,
        // _generateSingleEventHandler 0xf9d654: `data: event.data`).
        b.push_str(&format!("\nFuture {n}(BuildContext context, {{dynamic data}}) async {{\n  // TODO: the actions of this block\n}}\n"));
    }
    v.push(CodeFile { path: "lib/actions/action_blocks.dart".into(), text: b });
    v.push(app_events_file(project));
    v.push(crate::variable_sources::export_file(project));
    v.extend(crate::inspector_export::files(project));
    v.extend(crate::sources::export_files(project));
    v.extend(crate::schema::extra_files(project));
    v.extend(crate::localization::export_files(project));
    v.extend(crate::project_settings::extra_export_files(project));
    v.extend(crate::file_editor::export_files(project));
    for file in &mut v {if file.path == "lib/flutter_flow/flutter_flow_util.dart" {file.text.insert_str(0,"export '/app_events/app_events.dart';\nexport 'internationalization.dart';\nexport '/environment_values.dart';\nexport 'variable_sources.dart';\nexport 'inspector_runtime.dart';\nexport 'lat_lng.dart';\n");}}
    v.push(CodeFile { path: "lib/flutter_flow/lat_lng.dart".into(), text: crate::codegen_helpers::LAT_LNG_FILE.into() });
    for file in &mut v {
        if file.path.ends_with(".dart") && file.text.contains("OctoImage(") && !file.text.contains("package:octo_image/") {
            file.text = file.text.replacen("import 'package:flutter/material.dart';", "import 'package:flutter/material.dart';\nimport 'package:octo_image/octo_image.dart';\nimport 'package:flutter_blurhash/flutter_blurhash.dart';", 1);
        }
        if file.path.ends_with(".dart") && file.text.contains("CachedNetworkImageProvider(") && !file.text.contains("package:cached_network_image/") {
            file.text = file.text.replacen("import 'package:flutter/material.dart';", "import 'package:flutter/material.dart';\nimport 'package:cached_network_image/cached_network_image.dart';", 1);
        }
        if file.path.ends_with(".dart") && file.text.contains("CachedNetworkImage(") && !file.text.contains("package:cached_network_image/") {
            file.text = file.text.replacen("import 'package:flutter/material.dart';", "import 'package:flutter/material.dart';\nimport 'package:cached_network_image/cached_network_image.dart';", 1);
        }
        if file.path.ends_with(".dart") && file.text.contains("FontAwesomeIcons.") && !file.text.contains("package:font_awesome_flutter/") {
            file.text = file.text.replacen("import 'package:flutter/material.dart';", "import 'package:flutter/material.dart';\nimport 'package:font_awesome_flutter/font_awesome_flutter.dart';", 1);
        }
    }
    v.push(pubspec(project));
    // the original writes exactly this (0x3d57ce0): generated pages import more than each one uses. It also replaces
    // the `include: package:flutter_lints/...` that `flutter create` writes, which points at a package the
    // project doesn't depend on.
    v.push(CodeFile { path: "analysis_options.yaml".into(), text: "analyzer:\n  errors:\n    unused_import: ignore\n".into() });
    v
}

/// Write generated files, but keep any file changed since FlowCraft last wrote it (by the person or a coding agent):
/// what FlowCraft wrote is remembered in `.flowcraft/generated.json` (path → hash). Returns how many files were
/// written and which were kept.
pub fn write_generated(dir: &std::path::Path, files: &[CodeFile]) -> std::io::Result<(usize, Vec<String>)> {
    let bytes: Vec<_> = files.iter().map(|f| (f.path.as_str(),f.text.as_bytes())).collect();
    write_generated_bytes(dir,&bytes)
}

/// Image assets use the same edit protection as source files.
pub fn write_generated_bytes(dir: &std::path::Path, files: &[(&str,&[u8])]) -> std::io::Result<(usize, Vec<String>)> {
    let rec_path = dir.join(".flowcraft/generated.json");
    let mut rec: std::collections::BTreeMap<String, String> = std::fs::read_to_string(&rec_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut kept = vec![];
    let mut written = 0;
    for (relative,bytes) in files {
        let path = dir.join(relative);
        if let (Ok(cur), Some(last)) = (std::fs::read(&path), rec.get(*relative)) {
            if &crate::localrun::podfile_hash(&cur) != last && cur != *bytes {
                kept.push(relative.to_string());
                continue;
            }
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, bytes)?;
        rec.insert(relative.to_string(), crate::localrun::podfile_hash(bytes));
        written += 1;
    }
    if let Some(parent) = rec_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&rec_path, serde_json::to_string_pretty(&rec).unwrap_or_default())?;
    Ok((written, kept))
}

/// "Lock" one file someone changed: "Locking will overwrite the file with the version generated by FlutterFlow
/// Studio." (0x42850f0). It follows the builder again from then on.
pub fn lock_file(project: &Project, dir: &std::path::Path, path: &str) -> std::io::Result<()> {
    let files = all_files(project);
    let f = files.iter().find(|f| f.path == path).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, format!("{path} isn't generated by the builder")))?;
    let rec_path = dir.join(".flowcraft/generated.json");
    let mut rec: std::collections::BTreeMap<String, String> = std::fs::read_to_string(&rec_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    std::fs::write(dir.join(&f.path), &f.text)?;
    rec.insert(f.path.clone(), crate::localrun::podfile_hash(f.text.as_bytes()));
    std::fs::write(&rec_path, serde_json::to_string_pretty(&rec).unwrap_or_default())
}

/// Export, saying which files were kept because someone changed them.
pub fn export_report(project: &Project, dir: &std::path::Path) -> std::io::Result<(usize, Vec<String>)> {
    let name_errors = crate::document_names::project_errors(project);
    if !name_errors.is_empty() { return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, name_errors.join("\n"))); }
    let file_errors = crate::file_editor::project_errors(project);
    if !file_errors.is_empty() { return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, file_errors.join("\n"))); }
    let inspector_errors = crate::inspector::project_errors(project);
    if !inspector_errors.is_empty() {return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,inspector_errors.join("\n")));}
    if let Some(error) = crate::sources::cloud_package_error(project) {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, error));
    }
    let missing = crate::custom::project_errors(project);
    if !missing.is_empty() { return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, missing.join("\n"))); }
    for file in &project.custom_code {
        if let Some(error) = crate::sources::source_error(file, &project.custom_code) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("{}: {error}", file.name)));
        }
    }
    let files = all_files(project);
    let mut images = crate::media::export_files(project)?;
    if crate::inspector_export::uses_query(project,crate::inspector::QueryKind::Sqlite) {
        images.push(("assets/database.db".into(),std::fs::read(crate::settings::get(project,"sqlite.database",""))?));
    }
    let export_files = crate::file_editor::for_export(project, dir, &files);
    crate::file_editor::validate_export(&export_files)?;
    let (_, mut kept) = write_generated(dir, &export_files)?;
    let image_bytes: Vec<_> = images.iter().map(|(p,b)| (p.as_str(),b.as_slice())).collect();
    let (_, image_kept) = write_generated_bytes(dir,&image_bytes)?;
    kept.extend(image_kept);
    let preserved = crate::file_editor::preserve_kept(dir, &kept);
    crate::settings::patch_permissions(dir, &crate::settings::enabled_permissions(project));
    kept.extend(crate::platform_settings::patch(project, dir)?);
    crate::file_editor::restore_kept(preserved)?;
    crate::file_editor::finish_export(project, dir, &kept)?;
    let skills = crate::skills::sync_workspace(project, dir)?;
    Ok((files.len()+images.len()+skills, kept))
}

pub fn export(project: &Project, dir: &std::path::Path) -> std::io::Result<usize> {
    export_report(project, dir).map(|(count, _)| count)
}

/// One widget's exported code (for comparing with the original's "Copy Widget Code").
pub fn widget_code(project: &Project, node: &Node) -> String {
    let mut g = Gen { project, out: String::new(), uses_state: false };
    g.node(node, 0);
    g.out
}

#[cfg(test)]
mod widget_dump {
    use super::*;

    #[test]
    fn proxy_region_follows_the_continent() {
        assert_eq!(FF_CORS_PROXIES[proxy_region("America/New_York")].0, "americas");
        assert_eq!(FF_CORS_PROXIES[proxy_region("America/Sao_Paulo")].0, "americas");
        assert_eq!(FF_CORS_PROXIES[proxy_region("Australia/Sydney")].0, "asia");
        assert_eq!(FF_CORS_PROXIES[proxy_region("Asia/Tokyo")].0, "asia");
        assert_eq!(FF_CORS_PROXIES[proxy_region("Africa/Lagos")].0, "emea");
        assert_eq!(FF_CORS_PROXIES[proxy_region("Europe/Zurich")].0, "emea");
    }

    #[test]
    fn dump_default_widgets() {
        let project = Project::blank("Widgets");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/widget-code");
        std::fs::create_dir_all(&dir).unwrap();
        let all: Vec<Kind> = crate::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
        for kind in all {
            let node = Node::new(kind);
            std::fs::write(dir.join(format!("{}.dart", kind.label().replace(' ', ""))), widget_code(&project, &node)).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_dynamic_children_warn_beyond_three_levels() {
        let level = |kind: Kind, child: Option<Node>| {
            let mut n = Node::new(kind);
            n.inspector.dynamic = Some(Default::default());
            if let Some(c) = child { n.children.push(c); }
            n
        };
        let three = level(Kind::Flex, Some(level(Kind::Column, Some(level(Kind::Row, None)))));
        assert_eq!(crate::inspector::nested_dynamic_levels(&three), 3);
        let four = level(Kind::Flex, Some(three.clone()));
        let mut project = Project::blank("Nested");
        project.pages[0].root.children.push(three);
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(project.clone(), None);
        assert!(!app.issues().iter().any(|i| i.1.contains("has a lot of nested widgets")));
        project.pages[0].root.children = vec![four];
        app.open_project(project, None);
        assert!(app.issues().iter().any(|i| i.0 == 1 && i.1 == "Flex has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues."));
    }

    #[test]
    fn flex_exports_its_direction_like_the_original_generator() {
        let mut project = Project::blank("Flex");
        let mut flex = Node::new(Kind::Flex);
        flex.children.push(Node::new(Kind::Text));
        flex.props.spacing = 4.0;
        project.pages[0].root.children.push(flex.clone());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("Flex(\n") && source.contains("direction: Axis.vertical,") && source.contains("SizedBox(height: 4.0)"));
        flex.props.flex_horizontal = true;
        project.pages[0].root.children = vec![flex];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("direction: Axis.horizontal,") && source.contains("SizedBox(width: 4.0)"));
        assert!(balanced(&source));
        assert_eq!(Kind::Flex.label(), "Flex");
        assert!(crate::model::PALETTE.iter().any(|c| c.name == "Layout Elements" && c.kinds.last() == Some(&Kind::Flex)));
    }

    #[test]
    fn rich_text_is_made_of_spans_like_the_original() {
        // Default proto 0xee9eb4: seven RichTextSpan children made by _createFFText 0xeea46c.
        let rich = Node::new(Kind::RichText);
        assert_eq!(rich.props.style, "Body Medium");
        let texts: Vec<&str> = rich.children.iter().map(|c| c.props.text.as_str()).collect();
        assert_eq!(texts.concat(), "RichText allows for various styles and features to be customized within one set of text, such as bold, italics, and underline, unlike plain text.");
        assert!(rich.children.iter().all(|c| c.kind == Kind::RichTextSpan && c.props.style == "Body Medium"));
        assert!(rich.children[1].props.bold && rich.children[3].props.italic && rich.children[5].props.underline);
        assert_eq!(rich.children.iter().filter(|c| c.props.bold || c.props.italic || c.props.underline).count(), 3);
        assert_eq!(Node::new(Kind::RichTextSpan).props.text, "Hello World ");
        assert_eq!(Kind::RichTextSpan.label(), "RichTextSpan");
        assert!(!crate::model::PALETTE.iter().any(|c| c.kinds.contains(&Kind::RichTextSpan)));
        // shouldAddChildInternal 0xb9e500, shouldBeAdded 0xc8d4ac and allowedParents 0x121c778.
        assert!(rich.can_take(Kind::RichTextSpan) && !rich.can_take(Kind::Text));
        assert_eq!(rich.refusal(Kind::Text).as_deref(), Some("RichText does not accept children."));
        let column = Node::new(Kind::Column);
        assert_eq!(column.refusal(Kind::RichTextSpan).as_deref(), Some("Text span can not be added to other widgets."));
        assert!(column.can_take(Kind::Text));
    }

    #[test]
    fn rich_text_exports_like_the_original_generator() {
        let mut project = Project::blank("Rich");
        let mut rich = Node::new(Kind::RichText);
        rich.props.text_align = TextAlignment::Center;
        rich.props.max_lines = 2;
        rich.children[1] = rich.children[1].clone().on_tap(Action::NavigateBack);
        project.pages[0].root.children.push(rich);
        let source = page_file(&project, &project.pages[0]).text;
        // requiredImportsInternal 0x409edc, textWidgetCode 0x46e078, textSpanCodeBuild 0x46e2b4.
        assert!(source.contains("import 'package:flutter/gestures.dart';"));
        assert!(source.contains("RichText(\n") && source.contains("textScaler: MediaQuery.of(context).textScaler,"));
        assert!(source.contains("text: TextSpan(\n") && source.contains("children: ["));
        assert!(source.contains("text: 'bold',") && source.contains("fontWeight: FontWeight.w700"));
        assert!(source.contains("fontStyle: FontStyle.italic") && source.contains("decoration: TextDecoration.underline"));
        assert!(source.contains("mouseCursor: SystemMouseCursors.click,") && source.contains("recognizer: TapGestureRecognizer()..onTap = () async {"));
        assert_eq!(source.matches("recognizer:").count(), 1);
        assert!(source.contains("textAlign: TextAlign.center,") && source.contains("maxLines: 2,"));
        assert!(balanced(&source));
        project.pages[0].root.children.clear();
        assert!(!page_file(&project, &project.pages[0]).text.contains("gestures.dart"));
    }

    #[test]
    fn tab_bar_is_made_of_tabs_and_pages_like_the_original() {
        // FFTabBarClass.defaultProto 0xeee874, createDefaultTab 0xeeed80, createDefaultTabView 0xeeec98.
        let bar = Node::new(Kind::TabBar);
        assert_eq!(bar.children.len(), 6);
        let (tabs, pages) = crate::model::tab_bar_parts(&bar);
        assert_eq!(tabs.iter().map(|t| t.props.text.as_str()).collect::<Vec<_>>(), ["Tab 1", "Tab 2", "Tab 3"]);
        assert!(tabs.iter().all(|t| t.kind == Kind::Tab));
        assert!(pages.iter().all(|p| p.kind == Kind::PlaceholderWidget && p.children.len() == 1 && p.children[0].kind == Kind::Column));
        let t = &bar.props.tab_bar;
        assert_eq!((bar.props.color.clone(), bar.props.style.as_str()), (ColorRef::theme("Primary Text"), "Title Medium"));
        assert_eq!((t.unselected_label_color.clone(), t.indicator_color.clone()), (ColorRef::theme("Secondary Text"), ColorRef::theme("Primary")));
        assert_eq!((t.fill_color.clone(), t.idle_fill_color.clone()), (ColorRef::theme("Accent 1"), ColorRef::theme("Alternate")));
        assert_eq!((t.border_color.clone(), t.idle_border_color.clone()), (ColorRef::theme("Primary"), ColorRef::theme("Alternate")));
        assert_eq!((t.style, t.border_width, t.border_radius), (crate::model::TabBarStyle::Indicator, 2.0, 8.0));
        assert_eq!(Node::new(Kind::Tab).props.text, "Example Tab");
        assert!(Node::new(Kind::Tab).props.icon.is_empty());
        assert!(!crate::model::PALETTE.iter().any(|c| c.kinds.contains(&Kind::Tab)));
        // shouldAddChildInternal 0xb9eb1c and shouldBeAdded 0xc8d5b0.
        assert_eq!(bar.refusal(Kind::Text).as_deref(), Some("Add a tab in the \"Active Tab\" selector"));
        let mut root = Node::new(Kind::Column);
        root.children.push(bar.clone());
        let page = crate::model::tab_bar_parts(&root.children[0]).1[0].children[0].id;
        assert!(crate::model::nests_tab_bar(&root, page, &Node::new(Kind::TabBar)));
        assert!(!crate::model::nests_tab_bar(&root, page, &Node::new(Kind::Text)));
        assert!(!crate::model::nests_tab_bar(&root, root.id, &Node::new(Kind::TabBar)));
    }

    #[test]
    fn tab_bar_exports_like_the_original_generator() {
        let mut project = Project::blank("Tabs");
        let mut bar = Node::new(Kind::TabBar);
        bar.children[0].props.icon = "home".into();
        bar.children[2].props.icon = "star".into();
        bar.children[2].props.icon_inline = true;
        bar.children[2].props.padding = [0.0, 0.0, 8.0, 0.0];
        bar.children[4] = bar.children[4].clone().on_tap(Action::NavigateBack);
        bar.children[1].children[0].children.push(Node::new(Kind::Text));
        project.pages[0].root.children.push(bar.clone());
        let source = page_file(&project, &project.pages[0]).text;
        // TabBarCodeGen.internalGenerateCode 0x47ab14 and TabCodeGen 0x47a544.
        assert!(source.contains("DefaultTabController(\n") && source.contains("length: 3,") && source.contains("initialIndex: 0,"));
        assert!(source.contains("alignment: Alignment(0.0, 0),") && source.contains("child: TabBar(\n"));
        assert!(source.contains("labelColor: FlutterFlowTheme.of(context).primaryText,"));
        assert!(source.contains("unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,"));
        assert!(source.contains("labelStyle: FlutterFlowTheme.of(context).titleMedium,") && source.contains("unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium,"));
        assert!(source.contains("indicatorColor: FlutterFlowTheme.of(context).primary,") && !source.contains("indicatorWeight"));
        assert!(source.contains("text: 'Tab 1',") && source.contains("icon: Icon(Icons.home, size: 24.0),"));
        assert!(source.contains("mainAxisAlignment: MainAxisAlignment.center,") && source.contains("Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 8.0, 0.0), child: Icon(Icons.star, size: 24.0)),") && source.contains("Tab(text: 'Tab 2',),"));
        assert!(source.contains("onTap: (i) async {") && source.contains("][i]();"));
        assert!(source.contains("child: TabBarView(") && source.contains("Expanded("));
        assert!(!source.contains("NeverScrollableScrollPhysics") && !source.contains("flutter_flow_button_tabbar.dart"));
        assert!(source.find("child: TabBar(").unwrap() < source.find("child: TabBarView(").unwrap());
        assert!(balanced(&source));
        bar.props.tab_bar.style = crate::model::TabBarStyle::ToggleButton;
        bar.props.tab_bar.at_bottom = true;
        bar.props.tab_bar.prevent_swipe = true;
        bar.props.tab_bar.initial_index = 7;
        project.pages[0].root.children = vec![bar];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("import '/flutter_flow/flutter_flow_button_tabbar.dart';") && source.contains("child: FlutterFlowButtonTabBar(") && source.contains("useToggleButtonStyle: true,"));
        assert!(source.contains("backgroundColor: FlutterFlowTheme.of(context).accent1,") && source.contains("unselectedBorderColor: FlutterFlowTheme.of(context).alternate,"));
        assert!(source.contains("borderWidth: 2.0,") && source.contains("borderRadius: 8.0,") && source.contains("physics: const NeverScrollableScrollPhysics(),"));
        assert!(source.contains("initialIndex: 2,"));
        assert!(source.find("child: TabBarView(").unwrap() < source.find("child: FlutterFlowButtonTabBar(").unwrap());
        assert!(balanced(&source));
        assert!(all_files(&project).iter().any(|f| f.path == "lib/flutter_flow/flutter_flow_button_tabbar.dart"));
    }

    #[test]
    fn tab_bar_rules_follow_the_original() {
        let mut project = Project::blank("Tab rules");
        let mut bar = Node::new(Kind::TabBar);
        bar.props.tab_bar.keep_alive = true;
        let bar_id = bar.id;
        let (second_tab, first_page) = (bar.children[2].id, bar.children[1].id);
        project.pages[0].root.children.push(bar);
        let source = page_file(&project, &project.pages[0]).text;
        // shouldWrapInKeepAliveWidget 0x18d9e8 / wrapInKeepAliveWidget 0x18d980.
        assert_eq!(source.matches("KeepAliveWidgetWrapper(").count(), 3);
        assert!(source.contains("builder: (context) =>") && balanced(&source));
        assert!(util_file(&project).text.contains("class KeepAliveWidgetWrapper extends StatefulWidget"));
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(project, None);
        // deleteChild 0xba12fc: a page alone can't go; a tab takes its page with it.
        app.selected = Some(first_page);
        app.delete_selected();
        assert_eq!(app.root().unwrap().find(bar_id).unwrap().children.len(), 6);
        app.selected = Some(second_tab);
        app.delete_selected();
        let bar = app.root().unwrap().find(bar_id).unwrap();
        assert_eq!(bar.children.len(), 4);
        assert_eq!(crate::model::tab_bar_parts(bar).0.iter().map(|t| t.props.text.as_str()).collect::<Vec<_>>(), ["Tab 1", "Tab 3"]);
        let last = bar.children[2].id;
        app.selected = Some(last);
        app.delete_selected();
        let only = app.root().unwrap().find(bar_id).unwrap().children[0].id;
        app.selected = Some(only);
        app.delete_selected();
        assert_eq!(app.root().unwrap().find(bar_id).unwrap().children.len(), 2);
        assert!(!app.issues().iter().any(|i| i.1.starts_with("TabBar")));
        // projectErrorsInternal 0x4e4544.
        app.root_mut().unwrap().find_mut(bar_id).unwrap().children.swap(0, 1);
        assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "TabBar is improperly configured. You may need to delete and rebuild it."));
        app.root_mut().unwrap().find_mut(bar_id).unwrap().children.clear();
        assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "TabBar has no tabs"));
    }

    #[test]
    fn data_table_is_made_of_headers_and_cells_like_the_original() {
        // createDefaultChildren 0xee8d70, _createDefaultHeader 0xd06f70, _createDefaultDataRowCell 0xd06dbc.
        let mut table = Node::new(Kind::PaginatedDataTable);
        let (headers, cells) = crate::model::data_table_parts(&table);
        assert!(headers.iter().all(|h| h.kind == Kind::DataTableHeader && h.children.len() == 1 && h.children[0].props.style == "Label Large"));
        assert_eq!(headers.iter().map(|h| h.children[0].props.text.as_str()).collect::<Vec<_>>(), ["Edit Header 1", "Edit Header 2", "Edit Header 3"]);
        assert_eq!(cells.iter().map(|c| (c.props.text.as_str(), c.props.style.as_str())).collect::<Vec<_>>(), [("Edit Column 1", "Body Medium"), ("Edit Column 2", "Body Medium"), ("Edit Column 3", "Body Medium")]);
        // defaultProto 0xee8874.
        let t = &table.props.data_table;
        assert_eq!((t.heading_row_color.clone(), t.row_color.clone(), t.alternate_row_color.clone(), t.sort_icon_color.clone()),
            (ColorRef::theme("Primary"), ColorRef::theme("Secondary Background"), ColorRef::theme("Primary Background"), ColorRef::theme("Primary")));
        assert!(t.add_horizontal_dividers && !t.add_bottom_divider && t.hide_default_dividers && !t.add_vertical_dividers);
        assert_eq!(t.builder_rows, 4);
        // shouldAddChildInternal 0xb9e4d4.
        assert_eq!(table.refusal(Kind::Text).as_deref(), Some("Cannot add a widget directly to the Paginated Data Table widget."));
        assert!(!Node::new(Kind::Column).can_take(Kind::DataTableHeader));
        crate::extra::resize_table_columns(&mut table, 4);
        let (headers, cells) = crate::model::data_table_parts(&table);
        assert_eq!((headers.len(), cells.len()), (4, 4));
        assert_eq!(headers[3].children[0].props.text, "Edit Header 4");
        crate::extra::resize_table_columns(&mut table, 2);
        assert_eq!(table.children.len(), 4);
    }

    #[test]
    fn data_table_exports_its_headers_and_cells() {
        let mut project = Project::blank("Table");
        let mut table = Node::new(Kind::PaginatedDataTable);
        table.children[0].props.sortable = true;
        table.children[1].props.width_mode = SizeMode::Fixed;
        table.children[1].props.width = 120.0;
        table.props.data_table.selectable = true;
        let header = table.children[2].id;
        project.pages[0].root.children.push(table);
        let source = page_file(&project, &project.pages[0]).text;
        // PaginatedDataTableCodeGen.internalGenerateCode 0x464bc0 and the column closure 0x4672c4.
        assert!(source.contains("FlutterFlowDataTable<dynamic>(\n") && source.contains("columnsBuilder: (onSortChanged) => [") && source.contains("DataColumn2(\n") && source.contains("'Edit Header 1'") && source.contains("labelLarge"));
        assert!(source.contains("label: DefaultTextStyle.merge(") && source.contains("softWrap: true,"));
        assert!(source.contains("onSort: onSortChanged,") && source.contains("fixedWidth: 120.0,"));
        assert!(source.contains("dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(") && source.contains("'Edit Column 3'") && source.contains("bodyMedium"));
        assert!(source.contains("].map((c) => DataCell(c)).toList(),"));
        assert!(source.contains("color: MaterialStateProperty.all(index % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),"));
        assert!(source.contains("headingRowColor: FlutterFlowTheme.of(context).primary,") && source.contains("selectable: true,"));
        assert!(source.contains("import '/flutter_flow/flutter_flow_data_table.dart';") && source.contains("FlutterFlowDataTableController<dynamic>> _ffDataTableControllers = {};"));
        assert!(balanced(&source));
        assert!(all_files(&project).iter().any(|f| f.path == "lib/flutter_flow/flutter_flow_data_table.dart"));
        // deleteChild 0xba0ce4: headers and cells stay.
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(project, None);
        app.selected = Some(header);
        app.delete_selected();
        assert!(app.root().unwrap().find(header).is_some());
    }

    #[test]
    fn data_table_columns_can_follow_a_variable_like_the_original() {
        // areDataTableColumnsDynamic 0x3f7c00: "Number of Columns" set from a variable.
        let mut project = Project::blank("Columns");
        project.app_state.push(crate::model::Variable::new("columnCount", crate::model::VarType::Integer, "5"));
        let mut table = Node::new(Kind::PaginatedDataTable);
        let table_id = table.id;
        assert!(!crate::model::data_table_columns_dynamic(&table));
        assert_eq!(crate::bindings::field(Kind::PaginatedDataTable, "Number of Columns"), Some(("num_columns", crate::model::VarType::Integer)));
        let mut count = crate::bindings::Binding::new(crate::bindings::Source::AppState, "columnCount");
        count.ty = Some(crate::model::VarType::Integer);
        table.props.bindings.insert("num_columns".into(), count);
        assert!(crate::model::data_table_columns_dynamic(&table));
        let mut index = crate::bindings::Binding::new(crate::bindings::Source::WidgetState, &format!("{table_id}:_DynamicColumnIndex_"));
        index.ty = Some(crate::model::VarType::String);
        index.operation = "To String".into();
        let label_id = table.children[0].children[0].id;
        table.children[0].children[0].props.bindings.insert("text".into(), index.clone());
        table.children.iter_mut().find(|c| c.kind != Kind::DataTableHeader).unwrap().props.bindings.insert("text".into(), index);
        project.pages[0].root.children.push(table);
        let outside = Node::new(Kind::Text);
        let outside_id = outside.id;
        project.pages[0].root.children.push(outside);
        let source = page_file(&project, &project.pages[0]).text;
        // 0x464bc0: List.generate(<count>, (columnIndex) => …) for the headers and the cells, from
        // the first header and cell only; stateVarCode 0x3ebac0 reads `columnIndex`.
        assert!(source.contains("columnsBuilder: (onSortChanged) => List.generate(\n"), "{source}");
        assert!(source.contains("(columnIndex) => DataColumn2(") && source.contains("cells: List.generate(") && source.contains("(columnIndex) => DataCell("));
        assert!(source.contains(").toInt(),"));
        assert!(!source.contains("'Edit Header 2'") && !source.contains("'Edit Column 2'") && !source.contains(".map((c) => DataCell(c))"));
        assert!(source.matches("columnIndex").count() >= 4);
        assert!(balanced(&source));
        // canAccessStateVariable 0x3feb34: "Dynamic Column Index" inside the table only.
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(project, None);
        let name = format!("{table_id}:_DynamicColumnIndex_");
        app.selected = Some(label_id);
        assert!(crate::inspector::scoped_choices(&app).iter().any(|c| c.binding.name == name && c.ty == crate::model::VarType::Integer));
        app.selected = Some(outside_id);
        assert!(!crate::inspector::scoped_choices(&app).iter().any(|c| c.binding.name == name));
        // Builder 0xb6b608: "UI Builder Number of Columns", else the variable's value, else 4.
        let mut t = crate::model::DataTableSettings::default();
        assert_eq!(crate::model::builder_column_count(&t), 4);
        t.variable_columns = Some(5);
        assert_eq!(crate::model::builder_column_count(&t), 5);
        t.builder_columns = Some(2);
        assert_eq!(crate::model::builder_column_count(&t), 2);
        let table = app.root().unwrap().find(table_id).unwrap().clone();
        let resolved = crate::bindings::resolve(&table.props, &crate::render::Runtime::default());
        assert!(resolved.data_table.columns_dynamic && resolved.bindings.is_empty());
        // Each repeated header carries its column's index.
        let second = crate::inspector::bind_column(&table.children[0], table_id, 1);
        let b = &second.children[0].props.bindings["text"];
        assert_eq!(b.source, crate::bindings::Source::Sample);
        assert_eq!(b.args["value"].value, "1");
        // Unbound: the static columns and no column index.
        let mut fixed = Project::blank("Fixed");
        fixed.pages[0].root.children.push(Node::new(Kind::PaginatedDataTable));
        let fixed_source = page_file(&fixed, &fixed.pages[0]).text;
        assert!(fixed_source.contains("columnsBuilder: (onSortChanged) => [") && !fixed_source.contains("columnIndex"));
    }

    #[test]
    fn shader_widgets_export_like_the_original() {
        let mut project = Project::blank("Shaders");
        let mut wrapper = Node::new(Kind::ShaderWrapper);
        assert!(Kind::ShaderWrapper.is_single_child() && wrapper.children.is_empty());
        assert_eq!(wrapper.props.shader.preset, "RIPPLE");
        let mut text = Node::new(Kind::Text);
        text.props.text = "Shaded".into();
        wrapper.children.push(text);
        let fill = Node::new(Kind::ShaderFill);
        assert_eq!((fill.props.width, fill.props.height, fill.props.shader.preset.as_str(), fill.props.shader.cache), (200.0, 200.0, "GRITTY_GRADIENT", Some(true)));
        let mut tappable = Node::new(Kind::ShaderWrapper);
        tappable.props.shader.preset = "TAPPABLE_BURN".into();
        tappable.props.shader.interactive = Some(false);
        tappable.props.shader.animation_mode = crate::shaders::AnimationMode::Implicit;
        tappable.props.shader.time = 0.5;
        project.pages[0].root.children = vec![wrapper, fill, tappable];
        let source = page_file(&project, &project.pages[0]).text;
        // 0x47421c / 0x47175c / 0x471434 and the property helpers.
        assert!(source.contains("RippleShaderWrap(\n") && source.contains("animationMode: ShaderAnimationMode.continuous,") && source.contains("'Shaded'"), "{source}");
        assert!(source.contains("params: ShaderParams(values: {'frequency': 1.5,") && source.contains("'gradientAngle': 110.41") && source.contains("'bgColor': Color(0xFF202329)"));
        assert!(source.contains("LayoutBuilder(\n") && source.contains("return GrittyGradientShaderFill(") && source.contains("width: 200.0,") && source.contains("cache: true,"));
        assert!(source.contains("TappableBurnShaderWrap(") && source.contains("interactive: false,") && source.contains("time: 0.50,") && source.contains("child: Container(),"));
        assert!(source.contains("import 'package:material_palette/material_palette.dart';"));
        assert!(balanced(&source));
        assert!(pubspec(&project).text.contains("material_palette: ^1.5.0"));
        // Shader Animation (0x113b7dc, 0x49ecb0, 0x470f4c).
        let target = project.pages[0].root.children[0].id;
        let mut reset = crate::actions::new_call(crate::actions::def("shader_animation").unwrap());
        reset.params.insert("widget".into(), target.to_string());
        reset.params.insert("action".into(), "Reset Shader Animation".into());
        project.pages[0].root.children[2].flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(reset)] });
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains(&format!("animationMode: (_ffShaderAnimRunning['{target}'] ?? false) ? ShaderAnimationMode.continuous : ShaderAnimationMode.implicit,")), "{source}");
        assert!(source.contains(&format!("safeSetState(() => _ffShaderAnimRunning['{target}'] = false);")) && source.contains("SchedulerBinding.instance.addPostFrameCallback((_) {"));
        assert!(source.contains("final Map<String, bool> _ffShaderAnimRunning = {};"));
        // 0x113b7dc: START -> true, STOP -> false, an unset type -> true like START.
        let line_for = |action: &str| {
            let mut call = crate::actions::new_call(crate::actions::def("shader_animation").unwrap());
            call.params.insert("widget".into(), target.to_string());
            call.params.insert("action".into(), action.into());
            crate::actions::dart_lines(&call, &project).join("\n")
        };
        assert_eq!(line_for("Start Shader Animation"), format!("safeSetState(() => _ffShaderAnimRunning['{target}'] = true);"));
        assert_eq!(line_for("Stop Shader Animation"), format!("safeSetState(() => _ffShaderAnimRunning['{target}'] = false);"));
        assert_eq!(line_for(""), line_for("Start Shader Animation"));
        assert!(balanced(&source));
    }

    #[test]
    fn gradient_and_auto_size_text_follow_the_original() {
        // textCodeBuild 0x41c35c, kTextLinearGradientTemplates 0xe2a4e0, packages 0x40c4a0.
        let mut project = Project::blank("Gradient");
        let mut gradient = Node::new(Kind::Text);
        gradient.props.text_gradient = Some(crate::model::TextGradient::default());
        gradient.props.max_lines = 2;
        let mut radial = Node::new(Kind::Text);
        radial.props.text_gradient = Some(crate::model::TextGradient { radial: true, radius: 0.5, ..Default::default() });
        let mut auto = Node::new(Kind::Text);
        auto.props.auto_size = true;
        auto.props.min_font_size = Some(10.0);
        auto.props.text_animation = Some(crate::model::TextAnimation::default());
        // 0xe2a0f0: switching the gradient on turns Auto Size off and sets the radius to 1.0.
        let mut switched = Props::default();
        switched.auto_size = true;
        crate::model::set_text_gradient(&mut switched, true);
        assert!(!switched.auto_size && switched.text_gradient.as_ref().is_some_and(|g| g.radius == 1.0 && g.direction == crate::model::GradientDirection::Ltr && !g.radial));
        crate::model::set_text_gradient(&mut switched, false);
        assert!(switched.text_gradient.is_none());
        let mut radius = Node::new(Kind::Text);
        radius.props.text_gradient = Some(crate::model::TextGradient { radial: true, radius: 1.25, ..Default::default() });
        project.pages[0].root.children = vec![gradient, radial, auto, radius];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("GradientText('") && source.contains("colors: [FlutterFlowTheme.of(context).primary,FlutterFlowTheme.of(context).secondary],"), "{source}");
        assert!(source.contains("gradientDirection: GradientDirection.ltr,") && source.contains("gradientType: GradientType.linear,") && !source.contains("maxLines: 2,"));
        assert!(source.contains("gradientType: GradientType.radial,") && source.contains("radius: 0.5,") && source.contains("radius: 1.25,"));
        assert!(source.contains("AutoSizeText('") && source.contains("minFontSize: 10.0,") && !source.contains("AnimatedDefaultTextStyle("));
        assert!(source.contains("import 'package:auto_size_text/auto_size_text.dart';") && source.contains("import 'package:simple_gradient_text/simple_gradient_text.dart';"));
        assert!(balanced(&source));
        let spec = pubspec(&project).text;
        assert!(spec.contains("auto_size_text: 3.0.0") && spec.contains("simple_gradient_text: ^1.3.0"));
    }

    #[test]
    fn text_overflow_follows_the_original() {
        // _maybeOverflowReplacementCode 0x41d310: nothing when Unset, else overflow: TextOverflow.<x>,
        let mut project = Project::blank("Overflow");
        let mut plain = Node::new(Kind::Text);
        plain.props.text = "Plain".into();
        project.pages[0].root.children = vec![plain.clone()];
        assert!(!page_file(&project, &project.pages[0]).text.contains("overflow: TextOverflow"));
        for (mode, dart) in [(crate::model::TextOverflowMode::Clip, "TextOverflow.clip"), (crate::model::TextOverflowMode::Ellipsis, "TextOverflow.ellipsis"),
            (crate::model::TextOverflowMode::Fade, "TextOverflow.fade"), (crate::model::TextOverflowMode::Visible, "TextOverflow.visible")] {
            let mut text = plain.clone();
            text.props.text_overflow = Some(mode);
            project.pages[0].root.children = vec![text];
            let source = page_file(&project, &project.pages[0]).text;
            assert!(source.contains(&format!("overflow: {dart},")), "{source}");
            assert!(balanced(&source));
        }
    }

    #[test]
    fn animated_text_follows_the_original() {
        // 0xe29fb8: 600 ms when switched on; 0x41ccc4: AnimatedDefaultTextStyle, curve only when set.
        assert_eq!(crate::model::TextAnimation::default().duration_ms, 600.0);
        let mut project = Project::blank("Animate");
        let mut text = Node::new(Kind::Text);
        text.props.text = "Moving".into();
        text.props.text_animation = Some(crate::model::TextAnimation::default());
        project.pages[0].root.children.push(text.clone());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("AnimatedDefaultTextStyle(\n") && source.contains("duration: Duration(milliseconds: 600),") && !source.contains("curve: Curves."), "{source}");
        assert!(balanced(&source));
        text.props.text_animation.as_mut().unwrap().curve = Some("Ease In Out".into());
        text.props.selectable = true;
        project.pages[0].root.children = vec![text];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("curve: Curves.easeInOut,") && source.contains("SelectionArea(child:"));
        assert!(balanced(&source));
    }

    #[test]
    fn semantic_widget_warnings_follow_the_original() {
        let mut project = Project::blank("Semantics");
        let mut boxed = Node::new(Kind::Container).on_tap(Action::ShowSnackBar { message: "hi".into(), millis: 4000 });
        boxed.name = "Card".into();
        let button = Node::new(Kind::Button).on_tap(Action::ShowSnackBar { message: "hi".into(), millis: 4000 });
        assert!(crate::inspector::missing_semantic_label_warning(&project, &boxed).is_none());
        project.settings.insert(crate::inspector::SEMANTIC_WARNINGS.into(), "true".into());
        assert_eq!(crate::inspector::missing_semantic_label_warning(&project, &boxed).as_deref(),
            Some("Card has an action set but does not have a semantic label, which means accessibility settings will not properly work with this widget."));
        assert!(crate::inspector::missing_semantic_label_warning(&project, &button).is_none());
        boxed.inspector.semantic_label = "Open the card".into();
        assert!(crate::inspector::missing_semantic_label_warning(&project, &boxed).is_none());
    }

    #[test]
    fn radio_focus_border_follows_the_original() {
        let mut project = Project::blank("Radio");
        let mut radio = Node::new(Kind::RadioButton);
        radio.flows.push(ActionFlow { trigger: Trigger::OnChanged, actions: vec![Action::ShowSnackBar { message: "picked".into(), millis: 4000 }] });
        let mut focus = crate::inspector::FocusBorder::default();
        focus.show = true;
        focus.width = Some(2.0);
        focus.color = ColorRef::theme("Primary");
        focus.padding = 4.0;
        radio.inspector.focus_border = Some(focus);
        project.pages[0].root.children = vec![radio.clone()];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("focusBorder: Border.all(color: FlutterFlowTheme.of(context).primary, width: 2.0), focusBorderRadius: BorderRadius.circular(0.0), focusBorderPadding: EdgeInsets.all(4.0), showBorderAroundRadioButtonAndText: false,"), "{source}");
        assert!(!source.contains("FFFocusIndicator("));
        radio.inspector.focus_border.as_mut().unwrap().border_text = true;
        project.pages[0].root.children = vec![radio];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("focusBorderPadding: EdgeInsets.all(4.0), textStyle:") && !source.contains("showBorderAroundRadioButtonAndText"), "{source}");
    }

    #[test]
    fn password_icon_follows_the_original() {
        // decorationFromProp 0x47f494 and the focus indicator at 0x4805f8.
        let mut project = Project::blank("Password");
        let mut field = Node::new(Kind::TextField);
        field.props.obscure = true;
        field.props.password_toggle = true;
        field.props.password_icon_traversal = false;
        let id = field.id;
        project.pages[0].root.children = vec![field.clone()];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains(&format!("obscureText: !(_ffValues['{id}_visibility'] as bool? ?? false),")), "{source}");
        assert!(source.contains("suffixIcon: InkWell(") && source.contains("focusNode: FocusNode(skipTraversal: !(false)),"));
        assert!(source.contains("? Icons.visibility_outlined : Icons.visibility_off_outlined,"));
        assert!(!crate::inspector::allow_focus_border(&field));
        // With keyboard traversal the icon may take a focus border.
        field.props.password_icon_traversal = true;
        assert!(crate::inspector::allow_focus_border(&field));
        let mut focus = crate::inspector::FocusBorder::default();
        focus.show = true;
        focus.width = Some(2.0);
        focus.color = ColorRef::theme("Primary");
        field.inspector.focus_border = Some(focus);
        project.pages[0].root.children = vec![field];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("suffixIcon: FFFocusIndicator(") && !source.contains("suffixIcon: InkWell("), "{source}");
        assert!(source.contains("import '/flutter_flow/flutter_flow_focusable_action_detector.dart';") || source.contains("flutter_flow_focusable_action_detector"));
        assert!(balanced(&source));
    }

    #[test]
    fn focus_border_follows_the_original() {
        // allowFocusBorderConfig 0x13f6d94, wrapWithFocusIndicator 0x1fb460, generateFocusBorderProps
        // 0x1fb7e4, _misconfiguredFocusBorderErrors 0x13f5db4.
        let mut button = Node::new(Kind::Container);
        assert!(!crate::inspector::allow_focus_border(&button));
        button.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Hi".into(), millis: 4000 }] });
        assert!(crate::inspector::allow_focus_border(&button));
        let mut drop = Node::new(Kind::DropDown);
        drop.flows = button.flows.clone();
        assert!(!crate::inspector::allow_focus_border(&drop));
        button.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, ..Default::default() });
        assert_eq!(crate::inspector::focus_border_errors(&button), ["Focus border width is not set", "Focus border color is not set"]);
        let mut dashed = button.clone();
        dashed.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), radius: 8.0,
            style: crate::inspector::FocusBorderStyle::Dashed, dash_length: Some(4.0), dash_gap: Some(4.0), padding: 2.0, border_text: false });
        assert!(crate::inspector::focus_border_errors(&dashed).is_empty());
        let mut solid = button.clone();
        solid.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(1.5), color: ColorRef::theme("Primary"), ..Default::default() });
        let mut project = Project::blank("Focus");
        project.pages[0].root.children = vec![dashed, solid];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("FFFocusIndicator(\n") && source.contains("onTap: () async {"), "{source}");
        assert!(source.contains("border: FlutterFlowStyledBorder(side: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), style: FlutterFlowDashStyle.dashed, dashLength: 4.0, dashGap: 4.0),"));
        assert!(source.contains("border: Border.all(color: FlutterFlowTheme.of(context).primary, width: 1.5),") && source.contains("borderRadius: BorderRadius.circular(8.0),") && source.contains("padding: EdgeInsets.all(2.0),"));
        assert!(source.contains("import '/flutter_flow/flutter_flow_focusable_action_detector.dart';"));
        assert!(balanced(&source));
        assert!(all_files(&project).iter().any(|f| f.path == "lib/flutter_flow/flutter_flow_styled_border.dart"));
        // ButtonCodeGen 0x41f93c: a button with a focus border sits in an FFFocusIndicator without callbacks.
        let mut focused_button = Node::new(Kind::Button);
        focused_button.flows = button.flows.clone();
        focused_button.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), ..Default::default() });
        assert!(crate::inspector::allow_focus_border(&focused_button));
        project.pages[0].root.children = vec![focused_button];
        let source = page_file(&project, &project.pages[0]).text;
        let wrapper = &source[source.find("FFFocusIndicator(").unwrap()..];
        assert!(!wrapper[..wrapper.find("child:").unwrap()].contains("onTap"), "{source}");
        assert!(balanced(&source));
        // wrapInFocusTraversalWidget 0x1faad4 and wrapInDisabledState 0x18b50c.
        let mut ordered = button.clone();
        ordered.inspector.focus_border = None;
        ordered.inspector.focus_order = Some(2.0);
        ordered.inspector.focus_traversal_group = true;
        ordered.inspector.exclude_focus = true;
        let mut zero = button.clone();
        zero.inspector.focus_order = Some(0.0);
        project.pages[0].root.children = vec![ordered, zero];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("FocusTraversalOrder(order: NumericFocusOrder(2.0), child:") && source.matches("FocusTraversalOrder(").count() == 1, "{source}");
        assert!(source.contains("FocusTraversalGroup(policy: OrderedTraversalPolicy(), child:"));
        assert!(source.contains("ExcludeFocus(excluding: true, child: Semantics(enabled: !(true), child:"));
        assert!(balanced(&source));
        // textSpanCodeBuild 0x46e2b4: a tappable span with a focus border becomes a WidgetSpan.
        let mut rich = Node::new(Kind::RichText);
        let span = rich.children.iter_mut().find(|c| c.kind == Kind::RichTextSpan).unwrap();
        span.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Span".into(), millis: 4000 }] });
        span.inspector.focus_border = Some(crate::inspector::FocusBorder { show: true, width: Some(2.0), color: ColorRef::theme("Primary"), ..Default::default() });
        project.pages[0].root.children = vec![rich];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("WidgetSpan(") && source.contains("alignment: PlaceholderAlignment.baseline,") && source.contains("child: FFFocusIndicator("), "{source}");
        assert!(balanced(&source));
    }

    #[test]
    fn selectable_rich_text_follows_the_original() {
        // 0x46df44: with Enable Text Selection the RichText registers with the SelectionArea.
        let mut project = Project::blank("Rich");
        project.pages[0].root.children.push(Node::new(Kind::RichText));
        let plain = page_file(&project, &project.pages[0]).text;
        assert!(!plain.contains("selectionRegistrar"));
        project.settings.insert("app.text_selection".into(), "true".into());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("final selectionRegistrar = SelectionContainer.maybeOf(context);") && source.contains("final richText = RichText("), "{source}");
        assert!(source.contains("selectionRegistrar: selectionRegistrar,") && source.contains("return MouseRegion(") && source.contains("child: richText,"));
        assert!(balanced(&source));
    }

    #[test]
    fn selectable_text_follows_the_original() {
        // textCodeBuild 0x41c35c / projectErrorsInternal 0x4e4800 / _wrapPageInSelectionAreaCode 0xf81834.
        let mut project = Project::blank("Select");
        let mut text = Node::new(Kind::Text);
        text.props.text = "Copy me".into();
        text.props.selectable = true;
        project.pages[0].root.children.push(text.clone());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("SelectionArea(child:\n") && source.contains("'Copy me'"), "{source}");
        assert!(balanced(&source));
        project.settings.insert("app.text_selection".into(), "true".into());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(!source.contains("SelectionArea(child:"));
        assert!(all_files(&project).iter().any(|f| f.text.contains("SelectionArea(child: HomePageWidget())")));
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut tapped = text;
        tapped.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Hi".into(), millis: 4000 }] });
        project.pages[0].root.children = vec![tapped];
        app.open_project(project, None);
        assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "Text widget cannot have actions when selectable."));
    }

    #[test]
    fn custom_shaders_export_like_the_original() {
        // _generateCustomCode 0x473f74 / 0x46ffd8, generateCustomUniformsCode 0x47034c.
        let mut project = Project::blank("Custom shaders");
        let mut wrap = Node::new(Kind::ShaderWrapper);
        wrap.props.shader.custom = true;
        wrap.props.shader.asset = "/tmp/glow.frag".into();
        wrap.props.shader.uniforms = vec![0.5, 2.0];
        let mut fill = Node::new(Kind::ShaderFill);
        fill.props.shader.custom = true;
        fill.props.shader.asset = "/tmp/glow.frag".into();
        fill.props.shader.uniforms = vec![1.5];
        project.pages[0].root.children = vec![wrap, fill];
        let source = page_file(&project, &project.pages[0]).text;
        let path = crate::media::export_path("/tmp/glow.frag");
        assert!(path.starts_with("assets/shaders/glow_") && path.ends_with(".frag"));
        assert!(source.contains("ShaderWrap(") && source.contains(&format!("shaderPath: '{path}',")), "{source}");
        assert!(source.contains("..setFloat(time)") && source.contains("..setFloat(0.5)") && source.contains("..setFloat(2.0);"));
        assert!(source.contains("return ShaderFill(") && source.contains("var idx = 0;") && source.contains("shader.setFloat(idx++, time);") && source.contains("shader.setFloat(idx++, 1.5);"));
        assert!(!source.contains("params: ShaderParams("));
        assert!(balanced(&source));
        let spec = pubspec(&project).text;
        assert!(spec.contains("  shaders:\n") && spec.contains(&format!("    - {path}")));
    }

    #[test]
    fn saved_data_tables_become_headers_and_cells() {
        let mut project = Project::blank("Old table");
        let mut table = Node::new(Kind::PaginatedDataTable);
        table.children.clear();
        table.props.options = vec!["Name".into(), "Role".into()];
        project.pages[0].root.children.push(table);
        crate::extra::upgrade_data_tables(&mut project);
        let table = &project.pages[0].root.children[0];
        let (headers, cells) = crate::model::data_table_parts(table);
        assert_eq!(headers.iter().map(|h| h.children[0].props.text.as_str()).collect::<Vec<_>>(), ["Name", "Role"]);
        assert_eq!(cells.len(), 2);
    }

    #[test]
    fn slidable_list_tile_follows_the_original() {
        // FFSlidableListTileClass.defaultProto 0xee7280, FFSlidableActionWidgetClass.defaultProto 0xeeaea8.
        let tile = Node::new(Kind::SlidableListTile);
        assert_eq!((tile.props.text.as_str(), tile.props.style.as_str()), ("Title", "Title Large"));
        assert_eq!((tile.props.label.as_str(), tile.props.subtitle_style.as_str()), ("Subtitle", "Label Medium"));
        assert_eq!(tile.props.fill, ColorRef::theme("Secondary Background"));
        assert_eq!(tile.children.len(), 1);
        let action = &tile.children[0];
        assert_eq!((action.kind, action.props.text.as_str(), action.props.icon.as_str()), (Kind::SlidableActionWidget, "Delete", "delete_outline_rounded"));
        assert_eq!(action.props.color, ColorRef::theme("Error"));
        assert_eq!(tile.refusal(Kind::Text).as_deref(), Some("Add a SlidableActionWidget in the ListTile \"Slidable Properties\""));
        assert!(!Node::new(Kind::Column).can_take(Kind::SlidableActionWidget));
        // ListTileCodeGen 0x45ab84 and SlidableActionWidgetCodeGen 0x474864.
        let mut project = Project::blank("Slide");
        project.pages[0].root.children.push(tile.clone());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("Slidable(\n") && source.contains("motion: const ScrollMotion(),") && source.contains("extentRatio: 0.25,"));
        assert!(source.contains("SlidableAction(\n") && source.contains("label: 'Delete',") && source.contains("backgroundColor: FlutterFlowTheme.of(context).error,") && source.contains("icon: Icons.delete_outline_rounded,"));
        assert!(source.contains("onPressed: (_) { print('SlidableActionWidget pressed ...'); },"));
        assert!(source.contains("child: Material(") && source.contains("color: Colors.transparent,") && source.contains("title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge),"));
        assert!(source.contains("subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium),") && balanced(&source));
        let mut two = tile.clone();
        two.children.push(Node::new(Kind::SlidableActionWidget).on_tap(Action::NavigateBack));
        project.pages[0].root.children = vec![two];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("extentRatio: 0.5,") && source.contains("onPressed: (_) async {"));
    }

    #[test]
    fn slidable_list_tile_rules_follow_the_original() {
        let mut project = Project::blank("Slide rules");
        let tile = Node::new(Kind::SlidableListTile);
        let (tile_id, only) = (tile.id, tile.children[0].id);
        project.pages[0].root.children.push(tile);
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(project, None);
        // deleteChild 0xba0ac8.
        app.selected = Some(only);
        app.delete_selected();
        assert!(app.root().unwrap().find(only).is_some());
        let extra = Node::new(Kind::SlidableActionWidget);
        let extra_id = extra.id;
        app.root_mut().unwrap().find_mut(tile_id).unwrap().children.push(extra);
        app.selected = Some(extra_id);
        app.delete_selected();
        assert!(app.root().unwrap().find(extra_id).is_none());
        // projectErrorsInternal 0x4df14c.
        assert!(!app.issues().iter().any(|i| i.1.contains("Slidable Actions")));
        app.root_mut().unwrap().find_mut(tile_id).unwrap().children.clear();
        assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "ListTile is slidable but has no Slidable Actions"));
        // Projects saved with the built-in action keep it as a child.
        let mut old = Project::blank("Old slide");
        let mut legacy = Node::new(Kind::SlidableListTile);
        legacy.children.clear();
        legacy.props.icon = "archive".into();
        legacy.props.color = ColorRef::theme("Primary");
        old.pages[0].root.children.push(legacy);
        crate::extra::upgrade_slidable_tiles(&mut old);
        let upgraded = &old.pages[0].root.children[0];
        assert_eq!(upgraded.children.len(), 1);
        assert_eq!((upgraded.children[0].props.icon.as_str(), upgraded.children[0].props.color.clone()), ("archive", ColorRef::theme("Primary")));
        assert!(upgraded.props.icon.is_empty());
    }

    #[test]
    fn child_widget_parameters_follow_the_original() {
        assert!(!VarType::ALL.contains(&VarType::ChildWidget));
        assert_eq!((VarType::ChildWidget.label(), VarType::ChildWidget.dart()), ("Child Widget", "Widget"));
        let mut project = Project::blank("Slots");
        let mut card = Component { id: crate::model::new_id(), name: "Card Shell".into(), root: Node::new(Kind::Column) };
        card.root.inspector.component_parameters.push(Variable::new("content", VarType::ChildWidget, ""));
        let mut slot = Node::new(Kind::ChildSlot);
        slot.props.label = "content".into();
        card.root.children.push(slot);
        let card_id = card.id;
        project.components.push(card);
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(project, None);
        // addChildSlotPlaceholders 0x54fb74: the instance gets one slot per Child Widget parameter.
        let root = app.root().unwrap().id;
        app.add_component(card_id, Some((root, 0)));
        let instance = app.root().unwrap().children[0].clone();
        assert_eq!(instance.children.len(), 1);
        assert_eq!((instance.children[0].kind, instance.children[0].name.as_str()), (Kind::PlaceholderWidget, "content"));
        // ChildSlotCodeGen 0x430ae4 and childSlotFieldsCode 0xb81a3c.
        let component = component_file(&app.project, app.project.component(card_id).unwrap()).text;
        assert!(component.contains("final Widget? content;") && component.contains("widget.content ?? const SizedBox.shrink(),"));
        let page = page_file(&app.project, &app.project.pages[0]).text;
        assert!(page.contains("CardShellWidget(content: const SizedBox.shrink())"));
        // _generateChildSlotParamsCode 0x188e10: a filled slot passes its widget.
        let slot_id = instance.children[0].id;
        app.root_mut().unwrap().find_mut(slot_id).unwrap().children.push(Node::new(Kind::Text).with(|p| p.text = "Inside".into()));
        let page = page_file(&app.project, &app.project.pages[0]).text;
        assert!(page.contains("CardShellWidget(content: Text('Inside'"));
        assert!(balanced(&page));
        // childSlotDeleteMessage 0xba1710.
        app.selected = Some(slot_id);
        app.delete_selected();
        assert!(app.root().unwrap().find(slot_id).is_some());
        assert!(!app.issues().iter().any(|i| i.1.contains("no longer exists")));
        // _orphanedChildSlotErrors 0x13f546c.
        app.project.components[0].root.inspector.component_parameters.clear();
        let issues = app.issues();
        assert!(issues.iter().any(|i| i.0 == 2 && i.1 == "Child Widget \"content\" references a parameter that no longer exists. Delete this node or re-add the parameter."));
        assert!(issues.iter().any(|i| i.0 == 2 && i.1 == "Component \"Card Shell\" on HomePage references child widget slot \"content\" that no longer exists."));
    }

    #[test]
    fn page_view_exports_like_the_original_generator() {
        // PageViewCodeGen.internalGenerateCode 0x463644; colours from defaultProto 0xee8484.
        let mut view = Node::new(Kind::PageView);
        assert_eq!((view.props.page_view.active_color.clone(), view.props.page_view.inactive_color.clone()), (ColorRef::theme("Primary"), ColorRef::theme("Accent 1")));
        // A new PageView has Update Page on Swipe off (round14/pageview); on, pages rebuild.
        assert!(!view.props.page_view.update_on_swipe);
        view.props.page_view.update_on_swipe = true;
        // Expansion Factor 1.0 on a new PageView (SlideEffect); above 1, ExpandingDotsEffect.
        assert_eq!(view.props.page_view.expansion_factor, 1.0);
        view.props.page_view.expansion_factor = 3.0;
        let mut project = Project::blank("Pager");
        project.pages[0].root.children.push(view.clone());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;"));
        assert!(source.contains("Container(\n") && source.contains("child: Stack(") && source.contains("PageView(\n"));
        assert!(source.contains(&format!("controller: _ffPageControllers['{}'] ??= PageController(initialPage: 0),", view.id)));
        assert!(source.contains("scrollDirection: Axis.horizontal,") && source.contains("onPageChanged: (_) => safeSetState(() {}),"));
        assert!(source.contains("smooth_page_indicator.SmoothPageIndicator(") && source.contains("count: 3,") && source.contains("smooth_page_indicator.ExpandingDotsEffect("));
        assert!(source.contains("dotColor: FlutterFlowTheme.of(context).accent1,") && source.contains("activeDotColor: FlutterFlowTheme.of(context).primary,") && source.contains("paintStyle: PaintingStyle.fill,"));
        assert!(balanced(&source));
        let mut swiping = view.clone();
        swiping.props.page_view.allow_swipe = false;
        swiping.props.page_view.show_indicator = false;
        swiping.props.page_view.keep_alive = true;
        swiping.flows.push(crate::model::ActionFlow { trigger: Trigger::OnPageSwipe, actions: vec![Action::NavigateBack] });
        project.pages[0].root.children = vec![swiping];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("physics: const NeverScrollableScrollPhysics(),") && !source.contains("SmoothPageIndicator") && !source.contains("smooth_page_indicator.dart"));
        assert_eq!(source.matches("onPageChanged:").count(), 1);
        assert_eq!(source.matches("KeepAliveWidgetWrapper(").count(), 3);
        let mut sliding = view.clone();
        sliding.props.page_view.expansion_factor = 1.0;
        project.pages[0].root.children = vec![sliding];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("smooth_page_indicator.SlideEffect(") && !source.contains("expansionFactor"));
        assert!(balanced(&source));
    }

    #[test]
    fn scrollable_flex_widgets_export_like_the_original() {
        assert!(Node::new(Kind::Column).props.scroll.primary && !Node::new(Kind::Column).props.scroll.scrollable);
        let mut project = Project::blank("Scroll");
        let mut column = Node::new(Kind::Column);
        column.props.scroll.scrollable = true;
        column.props.scroll.primary = false;
        column.props.scroll.physics = crate::model::ScrollPhysics::Bouncing;
        column.props.scroll.intrinsic = true;
        column.children.push(Node::new(Kind::Text));
        let mut row = Node::new(Kind::Row);
        row.props.scroll.scrollable = true;
        row.children.push(Node::new(Kind::Text));
        let mut flex = Node::new(Kind::Flex);
        flex.props.scroll.scrollable = true;
        flex.props.scroll.physics = crate::model::ScrollPhysics::Never;
        project.pages[0].root.children = vec![column, row, flex];
        let source = page_file(&project, &project.pages[0]).text;
        // generateInternalCodeFlex 0x4449f8.
        assert_eq!(source.matches("SingleChildScrollView(").count(), 3);
        assert!(source.contains("primary: false,") && source.contains("physics: const BouncingScrollPhysics(),") && source.contains("IntrinsicWidth(child:"));
        assert!(source.contains("scrollDirection: Axis.horizontal,") && source.contains("physics: const NeverScrollableScrollPhysics(),"));
        assert!(balanced(&source));
        // hasPrimaryScroll / hasPrimaryScrollDescendant (0x4ad9fc / 0x4ad5e0).
        let mut outer = Node::new(Kind::Column);
        outer.props.scroll.scrollable = true;
        let mut inner = Node::new(Kind::Column);
        inner.props.scroll.scrollable = true;
        outer.children.push(inner);
        let mut nested = Project::blank("Nested scroll");
        nested.pages[0].root.children.push(outer);
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(nested, None);
        assert!(app.issues().iter().any(|i| i.0 == 1 && i.1 == "Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary."));
    }

    #[test]
    fn scroll_to_exports_like_the_original_generator() {
        let mut project = Project::blank("Scroll to");
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        let list_id = list.id.to_string();
        let mut call = crate::actions::new_call(crate::actions::def("scroll_to").unwrap());
        call.params.insert("widget".into(), list_id.clone());
        call.params.insert("value".into(), "0.5".into());
        call.params.insert("offset".into(), "20".into());
        call.params.insert("duration".into(), "300".into());
        call.params.insert("curve".into(), "Ease In Out".into());
        let button = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
        project.pages[0].root.children = vec![list, button];
        let source = page_file(&project, &project.pages[0]).text;
        // scrollToPercentageActionCode 0x1159d5c and scrollableControllerCode 0x445b04.
        assert!(source.contains(&format!("controller: _ffScrollControllers['{list_id}'] ??= ScrollController(),")));
        assert!(source.contains(&format!("await _ffScrollControllers['{list_id}']?.animateTo(")));
        assert!(source.contains(&format!("(_ffScrollControllers['{list_id}']!.position.maxScrollExtent * (0.5)) + (20.0),")));
        assert!(source.contains("duration: Duration(milliseconds: 300),") && source.contains("curve: Curves.easeInOut,"));
        let lines = |c: &crate::model::ActionCall| crate::actions::dart_lines(c, &project).join("\n");
        let mut bottom = call.clone();
        bottom.params.insert("value".into(), "1".into());
        bottom.params.insert("offset".into(), "0".into());
        bottom.params.insert("curve".into(), "Unset".into());
        assert!(lines(&bottom).contains(&format!("  _ffScrollControllers['{list_id}']!.position.maxScrollExtent,")) && lines(&bottom).contains("Curves.ease,"));
        let mut top = bottom.clone();
        top.params.insert("value".into(), "0".into());
        assert!(lines(&top).contains("  0,"));
        let mut pixels = bottom.clone();
        pixels.params.insert("mode".into(), "Pixels".into());
        pixels.params.insert("value".into(), "120".into());
        assert!(lines(&pixels).contains(&format!("(120.0).clamp(0.0, _ffScrollControllers['{list_id}']!.position.maxScrollExtent),")));
        let mut legacy = crate::model::ActionCall { kind: "scroll_to".into(), ..bottom.clone() };
        legacy.params = [("position".to_string(), "Bottom".to_string()), ("widget".to_string(), list_id.clone())].into_iter().collect();
        assert!(lines(&legacy).contains("maxScrollExtent,"));
        assert!(balanced(&source));
    }

    #[test]
    fn scroll_to_index_exports_like_the_original_generator() {
        use crate::bindings::{Binding, Source};
        let mut project = Project::blank("Scroll to index");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        project.app_state.push(items);
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        list.props.spacing = 8.0;
        let mut value = Binding::new(Source::AppState, "items");
        value.ty = Some(VarType::String);
        list.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        list.inspector.widget_fields.insert("primary".into(), crate::bindings::Input::literal(VarType::Boolean, "true"));
        list.inspector.widget_fields.insert("reverse".into(), crate::bindings::Input::literal(VarType::Boolean, "true"));
        let list_id = list.id.to_string();
        let mut call = crate::actions::new_call(crate::actions::def("scroll_to_index").unwrap());
        call.params.insert("widget".into(), list_id.clone());
        // A new action (FFScrollToIndex factory 0x11e12c0): alignment START, animated, 250 ms.
        assert_eq!((call.get("alignment"), call.get("animate"), call.get("duration"), call.get("index")), ("Start", "true", "250", "0"));
        call.params.insert("index".into(), "3".into());
        call.params.insert("alignment".into(), "Center".into());
        call.params.insert("animate".into(), "false".into());
        let button = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
        project.pages[0].root.children = vec![list.clone(), button];
        let source = page_file(&project, &project.pages[0]).text;
        // _generatePositionedListViewCode 0x45cb04 and scrollableStateCode 0x496b58.
        assert!(source.contains("return ScrollablePositionedList.separated("));
        assert!(source.contains(&format!("itemScrollController: _ffItemScrollControllers['{list_id}'] ??= ItemScrollController(),")));
        assert!(source.contains(&format!("itemPositionsListener: _ffItemPositionsListeners['{list_id}'] ??= ItemPositionsListener.create(),")));
        assert!(source.contains("final Map<String, ItemScrollController> _ffItemScrollControllers = {};"));
        assert!(source.contains("separatorBuilder: (_, __) => SizedBox(height: 8.0),") && source.contains("reverse: true,") && !source.contains("primary: true,"));
        // scrollToIndexActionCode 0x1159960: jumpTo unless animated; Center aligns at 0.5.
        assert!(source.contains(&format!("if (_ffItemScrollControllers['{list_id}']?.isAttached ?? false) {{ _ffItemScrollControllers['{list_id}']!.jumpTo(index: 3, alignment: 0.5); }}")));
        let lines = |c: &crate::model::ActionCall| crate::actions::dart_lines(c, &project).join("\n");
        let mut animated = call.clone();
        animated.params.insert("animate".into(), "true".into());
        animated.params.insert("alignment".into(), "Start".into());
        animated.params.insert("duration".into(), "250".into());
        animated.params.insert("curve".into(), "Bounce Out".into());
        let text = lines(&animated);
        assert!(text.contains(&format!("  await _ffItemScrollControllers['{list_id}']!.scrollTo(")) && text.contains("    alignment: 0.0,"));
        assert!(text.contains("    duration: Duration(milliseconds: 250),") && text.contains("    curve: Curves.bounceOut,"));
        assert!(balanced(&source));
        // A list that isn't moved by Scroll To Index stays a ListView.
        let mut plain = project.clone();
        plain.pages[0].root.children.truncate(1);
        assert!(!page_file(&plain, &plain.pages[0]).text.contains("ScrollablePositionedList"));
    }

    #[test]
    fn reorderable_lists_export_like_the_original_generator() {
        use crate::bindings::{Binding, Source};
        use crate::model::DragHandle;
        let mut project = Project::blank("Reorder");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        project.app_state.push(items);
        let grip = Component { id: crate::model::new_id(), name: "Grip".into(), root: Node::new(Kind::Container) };
        let grip_id = grip.id;
        project.components.push(grip);
        let list = |handle: DragHandle, start_at_end: bool| {
            let mut list = Node::new(Kind::ListView);
            list.children.push(Node::new(Kind::Text));
            let mut value = Binding::new(Source::AppState, "items");
            value.ty = Some(VarType::String);
            list.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
            list.props.list_view = crate::model::ListViewSettings { reorderable: true, drag_handle: handle, drag_component: grip_id, start_at_end, ..Default::default() };
            list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: vec![Action::NavigateBack] });
            list
        };
        let default = list(DragHandle::Default, false);
        let whole = list(DragHandle::EntireItem, true);
        let custom = list(DragHandle::Custom, false);
        let template = whole.children[0].id;
        let (whole_id, default_template) = (whole.id, default.children[0].id);
        project.pages[0].root.children = vec![default, whole, custom];
        let source = page_file(&project, &project.pages[0]).text;
        // ListViewCodeGen.internalGenerateCode 0x45b400.
        assert_eq!(source.matches("return ReorderableListView.builder(").count(), 3);
        assert_eq!(source.matches("proxyDecorator: (Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child),").count(), 3);
        assert_eq!(source.matches("buildDefaultDragHandles: false,").count(), 2);
        assert_eq!(source.matches("onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {").count(), 3);
        // internalGeneratedChildCode 0x423b5c.
        assert!(source.contains(&format!("key: ValueKey(\"{default_template}\" + '_' + itemIndex.toString()),")) && source.contains("return Container("));
        assert!(source.contains("return MouseRegion(") && source.contains(&format!("key: ValueKey(\"{template}\" + '_' + itemIndex.toString()),")));
        assert!(source.contains("return Stack(") && source.contains("alignment: AlignmentDirectional.centerEnd,") && source.contains("child: GripWidget(),"));
        // wrapInStartAtEnd 0x45c628.
        assert!(source.contains(&format!("if (true && !(_ffStartAtEndApplied['{whole_id}'] ?? false) && (_ffScrollControllers['{whole_id}']?.hasClients ?? false)) {{")));
        assert!(source.contains(&format!("scrollController: _ffScrollControllers['{whole_id}'] ??= ScrollController(),")));
        assert!(source.contains("final Map<String, bool> _ffStartAtEndApplied = {};"));
        // 0x45bb00: `primary: false,` unless Primary is on; onReorder is the last argument.
        assert_eq!(source.matches("primary: false,").count(), 3);
        let reorder = source.find("onReorder: (int reorderableOldIndex").unwrap();
        assert!(source.find("itemBuilder: (context, itemIndex) {").unwrap() < reorder);
        assert!(balanced(&source));
        // A reorderable list is never a positioned list (scrollTargetSupportsItemBranch 0x4094d0),
        // nor a target Scroll To Index may pick (_supportsScrollToIndex 0xbfd8e4).
        let reorderable = project.pages[0].root.children[0].clone();
        assert!(!crate::actions::supports_item_branch(&reorderable) && !crate::actions::can_scroll_to_index(&project, &reorderable));
        let mut free = reorderable.clone();
        free.props.list_view.reorderable = false;
        assert!(crate::actions::can_scroll_to_index(&project, &free));
        free.props.list_view.start_at_end = true;
        assert!(!crate::actions::can_scroll_to_index(&project, &free));
        // A plain list that starts at its end gets a controller and the same jump.
        let mut log = Node::new(Kind::ListView);
        log.children.push(Node::new(Kind::Text));
        log.props.list_view.start_at_end = true;
        let log_id = log.id;
        project.pages[0].root.children = vec![log];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains(&format!("controller: _ffScrollControllers['{log_id}'] ??= ScrollController(),")) && source.contains(&format!("_ffScrollControllers['{log_id}']!.jumpTo(_ffScrollControllers['{log_id}']!.position.maxScrollExtent);")));
        assert!(balanced(&source));
    }

    #[test]
    fn blur_hash_images_export_an_octo_image_placeholder() {
        // right/strips/image "Use Blur Hash" and the App's placeholder template.
        let mut project = Project::blank("Blur");
        let mut image = Node::new(Kind::Image);
        image.props.image_path = "https://example.com/a.png".into();
        image.props.spec.insert("blur_hash".into(), "true".into());
        image.props.spec.insert("blur_hash_string".into(), "LEHV6nWB2yk8".into());
        project.pages[0].root.children = vec![image];
        let text = page_file(&project, &project.pages[0]).text;
        assert!(text.contains("OctoImage(placeholderBuilder: (context) => 'LEHV6nWB2yk8'.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage('LEHV6nWB2yk8'), fit: BoxFit.cover)), image: NetworkImage('https://example.com/a.png')"), "{text}");
        assert!(!text.contains("Image.network('https://example.com/a.png'"));
        assert!(uses_blur_hash(&project));
    }

    #[test]
    fn list_separators_and_padding_follow_the_original_generator() {
        use crate::model::SeparatorType;
        let mut project = Project::blank("Separators");
        let divider = Component { id: crate::model::new_id(), name: "ItemDivider".into(), root: Node::new(Kind::Container) };
        let divider_id = divider.id;
        project.components.push(divider);
        let list = |configure: &dyn Fn(&mut crate::model::ListViewSettings)| {
            let mut list = Node::new(Kind::ListView);
            list.children = vec![Node::new(Kind::Text), Node::new(Kind::Text)];
            list.props.spacing = 8.0;
            configure(&mut list.props.list_view);
            list
        };
        let source = |project: &Project, list: Node| {
            let mut project = project.clone();
            project.pages[0].root.children = vec![list];
            page_file(&project, &project.pages[0]).text
        };
        // 0x45bbd4: Apply to Start & End pads the list's axis with the spacing.
        let both = source(&project, list(&|lv| lv.apply_to_start_end = true));
        assert!(both.contains("padding: EdgeInsets.symmetric(vertical: 8.0),") && both.contains("].divide(SizedBox(height: 8.0)),"));
        let mut horizontal = list(&|lv| lv.apply_to_start_end = true);
        horizontal.inspector.widget_fields.insert("scrollDirection".into(), crate::bindings::Input::literal(VarType::String, "horizontal"));
        let across = source(&project, horizontal);
        assert!(across.contains("padding: EdgeInsets.symmetric(horizontal: 8.0),") && across.contains("].divide(SizedBox(width: 8.0)),"));
        // 0x45bc7c: otherwise Start / End Spacing, on the list's axis.
        let ends = source(&project, list(&|lv| { lv.start_spacing = Some(16.0); lv.end_spacing = Some(24.0); }));
        assert!(ends.contains("padding: EdgeInsets.fromLTRB(0, 16.0, 0, 24.0),"));
        assert!(source(&project, list(&|_| {})).contains("padding: EdgeInsets.zero,"));
        // _generateSeparatorComponentCode 0x45e210: the component in a SizedBox, instead of the spacing.
        let component = source(&project, list(&|lv| { lv.separator = SeparatorType::Component; lv.separator_component = divider_id; lv.separator_height = Some(12.0); lv.apply_to_start_end = true; }));
        assert!(component.contains("].divide(SizedBox(width: null, height: 12.0, child: ItemDividerWidget())),"));
        assert!(component.contains("padding: EdgeInsets.zero,"));
        assert!(balanced(&component));
        // ListViewCodeGen.projectErrorsInternal 0x4df278: only for lists that aren't reorderable.
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut errors = project.clone();
        errors.pages[0].root.children = vec![list(&|lv| lv.separator = SeparatorType::Component)];
        app.open_project(errors.clone(), None);
        assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "List View separator requires a component to be selected."));
        errors.pages[0].root.children[0].props.list_view.separator_component = 7;
        app.open_project(errors.clone(), None);
        assert!(app.issues().iter().any(|i| i.1 == "ListView's separator is set to a non-existent component."));
        errors.pages[0].root.children[0].props.list_view.reorderable = true;
        app.open_project(errors, None);
        assert!(!app.issues().iter().any(|i| i.1.contains("separator")));
    }

    #[test]
    fn list_scroll_triggers_export_like_the_original_generator() {
        let mut project = Project::blank("Scroll triggers");
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        list.props.list_view.start_at_end = true;
        let end = Action::ShowSnackBar { message: "end".into(), millis: 4000 };
        list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: vec![end.clone()] });
        list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToStart, actions: vec![end.clone()] });
        list.flows.push(ActionFlow { trigger: Trigger::OnScrollDirectionChanged, actions: vec![end] });
        let id = list.id;
        assert!(crate::inspector::triggers(&list).contains(&Trigger::OnScrolledToEnd));
        project.pages[0].root.children = vec![list];
        let source = page_file(&project, &project.pages[0]).text;
        // _wrapInScrollNotificationListener 0x45d174, around the Start at End wrapper.
        let listener = source.find("NotificationListener<ScrollNotification>(").unwrap();
        assert!(listener < source.find("WidgetsBinding.instance.addPostFrameCallback").unwrap());
        assert!(source.contains("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= 50.0 && notification.metrics.extentAfter <= notification.metrics.extentBefore"));
        assert!(source.contains("notification.metrics.extentBefore <= 50.0 && notification.metrics.extentBefore < notification.metrics.extentAfter"));
        assert!(source.contains(&format!("notification.direction != ScrollDirection.idle && notification.direction != _ffScrollLastDirections['{id}']) {{")));
        assert!(source.contains(&format!("_ffScrollLastDirections['{id}'] = notification.direction;")));
        assert_eq!(source.matches("(() async {").count(), 3);
        assert!(source.contains("return false;") && source.contains("final Map<String, ScrollDirection> _ffScrollLastDirections = {};"));
        assert!(source.contains("import 'package:flutter/rendering.dart';") && source.contains("import '/flutter_flow/ff_builtin_enums.dart';"));
        assert!(balanced(&source));
    }

    #[test]
    fn list_action_inputs_follow_the_original() {
        use crate::bindings::{Binding, Source};
        let mut project = Project::blank("Action inputs");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        project.app_state.push(items);
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        let mut value = Binding::new(Source::AppState, "items");
        value.ty = Some(VarType::String);
        list.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        list.props.list_view.reorderable = true;
        // hierarchyItems 0x11ef2a0 / displayName 0x111d8dc / generateBaseVariableCode 0x110a230.
        assert_eq!(crate::actions::action_inputs(&list, Trigger::OnReorder), vec![("Reorderable ListView", "Old Index", "reorderableOldIndex"), ("Reorderable ListView", "New Index", "reorderableNewIndex")]);
        assert_eq!(crate::actions::action_inputs(&list, Trigger::OnScrolledToEnd).len(), 2);
        assert!(crate::actions::action_inputs(&list, Trigger::OnTap).is_empty());
        list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: vec![Action::ShowSnackBar { message: "Moved {{reorderableOldIndex}} to {{reorderableNewIndex}}".into(), millis: 4000 }] });
        list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: vec![Action::ShowSnackBar { message: "At {{scrollPixels}}".into(), millis: 4000 }] });
        assert!(crate::actions::action_input_errors(&list).is_empty());
        assert_eq!(crate::actions::action_inputs(&list, Trigger::OnScrollDirectionChanged), vec![("List View", "Scroll Direction", "scrollDirection")]);
        let mut direction = Node::new(Kind::ListView);
        direction.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "{{scrollDirection}}".into(), millis: 4000 }] });
        assert_eq!(crate::actions::action_input_errors(&direction), vec!["Scroll direction is only available for the On Scroll Direction Changed trigger"]);
        direction.flows[0].trigger = Trigger::OnScrollDirectionChanged;
        assert!(crate::actions::action_input_errors(&direction).is_empty());
        let mut direction_project = Project::blank("Direction");
        direction_project.pages[0].root.children = vec![direction];
        let direction_source = page_file(&direction_project, &direction_project.pages[0]).text;
        assert!(direction_source.contains("final scrollDirection = notification.direction.ffScrollDirection;"));
        assert!(all_files(&direction_project).iter().any(|f| f.path == "lib/flutter_flow/ff_builtin_enums.dart"));
        project.pages[0].root.children = vec![list.clone()];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("Moved ${reorderableOldIndex} to ${reorderableNewIndex}"));
        assert!(source.contains("final scrollPixels = notification.metrics.pixels;") && source.contains("At ${scrollPixels}"));
        assert!(balanced(&source));
        // baseVariableErrorMessage 0x23f1868.
        let mut wrong = list.clone();
        wrong.flows[1].actions = wrong.flows[0].actions.clone();
        assert_eq!(crate::actions::action_input_errors(&wrong), vec!["Action input not valid for the current trigger type"]);
        wrong.props.list_view.reorderable = false;
        assert!(crate::actions::action_input_errors(&wrong).contains(&"ListView must be reorderable to use this action input"));
        let mut tap = Node::new(Kind::Button);
        tap.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "{{scrollMaxExtent}}".into(), millis: 4000 }] });
        assert_eq!(crate::actions::action_input_errors(&tap), vec!["Scroll properties are only available for the On Scrolled To End and On Scrolled To Start triggers"]);
    }

    #[test]
    fn list_values_are_widget_state_like_the_original() {
        use crate::bindings::{Binding, Source};
        let mut project = Project::blank("List values");
        let mut items = crate::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
        items.is_list = true;
        project.app_state.push(items);
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        let mut value = Binding::new(Source::AppState, "items");
        value.ty = Some(VarType::String);
        list.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        let id = list.id;
        // stateVariables 0x4907fc.
        let mut choices = vec![];
        crate::variable_sources::extend_widget_choices(Some(&list), &mut choices);
        let names: Vec<String> = choices.iter().filter(|c| c.binding.page == Some(id)).map(|c| c.binding.name.clone()).collect();
        assert_eq!(names.len(), 6);
        assert!(names.contains(&format!("{id}:_FirstVisibleIndex_")) && names.contains(&format!("{id}:_ScrollOffset_")));
        let bound = |state: &str| {
            let mut text = Node::new(Kind::Text);
            let mut binding = Binding::new(Source::WidgetState, &format!("{id}:{state}"));
            binding.ty = Some(VarType::String);
            binding.operation = "To String".into();
            text.props.bindings.insert("text".into(), binding);
            text
        };
        // Reading the visible items makes the list positioned, with the item positions listener (0x45c818).
        project.pages[0].root.children = vec![list.clone(), bound("_FirstVisibleIndex_")];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("return ScrollablePositionedList.separated("));
        assert!(source.contains(&format!("(_ffItemPositionsListeners['{id}'] ??= ItemPositionsListener.create()).itemPositions.addListener(() {{")));
        assert!(source.contains("final indexes = positions.map((position) => position.index).toList()..sort();"));
        assert!(source.contains("final Map<String, int> _ffFirstVisibleIndexes = {};") && source.contains(&format!("(_ffFirstVisibleIndexes['{id}'] ?? 0)")));
        assert!(balanced(&source));
        // Reading the scroll offset keeps a ListView, with the metrics listener (0x45cfc0) and the update blocks (0x45d344).
        project.pages[0].root.children = vec![list.clone(), bound("_ScrollOffset_"), bound("_FirstVisibleIndex_")];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(!source.contains("ScrollablePositionedList") && source.contains("NotificationListener<ScrollMetricsNotification>("));
        assert!(source.contains("if (notification is ScrollUpdateNotification && notification.depth == 0) {"));
        assert!(source.contains(&format!("_ffScrollOffsetsRebuilt['{id}'] = _ffScrollOffsets['{id}'] ?? 0.0;")));
        assert!(balanced(&source));
        // Reading the direction (0x45d454).
        project.pages[0].root.children = vec![list, bound("_ScrollDirection_")];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains(&format!("safeSetState(() => _ffScrollDirections['{id}'] = notification.direction.ffScrollDirection);")));
        assert!(source.contains("import '/flutter_flow/ff_builtin_enums.dart';") && source.contains("final Map<String, FFScrollDirection> _ffScrollDirections = {};"));
        assert!(balanced(&source));
    }

    #[test]
    fn data_table_rows_can_be_generated_from_a_list() {
        use crate::bindings::{Binding, Source};
        let mut project = Project::blank("Table rows");
        let mut people = crate::model::Variable::new("people", VarType::String, "[\"Ada\",\"Grace\",\"Linus\"]");
        people.is_list = true;
        project.app_state.push(people);
        let mut table = Node::new(Kind::PaginatedDataTable);
        assert!(crate::inspector::dynamic_configurable(&table));
        let mut value = Binding::new(Source::AppState, "people");
        value.ty = Some(VarType::String);
        table.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "person".into(), value: Some(value), max_items: 0 });
        // The first cell shows the row's item.
        let cell_text = table.children.iter().position(|c| c.kind == Kind::Column || c.kind == Kind::Text).unwrap_or(3);
        let mut item = Binding::new(Source::DynamicItem, "person");
        item.page = Some(table.id);
        item.ty = Some(VarType::String);
        table.children[cell_text].walk_mut(&mut |n| if n.kind == Kind::Text { n.props.bindings.insert("text".into(), item.clone()); });
        project.pages[0].root.children = vec![table.clone()];
        let source = page_file(&project, &project.pages[0]).text;
        // PaginatedDataTableCodeGen 0x464bc0: `data: <list>` and the item / index names.
        assert!(source.contains("data: ((FFAppState().people) as List? ?? const []),"));
        assert!(source.contains("dataRowBuilder: (person, personIndex, selected, onSelectChanged) => DataRow("));
        assert!(source.contains("color: MaterialStateProperty.all(personIndex % 2 == 0 ?"));
        assert!(balanced(&source));
        // paginatedDataTableErrors 0x4e058c: rows generated, so no row error; the controller is disposed.
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.open_project(project.clone(), None);
        assert!(!app.issues().iter().any(|i| i.1 == "Data Table rows must be generated dynamically."));
        // Opening a project rebuilds missing headers (upgrade_data_tables), so remove them after.
        let table_node = &mut app.project.pages[0].root.children[0];
        table_node.inspector.dynamic = None;
        table_node.children.retain(|c| c.kind != Kind::DataTableHeader);
        let issues: Vec<String> = app.issues().into_iter().filter(|i| i.0 == 2).map(|i| i.1).collect();
        for expected in ["Data Table must have at least 1 header.", "Data Table rows must be generated dynamically.", "Column headers and data are not properly set in Data Table."] {
            assert!(issues.iter().any(|i| i == expected), "missing {expected}");
        }
        assert!(source.contains("for (final controller in _ffDataTableControllers.values) { controller.dispose(); }"));
        // The table keeps its headers and cells; it isn't expanded like a list.
        let rt = crate::render::Runtime::default();
        assert!(crate::inspector::expand_dynamic(&table, &project, &rt).is_none());
    }

    #[test]
    fn data_table_values_are_widget_state_like_the_original() {
        let mut project = Project::blank("Table values");
        let table = Node::new(Kind::PaginatedDataTable);
        let id = table.id;
        let mut choices = vec![];
        crate::variable_sources::extend_widget_choices(Some(&table), &mut choices);
        // stateVariables 0x490ffc.
        let names: Vec<String> = choices.iter().filter(|c| c.binding.page == Some(id)).map(|c| c.binding.name.clone()).collect();
        assert_eq!(names, ["_SelectedIndexes_", "_SortColumnIndex_", "_SortedAscending_", "_RowsPerPage_"].map(|s| format!("{id}:{s}")));
        let selected = choices.iter().find(|c| c.binding.name.ends_with("_SelectedIndexes_")).unwrap();
        assert!(selected.is_list && selected.binding.ty == Some(VarType::Integer));
        let mut text = Node::new(Kind::Text);
        let mut binding = selected.binding.clone();
        binding.name = format!("{id}:_RowsPerPage_");
        text.props.bindings.insert("text".into(), binding);
        project.pages[0].root.children = vec![table, text];
        let source = page_file(&project, &project.pages[0]).text;
        // stateVarCode 0x3ebac0.
        assert!(source.contains(&format!("_ffDataTableControllers['{id}']?.rowsPerPage ?? 0")));
        assert!(crate::variable_sources::dart(&selected.binding, &project).contains(".selectedRows.toList()"));
    }

    #[test]
    fn data_table_action_follows_the_original_generator() {
        let mut project = Project::blank("Table action");
        let table = Node::new(Kind::PaginatedDataTable);
        let id = table.id.to_string();
        project.pages[0].root.children = vec![table];
        let mut call = crate::actions::new_call(crate::actions::def("data_table").unwrap());
        // initializeAction 0x11df9d8: Control Page, Next.
        assert_eq!((call.get("type"), call.get("action")), ("Control Page", "Next Page"));
        call.params.insert("widget".into(), id.clone());
        let lines = |c: &crate::model::ActionCall| crate::actions::dart_lines(c, &project).join("\n");
        // createDataTableActionCode 0x1146208.
        assert_eq!(lines(&call), format!("_ffDataTableControllers['{id}']?.paginatorController.goToNextPage();"));
        let mut page = call.clone();
        page.params.insert("action".into(), "Page With Row".into());
        page.params.insert("row".into(), "12".into());
        assert_eq!(lines(&page), format!("_ffDataTableControllers['{id}']?.paginatorController.goToPageWithRow(12);"));
        let mut sort = call.clone();
        sort.params.insert("type".into(), "Update Sorting".into());
        sort.params.insert("column".into(), "2".into());
        sort.params.insert("ascending".into(), "false".into());
        assert_eq!(lines(&sort), format!("_ffDataTableControllers['{id}']?.updateSort(columnIndex: 2, ascending: false,);"));
        let mut rows = call.clone();
        rows.params.insert("type".into(), "Update Rows Per Page".into());
        // dataTableActionErrors 0x11b99a0.
        assert!(crate::actions::problems(&Action::Do(rows.clone()), &project).contains(&"Rows per page in update Data Table action improperly set.".to_string()));
        rows.params.insert("rows".into(), "25".into());
        assert_eq!(lines(&rows), format!("_ffDataTableControllers['{id}']?.paginatorController.setRowsPerPage(25);"));
        let mut missing = call.clone();
        missing.params.insert("widget".into(), "9".into());
        assert!(lines(&missing).is_empty());
        assert!(crate::actions::problems(&Action::Do(missing), &project)[0].starts_with("Data Table action for {owner} is trying to update a data table that doesn't exist or is dynamic."));
    }

    #[test]
    fn generated_lists_that_shrink_wrap_get_the_optimisation_hint() {
        use crate::bindings::{Binding, Source};
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut project = Project::blank("Hint");
        let mut list = Node::new(Kind::ListView);
        list.name = "People".into();
        list.children.push(Node::new(Kind::Text));
        list.inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(Binding::new(Source::AppState, "items")), max_items: 0 });
        project.pages[0].root.children = vec![list.clone()];
        app.open_project(project.clone(), None);
        // ListViewCodeGen.projectErrorsInternal 0x4df278 (listViewShrinkWrap).
        assert!(app.issues().iter().any(|i| i.0 == 0 && i.1 == "Go to People."));
        project.pages[0].root.children[0].inspector.widget_fields.insert("shrinkWrap".into(), crate::bindings::Input::literal(VarType::Boolean, "false"));
        app.open_project(project, None);
        assert!(!app.issues().iter().any(|i| i.1 == "Go to People."));
    }

    #[test]
    fn list_view_settings_report_the_original_errors() {
        use crate::model::DragHandle;
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut project = Project::blank("List errors");
        let mut list = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
        list.props.list_view = crate::model::ListViewSettings { reorderable: true, drag_handle: DragHandle::Custom, drag_component: 0, start_at_end: true, ..Default::default() };
        list.inspector.backend = Some(crate::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
        project.pages[0].root.children = vec![list.clone()];
        app.open_project(project.clone(), None);
        let issues: Vec<String> = app.issues().into_iter().filter(|i| i.0 == 2).map(|i| i.1).collect();
        for expected in ["Reorderable List View cannot use Infinite Scrolling.", "Start at End isn't supported on infinite-scrolling lists.", "Reorderable List View must have dynamic children.", "Custom drag handle requires a component to be selected."] {
            assert!(issues.iter().any(|i| i == expected), "missing {expected}");
        }
        project.pages[0].root.children[0].props.list_view.drag_component = 42;
        app.open_project(project.clone(), None);
        assert!(app.issues().iter().any(|i| i.1 == "ListView's drag handle is set to a non-existent component."));
        // The ListView gets "On Reorder" once it is reorderable.
        assert!(crate::inspector::triggers(&project.pages[0].root.children[0]).contains(&Trigger::OnReorder));
        assert!(!crate::inspector::triggers(&Node::new(Kind::ListView)).contains(&Trigger::OnReorder));
        // Scroll To Index errors on such a list (0x11cc2bc).
        let mut call = crate::actions::new_call(crate::actions::def("scroll_to_index").unwrap());
        call.params.insert("widget".into(), list.id.to_string());
        let mut plain = project.clone();
        plain.pages[0].root.children[0].inspector.backend = None;
        plain.pages[0].root.children[0].inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(crate::bindings::Binding::new(crate::bindings::Source::AppState, "items")), max_items: 0 });
        assert_eq!(crate::actions::scroll_to_index_error(&call, &plain, &plain.pages[0].root), Some("Scroll To Index isn't supported on reorderable lists."));
        plain.pages[0].root.children[0].props.list_view.reorderable = false;
        assert_eq!(crate::actions::scroll_to_index_error(&call, &plain, &plain.pages[0].root), Some("A list can't use both Start at End and Scroll To Index."));
        plain.pages[0].root.children.push(Node::new(Kind::Button).on_tap(Action::Do(call)));
        assert_eq!(crate::actions::index_scroll_host(&plain, list.id).as_deref(), Some(plain.pages[0].root.children[1].display_name().as_str()));
    }

    #[test]
    fn scroll_to_index_reports_the_original_errors() {
        let ctx = egui::Context::default();
        let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        let mut project = Project::blank("Index errors");
        let list = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
        let mut call = crate::actions::new_call(crate::actions::def("scroll_to_index").unwrap());
        let button = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
        project.pages[0].root.children = vec![list.clone(), button];
        app.open_project(project.clone(), None);
        assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "Scroll To Index action improperly set."));
        call.params.insert("widget".into(), list.id.to_string());
        project.pages[0].root.children[1] = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
        app.open_project(project.clone(), None);
        assert!(app.issues().iter().any(|i| i.1 == "Scroll To Index requires a dynamic (generated) list."));
        let mut scroll = crate::actions::new_call(crate::actions::def("scroll_to").unwrap());
        scroll.params.insert("widget".into(), list.id.to_string());
        project.pages[0].root.children[0].inspector.dynamic = Some(crate::inspector::DynamicChildren { variable: "item".into(), value: Some(crate::bindings::Binding::new(crate::bindings::Source::AppState, "items")), max_items: 0 });
        project.pages[0].root.children.push(Node::new(Kind::Button).on_tap(Action::Do(scroll)));
        app.open_project(project, None);
        assert!(app.issues().iter().any(|i| i.1 == "A list can't use both Scroll To and Scroll To Index."));
    }

    #[test]
    fn carousel_exports_like_the_original_generator() {
        // FFCarouselClass.defaultProto 0xee1010 and CarouselCodeGen.internalGenerateCode 0x422410.
        let carousel = Node::new(Kind::Carousel);
        let c = &carousel.props.carousel;
        assert_eq!((c.initial_index, c.loop_items, c.center_items, c.auto_play, c.replay), (1, true, false, false, false));
        assert_eq!((c.auto_play_duration_ms, c.auto_play_delay_ms, c.vertical), (800, 4000, false));
        let mut project = Project::blank("Slides");
        project.pages[0].root.children.push(carousel.clone());
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("Container(\n") && source.contains("child: CarouselSlider("));
        assert!(source.contains(&format!("carouselController: _ffCarouselControllers['{}'] ??= CarouselSliderController(),", carousel.id)));
        assert!(source.contains("initialPage: 1,") && source.contains("disableCenter: true,") && source.contains("enlargeCenterPage: true,"));
        assert!(source.contains("enableInfiniteScroll: true,") && source.contains("scrollDirection: Axis.horizontal,") && source.contains("autoPlay: false,"));
        assert!(!source.contains("autoPlayInterval") && balanced(&source));
        let mut auto = carousel.clone();
        auto.props.carousel.auto_play = true;
        auto.props.carousel.shrink_factor = 0.0;
        project.pages[0].root.children = vec![auto];
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("autoPlayAnimationDuration: Duration(milliseconds: 800), autoPlayInterval: Duration(milliseconds: (800 + 4000)), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: true,"));
        assert!(source.contains("enlargeCenterPage: false,") && balanced(&source));
    }

    #[test]
    fn page_view_and_carousel_pages_follow_the_original() {
        for kind in [Kind::PageView, Kind::Carousel] {
            let view = Node::new(kind);
            assert_eq!(view.children.len(), 3);
            // A PageView's pages hold a Column; a Carousel's a photo (WidgetsTest capture).
            let inside = if kind == Kind::Carousel { Kind::Image } else { Kind::Column };
            assert!(view.children.iter().all(|page| page.kind == Kind::PlaceholderWidget && page.children.len() == 1 && page.children[0].kind == inside));
            let mut project = Project::blank("Pages");
            let mut single = view.clone();
            single.children.truncate(1);
            let (view_id, only) = (single.id, single.children[0].id);
            project.pages[0].root.children.push(single);
            let source = page_file(&project, &project.pages[0]).text;
            assert!(balanced(&source));
            let ctx = egui::Context::default();
            let mut app = crate::app::FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.open_project(project, None);
            app.selected = Some(only);
            app.delete_selected();
            assert!(app.root().unwrap().find(only).is_some(), "{kind:?} kept its only page");
            app.root_mut().unwrap().find_mut(view_id).unwrap().children.push(default_page());
            app.selected = Some(only);
            app.delete_selected();
            assert!(app.root().unwrap().find(only).is_none());
        }
    }

    fn default_page() -> Node {
        crate::extra::default_tab_page()
    }

    #[test]
    fn saved_tab_bars_become_tabs_and_pages() {
        let mut project = Project::blank("Old tabs");
        let mut bar = Node::new(Kind::TabBar);
        bar.children = vec![Node::new(Kind::Text), Node::new(Kind::Image)];
        bar.props.options = vec!["First".into(), "Second".into(), "Third".into()];
        project.pages[0].root.children.push(bar);
        crate::extra::upgrade_tab_bars(&mut project);
        let bar = &project.pages[0].root.children[0];
        let (tabs, pages) = crate::model::tab_bar_parts(bar);
        assert_eq!(tabs.iter().map(|t| t.props.text.as_str()).collect::<Vec<_>>(), ["First", "Second", "Third"]);
        assert_eq!(pages.iter().map(|p| p.children[0].kind).collect::<Vec<_>>(), [Kind::Text, Kind::Image, Kind::Column]);
        assert!(bar.props.options.is_empty());
    }

    #[test]
    fn saved_rich_text_spans_become_span_widgets() {
        let mut project = Project::blank("Old");
        let mut rich = Node::new(Kind::RichText);
        rich.children.clear();
        rich.props.options = vec!["Hello ".into(), "World".into()];
        rich.props.color = ColorRef::theme("Primary");
        project.pages[0].root.children.push(rich);
        crate::extra::upgrade_rich_text_spans(&mut project);
        let rich = &project.pages[0].root.children[0];
        assert!(rich.props.options.is_empty() && rich.props.color == ColorRef::None);
        assert_eq!(rich.children.len(), 2);
        assert!(!rich.children[0].props.bold && rich.children[1].props.bold);
        assert_eq!(rich.children[1].props.color, ColorRef::theme("Primary"));
    }

    #[test]
    fn scaffold_options_persist_and_reach_both_flutter_scaffolds() {
        let mut project = project_from_template("Travel App", "Scaffold Options");
        let id = project.pages[0].id;
        let mut saved = serde_json::to_value(&project).unwrap();
        for key in ["exclude_background_dismiss_from_accessibility", "disable_android_back_button", "disable_resize_to_avoid_bottom_inset"] {
            saved["pages"][0][key] = true.into();
        }
        project = serde_json::from_value(saved).unwrap();
        let roundtrip = serde_json::to_value(&project).unwrap();
        for key in ["exclude_background_dismiss_from_accessibility", "disable_android_back_button", "disable_resize_to_avoid_bottom_inset"] {
            assert_eq!(roundtrip["pages"][0][key], true, "Lost saved option {key}");
        }
        let source = page_file(&project, project.page(id).unwrap()).text;
        assert!(source.contains("excludeFromSemantics: true,"));
        assert!(source.contains("PopScope(\n        canPop: false,"));
        assert!(source.contains("resizeToAvoidBottomInset: false,"));
        assert!(balanced(&source));
        let main = main_file(&project).text;
        assert!(main.contains("NavBarPage(initialPage: 'HomePage', disableResizeToAvoidBottomInset: true)"));
        assert!(main.contains("resizeToAvoidBottomInset: !widget.disableResizeToAvoidBottomInset,"));
        assert!(balanced(&main));
    }

    #[test]
    fn keyboard_dismiss_and_old_page_settings_keep_their_meaning() {
        let mut project = Project::blank("Keyboard");
        project.pages[0].hide_keyboard_on_tap = false;
        let source = page_file(&project, &project.pages[0]).text;
        assert!(!source.contains("onTap:"), "Disabled dismissal still adds a tap action");
        let mut old = serde_json::to_value(&project).unwrap();
        for page in old["pages"].as_array_mut().unwrap() {
            for key in ["exclude_background_dismiss_from_accessibility", "disable_android_back_button", "disable_resize_to_avoid_bottom_inset"] {
                page.as_object_mut().unwrap().remove(key);
            }
        }
        let restored: Project = serde_json::from_value(old).unwrap();
        let source = page_file(&restored, &restored.pages[0]).text;
        assert!(!source.contains("PopScope("));
        assert!(!source.contains("excludeFromSemantics: true"));
        assert!(!source.contains("resizeToAvoidBottomInset: false"));
        project.pages[0].hide_keyboard_on_tap = true;
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("FocusScope.of(context).unfocus();"));
        assert!(source.contains("FocusManager.instance.primaryFocus?.unfocus();"));
    }

    #[test]
    fn scaffold_browser_fixture_exports_the_actual_page_generator() {
        let project = crate::audit::scaffold_fixture();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/scaffold-options-export");
        export(&project, &dir).unwrap();
        std::fs::write(dir.join("project.json"), serde_json::to_string_pretty(&project).unwrap()).unwrap();
        for file in all_files(&project).into_iter().filter(|f| f.path.ends_with(".dart")) {
            assert!(balanced(&file.text), "Unbalanced {}", file.path);
        }
    }

    #[test]
    fn scaffold_edge_masks_export_without_losing_independent_mode_or_old_projects() {
        let mut project = Project::blank("Edge Masks");
        let mut old = serde_json::to_value(&project).unwrap();
        old["pages"][0].as_object_mut().unwrap().remove("safe_area_edges");
        let restored: Project = serde_json::from_value(old).unwrap();
        assert_eq!(restored.pages[0].safe_area_edges, None);
        for mask in 0..16 {
            let edges = SafeAreaEdges { left: mask & 1 != 0, top: mask & 2 != 0, right: mask & 4 != 0, bottom: mask & 8 != 0 };
            project.pages[0].safe_area = false;
            project.pages[0].safe_area_edges = Some(edges);
            let source = page_file(&project, &project.pages[0]).text;
            for (label, value) in [("left", edges.left), ("top", edges.top), ("right", edges.right), ("bottom", edges.bottom)] {
                assert!(source.contains(&format!("          {label}: {value},")));
            }
            assert!(source.contains("body: SafeArea("));
            assert!(balanced(&source));
        }
        project.pages[0].select_safe_area_mode(true);
        let edges = project.pages[0].safe_area_edges;
        project.pages[0].select_safe_area_mode(true);
        assert_eq!(project.pages[0].safe_area_edges, edges);
        project.pages[0].safe_area_edges = Some(SafeAreaEdges::all(false));
        project.pages[0].select_safe_area_mode(true);
        assert_eq!(project.pages[0].safe_area_edges, Some(SafeAreaEdges::all(true)));
    }

    #[test]
    fn empty_spaced_layout_exports_a_typed_widget_list() {
        let mut project = Project::blank("Empty");
        project.pages[0].root.props.spacing = 8.0;
        let source = page_file(&project, &project.pages[0]).text;
        assert!(source.contains("children: <Widget>["));
        assert!(source.contains("].divide(SizedBox(height: 8.0))"));
    }

    #[test]
    fn edited_files_are_kept() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch/keep");
        std::fs::create_dir_all(&dir).unwrap();
        let _ = std::fs::write(dir.join(".flowcraft-reset"), "");
        std::fs::create_dir_all(dir.join(".flowcraft")).unwrap();
        std::fs::write(dir.join(".flowcraft/generated.json"), "{}").unwrap();
        let v1 = vec![CodeFile { path: "lib/a.dart".into(), text: "one".into() }];
        assert_eq!(write_generated(&dir, &v1).unwrap(), (1, vec![]));
        assert!(lock_file(&kitchen_sink(), &dir, "lib/nope.dart").is_err());
        // FlowCraft's own update goes through
        let v2 = vec![CodeFile { path: "lib/a.dart".into(), text: "two".into() }];
        assert_eq!(write_generated(&dir, &v2).unwrap(), (1, vec![]));
        // someone edits the file: the next export keeps it
        std::fs::write(dir.join("lib/a.dart"), "edited by an agent").unwrap();
        let v3 = vec![CodeFile { path: "lib/a.dart".into(), text: "three".into() }];
        assert_eq!(write_generated(&dir, &v3).unwrap(), (0, vec!["lib/a.dart".to_string()]));
        assert_eq!(std::fs::read_to_string(dir.join("lib/a.dart")).unwrap(), "edited by an agent");
    }

    /// Brackets outside string literals must balance in every generated file.
    fn balanced(text: &str) -> bool {
        let mut stack = vec![];
        let mut quote: Option<char> = None;
        let mut prev = ' ';
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            // skip // comments (they may hold apostrophes)
            if quote.is_none() && c == '/' && chars.peek() == Some(&'/') {
                for n in chars.by_ref() {
                    if n == '\n' {
                        break;
                    }
                }
                prev = '\n';
                continue;
            }
            if let Some(q) = quote {
                if c == q && prev != '\\' {
                    quote = None;
                }
            } else if c == '\'' || c == '"' {
                quote = Some(c);
            } else if "([{".contains(c) {
                stack.push(c);
            } else if ")]}".contains(c) {
                let open = stack.pop();
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if open != Some(want) {
                    return false;
                }
            }
            prev = if prev == '\\' && c == '\\' { ' ' } else { c };
        }
        stack.is_empty()
    }

    #[test]
    fn palette_has_every_widget() {
        let mut seen = std::collections::HashSet::new();
        for cat in PALETTE {
            seen.extend(cat.kinds.iter().copied());
        }
        assert_eq!(seen.len(), palette_widget_count(""));
    }

    #[test]
    fn every_template_exports_balanced_dart() {
        for t in PROJECT_TEMPLATES {
            let p = project_from_template(t, "Test App");
            for f in all_files(&p) {
                if f.path.ends_with(".dart") {
                    assert!(balanced(&f.text), "{} from {t} is unbalanced:\n{}", f.path, f.text);
                }
            }
        }
    }

    #[test]
    fn every_widget_exports_balanced_dart() {
        let mut p = Project::blank("All");
        let mut seen = std::collections::HashSet::new();
        for cat in PALETTE {
            for k in cat.kinds {
                if seen.insert(*k) {
                    let mut n = Node::new(*k);
                    n.props.flex = 1;
                    n.props.padding = [4.0; 4];
                    n.props.visible_if = "flag".into();
                    n.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: Action::templates() });
                    p.pages[0].root.children.push(n);
                }
            }
        }
        p.app_state.push(Variable::new("flag", VarType::Boolean, "true"));
        let mut calls: Vec<Action> = crate::actions::CATALOG.iter().map(|d| Action::Do(crate::actions::new_call(d))).collect();
        calls.push(Action::Conditional { condition: Condition { left: "flag".into(), op: CondOp::IsTrue, right: String::new(), ..Default::default() }, then: Action::templates(), else_ifs: vec![], otherwise: vec![Action::Terminate] });
        calls.push(Action::Conditional {
            condition: Condition { left: "flag".into(), op: CondOp::IsTrue, right: String::new(), extra: vec![Condition { left: "count".into(), op: CondOp::Greater, right: "1".into(), ..Default::default() }], any: true },
            then: vec![],
            else_ifs: vec![ElseIf { condition: Condition { left: "count".into(), op: CondOp::Equal, right: "0".into(), ..Default::default() }, actions: Action::templates() }],
            otherwise: vec![Action::LoopBreak],
        });
        calls.push(Action::Loop { condition: Condition { left: "flag".into(), op: CondOp::Equal, right: "x".into(), ..Default::default() }, body: vec![Action::LoopBreak] });
        calls.push(Action::Parallel { branches: vec![Action::templates(), vec![]] });
        calls.push(Action::TryCatch { body: Action::templates(), catch: vec![] });
        p.pages[0].state.push(Variable::new("count", VarType::Integer, "0"));
        p.pages[0].on_load = calls;
        for f in all_files(&p) {
            if f.path.ends_with(".dart") {
                assert!(balanced(&f.text), "{} is unbalanced:\n{}", f.path, f.text);
            }
        }
    }
}

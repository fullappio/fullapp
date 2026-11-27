pub(crate) use crate::widgets::code::*;
use crate::codegen::*;
use crate::model::*;

impl Gen<'_> {
    pub(crate) fn icon_code(&self, p: &WidgetProps) -> String {
        self.bound_icon(p, "icon", p.icon())
    }

    pub(crate) fn bound_icon(&self, p: &WidgetProps, key: &str, name: &str) -> String {
        if let Some(b) = p.bindings.get(key).filter(|b| b.ty == Some(VarType::String)) {
            return self.passed_icon(p, key, b, name).unwrap_or_else(|| icon(name));
        }
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| icon(name))
    }

    fn passed_icon(&self, p: &WidgetProps, key: &str, b: &crate::bindings::Binding, name: &str) -> Option<String> {
        if b.source != crate::bindings::Source::ComponentParameter { return None; }
        let mut names: Vec<String> = vec![];
        let roots = self.project.roots().into_iter();
        for root in roots {
            root.walk(&mut |n| {
                if n.kind != Kind::ComponentRef || b.page.is_some_and(|c| n.props.component() != c) { return; }
                let value = match n.inspector.component_arguments.get(&b.name) {
                    Some(input) if input.variable.is_none() => Some(input.value.clone()),
                    Some(_) => None,
                    None => n.props.custom_args().get(&b.name).cloned(),
                };
                if let Some(v) = value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty() && crate::icon_picker::known(v)) {
                    if !names.contains(&v) { names.push(v); }
                }
            });
        }
        if names.is_empty() { return None; }
        let entries: Vec<String> = names.iter().map(|n| format!("{}: {}", state_literal(VarType::String, n), icon(n))).collect();
        let value = crate::bindings::dart_value(self.project, p, key)?;
        Some(format!("(<String, IconData>{{{}}}[{value}] ?? {})", entries.join(", "), icon(name)))
    }

    pub(crate) fn radius_code(&self, p: &WidgetProps) -> String {
        let corners: Option<Vec<f32>> = p.spec.get("radii").map(|s| s.split(',').filter_map(|x| x.trim().parse().ok()).collect()).filter(|v: &Vec<f32>| v.len() == 4);
        let corner_bound = crate::widgets::RADIUS_KEYS.iter().any(|k| p.bindings.contains_key(*k));
        if corners.is_some() || corner_bound {
            let v = corners.unwrap_or_else(|| vec![p.radius(); 4]);
            let names = ["topLeft", "topRight", "bottomLeft", "bottomRight"];
            let parts: Vec<String> = (0..4).map(|i| format!("{}: Radius.circular({:.1})", names[i], self.number(p, crate::widgets::RADIUS_KEYS[i], v[i]))).collect();
            format!("BorderRadius.only({})", parts.join(", "))
        } else {
            format!("BorderRadius.circular({:.1})", self.number(p, "radius", p.radius()))
        }
    }

    pub(crate) fn bound_look(&self, p: &WidgetProps, text: &str, look: &crate::model::TextLook, text_key: &str) -> String {
        let keys = crate::right::look_keys(text_key);
        let names = ["fontSize", "color", "lineHeight", "letterSpacing"];
        let values = keys.map(|k| crate::bindings::dart_value(self.project, p, k));
        let extra: Vec<String> = values.iter().zip(names).filter_map(|(v, n)| v.as_ref().map(|v| format!("{n}: {v}"))).collect();
        let mut look = look.clone();
        if values[0].is_some() { look.size = 0.0; }
        if values[1].is_some() { look.color = ColorRef::None; }
        if values[2].is_some() { look.line_height = 0.0; }
        if values[3].is_some() { look.letter_spacing = 0.0; }
        let look = &look;
        let base = text_look_widget(text, look);
        if extra.is_empty() { return base; }
        let style = style(&look.style);
        if let Some(at) = base.find(&format!("{style}.override(")) {
            let open = at + style.len() + ".override(".len();
            format!("{}{}, {}", &base[..open], extra.join(", "), &base[open..])
        } else {
            base.replacen(&style, &format!("{style}.override({})", extra.join(", ")), 1)
        }
    }

    pub(crate) fn spec_color(&self, p: &WidgetProps, kind: Kind, key: &str) -> Option<String> {
        if let Some(v) = crate::bindings::dart_value(self.project, p, key) { return Some(v); }
        let c = crate::widget_specs::color(p, kind, key);
        (c != ColorRef::None).then(|| color(&c))
    }

    pub(crate) fn spec_on(&self, p: &WidgetProps, kind: Kind, key: &str) -> String {
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| crate::widget_specs::on(p, kind, key).to_string())
    }

    pub(crate) fn spec_text(&self, p: &WidgetProps, kind: Kind, key: &str) -> String {
        crate::bindings::dart_value(self.project, p, key).unwrap_or_else(|| dart_str(&crate::widget_specs::text(p, kind, key)))
    }

    pub(crate) fn spec_style(&self, p: &WidgetProps, kind: Kind, prefix: &str) -> String {
        use crate::widget_specs as ws;
        let mut extra = vec![];
        let size_key = format!("{prefix}.size");
        if p.bindings.contains_key(&size_key) { extra.push(format!("fontSize: {}", self.number(p, &size_key, 0.0))); }
        else if let Some(size) = ws::opt(p, kind, &size_key) { extra.push(format!("fontSize: {size:.1}")); }
        if let Some(c) = self.spec_color(p, kind, &format!("{prefix}.color")) { extra.push(format!("color: {c}")); }
        let base = style(&ws::text(p, kind, &format!("{prefix}.style")));
        if extra.is_empty() { base } else { format!("{base}.override({})", extra.join(", ")) }
    }

    pub(crate) fn text_style_code(&self, p: &WidgetProps, base: &str) -> String {
        let mut extra = String::new();
        if *p.color() != ColorRef::None || p.bindings.contains_key("color") { extra.push_str(&format!("color: {}, ", self.bound_color(p, "color", p.color()))); }
        if p.font_size() > 0.0 || p.bindings.contains_key("font_size") { extra.push_str(&format!("fontSize: {:.1}, ", self.number(p, "font_size", p.font_size()))); }
        let b = p.button();
        if p.bold() { extra.push_str("fontWeight: FontWeight.w600, "); } else if b.font_weight != 400 && b.font_weight != 0 { extra.push_str(&format!("fontWeight: FontWeight.w{}, ", b.font_weight)); }
        if !b.font_family.is_empty() { extra.push_str(&format!("fontFamily: '{}', ", b.font_family.replace('\'', ""))); }
        if p.italic() { extra.push_str("fontStyle: FontStyle.italic, "); }
        match (p.underline(), b.strikethrough) {
            (true, true) => extra.push_str("decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), "),
            (true, false) => extra.push_str("decoration: TextDecoration.underline, "),
            (false, true) => extra.push_str("decoration: TextDecoration.lineThrough, "),
            _ => {}
        }
        if b.letter_spacing != 0.0 || p.bindings.contains_key("letter_spacing") { extra.push_str(&format!("letterSpacing: {}, ", self.number(p, "letter_spacing", dart_f32(b.letter_spacing)))); }
        if b.line_height > 0.0 || p.bindings.contains_key("line_height") { extra.push_str(&format!("lineHeight: {:.2}, ", self.number(p, "line_height", b.line_height))); }
        if !b.text_shadows.is_empty() {
            let shadows: Vec<String> = b.text_shadows.iter().map(|s| format!("Shadow(color: Color(0x40000000), offset: Offset({:.1}, {:.1}), blurRadius: {:.1})", s[0], s[1], s[2])).collect();
            extra.push_str(&format!("shadows: [{}], ", shadows.join(", ")));
        }
        if extra.is_empty() { style(base) } else { format!("{}.override({})", style(base), extra.trim_end_matches(", ")) }
    }
}

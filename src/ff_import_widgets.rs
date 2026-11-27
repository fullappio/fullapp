//! The widgets `ff_import::Reader::apply` didn't read (their settings were lost on the canvas, which drew them at a new
//! widget's defaults: « Example Tab », « Title », the Markdown sample): Tab and TabBar, the check boxes and switches with
//! a title, VerticalDivider, Markdown, RatingBar, Slider, Badge, Blur, Transform, ToggleIcon, Carousel, StaggeredView,
//! CountController, VideoPlayer, Timer, PinCode, Tooltip, RadioButton, CheckboxGroup, Barcode, Calendar, Signature,
//! AspectRatio, the hero of a picture, and the Scaffold's FloatingActionButton and drawers (`page_elements`).
//! The names are those of FlutterFlow's current export (`marketplace_import::migrate` brings the old templates to it).

use super::{at, colour, dimensions, flag, icon_value, num, padding_of, radius, text_of, words, Reader};
use crate::model::*;
use serde_json::Value;

/// An icon value (`{inputValue: {iconDataValue, sizeValue, colorValue}}`): its name, size and colour.
fn icon_of(v: &Value, path: &str) -> (Option<String>, Option<f32>, Option<ColorRef>) {
    let Some(icon) = at(v, path).map(|i| i.get("inputValue").unwrap_or(i)) else { return (None, None, None) };
    (at(icon, "iconDataValue.inputValue").and_then(icon_value), num(icon, "sizeValue.inputValue"), colour(icon, "colorValue"))
}

/// A text style (`{themeStyle, colorValue, fontSizeValue, fontWeightValue}`) on a widget's own text.
fn style(p: &mut WidgetProps, v: &Value) {
    if let Some(s) = text_of(v, "themeStyle") { *p.style_mut() = super::theme_style(&s); }
    if let Some(c) = colour(v, "colorValue") { *p.color_mut() = c; }
    if let Some(size) = num(v, "fontSizeValue.inputValue") { *p.font_size_mut() = size; }
    // The weight as written (w700 is w700, not the w600 of Bold), as `ff_import_props::text_look` keeps it.
    if let Some(w) = text_of(v, "fontWeightValue.inputValue").and_then(|w| w.trim_start_matches('w').parse::<u16>().ok()) {
        *p.bold_mut() = w == 600;
        p.button_mut().font_weight = w;
    }
}

/// A text style (`{themeStyle, colorValue, fontSizeValue, fontWeightValue, fontFamily, heightValue, letterSpacingValue}`)
/// as a look of its own (a list tile's title or subtitle, `TextLook`).
fn text_look(l: &mut TextLook, v: &Value) {
    if let Some(s) = text_of(v, "themeStyle") { l.style = super::theme_style(&s); }
    if let Some(c) = colour(v, "colorValue") { l.color = c; }
    if let Some(size) = num(v, "fontSizeValue.inputValue").filter(|s| *s > 0.0) { l.size = size; }
    if let Some(w) = text_of(v, "fontWeightValue.inputValue").and_then(|w| w.trim_start_matches('w').parse::<u16>().ok()) { l.weight = w; }
    if let Some(f) = text_of(v, "fontFamily").filter(|f| !f.is_empty()) { l.family = f; }
    if let Some(h) = num(v, "heightValue.inputValue").filter(|h| *h > 0.0) { l.line_height = h; }
    if let Some(s) = num(v, "letterSpacingValue.inputValue") { l.letter_spacing = s; }
}

/// A radius (`{allValue, topLeftValue, …, type}`) as its four corners (top left, top right, bottom left, bottom
/// right): « all » for FF_BORDER_RADIUS_ALL or when no corner is written, else each corner (0 when left out).
fn corners_of(r: Option<&Value>) -> Option<[f32; 4]> {
    let r = r.filter(|r| r.is_object())?;
    let all = num(r, "allValue.inputValue").filter(|x| x.is_finite());
    if text_of(r, "type").as_deref() == Some("FF_BORDER_RADIUS_ALL") { return all.map(|a| [a; 4]); }
    let c = ["topLeft", "topRight", "bottomLeft", "bottomRight"].map(|k| num(r, &format!("{k}Value.inputValue")).filter(|x| x.is_finite()));
    if c.iter().all(Option::is_none) { return all.map(|a| [a; 4]); }
    Some(c.map(|x| x.unwrap_or(0.0)))
}

/// A size kept as two rows of the panel (`w_key`, `h_key`: a number, "inf" to fill, with "<key>_unit" "%" for a share
/// of the screen), from FlutterFlow's `dimensions` at `path`; a size set from a variable is bound to its row once the
/// project's variables are known (`ff_import_actions::import`).
fn spec_dims(p: &mut WidgetProps, v: &Value, path: &str, w_key: &str, h_key: &str) {
    let Some(d) = at(v, path) else { return };
    for (axis, key) in [("width", w_key), ("height", h_key)] {
        if let Some(px) = num(d, &format!("{axis}.pixelsValue.inputValue")) {
            p.spec.insert(key.into(), if px.is_finite() { px.to_string() } else { "inf".into() });
            p.spec.remove(&format!("{key}_unit"));
        } else if let Some(pct) = num(d, &format!("{axis}.percentOfScreenSizeValue.inputValue")) {
            p.spec.insert(key.into(), pct.to_string());
            p.spec.insert(format!("{key}_unit"), "%".into());
        } else if let Some(value) = at(d, &format!("{axis}.pixelsValue")).filter(|x| x.get("variable").is_some()) {
            p.spec.insert(crate::ff_import_actions::raw_bind_key(key, VarType::Double), value.to_string());
        }
    }
}

/// A text style written on a widget (`{themeStyle, colorValue, fontSizeValue, fontWeightValue, fontFamily}`) as a style
/// group of the panel's rows: `key` the theme style's name, `<key>.color`, `<key>.size`, `<key>.weight`, `<key>.family`
/// (`form_kit::spec_style`).
fn spec_style_of(p: &mut WidgetProps, key: &str, v: &Value) {
    if let Some(s) = text_of(v, "themeStyle") { p.spec.insert(key.into(), super::theme_style(&s)); }
    if let Some(c) = colour(v, "colorValue") { p.spec.insert(format!("{key}.color"), crate::widget_specs::encode_color(&c)); }
    if let Some(size) = num(v, "fontSizeValue.inputValue").filter(|s| *s > 0.0) { p.spec.insert(format!("{key}.size"), size.to_string()); }
    if let Some(w) = text_of(v, "fontWeightValue.inputValue").and_then(|w| w.trim_start_matches('w').parse::<u16>().ok()) { p.spec.insert(format!("{key}.weight"), w.to_string()); }
    if let Some(f) = text_of(v, "fontFamily").filter(|f| !f.is_empty()) { p.spec.insert(format!("{key}.family"), f); }
}

impl Reader<'_> {
    /// The settings of the widgets `apply` leaves out (see the module).
    pub(super) fn apply_more(&mut self, n: &mut Node, v: &Value, owner: Option<u64>) {
        let kind = n.kind;
        let p = &mut n.props;
        // A picture's Hero (any widget may carry one in the old templates: Container, Image).
        if let Some(hero) = v.get("hero") {
            if flag(hero, "enabled") == Some(true) {
                p.form_mut().hero = true;
                if let Some(tag) = text_of(hero, "tagValue.inputValue") { p.spec.insert("hero_tag".into(), tag); }
            }
        }
        let group = |name: &str| v.get(name).cloned().unwrap_or(Value::Null);
        // A Container's shadow as written (its colour, blur, spread and offset), not only an elevation's.
        if let Some(sh) = at(v, "container.boxDecoration.boxShadow").filter(|_| kind == Kind::Container) {
            if num(sh, "blurRadiusValue.inputValue").is_some_and(|b| b > 0.0) || colour(sh, "colorValue").is_some() {
                p.container_mut().box_shadow = true;
                if let Some(c) = colour(sh, "colorValue") { crate::layout_props::set_spec_color(p, "shadow_color", &c); }
                for (key, path) in [("shadow_blur", "blurRadiusValue"), ("shadow_spread", "spreadRadiusValue"), ("shadow_dx", "dxValue"), ("shadow_dy", "dyValue")] {
                    if let Some(x) = num(sh, &format!("{path}.inputValue")) { p.spec.insert(key.into(), crate::shaders::dart_double(x as f64)); }
                }
            }
        }
        // A Container's gradient (its colours, transition points, angle; linear or radial): FinWallet's VISA card.
        if let Some(g) = at(v, "container.boxDecoration.gradient").filter(|_| kind == Kind::Container) {
            let stops: Vec<(ColorRef, Option<f32>)> = g.get("colors").and_then(Value::as_array).cloned().unwrap_or_default().iter()
                .filter_map(|c| Some((colour(c, "color")?, text_of(c, "transitionPoint.inputValue.serializedValue").and_then(|t| t.parse().ok()).or_else(|| num(c, "transitionPoint.inputValue")))))
                .collect();
            if stops.len() >= 2 {
                *p.gradient_mut() = true;
                *p.fill_mut() = stops[0].0.clone();
                crate::layout_props::set_gradient_colors(p, &stops.iter().map(|(c, _)| c.clone()).collect::<Vec<_>>());
                if stops.iter().any(|(_, s)| s.is_some()) {
                    p.spec.insert("gradient_stops".into(), stops.iter().map(|(_, s)| s.map(|x| x.to_string()).unwrap_or_default()).collect::<Vec<_>>().join(","));
                }
                if let Some(a) = num(g, "angleValue.inputValue") { p.spec.insert("gradient_angle".into(), a.to_string()); }
                if text_of(g, "type").or_else(|| text_of(g, "gradientType")).is_some_and(|t| t.to_uppercase().contains("RADIAL")) {
                    p.spec.insert("gradient_type".into(), "radial".into());
                    if let Some(r) = num(g, "radiusValue.inputValue") { p.spec.insert("gradient_radius".into(), r.to_string()); }
                }
            }
        }
        // A text FlutterFlow didn't write is empty (proto3 leaves out ""), not a new widget's sample text.
        let says = |t: Option<&Value>| t.is_some_and(|t| ["textValue", "translatableText", "inputValue", "variable", "legacyText"].iter()
            .any(|k| t.get(*k).is_some_and(|x| !x.as_object().is_some_and(|o| o.is_empty()))));
        // A text's own family, line height and letter spacing (Text, RichTextSpan, a Button's text).
        let own = match kind { Kind::Text => v.get("text"), Kind::RichTextSpan => at(v, "richTextSpan.textSpan"), Kind::Button => at(v, "button.text"), _ => None };
        if let Some(t) = own {
            if let Some(f) = text_of(t, "fontFamily").filter(|f| !f.is_empty()) { p.button_mut().font_family = f; }
            if let Some(h) = num(t, "heightValue.inputValue").filter(|h| *h > 0.0) { p.button_mut().line_height = h; }
            if let Some(l) = num(t, "letterSpacingValue.inputValue") { p.button_mut().letter_spacing = l; }
            if kind == Kind::Text {
                if let Some(o) = text_of(t, "overflowReplacement") {
                    match o.as_str() { "ELLIPSIS" => *p.text_overflow_mut() = Some(TextOverflowMode::Ellipsis), "CLIP" => *p.text_overflow_mut() = Some(TextOverflowMode::Clip), "FADE" => *p.text_overflow_mut() = Some(TextOverflowMode::Fade), _ => {} }
                }
            }
        }
        // A button's text without a colour of its own is in its style's colour, not a new button's white (Treads.io's
        // « Continue as guest » on a light fill).
        if kind == Kind::Button && at(v, "button.text.colorValue").is_none() {
            *p.color_mut() = self.style_colours.get(p.style()).cloned().unwrap_or_else(|| ColorRef::theme(Theme::style_default_color(p.style())));
        }
        match kind {
            Kind::Text if !says(v.get("text")) => p.text_mut().clear(),
            Kind::RichTextSpan if !says(at(v, "richTextSpan.textSpan")) => p.text_mut().clear(),
            Kind::ProgressBar if !says(at(v, "progressBar.text")) => p.text_mut().clear(),
            Kind::Tab if !says(at(v, "tab.text")) => p.text_mut().clear(),
            Kind::AudioPlayer if !says(at(v, "audioPlayer.audio.title")) => p.text_mut().clear(),
            Kind::Expandable if !says(at(v, "expandable.header")) && p.text() == "Expandable header" => p.text_mut().clear(),
            _ => {}
        }
        match kind {
            Kind::Tab => {
                let t = group("tab");
                if let Some(s) = self.text(p, "text", t.get("text"), owner) { *p.text_mut() = s; }
                if let Some(text) = t.get("text") { style(p, text); }
                let (icon, size, c) = icon_of(&t, "iconValue");
                *p.icon_mut() = icon.unwrap_or_default();
                if let Some(size) = size { *p.icon_size_mut() = size; }
                if let Some(c) = c { *p.color_mut() = c; }
                if let Some(h) = flag(&t, "horizontal") { *p.icon_inline_mut() = h; }
            }
            Kind::TabBar => {
                let t = group("tabBar");
                if let Some(c) = colour(&t, "labelColorValue") { *p.color_mut() = c; }
                if let Some(label) = t.get("labelStyle") { if let Some(s) = text_of(label, "themeStyle") { *p.style_mut() = super::theme_style(&s); } if let Some(size) = num(label, "fontSizeValue.inputValue") { *p.font_size_mut() = size; } }
                let tb = p.tab_bar_mut();
                if let Some(c) = colour(&t, "unselectedLabelColorValue") { tb.unselected_label_color = c; }
                if let Some(c) = colour(&t, "indicatorColorValue") { tb.indicator_color = c; }
                if let Some(w) = num(&t, "indicatorWeightValue.inputValue") { tb.indicator_weight = w; }
                if let Some(c) = colour(&t, "backgroundColorValue") { tb.fill_color = c; }
                if let Some(c) = colour(&t, "unselectedBackgroundColorValue") { tb.idle_fill_color = c; }
                if let Some(c) = colour(&t, "borderColorValue") { tb.border_color = c; }
                if let Some(c) = colour(&t, "unselectedBorderColorValue") { tb.idle_border_color = c; }
                if let Some(w) = num(&t, "borderWidthValue.inputValue") { tb.border_width = w; }
                if let Some(r) = num(&t, "borderRadiusValue.inputValue") { tb.border_radius = r; }
                if let Some(e) = num(&t, "elevationValue.inputValue") { tb.elevation = e; }
                if let Some(m) = t.get("buttonMargin").and_then(padding_of) { tb.button_margin = m; }
                if let Some(m) = t.get("tabbarMargin").and_then(padding_of) { tb.padding = m; }
                if let Some(m) = t.get("labelPadding").and_then(padding_of) { tb.label_padding = Some(m); }
                if let Some(i) = num(&t, "initialIndexValue.inputValue") { tb.initial_index = i as u32; }
                if let Some(b) = flag(&t, "tabOnBottomValue.inputValue") { tb.at_bottom = b; }
                if let Some(s) = flag(&t, "scrollableValue.inputValue") { tb.scrollable = s; }
                if let Some(s) = flag(&t, "preventSwipeToSwitchTabsValue.inputValue") { tb.prevent_swipe = s; }
                if let Some(k) = flag(&t, "keepTabStateAlive") { tb.keep_alive = k; }
                match text_of(&t, "tabBarStyle").as_deref() {
                    Some(s) if s.contains("TOGGLE") => tb.style = TabBarStyle::ToggleButton,
                    Some(s) if s.contains("BUTTON") => tb.style = TabBarStyle::Button,
                    Some(_) => tb.style = TabBarStyle::Indicator,
                    None => {}
                }
            }
            Kind::VerticalDivider => {
                let d = group("verticalDivider");
                if let Some(c) = colour(&d, "colorValue") { *p.color_mut() = c; }
                // Thickness is the line's (`thickness:`); Width the divider's own extent (`width:`, Line Width in the panel).
                if let Some(t) = num(&d, "thicknessValue.inputValue") { *p.border_width_mut() = t; }
                if let Some(w) = num(&d, "widthValue.inputValue").filter(|w| w.is_finite()) { p.form_mut().line_width = Some(w); }
                if let Some(h) = num(&d, "heightValue.inputValue") {
                    if h.is_finite() { p.height_mode = SizeMode::Fixed; p.height = h; } else { p.height_mode = SizeMode::Fill; }
                }
                if let Some(i) = num(&d, "indentValue.inputValue") { p.form_mut().indent = Some(i); }
                if let Some(i) = num(&d, "endIndentValue.inputValue") { p.form_mut().end_indent = Some(i); }
            }
            Kind::Checkbox | Kind::CheckboxListTile | Kind::SwitchListTile => {
                let name = match kind { Kind::Checkbox => "checkbox", Kind::CheckboxListTile => "checkboxListTile", _ => "switchListTile" };
                let c = group(name);
                if let Some(on) = flag(&c, "initialValueValue.inputValue") { *p.checked_mut() = on; }
                if let Some(col) = colour(&c, "activeColorValue") { *p.color_mut() = col; }
                if let Some(col) = colour(&c, "checkColorValue") { p.form_mut().check_color = col; }
                if let Some(col) = colour(&c, "uncheckedColorValue").or_else(|| colour(&c, "checkboxBorderColorValue")) { p.form_mut().check_border_color = col; }
                if let Some(on) = flag(&c, "circularCheckValue.inputValue").or_else(|| flag(&c, "circularCheck")) { p.form_mut().circular_check = on; }
                // Density as the panel names it (`widgets::checkbox::DENSITY_LIST`): Dense (COMPACT), Padded (PADDED, Flutter's
                // VisualDensity.standard), Platform Default.
                if let Some(d) = text_of(&c, "density") {
                    p.form_mut().density = if d.contains("PADDED") || d.contains("STANDARD") { "Standard" } else if d.contains("PLATFORM") { "Platform" } else { "Dense" }.into();
                }
                if let Some(col) = colour(&c, "activeTrackColorValue") { p.form_mut().active_track_color = col; }
                if kind == Kind::Checkbox {
                    if let Some(r) = radius(&c, "borderRadius") { p.form_mut().check_radius = r; }
                } else {
                    if let Some(s) = self.text(p, "text", c.get("title"), owner) { *p.text_mut() = s; }
                    if let Some(s) = self.text(p, "label", c.get("subtitle"), owner) { *p.label_mut() = s; }
                    if let Some(col) = colour(&c, "tileColorValue") { *p.fill_mut() = col; }
                    // The tile's own settings (`ListTileExtras`, what the panel and the code read): the title's and the
                    // subtitle's looks (not the widget's colour, which is the box's Active Color), Content Padding and
                    // the tile's corners (`shape: RoundedRectangleBorder(…)`).
                    let lt = p.list_tile_mut();
                    if let Some(t) = c.get("title") { text_look(&mut lt.title, t); }
                    if let Some(t) = c.get("subtitle") { text_look(&mut lt.subtitle, t); }
                    if let Some(pad) = c.get("contentPadding").and_then(padding_of) { lt.content_padding = Some(pad); }
                    if let Some(r) = corners_of(c.get("borderRadius")) { lt.radius = Some(r); }
                }
            }
            Kind::Markdown => {
                let m = group("markdown");
                if let Some(s) = text_of(&m, "dataValue.inputValue") { *p.text_mut() = s; }
                else if let Some(s) = self.text(p, "text", m.get("dataValue").map(|d| serde_json::json!({ "textValue": d })).as_ref(), owner) { *p.text_mut() = s; }
                if let Some(s) = flag(&m, "selectableValue.inputValue") { p.form_mut().selectable = s; }
            }
            Kind::RatingBar => {
                let r = group("ratingBar");
                if let Some(v) = num(&r, "initialRatingValue.inputValue") { *p.value_mut() = v; }
                if let Some(c) = num(&r, "iconCountValue.inputValue") { *p.max_mut() = c; }
                if let Some(s) = num(&r, "iconSizeValue.inputValue") { *p.icon_size_mut() = s; }
                let (icon, _, c) = icon_of(&r, "fullIconValue");
                if let Some(icon) = icon { *p.icon_mut() = icon; }
                if let Some(c) = c { *p.color_mut() = c; }
                if let Some(c) = colour(&r, "unratedColorValue") { p.form_mut().unrated_color = c; }
                if let Some(i) = flag(&r, "allowInteraction") { p.form_mut().interactive = i; }
                if let Some(pad) = r.get("iconPadding").and_then(padding_of) { p.form_mut().icon_padding = pad; }
                p.form_mut().vertical = text_of(&r, "direction").is_some_and(|d| d.contains("VERTICAL"));
            }
            Kind::Slider => {
                let s = group("slider");
                if let Some(v) = num(&s, "initialValueValue.inputValue") { *p.value_mut() = v; }
                if let Some(v) = num(&s, "minValue.inputValue") { *p.min_mut() = v; }
                if let Some(v) = num(&s, "maxValue.inputValue") { *p.max_mut() = v; }
                if let Some(c) = colour(&s, "activeColorValue") { *p.color_mut() = c; }
                if let Some(c) = colour(&s, "inactiveColorValue") { p.form_mut().inactive_color = c; }
                if let Some(b) = flag(&s, "showValue") { p.form_mut().show_value = b; }
                if let Some(d) = num(&s, "numDecimalPlaces") { p.form_mut().decimals = d as u8; }
                if let Some(st) = num(&s, "stepSize").filter(|s| *s > 0.0) { p.form_mut().step = Some(st); }
                if let Some(w) = num(&s, "widthValue.inputValue").filter(|w| w.is_finite()) { p.width_mode = SizeMode::Fixed; p.width = w; }
            }
            Kind::Badge => {
                let b = group("badge");
                if let Some(s) = self.text(p, "text", b.get("text"), owner) { *p.text_mut() = s; }
                if let Some(t) = b.get("text") { style(p, t); }
                if let Some(c) = colour(&b, "colorValue") { *p.fill_mut() = c; }
                if let Some(e) = num(&b, "elevationValue.inputValue") { *p.elevation_mut() = e; }
                if let Some(s) = flag(&b, "showBadgeValue.inputValue") { p.form_mut().show_badge = s; }
                if let Some(s) = flag(&b, "positionStartValue.inputValue") { p.form_mut().badge_start = s; }
                if let Some(a) = flag(&b, "animationValue.inputValue") { p.form_mut().animate = a; }
                if let Some(pad) = b.get("innerPadding").and_then(padding_of) { p.form_mut().badge_padding = pad; }
            }
            Kind::Blur => {
                let b = group("blur");
                if let Some(x) = num(&b, "sigmaXValue.inputValue") { *p.value_mut() = x; }
                if let Some(y) = num(&b, "sigmaYValue.inputValue") { p.form_mut().sigma_y = Some(y); }
                if let Some(on) = flag(&b, "blurValue.inputValue") { p.form_mut().apply_blur = on; }
                if let Some(on) = flag(&b, "backdrop") { p.form_mut().backdrop = on; }
                if let Some(r) = radius(&b, "borderRadius") { p.spec.insert("clip_radius".into(), r.to_string()); }
                if flag(&b, "isCircle") == Some(true) { p.spec.insert("clip_radius".into(), "999".into()); }
            }
            Kind::Transform => {
                let t = group("transform");
                if let Some(deg) = num(&t, "rotateInDegreesValue.inputValue") { p.spec.insert("type".into(), "Rotate".into()); p.spec.insert("rotate".into(), deg.to_string()); }
                else if let Some(x) = num(&t, "scale.xValue.inputValue").or_else(|| num(&t, "scale.yValue.inputValue")) { p.spec.insert("type".into(), "Scale".into()); p.spec.insert("scale".into(), x.to_string()); *p.value_mut() = x; }
                else if t.get("translate").is_some() {
                    p.spec.insert("type".into(), "Translate".into());
                    p.spec.insert("dx".into(), num(&t, "translate.xValue.inputValue").unwrap_or(0.0).to_string());
                    p.spec.insert("dy".into(), num(&t, "translate.yValue.inputValue").unwrap_or(0.0).to_string());
                } else if t.get("skew").is_some() {
                    p.spec.insert("type".into(), "Skew".into());
                    p.spec.insert("skew_x".into(), num(&t, "skew.xValue.inputValue").unwrap_or(0.0).to_string());
                    p.spec.insert("skew_y".into(), num(&t, "skew.yValue.inputValue").unwrap_or(0.0).to_string());
                }
                let (x, y) = (num(&t, "origin.xValue.inputValue").unwrap_or(0.0), num(&t, "origin.yValue.inputValue").unwrap_or(0.0));
                let origin = match (x.round() as i32, y.round() as i32) {
                    (-1, -1) => "Top Left", (0, -1) => "Top Center", (1, -1) => "Top Right", (-1, 0) => "Center Left", (1, 0) => "Center Right",
                    (-1, 1) => "Bottom Left", (0, 1) => "Bottom Center", (1, 1) => "Bottom Right", _ => "Center",
                };
                p.spec.insert("origin".into(), origin.into());
            }
            Kind::ToggleIcon => {
                let t = group("toggleIcon");
                if let Some(on) = flag(&t, "valueValue.inputValue").or_else(|| flag(&t, "valueValue.mostRecentInputValue")) { *p.checked_mut() = on; }
                // Its value set from a variable (a page state, a list that contains the item…): bound once the
                // project's variables are known (`ff_import_actions::import`).
                if let Some(value) = t.get("valueValue").filter(|v| v.get("variable").is_some()) {
                    p.spec.insert(crate::ff_import_actions::raw_bind_key("checked", VarType::Boolean), value.to_string());
                }
                let (icon, size, c) = icon_of(&t, "iconOnValue");
                if let Some(icon) = icon { *p.icon_mut() = icon; }
                if let Some(size) = size { *p.icon_size_mut() = size; }
                if let Some(c) = c { *p.color_mut() = c; }
                let (icon, size, c) = icon_of(&t, "iconOffValue");
                if let Some(icon) = icon { p.form_mut().off_icon = icon; }
                if size.is_some() { p.form_mut().off_icon_size = size; }
                if let Some(c) = c { p.form_mut().off_icon_color = c; }
            }
            Kind::Carousel => {
                let c = group("carousel");
                dimensions(p, &c, "dimensions");
                let s = p.carousel_mut();
                s.vertical = text_of(&c, "axis").is_some_and(|a| a.contains("VERTICAL"));
                if let Some(i) = num(&c, "initialPageIndexValue.inputValue") { s.initial_index = i as u32; }
                if let Some(b) = flag(&c, "infiniteScrollValue.inputValue") { s.loop_items = b; }
                if let Some(b) = flag(&c, "wrapItemsInCenterValue.inputValue") { s.center_items = b; }
                if let Some(f) = num(&c, "viewportFractionValue.inputValue") { s.viewport_fraction = f; }
                if let Some(f) = num(&c, "shrinkFactorValue.inputValue") { s.shrink_factor = f; }
                if let Some(a) = c.get("autoPlayOptions") {
                    // FlutterFlow's names (`autoPlayEnabledValue`, `animationDurationValue`, `animationDelayValue`,
                    // `replayAtLastItemValue`), and older ones.
                    if let Some(b) = flag(a, "autoPlayEnabledValue.inputValue").or_else(|| flag(a, "autoPlay")).or_else(|| flag(a, "autoPlayValue.inputValue")) { s.auto_play = b; }
                    if let Some(ms) = num(a, "animationDurationValue.inputValue").or_else(|| num(a, "autoPlayAnimationDurationMillisValue.inputValue")).or_else(|| num(a, "animationDurationMillisValue.inputValue")) { s.auto_play_duration_ms = ms as u32; }
                    if let Some(ms) = num(a, "animationDelayValue.inputValue").or_else(|| num(a, "autoPlayIntervalMillisValue.inputValue")).or_else(|| num(a, "delayMillisValue.inputValue")) { s.auto_play_delay_ms = ms as u32; }
                    if let Some(b) = flag(a, "replayAtLastItemValue.inputValue") { s.replay = b; }
                }
            }
            Kind::StaggeredView => {
                let s = group("staggeredView");
                if let Some(c) = num(&s, "crossAxisCountValue.inputValue") { *p.columns_mut() = c as u32; }
                if let Some(x) = num(&s, "crossAxisSpacingValue.inputValue") { *p.spacing_mut() = x; }
                if let Some(x) = num(&s, "mainAxisSpacingValue.inputValue") { p.form_mut().main_spacing = Some(x); }
                if let Some(b) = flag(&s, "shrinkWrapValue.inputValue") { p.spec.insert("shrink_wrap".into(), b.to_string()); }
                if let Some(b) = flag(&s, "allowScrollingValue.inputValue") { p.spec.insert("scrollable".into(), b.to_string()); }
                if let Some(x) = num(&s, "startSpacingValue.inputValue") { p.list_view_mut().start_spacing = Some(x); }
                if let Some(x) = num(&s, "endSpacingValue.inputValue") { p.list_view_mut().end_spacing = Some(x); }
            }
            Kind::CountController => {
                let c = group("countController");
                if let Some(v) = num(&c, "initialCountValue.inputValue") { *p.value_mut() = v; }
                // Step Size (`p.step`, what the panel and `stepSize:` read).
                if let Some(s) = num(&c, "stepSizeValue.inputValue").filter(|s| s.is_finite()) { *p.step_mut() = s; }
                if let Some(m) = num(&c, "minimumValue.inputValue") { p.form_mut().count_min = Some(m); }
                if let Some(m) = num(&c, "maximumValue.inputValue") { p.form_mut().count_max = Some(m); }
                if let Some(col) = colour(&c, "disabledColorValue") { p.form_mut().disabled_icon_color = col; }
                let (icon, size, col) = icon_of(&c, "decrementIconValue");
                if let Some(icon) = icon { p.form_mut().decrement_icon = icon; }
                if let Some(col) = col { p.form_mut().decrement_color = col; }
                if let Some(size) = size { p.form_mut().control_icon_size = size; }
                let (icon, _, col) = icon_of(&c, "incrementIconValue");
                if let Some(icon) = icon { p.form_mut().increment_icon = icon; }
                if let Some(col) = col { p.form_mut().increment_color = col; }
                if let Some(t) = c.get("countTextStyle") { style(p, t); }
                if let Some(pad) = c.get("contentPadding").and_then(padding_of) { p.form_mut().content_padding = pad; }
                if let Some(b) = c.get("containerProps") {
                    dimensions(p, b, "dimensions");
                    if let Some(col) = colour(b, "boxDecoration.colorValue") { *p.fill_mut() = col; }
                    if let Some(col) = colour(b, "boxDecoration.borderColorValue") { *p.border_color_mut() = col; }
                    if let Some(w) = num(b, "boxDecoration.borderWidthValue.inputValue") { *p.border_width_mut() = w; }
                    if let Some(r) = radius(b, "boxDecoration.borderRadius") { *p.radius_mut() = r; }
                    if let Some(e) = num(b, "elevationValue.inputValue") { *p.elevation_mut() = e; }
                }
            }
            Kind::VideoPlayer | Kind::MediaDisplay => {
                // Its settings are rows of the panel (`widgets::video_player::ROWS`, `MEDIA_ROWS`), which the canvas
                // and the code read: the path, the source and the player's switches.
                let vp = if kind == Kind::VideoPlayer { group("videoPlayer") } else { group("mediaDisplay") };
                if let Some(path) = text_of(&vp, "pathValue.inputValue") { p.spec.insert("path".into(), self.asset(&path)); }
                // Its media set from a variable (a document's photo, an uploaded file): bound once the project's
                // variables are known (`ff_import_actions::import`).
                else if let Some(value) = vp.get("pathValue").filter(|v| v.get("variable").is_some()) {
                    p.spec.insert(crate::ff_import_actions::raw_bind_key("path", VarType::String), value.to_string());
                }
                if kind == Kind::VideoPlayer && text_of(&vp, "type").is_some_and(|t| t.contains("ASSET")) { p.spec.insert("source".into(), "Asset".into()); }
                // A Media Display's video settings are its Video Player's (`videoPlayer`), its picture's its Image's.
                let player = if kind == Kind::VideoPlayer { vp.clone() } else { vp.get("videoPlayer").cloned().unwrap_or(Value::Null) };
                for (key, path) in [("autoplay", "autoPlayValue.inputValue"), ("loop", "loopingValue.inputValue"), ("controls", "showControlsValue.inputValue"),
                    ("fullscreen", "allowFullScreenValue.inputValue"), ("speed", "allowPlaybackSpeedMenuValue.inputValue"), ("pause_nav", "pauseOnNavigateValue.inputValue")] {
                    if let Some(b) = flag(&player, path) { p.spec.insert(key.into(), b.to_string()); }
                }
                if let Some(a) = num(&player, "aspectRatioValue.inputValue").filter(|a| a.is_finite() && *a > 0.0) { p.spec.insert("aspect".into(), a.to_string()); }
                if kind == Kind::VideoPlayer {
                    if let Some(b) = flag(&player, "lazyLoad").or_else(|| flag(&player, "lazyLoadValue.inputValue")) { p.spec.insert("preload".into(), (!b).to_string()); }
                    dimensions(p, &vp, "dimensions");
                } else {
                    spec_dims(p, &player, "dimensions", "video_w", "video_h");
                    let img = vp.get("image").cloned().unwrap_or(Value::Null);
                    // The picture the builder shows while the media comes from a variable (its UI Builder sample).
                    if let Some(path) = text_of(&img, "pathValue.inputValue") { *p.label_mut() = self.asset(&path); }
                    dimensions(p, &img, "dimensions");
                    if let Some(r) = radius(&img, "borderRadius") { p.spec.insert("radius".into(), r.to_string()); }
                    if let Some(fit) = text_of(&img, "fit").and_then(|f| f.strip_prefix("FF_BOX_FIT_").map(words)) { p.spec.insert("fit".into(), fit); }
                    if let Some(c) = flag(&img, "cached") { p.spec.insert("cached".into(), c.to_string()); }
                    if let Some(d) = flag(&vp, "displayingImage") { p.spec.insert("view".into(), if d { "Image" } else { "Video Player" }.into()); }
                }
            }
            Kind::Timer => {
                let t = group("timer");
                if let Some(ms) = num(&t, "presetMillisecondsValue.inputValue") { *p.value_mut() = ms; }
                if let Some(ty) = text_of(&t, "type") { p.form_mut().count_up = ty.contains("UP"); }
                if let Some(f) = text_of(&t, "format") { p.form_mut().timer_format = f; }
                if let Some(ms) = num(&t, "updateStateIntervalMsValue.inputValue") { p.form_mut().update_interval_ms = ms; }
                if let Some(text) = t.get("text") { style(p, text); }
            }
            Kind::PinCode => {
                let c = group("pinCode");
                if let Some(l) = num(&c, "lengthValue.inputValue") { *p.columns_mut() = l as u32; }
                if let Some(t) = c.get("textStyle") { style(p, t); }
                if let Some(col) = colour(&c, "activeColorValue") { *p.border_color_mut() = col; }
                if let Some(col) = colour(&c, "selectedColorValue") { p.spec.insert("active".into(), crate::widget_specs::encode_color(&col)); }
                if let Some(col) = colour(&c, "inactiveColorValue") { p.form_mut().inactive_color = col; }
                if let Some(col) = colour(&c, "activeFillColorValue").or_else(|| colour(&c, "inactiveFillColorValue")) { *p.fill_mut() = col; }
                if let Some(w) = num(&c, "fieldWidthValue.inputValue") { p.width = w; }
                if let Some(h) = num(&c, "fieldHeightValue.inputValue") { p.height = h; }
                if let Some(w) = num(&c, "borderWidthValue.inputValue") { *p.border_width_mut() = w; }
                if let Some(r) = num(&c, "borderRadiusValue.inputValue") { *p.radius_mut() = r; }
                if let Some(k) = text_of(&c, "keyboardType") { p.spec.insert("keyboard".into(), k); }
            }
            Kind::Tooltip => {
                let t = group("tooltip");
                if let Some(s) = self.text(p, "text", t.get("message"), owner) { *p.text_mut() = s; }
                if let Some(m) = t.get("message") { style(p, m); }
                // The bubble's settings are rows of the panel (`widgets::tooltip::ROWS`), which the code reads.
                if let Some(c) = colour(&t, "backgroundColorValue") { p.spec.insert("background".into(), crate::widget_specs::encode_color(&c)); }
                for (key, path) in [("radius", "borderRadiusValue"), ("elevation", "elevationValue"), ("offset", "offsetValue"), ("tail_w", "tailBaseWidthValue"),
                    ("tail_l", "tailLengthValue"), ("wait", "waitDurationValue"), ("show", "showDurationValue")] {
                    if let Some(x) = num(&t, &format!("{path}.inputValue")).filter(|x| x.is_finite()) { p.spec.insert(key.into(), x.to_string()); }
                }
                if let Some(pad) = t.get("innerPadding").and_then(padding_of) { p.spec.insert("padding".into(), pad.map(|v| v.to_string()).join(",")); }
                // ON_TAP, ON_LONG_PRESS (TooltipTriggerMode), as the panel and the code name them.
                if let Some(m) = text_of(&t, "triggerMode") {
                    p.form_mut().tooltip_trigger = match m.as_str() { "ON_LONG_PRESS" | "LONG_PRESS" => "Long Press", "MANUAL" | "ON_MANUAL" => "Manual", _ => "Tap" }.into();
                }
                if let Some(d) = text_of(&t, "preferredDirection") {
                    p.form_mut().prefer_above = d.contains("UP") || d.contains("ABOVE");
                    let side = if d.contains("LEFT") { "Left" } else if d.contains("RIGHT") { "Right" } else if p.form().prefer_above { "Above" } else { "Below" };
                    p.spec.insert("direction".into(), side.into());
                }
            }
            Kind::RadioButton | Kind::CheckboxGroup => {
                let r = if kind == Kind::RadioButton { group("radioButton") } else { group("checkboxGroup") };
                if let Some(Value::Array(texts)) = at(&r, "options.texts") {
                    *p.options_mut() = texts.iter().filter_map(|t| text_of(t, "textValue.inputValue")).collect();
                }
                if let Some(first) = at(&r, "initialValue.textValue.inputValue").and_then(Value::as_str).or_else(|| at(&r, "initialValue.texts.0.textValue.inputValue").and_then(Value::as_str)) {
                    p.form_mut().initial_option = first.to_string();
                }
                if let Some(Value::Array(texts)) = at(&r, "initiallySelected.texts") {
                    p.form_mut().initial_option = texts.iter().filter_map(|t| text_of(t, "textValue.inputValue")).collect::<Vec<_>>().join("\n");
                }
                // The colours, Option Height and Axis are rows of the panel (`widgets::radio_button::ROWS`,
                // `widgets::checkbox_group::ROWS`), which the canvas and the code read; the widget's colour is its text's.
                let spec_colour = |p: &mut WidgetProps, key: &str, c: Option<ColorRef>| if let Some(c) = c { p.spec.insert(key.into(), crate::widget_specs::encode_color(&c)); };
                if kind == Kind::RadioButton {
                    spec_colour(p, "selected_color", colour(&r, "radioButtonColorValue").or_else(|| colour(&r, "activeColorValue")));
                    spec_colour(p, "unselected_color", colour(&r, "inactiveRadioButtonColorValue"));
                    if let Some(h) = num(&r, "optionHeightValue.inputValue").filter(|h| h.is_finite()) { p.spec.insert("height".into(), h.to_string()); }
                    if let Some(d) = text_of(&r, "direction") { p.spec.insert("axis".into(), if d.contains("HORIZONTAL") { "Horizontal" } else { "Vertical" }.into()); }
                } else {
                    spec_colour(p, "checked", colour(&r, "activeColorValue"));
                    spec_colour(p, "border", colour(&r, "borderColorValue").or_else(|| colour(&r, "checkboxBorderColorValue")));
                    spec_colour(p, "check", colour(&r, "checkColorValue"));
                    // Initially Selected, one option a line (`spec.initial`).
                    let initial = p.form().initial_option.clone();
                    if !initial.is_empty() { p.spec.insert("initial".into(), initial); }
                }
                if let Some(t) = r.get("textStyle") { style(p, t); }
            }
            Kind::Barcode => {
                // Every setting is a row of the panel (`widgets::barcode::ROWS`), which the canvas and the code read.
                let b = group("barcode");
                if let Some(s) = text_of(&b, "valueValue.inputValue") { p.spec.insert("value".into(), s.clone()); *p.text_mut() = s; }
                else if let Some(value) = b.get("valueValue").filter(|v| v.get("variable").is_some()) {
                    p.spec.insert(crate::ff_import_actions::raw_bind_key("value", VarType::String), value.to_string());
                }
                if let Some(c) = colour(&b, "foregroundColorValue") { p.spec.insert("fg".into(), crate::widget_specs::encode_color(&c)); }
                if let Some(c) = colour(&b, "backgroundColorValue") { p.spec.insert("bg".into(), crate::widget_specs::encode_color(&c)); }
                // Barcode Dimensions and Type (typeCategory ONE_DIMENSION / TWO_DIMENSION, type CODE_128, QR_CODE…).
                let label = match text_of(&b, "type").as_deref() {
                    Some("QR_CODE") => "QR-Code", Some("PDF_417" | "PDF417") => "PDF417", Some("DATA_MATRIX") => "Data Matrix", Some("AZTEC") => "Aztec",
                    Some("RM4SCC" | "RM_4_SCC") => "RM4SCC", Some("CODE_128") => "Code 128", Some("CODE_39") => "Code 39", Some("CODE_93") => "Code 93",
                    Some("EAN_13") => "EAN-13", Some("EAN_8") => "EAN-8", Some("UPC_A") => "UPC-A", Some("ITF") => "ITF",
                    _ => "",
                };
                let one_d = text_of(&b, "typeCategory").is_some_and(|c| c.contains("ONE"))
                    || matches!(label, "Code 128" | "Code 39" | "Code 93" | "EAN-13" | "EAN-8" | "UPC-A" | "ITF");
                if !label.is_empty() { p.spec.insert(if one_d { "type1" } else { "type" }.into(), label.into()); }
                if one_d { p.spec.insert("dims".into(), "1D Barcode".into()); }
                if let Some(s) = flag(&b, "showTextValue.inputValue") { p.spec.insert("show_text".into(), s.to_string()); }
                dimensions(p, &b, "dimensions");
                spec_dims(p, &b, "dimensions", "w", "h");
                // An older template's size (widthValue / heightValue).
                for (key, path) in [("w", "widthValue.inputValue"), ("h", "heightValue.inputValue")] {
                    if !p.spec.contains_key(key) { if let Some(x) = num(&b, path) { p.spec.insert(key.into(), if x.is_finite() { x.to_string() } else { "inf".into() }); } }
                }
            }
            Kind::Calendar => {
                // Every setting is a row of the panel (`widgets::calendar::ROWS`), which the canvas and the code read.
                let c = group("calendar");
                if let Some(col) = colour(&c, "colorValue") { p.spec.insert("color".into(), crate::widget_specs::encode_color(&col)); }
                if let Some(col) = colour(&c, "iconColorValue") { p.spec.insert("icon_color".into(), crate::widget_specs::encode_color(&col)); }
                if let Some(w) = flag(&c, "weekFormatValue.inputValue") { p.spec.insert("week".into(), w.to_string()); }
                if let Some(m) = flag(&c, "weekStartsMondayValue.inputValue") { p.spec.insert("monday".into(), m.to_string()); }
                if let Some(h) = num(&c, "rowHeightValue.inputValue").filter(|h| h.is_finite()) { p.spec.insert("row_h".into(), h.to_string()); }
                for (key, name) in [("title_style", "titleStyle"), ("dow_style", "dayOfWeekStyle"), ("date_style", "dateStyle"), ("selected_style", "selectedDateStyle"),
                    ("inactive_style", "inactiveDateStyle")] {
                    if let Some(s) = c.get(name).filter(|s| s.is_object()) { spec_style_of(p, key, s); }
                }
            }
            Kind::Signature => {
                let s = group("signature");
                if let Some(c) = colour(&s, "penColorValue") { *p.color_mut() = c; }
                if let Some(c) = colour(&s, "backgroundColorValue") { *p.fill_mut() = c; }
                // Pen Stroke Width (SignatureController's penStrokeWidth) and Export Background Color.
                if let Some(w) = num(&s, "strokeWidthValue.inputValue").filter(|w| w.is_finite()) { *p.pen_stroke_width_mut() = w; }
                if let Some(c) = colour(&s, "exportBackgroundColorValue") { *p.export_background_mut() = c; }
                dimensions(p, &s, "dimensions");
            }
            Kind::AspectRatio => {
                if let Some(r) = num(v, "aspectRatio.aspectRatioValue.inputValue") { *p.aspect_mut() = r; }
            }
            Kind::HtmlView => {
                if let Some(html) = text_of(v, "htmlView.htmlContentValue.inputValue") { *p.text_mut() = html; }
            }
            Kind::PlacePicker => {
                let b = at(v, "placePicker.buttonOptions").cloned().unwrap_or(Value::Null);
                if let Some(s) = self.text(p, "text", b.get("text"), owner) { *p.text_mut() = s; }
                if let Some(t) = b.get("text") { style(p, t); }
                // The button's settings are rows of the panel (`widgets::place_picker::ROWS`: w, h, fill, border,
                // border_w, radius, icon, icon_size, icon_color, elevation), which the canvas and `buttonOptions` read.
                let put = |p: &mut WidgetProps, key: &str, value: String| { p.spec.insert(key.into(), value); };
                if let Some(c) = colour(&b, "fillColorValue") { put(p, "fill", crate::widget_specs::encode_color(&c)); }
                if let Some(c) = colour(&b, "borderColorValue") { put(p, "border", crate::widget_specs::encode_color(&c)); }
                if let Some(w) = num(&b, "borderWidthValue.inputValue").filter(|w| w.is_finite()) { put(p, "border_w", w.to_string()); }
                if let Some(e) = num(&b, "elevationValue.inputValue").filter(|e| e.is_finite()) { put(p, "elevation", e.to_string()); }
                match corners_of(b.get("borderRadius")) {
                    Some(r) if r.iter().any(|x| *x != r[0]) => {
                        put(p, "radius", r.iter().copied().fold(0.0, f32::max).to_string());
                        put(p, "radii", format!("{},{},{},{}", r[0], r[1], r[2], r[3]));
                    }
                    Some(r) => put(p, "radius", r[0].to_string()),
                    None => if let Some(r) = num(&b, "borderRadiusDeprecated") { put(p, "radius", r.to_string()); },
                }
                let (icon, size, c) = icon_of(&b, "iconValue");
                if let Some(icon) = icon { put(p, "icon", icon); }
                if let Some(size) = size.filter(|s| s.is_finite()) { put(p, "icon_size", size.to_string()); }
                if let Some(c) = c { put(p, "icon_color", crate::widget_specs::encode_color(&c)); }
                // Width and Height: pixels, Infinity to fill, or a share of the screen (`w_unit` / `h_unit`).
                for (axis, key) in [("width", "w"), ("height", "h")] {
                    if let Some(px) = num(&b, &format!("dimensions.{axis}.pixelsValue.inputValue")) { put(p, key, px.to_string()); }
                    else if let Some(pct) = num(&b, &format!("dimensions.{axis}.percentOfScreenSizeValue.inputValue")) { put(p, key, pct.to_string()); put(p, &format!("{key}_unit"), "%".into()); }
                }
                // The picker is its button: no size of its own around it.
                p.width_mode = SizeMode::Auto;
                p.height_mode = SizeMode::Auto;
            }
            // The widgets whose settings are rows of the panel (`p.spec`, their `ROWS`).
            Kind::YoutubePlayer | Kind::FlippableCard | Kind::SwipeableStack | Kind::LanguageSelector | Kind::AudioPlayer | Kind::PdfViewer
            | Kind::StaticMap | Kind::StickyHeader | Kind::GoogleMap | Kind::Chart => {
                let name = match kind {
                    Kind::YoutubePlayer => "youtubePlayer", Kind::FlippableCard => "flippableCard", Kind::SwipeableStack => "swipeableStack",
                    Kind::LanguageSelector => "languageSelector", Kind::AudioPlayer => "audioPlayer", Kind::PdfViewer => "pdfViewer",
                    Kind::StaticMap => "staticMap", Kind::StickyHeader => "stickyHeader", Kind::GoogleMap => "googleMap", _ => "chart",
                };
                let g = group(name);
                let mut rows: Vec<(&str, String)> = vec![];
                let mut colour_row = |rows: &mut Vec<(&str, String)>, key: &'static str, path: &str| if let Some(c) = colour(&g, path) { rows.push((key, crate::widget_specs::encode_color(&c))); };
                let flag_row = |rows: &mut Vec<(&str, String)>, key: &'static str, path: &str| if let Some(b) = flag(&g, path) { rows.push((key, b.to_string())); };
                let num_row = |rows: &mut Vec<(&str, String)>, key: &'static str, path: &str| if let Some(x) = num(&g, path) { rows.push((key, x.to_string())); };
                let word_row = |rows: &mut Vec<(&str, String)>, key: &'static str, path: &str, prefix: &str| if let Some(t) = text_of(&g, path) { rows.push((key, words(t.trim_start_matches(prefix)))); };
                match kind {
                    Kind::YoutubePlayer => {
                        if let Some(url) = text_of(&g, "urlValue.inputValue") { rows.push(("url", url)); }
                        flag_row(&mut rows, "mute", "muteValue.inputValue"); flag_row(&mut rows, "controls", "showControlsValue.inputValue");
                        flag_row(&mut rows, "fullscreen", "showFullScreen"); flag_row(&mut rows, "pause_nav", "pauseOnNavigateValue.inputValue");
                        flag_row(&mut rows, "strict", "strictRelatedVideosValue.inputValue");
                    }
                    Kind::FlippableCard => {
                        flag_row(&mut rows, "flip_tap", "flipOnTapValue.inputValue"); word_row(&mut rows, "direction", "axis", "FF_AXIS_");
                        num_row(&mut rows, "duration", "animationDurationMillisValue.inputValue");
                    }
                    Kind::SwipeableStack => {
                        flag_row(&mut rows, "loop", "loopValue.inputValue"); num_row(&mut rows, "count", "cardDisplayCountValue.inputValue");
                        num_row(&mut rows, "scale", "scaleValue.inputValue");
                    }
                    Kind::LanguageSelector => {
                        colour_row(&mut rows, "background", "backgroundColorValue"); colour_row(&mut rows, "border", "borderColorValue");
                        colour_row(&mut rows, "items", "dropdownColorValue"); colour_row(&mut rows, "icon", "dropdownIconColorValue");
                        num_row(&mut rows, "radius", "borderRadiusValue.inputValue"); num_row(&mut rows, "flag", "flagSizeValue.inputValue");
                        num_row(&mut rows, "gap", "flagTextGapValue.inputValue"); flag_row(&mut rows, "hide_flags", "hideFlagsValue.inputValue");
                    }
                    Kind::AudioPlayer => {
                        if let Some(t) = text_of(&g, "audio.title.textValue.inputValue") { rows.push(("title", t.clone())); *p.text_mut() = t; }
                        else if let Some(t) = text_of(&g, "audio.titleValue.inputValue") { rows.push(("title", t.clone())); *p.text_mut() = t; }
                        if let Some(path) = text_of(&g, "audio.pathValue.inputValue") { rows.push(("path", self.asset(&path))); }
                        // The path and the title set from a variable (a list item's audio): bound once the project's
                        // variables are known (`ff_import_actions::import`).
                        for (key, path) in [("path", "audio.pathValue"), ("title", "audio.titleValue")] {
                            if let Some(value) = at(&g, path).filter(|v| v.get("variable").is_some() && v.get("inputValue").is_none()) {
                                p.spec.insert(crate::ff_import_actions::raw_bind_key(key, VarType::String), value.to_string());
                            }
                        }
                        if text_of(&g, "audio.type").is_some_and(|t| t.contains("ASSET")) { rows.push(("source", "Asset".into())); }
                        if let Some(b) = text_of(&g, "playInBackground") {
                            let label = match b.as_str() { "ENABLED" => "Enabled", "DISABLED_PAUSE" => "Disabled, pause", _ => "Disabled, restore on foreground" };
                            rows.push(("background", label.into()));
                        }
                        if let Some(d) = g.get("playbackDurationTextStyle").filter(|d| d.is_object()) {
                            if let Some(s) = text_of(d, "themeStyle") { rows.push(("duration.style", super::theme_style(&s))); }
                            if let Some(size) = num(d, "fontSizeValue.inputValue").filter(|s| *s > 0.0) { rows.push(("duration.size", size.to_string())); }
                            if let Some(c) = colour(d, "colorValue") { rows.push(("duration.color", crate::widget_specs::encode_color(&c))); }
                        }
                        colour_row(&mut rows, "fill", "fillColorValue"); colour_row(&mut rows, "button", "playbackButtonColorValue");
                        colour_row(&mut rows, "active", "activeTrackColorValue"); colour_row(&mut rows, "inactive", "inactiveTrackColorValue");
                        num_row(&mut rows, "elevation", "elevationValue.inputValue"); flag_row(&mut rows, "pause_nav", "pauseOnNavigateValue.inputValue");
                        if let Some(t) = g.get("titleTextStyle") { style(p, t); }
                    }
                    Kind::PdfViewer => {
                        if let Some(path) = text_of(&g, "pathValue.inputValue") { rows.push(("path", self.asset(&path))); }
                        if text_of(&g, "source").is_some_and(|t| t.contains("ASSET")) { rows.push(("source", "Asset".into())); }
                        flag_row(&mut rows, "horizontal", "horizontalScrollValue.inputValue");
                        if let Some(b) = flag(&g, "noProxy") { rows.push(("proxy", (!b).to_string())); }
                    }
                    Kind::StaticMap => {
                        if let Some(k) = text_of(&g, "apiKeyValue.inputValue") { rows.push(("key", k)); }
                        num_row(&mut rows, "lat", "locationValue.inputValue.lat"); num_row(&mut rows, "lng", "locationValue.inputValue.lng");
                        num_row(&mut rows, "zoom", "zoomValue.inputValue"); num_row(&mut rows, "tilt", "tiltValue.inputValue"); num_row(&mut rows, "rotation", "rotationValue.inputValue");
                        if let Some(st) = text_of(&g, "style") { rows.push(("style", st)); }
                        colour_row(&mut rows, "marker_color", "markerColorValue");
                    }
                    Kind::StickyHeader => flag_row(&mut rows, "overlap", "allowOverlapValue.inputValue"),
                    Kind::GoogleMap => {
                        // Map Type and Marker Icon as the panel names them (NORMAL is Roadmap; an asset marker is Image).
                        if let Some(t) = text_of(&g, "mapType") { rows.push(("map_type", if t == "NORMAL" { "Roadmap".to_string() } else { words(&t) })); }
                        word_row(&mut rows, "map_style", "mapStyle", "");
                        word_row(&mut rows, "marker_color", "markerColor", "");
                        if let Some(t) = text_of(&g, "markerIcon") { rows.push(("marker_icon", if t == "DEFAULT" { "Default" } else { "Image" }.to_string())); }
                        for (key, path) in [("lat", "initialLocationValue.inputValue.lat"), ("lng", "initialLocationValue.inputValue.lng")] { num_row(&mut rows, key, path); }
                        if !rows.iter().any(|(k, _)| *k == "lat") {
                            num_row(&mut rows, "lat", "initialLocationValue.mostRecentInputValue.lat"); num_row(&mut rows, "lng", "initialLocationValue.mostRecentInputValue.lng");
                        }
                        num_row(&mut rows, "zoom", "initialZoomValue.inputValue");
                        for (key, path) in [("interact", "allowInteraction"), ("zooming", "allowZoom"), ("zoom_buttons", "showZoomControls"), ("update_move", "updatePageOnMapMove"),
                            ("user_location", "showLocationValue.inputValue"), ("compass", "showCompassValue.inputValue"), ("toolbar", "showMapToolbarValue.inputValue"),
                            ("traffic", "showTrafficValue.inputValue"), ("center_tap", "centerMapOnMarkerTapValue.inputValue")] { flag_row(&mut rows, key, path); }
                    }
                    _ => {
                        // Chart: its kind, frame and look (its series are data, bound in the templates).
                        word_row(&mut rows, "type", "chartType", "");
                        colour_row(&mut rows, "background", "backgroundColorValue"); colour_row(&mut rows, "border_color", "borderColorValue");
                        num_row(&mut rows, "border_width", "borderWidthValue.inputValue"); flag_row(&mut rows, "grid", "showGridValue.inputValue");
                        flag_row(&mut rows, "border", "showBorderValue.inputValue"); flag_row(&mut rows, "legend_on", "showLegendValue.inputValue");
                        if let Some(line) = at(&g, "lineChart.lines.0") {
                            if let Some(c) = colour(line, "fillColorValue").or_else(|| colour(line, "colorValue")) { rows.push(("color", crate::widget_specs::encode_color(&c))); }
                            if let Some(w) = num(line, "lineWidthValue.inputValue") { rows.push(("thickness", w.to_string())); }
                            if let Some(b) = flag(line, "curvedValue.inputValue") { rows.push(("curved", b.to_string())); }
                            if let Some(b) = flag(line, "showDotsValue.inputValue") { rows.push(("dots", b.to_string())); }
                            if let Some(b) = flag(line, "fillBelowLineValue.inputValue") { rows.push(("fill_below", b.to_string())); }
                        }
                        for (key, axis) in [("w", "width"), ("h", "height")] {
                            if let Some(x) = num(&g, &format!("dimensions.{axis}.pixelsValue.inputValue")) { rows.push((key, if x.is_finite() { x.to_string() } else { "inf".into() })); }
                        }
                        // Its series (`data`): each one's values (a list of numbers from a variable, or a field of the
                        // documents its query gives), legend and colour. The values are bound once the project's
                        // variables are known (`ff_import_actions::import`).
                        let series = g.get("data").and_then(Value::as_array).cloned().unwrap_or_default();
                        if series.len() > 1 { p.spec.insert("series".into(), series.len().to_string()); }
                        for (i, s) in series.iter().enumerate() {
                            let key = |base: &str| if i == 0 { base.to_string() } else { format!("{base}@{i}") };
                            let values = match text_of(s, "firestoreDocuments.yField.name") {
                                Some(field) => at(s, "firestoreDocuments.documents").filter(|d| d.get("source").is_some()).map(|docs| {
                                    let mut docs = docs.clone();
                                    let map = serde_json::json!({"listMapOperation": {"listMapVariable": {"source": "LIST_MAP",
                                        "operations": [{"accessDocumentField": {"fieldIdentifier": {"name": field}}}]}}});
                                    if let Some(o) = docs.as_object_mut() { o.entry("operations").or_insert_with(|| Value::Array(vec![])).as_array_mut().map(|ops| ops.push(map)); }
                                    docs
                                }),
                                None => at(s, "numbersList.yData").filter(|d| d.get("source").is_some()).cloned(),
                            };
                            if let Some(values) = values { p.spec.insert(crate::ff_import_actions::raw_bind_key(&key("values"), VarType::Double), values.to_string()); }
                            if let Some(legend) = text_of(s, "legendName.textValue.inputValue").filter(|l| !l.is_empty()) { p.spec.insert(key("legend"), legend); }
                            if i > 0 { if let Some(c) = colour(s, "colorValue") { p.spec.insert(key("color"), crate::widget_specs::encode_color(&c)); } }
                        }
                    }
                }
                if matches!(kind, Kind::YoutubePlayer | Kind::LanguageSelector | Kind::PdfViewer | Kind::GoogleMap) { dimensions(p, &g, "dimensions"); }
                if let Some(t) = g.get("textStyle") { style(p, t); }
                for (k, val) in rows { p.spec.insert(k.into(), val); }
            }
            Kind::ShaderFill | Kind::ShaderWrapper => {
                let props = at(v, if kind == Kind::ShaderFill { "shaderFill.shaderProperties" } else { "shaderWrapper.shaderProperties" }).cloned().unwrap_or(Value::Null);
                let sh = p.shader_mut();
                if let Some(preset) = text_of(&props, "presetType").and_then(|t| t.strip_prefix("FF_SHADER_PRESET_").map(str::to_string)) { crate::shaders::set_preset(sh, &preset); }
                for param in props.get("params").and_then(Value::as_array).cloned().unwrap_or_default() {
                    let Some(key) = text_of(&param, "key") else { continue };
                    if let Some(x) = num(&param, "doubleValue.inputValue") {
                        match sh.values.iter_mut().find(|(k, _)| *k == key) { Some(slot) => slot.1 = x as f64, None => sh.values.push((key, x as f64)) }
                    } else if let Some(c) = colour(&param, "colorValue") {
                        match sh.colors.iter_mut().find(|(k, _)| *k == key) { Some(slot) => slot.1 = c, None => sh.colors.push((key, c)) }
                    }
                }
                match text_of(&props, "animationMode").as_deref() {
                    Some(m) if m.contains("IMPLICIT") => sh.animation_mode = crate::shaders::AnimationMode::Implicit,
                    Some(m) if m.contains("EXPLICIT") => sh.animation_mode = crate::shaders::AnimationMode::Explicit,
                    Some(_) => sh.animation_mode = crate::shaders::AnimationMode::Continuous,
                    None => {}
                }
                if text_of(&props, "shaderMode").is_some_and(|m| m.contains("ASSET") || m.contains("CUSTOM")) {
                    sh.custom = true;
                    if let Some(path) = text_of(&props, "pathValue.inputValue").or_else(|| text_of(&props, "assetPath")) { sh.asset = path; }
                }
            }
            Kind::RiveAnimation => {
                let r = group("riveAnimation");
                if let Some(path) = text_of(&r, "pathValue.inputValue") { p.spec.insert("path".into(), self.asset(&path)); }
                if text_of(&r, "source").is_some_and(|t| t.contains("ASSET")) { p.spec.insert("source".into(), "Asset".into()); }
                if let Some(Value::Array(names)) = r.get("selectedAnimations") {
                    p.spec.insert("animations".into(), names.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
                }
                if let Some(a) = text_of(&r, "selectedArtboardValue.inputValue") { p.spec.insert("artboard".into(), a); }
                if let Some(b) = flag(&r, "autoplay") { p.spec.insert("auto".into(), b.to_string()); }
                if let Some(t) = text_of(&r, "simpleAnimationType") { p.spec.insert("type".into(), if t.ends_with("ONCE") { "Once" } else { "Continuous" }.into()); }
                if let Some(fit) = text_of(&r, "fit").and_then(|f| f.strip_prefix("FF_BOX_FIT_").map(|f| words(f))) { p.spec.insert("fit".into(), fit); }
                dimensions(p, &r, "dimensions");
                for (axis, key, mode, size) in [("width", "w", p.width_mode, p.width), ("height", "h", p.height_mode, p.height)] {
                    let _ = axis;
                    match mode { SizeMode::Fixed => { p.spec.insert(key.into(), size.to_string()); } SizeMode::Fill => { p.spec.insert(key.into(), "inf".into()); } _ => {} }
                }
            }
            Kind::CreditCardForm => {
                let c = group("creditCardForm");
                if let Some(t) = c.get("textStyle") { style(p, t); }
                let mut rows: Vec<(&str, String)> = vec![];
                for (key, path) in [("obscure_number", "obscureCardValue.inputValue"), ("obscure_cvv", "obscureCvvValue.inputValue"), ("filled", "inputDecoration.filledValue.inputValue"), ("dense", "inputDecoration.denseValue.inputValue")] {
                    if let Some(b) = flag(&c, path) { rows.push((key, b.to_string())); }
                }
                if let Some(x) = num(&c, "spacingValue.inputValue") { rows.push(("spacing", x.to_string())); }
                if let Some(t) = text_of(&c, "inputDecoration.inputBorderType") { rows.push(("border_type", words(&t))); }
                for (key, path) in [("border", "inputDecoration.borderColorValue"), ("fill", "inputDecoration.fillColorValue")] {
                    if let Some(col) = colour(&c, path) { rows.push((key, crate::widget_specs::encode_color(&col))); }
                }
                if let Some(w) = num(&c, "inputDecoration.borderWidthValue.inputValue") { rows.push(("border_w", w.to_string())); }
                if let Some(r) = radius(&c, "inputDecoration.borderRadius") { rows.push(("radius", r.to_string())); }
                for (k, val) in rows { p.spec.insert(k.into(), val); }
            }
            Kind::Draggable | Kind::DragTarget => {
                // The type of the data dragged (its value is bound to the list's item: the actions read it).
                let d = group(if kind == Kind::Draggable { "draggable" } else { "dragTarget" });
                let ty = at(&d, "dataType.dataType").map(|t| { let (vt, structure, _) = super::declared_type(t); if structure.is_empty() { format!("{vt:?}") } else { structure } })
                    .or_else(|| text_of(&d, "dataType.dataType.subType.collectionIdentifier.name"));
                if let Some(ty) = ty { p.spec.insert("type".into(), ty); }
            }
            Kind::SlidableActionWidget => {
                let a = group("slidableActionWidget");
                if let Some(s) = self.text(p, "text", a.get("text"), owner) { *p.text_mut() = s; }
                // Color is the action's backgroundColor (`p.color`, what the panel and SlidableAction read); its icon is
                // a glyph only (SlidableAction has no icon size nor colour).
                if let Some(c) = colour(&a, "colorValue") { *p.color_mut() = c; }
                let (icon, size, _) = icon_of(&a, "iconValue");
                if let Some(icon) = icon { *p.icon_mut() = icon; }
                if let Some(size) = size { *p.icon_size_mut() = size; }
            }
            _ => {}
        }
        // A colour bound to the component's caller keeps its binding (as `apply` does for Text and Icon).
        if matches!(kind, Kind::VerticalDivider) { let d = group("verticalDivider"); self.bind_parameter(&mut n.props, "color", d.get("colorValue"), owner, VarType::Color); }
    }

    /// The Scaffold's own elements besides its app bar and body (the outline's other entries): its
    /// FloatingActionButton (colour, elevation, extended, its child), Drawer and EndDrawer (width, elevation). A drawer's
    /// content has no place in the rebuild's page (`Page::drawer` is a switch): it is said in the report.
    pub(super) fn page_elements(&mut self, page: &mut Page, scaffold: &Value, dir: &str) {
        let entries: Vec<Value> = scaffold.get("children").and_then(Value::as_array).cloned().unwrap_or_default();
        for entry in entries {
            let Some(key) = text_of(&entry, "key") else { continue };
            let file = super::yaml(self.files, &format!("{dir}/id-{key}.yaml")).unwrap_or(Value::Null);
            let ty = text_of(&file, "type").unwrap_or_else(|| key.rsplit_once('_').map(|(t, _)| t.to_string()).unwrap_or_default());
            let props = file.get("props").cloned().unwrap_or(Value::Null);
            match ty.as_str() {
                "FloatingActionButton" => {
                    let f = props.get("floatingActionButton").cloned().unwrap_or(Value::Null);
                    let o = &mut page.fab_options;
                    if let Some(c) = colour(&f, "colorValue") { o.color = c; }
                    if let Some(e) = num(&f, "elevationValue.inputValue") { o.elevation = e; }
                    if let Some(x) = flag(&f, "extended") { o.extended = x; }
                    if let Some(pad) = props.get("padding").and_then(padding_of) { o.padding = pad; }
                    if let Some(name) = text_of(&file, "name") { o.name = name; }
                    let child = ["children", "body"].iter().filter_map(|s| entry.get(*s)).flat_map(|v| match v { Value::Array(a) => a.clone(), other => vec![other.clone()] })
                        .next().and_then(|c| self.node(&c, dir, None));
                    let icon = child.as_ref().and_then(|c| (c.kind == Kind::Icon).then(|| c.props.icon().clone())).unwrap_or_else(|| "add".into());
                    // The button's own actions (On Tap) go to its child: the rebuild's FAB keeps none of its own.
                    if let Some(c) = &child { self.widget_keys.insert(key, c.id); }
                    o.child = child;
                    page.fab = Some(icon);
                }
                "Drawer" | "EndDrawer" => {
                    let d = props.get("drawer").cloned().unwrap_or(Value::Null);
                    let end = ty == "EndDrawer";
                    let o = if end { &mut page.end_drawer_options } else { &mut page.drawer_options };
                    if let Some(e) = num(&d, "elevationValue.inputValue") { o.elevation = e; }
                    if let Some(w) = num(&d, "width.pixelsValue.inputValue") { if w.is_finite() { o.width = Some(w); } else { o.width_infinite = true; } }
                    else if let Some(w) = num(&d, "width.percentOfScreenSizeValue.inputValue") { o.width = Some(w); o.width_percent = true; }
                    if end { page.end_drawer = true; } else { page.drawer = true; }
                    if let Some(name) = text_of(&file, "name") { o.name = name; }
                    // What it holds (a Drawer takes one child; more are put in a Column, in their order).
                    let mut kids: Vec<Node> = ["children", "body"].iter().filter_map(|s| entry.get(*s))
                        .flat_map(|v| match v { Value::Array(a) => a.clone(), other => vec![other.clone()] })
                        .filter_map(|c| self.node(&c, dir, None)).collect();
                    o.child = match kids.len() {
                        0 => None,
                        1 => kids.pop(),
                        _ => { let mut column = Node::new(Kind::Column).with(|p| { p.width_mode = SizeMode::Fill; }); column.children = kids; Some(column) }
                    };
                }
                _ => {}
            }
        }
    }
}

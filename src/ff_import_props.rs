//! The widget settings of FlutterFlow's export that `ff_import::Reader::apply` and `apply_more` leave out, read as the
//! panel, the canvas and the export keep them (the conformity inventory, `fullapp --conformity`): the Text's selectable,
//! auto size, decorations, shadows, gradient and animation; the Container's implicit animation, safe area, clip and
//! corners; the TextField's text style, label, hint and error styles, decoration and Additional Properties; the corners,
//! states and icons of Buttons and Images; the RichText's own style; DropDown, PinCode, Expandable, MouseRegion,
//! GridView, Switch, ProgressBar, Column / Row / ListView settings.

use super::{at, colour, flag, icon_value, num, padding_of, text_of, theme_style, words, Reader};
use crate::bindings::Input;
use crate::model::*;
use serde_json::{json, Value};

/// A setting FlutterFlow keeps either plain (`selectable: true`) or as a value (`autofocusValue: {inputValue: true}`):
/// what it is, None when it isn't written or is set from a variable.
fn input<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let x = at(v, path)?;
    match x {
        Value::Object(o) => o.get("inputValue"),
        Value::Null => None,
        other => Some(other),
    }
}

fn on(v: &Value, path: &str) -> Option<bool> {
    input(v, path).and_then(|x| x.as_bool().or_else(|| x.as_str().and_then(|s| s.parse().ok())))
}

/// A number, plain, as a value, or written as text (`{inputValue: {serializedValue: "400"}}`); "Infinity" included.
fn number(v: &Value, path: &str) -> Option<f32> {
    let x = input(v, path)?;
    let x = x.get("serializedValue").unwrap_or(x).clone();
    num(&json!({ "x": x }), "x")
}

/// A colour as FlutterFlow writes it inside a list (`{themeColor}`, `{value}`, `{paletteColorName}`), not as a value.
fn raw_colour(c: &Value) -> Option<ColorRef> {
    colour(&json!({ "c": { "inputValue": c } }), "c")
}

fn put(p: &mut WidgetProps, key: &str, value: impl Into<String>) {
    p.spec.insert(key.into(), value.into());
}

fn put_on(p: &mut WidgetProps, key: &str, value: Option<bool>) {
    if let Some(b) = value { put(p, key, b.to_string()); }
}

fn put_number(p: &mut WidgetProps, key: &str, value: Option<f32>) {
    if let Some(x) = value.filter(|x| x.is_finite()) { put(p, key, x.to_string()); }
}

fn put_colour(p: &mut WidgetProps, key: &str, value: Option<ColorRef>) {
    if let Some(c) = value { put(p, key, crate::widget_specs::encode_color(&c)); }
}

/// A field of the widget's Additional Properties (`inspector.widget_fields`, `widgets::text_field::ADVANCED`).
fn field(fields: &mut std::collections::BTreeMap<String, Input>, key: &str, ty: VarType, value: impl Into<String>) {
    fields.insert(key.into(), Input::literal(ty, value));
}

/// FlutterFlow's weight (`w500`) as a number.
fn weight(v: &Value, path: &str) -> Option<u16> {
    text_of(v, &format!("{path}.inputValue")).or_else(|| text_of(v, path)).and_then(|w| w.trim_start_matches('w').parse().ok())
}

/// A text's shadows (`[{dx, dy, blurRadius, color}]`, their numbers as text): x, y, blur and colour.
fn shadows(list: Option<&Value>) -> Vec<([f32; 3], ColorRef)> {
    list.and_then(Value::as_array).into_iter().flatten().map(|s| {
        let n = |k: &str| number(s, k).unwrap_or(0.0);
        ([n("dx"), n("dy"), n("blurRadius")], colour(s, "color").unwrap_or(ColorRef::None))
    }).collect()
}

/// The corners of a radius written one by one (`{topLeftValue, topRightValue, bottomLeftValue, bottomRightValue}`,
/// its type left out or FF_BORDER_RADIUS_ONLY) that aren't all alike: spec "radii" (top left, top right, bottom left,
/// bottom right) with the largest as the radius, as the panel's corner editor keeps them (`widgets::container::radii`).
/// The same on every corner is the radius alone.
pub(super) fn corners(p: &mut WidgetProps, r: Option<&Value>) {
    let Some(r) = r.filter(|r| r.is_object()) else { return };
    if text_of(r, "type").as_deref() == Some("FF_BORDER_RADIUS_ALL") { return; }
    let c = ["topLeft", "topRight", "bottomLeft", "bottomRight"].map(|k| num(r, &format!("{k}Value.inputValue")));
    if c.iter().all(Option::is_none) { return; }
    let c = c.map(|x| x.filter(|x| x.is_finite()).unwrap_or(0.0));
    if c.iter().all(|x| *x == c[0]) {
        *p.radius_mut() = c[0];
        p.spec.remove("radii");
        return;
    }
    *p.radius_mut() = c.iter().copied().fold(0.0, f32::max);
    p.spec.insert("radii".into(), format!("{},{},{},{}", c[0], c[1], c[2], c[3]));
}

/// A text style written on a widget (`{themeStyle, colorValue, fontSizeValue, fontWeightValue, fontFamily, heightValue,
/// letterSpacingValue, italicValue, underline, strikethrough, textAlignValue, shadows}`) as its own text props: the
/// theme style, colour (with `style_colours`, the style's when none), size, weight, family, line height, letter spacing, alignment and, when
/// `decorations` (the kind has them), italic, underline, strikethrough and shadows.
fn text_look(style_colours: Option<&std::collections::HashMap<String, ColorRef>>, p: &mut WidgetProps, s: &Value, decorations: bool) {
    if let Some(st) = text_of(s, "themeStyle") { *p.style_mut() = theme_style(&st); }
    match colour(s, "colorValue") {
        Some(c) => *p.color_mut() = c,
        None => if let Some(c) = style_colours.and_then(|m| m.get(p.style())) { *p.color_mut() = c.clone(); },
    }
    if let Some(size) = number(s, "fontSizeValue").filter(|x| *x > 0.0) { *p.font_size_mut() = size; }
    if let Some(w) = weight(s, "fontWeightValue") {
        *p.bold_mut() = w == 600;
        p.button_mut().font_weight = w;
    }
    if let Some(f) = text_of(s, "fontFamily").filter(|f| !f.is_empty()) { p.button_mut().font_family = f; }
    if let Some(h) = number(s, "heightValue").filter(|h| *h > 0.0) { p.button_mut().line_height = h; }
    if let Some(l) = number(s, "letterSpacingValue") { p.button_mut().letter_spacing = l; }
    if let Some(a) = text_of(s, "textAlignValue.inputValue") {
        *p.text_align_mut() = match a.as_str() { "ALIGN_CENTER" => TextAlignment::Center, "ALIGN_END" | "ALIGN_RIGHT" => TextAlignment::End, "ALIGN_JUSTIFY" => TextAlignment::Justify, _ => TextAlignment::Start };
    }
    if decorations {
        if let Some(i) = on(s, "italicValue") { *p.italic_mut() = i; }
        if let Some(u) = flag(s, "underline") { *p.underline_mut() = u; }
        if let Some(t) = flag(s, "strikethrough") { p.button_mut().strikethrough = t; }
        let list = shadows(s.get("shadows"));
        if !list.is_empty() {
            let b = p.button_mut();
            b.text_shadows = list.iter().map(|(s, _)| *s).collect();
            b.text_shadow_colors = list.into_iter().map(|(_, c)| c).collect();
        }
    }
}

/// A custom label, hint or error style of a TextField (`labelStyle`, `hintStyle`, `errorTextStyle`): its group of spec
/// rows on (`<prefix>.custom`) with the whole style (`style_group`).
fn custom_style(p: &mut WidgetProps, prefix: &str, s: Option<&Value>, default: &str) {
    let Some(s) = s.filter(|s| s.as_object().is_some_and(|o| !o.is_empty())) else { return };
    put(p, &format!("{prefix}.custom"), "true");
    style_group(p, prefix, s, default);
}

/// A text style kept under a spec prefix as `form_kit::spec_style` reads it: the theme style, size, colour, family,
/// weight, line height, letter spacing, italic, underline, strikethrough and shadows.
fn style_group(p: &mut WidgetProps, prefix: &str, s: &Value, default: &str) {
    let key = |k: &str| format!("{prefix}.{k}");
    put(p, &key("style"), text_of(s, "themeStyle").map(|t| theme_style(&t)).unwrap_or_else(|| default.into()));
    put_number(p, &key("size"), number(s, "fontSizeValue").filter(|x| *x > 0.0));
    put_colour(p, &key("color"), colour(s, "colorValue"));
    if let Some(f) = text_of(s, "fontFamily").filter(|f| !f.is_empty()) { put(p, &key("family"), f); }
    if let Some(w) = weight(s, "fontWeightValue") { put(p, &key("weight"), w.to_string()); }
    put_number(p, &key("line_height"), number(s, "heightValue").filter(|h| *h > 0.0));
    put_number(p, &key("letter_spacing"), number(s, "letterSpacingValue").filter(|l| *l != 0.0));
    if on(s, "italicValue") == Some(true) { put(p, &key("italic"), "true"); }
    if flag(s, "underline") == Some(true) { put(p, &key("underline"), "true"); }
    if flag(s, "strikethrough") == Some(true) { put(p, &key("strike"), "true"); }
    let list: Vec<(f32, f32, f32, String)> = shadows(s.get("shadows")).into_iter().map(|([x, y, b], c)| (x, y, b, crate::widget_specs::encode_color(&c))).collect();
    if !list.is_empty() { put(p, &key("shadows"), serde_json::to_string(&list).unwrap_or_default()); }
}

/// Whether a text value says something (FlutterFlow leaves an empty text out): typed, translated or bound.
fn says(t: Option<&Value>) -> bool {
    t.is_some_and(|t| ["textValue", "translatableText", "inputValue", "variable", "legacyText"].iter()
        .any(|k| t.get(*k).is_some_and(|x| !x.is_null() && !x.as_object().is_some_and(|o| o.is_empty()))))
}

/// FlutterFlow's constant (`EMAIL_ADDRESS`) as Dart's name (`emailAddress`).
fn dart_name(constant: &str) -> String {
    crate::codegen::camel(&words(constant))
}

impl Reader<'_> {
    /// The settings `apply` and `apply_more` leave out (see the module).
    pub(super) fn apply_props(&mut self, n: &mut Node, v: &Value, owner: Option<u64>) {
        let _ = owner;
        let kind = n.kind;
        let group = |name: &str| v.get(name).cloned().unwrap_or(Value::Null);
        match kind {
            Kind::Text => {
                let t = group("text");
                let p = &mut n.props;
                if let Some(s) = flag(&t, "selectable") { *p.selectable_mut() = s; }
                if let Some(a) = flag(&t, "autoSize") { *p.auto_size_mut() = a; }
                if let Some(m) = number(&t, "minFontSizeValue").filter(|m| *m > 0.0) { *p.min_font_size_mut() = Some(m); }
                if let Some(u) = flag(&t, "underline") { *p.underline_mut() = u; }
                if let Some(s) = flag(&t, "strikethrough") { p.button_mut().strikethrough = s; }
                let list = shadows(t.get("shadows"));
                if !list.is_empty() {
                    let b = p.button_mut();
                    b.text_shadows = list.iter().map(|(s, _)| *s).collect();
                    b.text_shadow_colors = list.into_iter().map(|(_, c)| c).collect();
                }
                // Gradient (FFTextGradient): its colours, direction, linear or radial, radius. It turns Auto Size off.
                if let Some(g) = t.get("gradient").filter(|g| g.get("colors").and_then(Value::as_array).is_some_and(|c| c.len() >= 2)) {
                    let colors: Vec<ColorRef> = g["colors"].as_array().into_iter().flatten().filter_map(raw_colour).collect();
                    if colors.len() >= 2 {
                        crate::model::set_text_gradient(p, true);
                        let direction = match text_of(g, "direction").as_deref() {
                            Some("DIRECTION_RTL") => GradientDirection::Rtl, Some("DIRECTION_TTB") => GradientDirection::Ttb,
                            Some("DIRECTION_BTT") => GradientDirection::Btt, _ => GradientDirection::Ltr,
                        };
                        *p.text_gradient_mut() = Some(TextGradient {
                            colors, direction, radial: text_of(g, "type").is_some_and(|t| t.contains("RADIAL")),
                            radius: num(g, "radius").unwrap_or(crate::model::TextGradient::default().radius),
                        });
                    }
                }
                // Animate Changes (FFTextStyleAnimation): its duration (ms, as text) and curve.
                if let Some(a) = t.get("animation").filter(|a| a.is_object()) {
                    let duration = number(a, "durationMs").unwrap_or(600.0);
                    let curve = text_of(a, "curve").filter(|c| !c.is_empty() && c != "CURVE_UNDEFINED").map(|c| words(&c));
                    *p.text_animation_mut() = Some(TextAnimation { duration_ms: duration, curve });
                }
            }
            Kind::RichText => {
                // The style under every span (Font Family, Weight, Size, Color, Line Height, Letter Spacing, Text Align,
                // Max Lines: FFRichTextClass' own rows).
                let s = at(v, "richText.textStyle").cloned().unwrap_or(Value::Null);
                let p = &mut n.props;
                text_look(None, p, &s, false);
                if let Some(m) = number(&s, "maxLinesValue").filter(|m| *m > 0.0) { *p.max_lines_mut() = m as u32; }
            }
            Kind::Container => {
                let c = group("container");
                let p = &mut n.props;
                // Implicit Animated: an AnimatedContainer, its duration (ms) and curve.
                if let Some(a) = flag(&c, "animated") { p.container_mut().implicit_animated = a; }
                if p.container().implicit_animated {
                    put_number(p, "anim_duration", number(&c, "animationDurationValue"));
                    if let Some(curve) = text_of(&c, "animationCurve").filter(|c| !c.is_empty() && c != "CURVE_UNDEFINED") { put(p, "anim_curve", words(&curve)); }
                }
                // Safe Area and its edges (top, left, right, bottom).
                if let Some(s) = flag(&c, "safeArea") { p.container_mut().safe_area = s; }
                if let Some(e) = c.get("safeAreaEdges").filter(|e| e.is_object() && p.container().safe_area) {
                    let edge = |k: &str| if flag(e, k).unwrap_or(false) { "1" } else { "0" };
                    put(p, "safe_edges", format!("{},{},{},{}", edge("top"), edge("left"), edge("right"), edge("bottom")));
                }
                if let Some(clip) = flag(&c, "clipContent") { p.container_mut().clip = clip; }
                // The background image's type, Cached and alignment (its Set Dark Mode picture below).
                if let Some(i) = at(&c, "boxDecoration.image").filter(|_| !p.container().background_image.is_empty()) {
                    if text_of(i, "type").as_deref() == Some("FF_IMAGE_TYPE_ASSET") { put(p, "bg_type", "asset"); }
                    if flag(i, "cached") == Some(true) { put(p, "bg_cached", "true"); }
                    let (ax, ay) = (number(i, "imageAlignment.xValue"), number(i, "imageAlignment.yValue"));
                    if ax.is_some() || ay.is_some() { crate::layout_props::set_spec_align(p, "bg_align", Some((ax.unwrap_or(0.0), ay.unwrap_or(0.0)))); }
                }
                if text_of(&c, "boxDecoration.boxShape").as_deref() != Some("FF_BOX_SHAPE_CIRCLE") { corners(p, at(&c, "boxDecoration.borderRadius")); }
                // Set Dark Mode of the background picture: the file shown while the app is dark.
                if flag(&c, "boxDecoration.image.hasDarkModeAsset") == Some(true) && !p.container().background_image.is_empty() {
                    if let Some(dark) = text_of(&c, "boxDecoration.image.darkModePath").map(|d| d.trim().to_string()).filter(|d| !d.is_empty()) {
                        put(p, "bg_dark", self.asset(&dark));
                    }
                }
            }
            Kind::Image | Kind::CircleImage => {
                let i = group("image");
                let p = &mut n.props;
                if kind == Kind::Image { corners(p, i.get("borderRadius")); }
                match text_of(&i, "type").as_deref() {
                    Some("FF_IMAGE_TYPE_ASSET") => put(p, "image_type", "Asset"),
                    Some("FF_IMAGE_TYPE_NETWORK") => put(p, "image_type", "Network"),
                    Some("FF_IMAGE_TYPE_BYTES") => put(p, "image_type", "Uploaded file"),
                    _ => {}
                }
                // An uploaded file's picture: the file it shows (`localFileVariable`, an upload action's output), bound
                // once the actions are read as the other deferred values are.
                if let Some(file) = i.get("localFileVariable").filter(|f| f.get("source").is_some()) {
                    p.spec.insert(crate::ff_import_actions::raw_bind_key("uploaded_file", VarType::UploadedFile), file.to_string());
                }
                match text_of(&i, "format").as_deref() {
                    Some("FF_IMAGE_FORMAT_SVG") => put(p, "image_format", "SVG"),
                    Some("FF_IMAGE_FORMAT_IMAGE") => put(p, "image_format", "Image"),
                    _ => {}
                }
                if let Some(c) = flag(&i, "cached") { p.form_mut().cached = c; }
                if let Some(ms) = number(&i, "cacheFadeDuration").filter(|ms| *ms != 500.0) { put_number(p, "cache_fade", Some(ms)); }
                if let Some(e) = on(&i, "showErrorImageValue") { p.form_mut().error_image = e; }
                // A network picture the import put in the marketplace's local cache (`Reader::asset`): the address
                // FlutterFlow loads it from, which the export writes (Image.network, CachedNetworkImage).
                let network = text_of(&i, "type").as_deref() == Some("FF_IMAGE_TYPE_NETWORK");
                if network {
                    if let Some(url) = text_of(&i, "pathValue.inputValue").map(|u| u.trim().to_string()).filter(|u| crate::media::is_remote(u) && u.as_str() != p.image_path().trim()) {
                        put(p, "network_url", url);
                    }
                }
                if flag(&i, "hasDarkModeAsset") == Some(true) {
                    put(p, "dark_mode", "true");
                    // Set Dark Mode's picture: a network address as it is (as the picture's own), else the file.
                    if let Some(dark) = text_of(&i, "darkModePath").map(|d| d.trim().to_string()).filter(|d| !d.is_empty()) {
                        let file = if network && crate::media::is_remote(&dark) { dark } else { self.asset(&dark) };
                        put(p, "dark_path", file);
                    }
                }
                // Use Hero Animation and its tag (`image.hero`).
                if let Some(h) = i.get("hero") {
                    if let Some(e) = flag(h, "enabled") { p.form_mut().hero = e; }
                    if let Some(tag) = text_of(h, "tagValue.inputValue").filter(|t| !t.trim().is_empty()) { put(p, "hero_tag", tag); }
                }
                // Image Alignment (one axis written: the other is 0).
                let (ax, ay) = (number(&i, "imageAlignment.xValue"), number(&i, "imageAlignment.yValue"));
                if kind == Kind::Image && (ax.is_some() || ay.is_some()) {
                    let a = (ax.unwrap_or(0.0), ay.unwrap_or(0.0));
                    crate::widgets::image::set_image_alignment(p, (a != (0.0, 0.0)).then_some(a));
                }
                // Use Blur Hash and its string, typed or from a variable (bound once the variables are read).
                if kind == Kind::Image {
                    if let Some(b) = on(&i, "useBlurHashValue") { put(p, "blur_hash", b.to_string()); }
                    match i.get("blurHashStringValue") {
                        Some(h) if h.get("variable").is_some() => { p.spec.insert(crate::ff_import_actions::raw_bind_key("blur_hash_string", VarType::String), h.to_string()); }
                        Some(h) => if let Some(s) = text_of(h, "inputValue").filter(|s| !s.is_empty()) { put(p, "blur_hash_string", s); },
                        None => {}
                    }
                    // Mem Width / Mem Height (cacheWidth, cacheHeight).
                    put_number(p, "mem_w", number(&i, "cacheWidthValue").filter(|v| *v > 0.0));
                    put_number(p, "mem_h", number(&i, "cacheHeightValue").filter(|v| *v > 0.0));
                }
            }
            Kind::Button => {
                let b = group("button");
                let p = &mut n.props;
                corners(p, b.get("borderRadius"));
                // The old single radius, when the button has no corners of its own.
                if b.get("borderRadius").is_none() {
                    if let Some(r) = num(&b, "borderRadiusDeprecated") { *p.radius_mut() = r; }
                }
                let x = p.button_mut();
                if let Some(c) = colour(&b, "disabledColorValue") { x.disabled_color = c; }
                if let Some(c) = colour(&b, "disabledTextColorValue") { x.disabled_text_color = c; }
                if let Some(l) = on(&b, "showLoadingIndicatorValue") { x.show_loading = l; }
                if let Some(h) = flag(&b, "hasHoverStyle") { x.hover_style = h; }
                if let Some(c) = colour(&b, "hoverColorValue") { x.hover_color = c; }
                if let Some(c) = colour(&b, "hoverTextColorValue") { x.hover_text_color = c; }
                if let Some(c) = colour(&b, "hoverBorderColorValue") { x.hover_border_color = c; }
                if let Some(e) = number(&b, "hoverElevationValue") { x.hover_elevation = Some(e); }
                if let Some(pos) = text_of(&b, "iconPosition") { x.icon_trailing = pos == "TRAILING"; }
                if let Some(pad) = b.get("iconPadding").and_then(padding_of) { x.icon_padding = pad; }
                if let Some(t) = b.get("text") {
                    if let Some(s) = flag(t, "strikethrough") { x.strikethrough = s; }
                    let list = shadows(t.get("shadows"));
                    if !list.is_empty() {
                        x.text_shadows = list.iter().map(|(s, _)| *s).collect();
                        x.text_shadow_colors = list.into_iter().map(|(_, c)| c).collect();
                    }
                }
                // Button Disable Options: its condition, bound once the project's variables are read
                // (`ff_import_actions::import`), or a fixed one.
                match at(&b, "disabled.disabledValue") {
                    Some(d) if d.get("variable").is_some() => {
                        x.disable_options = true;
                        p.spec.insert(crate::ff_import_actions::raw_bind_key("disabled", VarType::Boolean), d.to_string());
                    }
                    Some(d) if d.get("inputValue").and_then(Value::as_bool) == Some(true) => x.disable_options = true,
                    _ => {}
                }
            }
            Kind::TextField => self.text_field(n, v),
            Kind::Form => {
                // Its fields' rules (crate::form_validation), the fields read before it; Automatically Validate.
                let f = group("form");
                let rules = crate::form_validation::read(&f, &self.widget_keys);
                crate::form_validation::set_rules(&mut n.props, &rules);
                if let Some(m) = text_of(&f, "autovalidateMode") { put(&mut n.props, "auto_validate", (m != "DISABLED").to_string()); }
            }
            Kind::DropDown => {
                let d = group("dropDown");
                let p = &mut n.props;
                put_colour(p, "fill", colour(&d, "fillColorValue"));
                put_number(p, "elevation", number(&d, "elevationValue"));
                put_number(p, "border_w", number(&d, "borderWidthValue"));
                put_colour(p, "focus_border", colour(&d, "focusBorderColorValue"));
                put_on(p, "hides_underline", on(&d, "hidesUnderlineValue"));
                put_on(p, "fix_position", flag(&d, "fixPosition"));
                put_on(p, "multi", flag(&d, "isMultiSelect"));
                if let Some(m) = d.get("margin").and_then(padding_of) { put(p, "margin", format!("{},{},{},{}", m[0], m[1], m[2], m[3])); }
                if let Some(icon) = at(&d, "iconValue.inputValue") {
                    if let Some(name) = at(icon, "iconDataValue.inputValue").and_then(icon_value) { put(p, "icon", name); }
                    put_number(p, "icon_size", number(icon, "sizeValue"));
                    put_colour(p, "icon_color", colour(icon, "colorValue"));
                }
            }
            Kind::PinCode => {
                // Every setting is a row of its own (`widgets::pin_code::ROWS`), which the canvas and the code read.
                let c = group("pinCode");
                let p = &mut n.props;
                if let Some(k) = text_of(&c, "keyboardType") {
                    put(p, "keyboard", match k.as_str() { "VISIBLE_PASSWORD" => "Visible Password".to_string(), "TEXT" => "Text".into(), "PHONE" => "Phone".into(), "EMAIL_ADDRESS" => "Email".into(), _ => "Number".into() });
                }
                put_on(p, "obscure", on(&c, "obscureTextValue"));
                if let Some(ch) = text_of(&c, "obscuringCharacterValue.inputValue").filter(|s| !s.is_empty()) { put(p, "obscuring", ch); }
                put_on(p, "blink", on(&c, "blinkWhenObscuringValue"));
                if let Some(ms) = number(&c, "blinkDurationValue") { put(p, "blink_ms", (ms.round() as i64).to_string()); }
                put_on(p, "hint", flag(&c, "hintText"));
                if let Some(ch) = text_of(&c, "hintCharacterValue.inputValue").filter(|s| !s.is_empty()) { put(p, "hint_char", ch); }
                put_on(p, "autofocus", flag(&c, "autoFocus"));
                put_on(p, "autofill", flag(&c, "autoFill"));
                if let Some(a) = text_of(&c, "mainAxisAlignment") { put(p, "align", words(a.trim_start_matches("main_axis_").trim_start_matches("MAIN_AXIS_"))); }
                if let Some(s) = text_of(&c, "shape") { put(p, "shape", match s.as_str() { "SHAPE_CIRCLE" => "Circle", "SHAPE_UNDERLINE" => "Underline", _ => "Box" }); }
                put_number(p, "field_h", number(&c, "fieldHeightValue"));
                put_number(p, "field_w", number(&c, "fieldWidthValue"));
                put_number(p, "radius", number(&c, "borderRadiusValue"));
                put_number(p, "border_w", number(&c, "borderWidthValue"));
                put_colour(p, "active", colour(&c, "activeColorValue"));
                put_colour(p, "inactive", colour(&c, "inactiveColorValue"));
                put_colour(p, "selected", colour(&c, "selectedColorValue"));
                put_number(p, "error_h", num(&c, "errorTextSpace"));
                put_on(p, "read_only", on(&c, "readOnlyValue"));
                put_on(p, "active_fill", on(&c, "enableActiveFillValue"));
                put_colour(p, "active_fill_color", colour(&c, "activeFillColorValue"));
                put_colour(p, "inactive_fill_color", colour(&c, "inactiveFillColorValue"));
                put_colour(p, "selected_fill_color", colour(&c, "selectedFillColorValue"));
                put_on(p, "cursor", flag(&c, "showCursor"));
                put_colour(p, "cursor_color", colour(&c, "cursorColorValue"));
            }
            Kind::Expandable => {
                let e = group("expandable");
                let p = &mut n.props;
                put_on(p, "tap_header", on(&e, "tapHeaderToToggleValue"));
                put_on(p, "tap_expand", on(&e, "tapBodyToExpandValue"));
                put_on(p, "tap_collapse", on(&e, "tapBodyToCollapseValue"));
                put_on(p, "has_icon", flag(&e, "hasIcon"));
                if let Some(name) = e.get("collapsedIcon").and_then(icon_value) { put(p, "collapsed_icon", name); }
                if let Some(name) = e.get("expandedIcon").and_then(icon_value) { put(p, "expanded_icon", name); }
                put_number(p, "icon_size", number(&e, "iconSizeValue"));
                put_colour(p, "icon_color", colour(&e, "iconColorValue"));
                if let Some(pad) = e.get("iconPadding").and_then(padding_of) { put(p, "icon_padding", format!("{},{},{},{}", pad[0], pad[1], pad[2], pad[3])); }
                put_colour(p, "background", colour(&e, "backgroundColorValue"));
                // Header Alignment: TOP (the panel's Start), CENTER, BOTTOM (End).
                if let Some(a) = text_of(&e, "headerAlignment") { put(p, "header_align", match a.as_str() { "CENTER" => "Center", "BOTTOM" => "End", _ => "Start" }); }
            }
            Kind::MouseRegion => {
                let m = group("mouseRegion");
                let p = &mut n.props;
                put_on(p, "opaque", on(&m, "opaqueValue"));
                if let Some(c) = text_of(&m, "cursor") {
                    // DEFER is Flutter's MouseCursor.defer, the panel's Automatic.
                    put(p, "cursor", if c == "DEFER" { "Automatic".to_string() } else { words(&c) });
                }
            }
            Kind::GridView => {
                let g = group("gridView");
                let fields = &mut n.inspector.widget_fields;
                if on(&g, "isHorizontalValue") == Some(true) { field(fields, "scrollDirection", VarType::String, "horizontal"); }
                if let Some(s) = on(&g, "shrinkWrapValue") { field(fields, "shrinkWrap", VarType::Boolean, s.to_string()); }
                if let Some(s) = on(&g, "primaryValue") { field(fields, "primary", VarType::Boolean, s.to_string()); }
                if let Some(s) = number(&g, "mainAxisSpacingValue") { n.props.form_mut().main_spacing = Some(s); }
            }
            Kind::Switch => {
                let s = group("switchWidget");
                let p = &mut n.props;
                if let Some(c) = colour(&s, "activeTrackColorValue") { p.form_mut().active_track_color = c; }
                if let Some(c) = colour(&s, "inactiveTrackColorValue") { p.form_mut().inactive_track_color = c; }
                if let Some(c) = colour(&s, "inactiveThumbColorValue") { p.form_mut().inactive_thumb_color = c; }
            }
            Kind::ProgressBar => {
                // A linear bar's End Radius (barRadius); a ring has none.
                let b = group("progressBar");
                if !n.props.circular() { put_number(&mut n.props, "end_radius", number(&b, "barRadiusValue")); }
            }
            Kind::Column | Kind::Row | Kind::ListView => {
                let name = match kind { Kind::Row => "row", Kind::Column => "column", _ => "listView" };
                let c = group(name);
                let p = &mut n.props;
                if let Some(a) = flag(&c, "listSpacing.applyStartEndSpace") { p.list_view_mut().apply_to_start_end = a; }
                if kind != Kind::ListView {
                    if let Some(primary) = flag(&c, "primary") { p.scroll_mut().primary = primary; }
                    if let Some(physics) = text_of(&c, "scrollPhysics") {
                        p.scroll_mut().physics = match physics.as_str() {
                            "FF_SCROLL_PHYSICS_BOUNCING" => ScrollPhysics::Bouncing, "FF_SCROLL_PHYSICS_CLAMPING" => ScrollPhysics::Clamping,
                            "FF_SCROLL_PHYSICS_NEVER_SCROLLABLE" | "FF_SCROLL_PHYSICS_NEVER" => ScrollPhysics::Never,
                            "FF_SCROLL_PHYSICS_ALWAYS_SCROLLABLE" | "FF_SCROLL_PHYSICS_ALWAYS" => ScrollPhysics::Always,
                            _ => ScrollPhysics::Unset,
                        };
                    }
                }
            }
            _ => {}
        }
    }

    /// A TextField as FlutterFlow keeps it (`textField`): its width, text style, initial value, label, hint and error
    /// styles, decoration (border type, colours, width, radius, content padding, dense, fill), icon, password and its
    /// Additional Properties (`widgets::text_field::ADVANCED`, fields of the widget's inspector).
    fn text_field(&mut self, n: &mut Node, v: &Value) {
        let t = v.get("textField").cloned().unwrap_or(Value::Null);
        let d = t.get("inputDecoration").cloned().unwrap_or(Value::Null);
        let p = &mut n.props;
        if let Some(w) = t.get("width").filter(|w| w.as_object().is_some_and(|o| !o.is_empty())) {
            super::dimensions(p, &json!({ "d": { "width": w } }), "d");
        }
        if let Some(s) = t.get("textStyle") { text_look(Some(&self.style_colours), p, s, true); }
        // The initial text as typed, else from a variable (bound once the project's variables are read).
        match at(&t, "initialText.textValue") {
            Some(tv) if tv.get("inputValue").is_some() => p.text_field_mut().initial_value = text_of(tv, "inputValue").unwrap_or_default(),
            Some(tv) if tv.get("variable").is_some() && !p.bindings.contains_key("value") => {
                p.spec.insert(crate::ff_import_actions::raw_bind_key("value", VarType::String), tv.to_string());
            }
            _ => {}
        }
        // No label written: none (not a new field's « Label here... »).
        if !says(d.get("labelText")) && !p.bindings.contains_key("label") { p.label_mut().clear(); }
        custom_style(p, "label", d.get("labelStyle"), "Label Medium");
        custom_style(p, "hint", d.get("hintStyle"), "Label Medium");
        custom_style(p, "error", d.get("errorTextStyle"), "Body Small");
        if let Some(b) = text_of(&d, "inputBorderType") {
            p.text_field_mut().border_type = match b.as_str() { "underline" => "Underline", "none" => "None", _ => "Outline" }.into();
        }
        if let Some(f) = on(&d, "filledValue") { p.text_field_mut().not_filled = !f; }
        // An unset border colour is transparent, as the code writes it (`Color(0x00000000)`).
        *p.border_color_mut() = colour(&d, "borderColorValue").unwrap_or(ColorRef::None);
        if let Some(c) = colour(&d, "fillColorValue") { *p.fill_mut() = c; }
        if let Some(c) = colour(&d, "focusBorderColorValue") { p.text_field_mut().focus_border_color = c; }
        if let Some(c) = colour(&d, "errorBorderColorValue") { p.text_field_mut().error_border_color = c; }
        if let Some(c) = colour(&d, "hoverColorValue") { p.text_field_mut().hover_color = c; }
        if let Some(w) = number(&d, "borderWidthValue") { *p.border_width_mut() = w; }
        if let Some(r) = super::radius(&d, "borderRadius") { *p.radius_mut() = r; }
        // Corners set one by one (spec "radii").
        corners(p, d.get("borderRadius"));
        if let Some(pad) = d.get("contentPadding").and_then(padding_of) { p.text_field_mut().content_padding = pad; }
        if let Some(x) = on(&d, "denseValue") { p.text_field_mut().dense = x; }
        if let Some(x) = on(&d, "alignLabelWithHintValue") { p.text_field_mut().align_label_with_hint = x; }
        // The leading icon is the prefix icon; an empty one is none.
        match at(&t, "leadingIconValue.inputValue.iconDataValue.inputValue").and_then(icon_value) {
            Some(icon) => *p.icon_mut() = icon,
            None => p.icon_mut().clear(),
        }
        // The prefix icon's size and colour, the suffix (trailing) icon and its own: kept as written (FlutterFlow's
        // panel keeps them without an icon too), drawn and written only with an icon.
        for (path, prefix) in [("leadingIconValue.inputValue", "prefix"), ("trailingIconValue.inputValue", "trailing")] {
            let Some(icon) = at(&t, path) else { continue };
            put_number(p, &format!("{prefix}_size"), number(icon, "sizeValue"));
            put_colour(p, &format!("{prefix}_color"), colour(icon, "colorValue"));
        }
        if let Some(icon) = at(&t, "trailingIconValue.inputValue.iconDataValue.inputValue").and_then(icon_value) { put(p, "trailing_icon", icon); }
        // Autocomplete's option styles (`optionTextStyle`, the typed part's `optionSubstringStyle`) and its options
        // from a variable (bound once the variables are read).
        let autocomplete = flag(&t, "autocomplete") == Some(true);
        if autocomplete {
            if let Some(s) = t.get("optionTextStyle").filter(|s| s.as_object().is_some_and(|o| !o.is_empty())) { style_group(p, "option", s, "Body Medium"); }
            if let Some(s) = t.get("optionSubstringStyle").filter(|s| s.as_object().is_some_and(|o| !o.is_empty())) { style_group(p, "substring", s, "Body Medium"); }
            if let Some(o) = t.get("optionsValue").filter(|o| o.get("variable").is_some()) {
                p.spec.insert(crate::ff_import_actions::raw_bind_key(crate::widgets::text_field::OPTIONS_BINDING, VarType::String), o.to_string());
            }
        }
        // A password field shows its eye icon (FlutterFlow writes no switch for it).
        if p.obscure() { *p.password_toggle_mut() = true; }
        if let Some(x) = on(&t, "passwordIconAllowKeyboardTraversal") { *p.password_icon_traversal_mut() = x; }
        let fields = &mut n.inspector.widget_fields;
        if let Some(x) = on(&t, "enabledValue") { field(fields, "enabled", VarType::Boolean, x.to_string()); }
        if let Some(x) = flag(&t, "showClearButton") { field(fields, "showClearIcon", VarType::Boolean, x.to_string()); }
        if let Some(x) = on(&t, "autofocusValue") { field(fields, "autofocus", VarType::Boolean, x.to_string()); }
        if let Some(x) = on(&t, "enableInteractiveSelection") { field(fields, "enableInteractiveSelection", VarType::Boolean, x.to_string()); }
        if let Some(x) = on(&t, "readOnlyValue") { field(fields, "readOnly", VarType::Boolean, x.to_string()); }
        if let Some(h) = text_of(&t, "autoFillHint").filter(|h| !h.is_empty() && h != "NONE") {
            let name = match h.as_str() { "STREET_ADDRESS" => "streetAddressLine1".to_string(), other => dart_name(other) };
            field(fields, "autofillHints", VarType::String, format!("AutofillHints.{name}"));
        }
        if let Some(c) = colour(&t, "cursorColorValue") { field(fields, "cursorColor", VarType::String, crate::widget_specs::encode_color(&c)); }
        if let Some(k) = text_of(&t, "keyboardType").or_else(|| text_of(&t, "keyboardTypeValue.inputValue")) {
            let dart = match k.as_str() {
                "DECIMAL" => "numberWithOptions(decimal: true)".to_string(),
                "SIGNED_DECIMAL" => "numberWithOptions(signed: true, decimal: true)".into(),
                "DATE_TIME" | "DATETIME" => "datetime".into(),
                other => dart_name(other),
            };
            field(fields, "keyboardType", VarType::String, dart);
        }
        // A mask or a filter of FlutterFlow's list, or one of the template's own (written as it is).
        let pattern = |g: Option<&Value>, key: &str| g.and_then(|g| text_of(g, &format!("{key}.inputValue")).or_else(|| text_of(g, key))).filter(|s| !s.is_empty());
        if let Some(m) = pattern(t.get("mask"), "maskValue") { field(fields, "mask", VarType::String, m); }
        if let Some(f) = pattern(t.get("filter"), "patternValue") { field(fields, "filter", VarType::String, f); }
        if let Some(c) = text_of(&t, "capitalization") { field(fields, "textCapitalization", VarType::String, c.to_lowercase()); }
        if let Some(s) = text_of(&t, "submitType") {
            field(fields, "textInputAction", VarType::String, if s == "SUBMIT_TYPE_NONE" { String::new() } else { s.to_lowercase() });
        }
        if let Some(m) = number(&t, "maxLengthValue").filter(|m| *m > 0.0) { field(fields, "maxLength", VarType::Integer, (m as i64).to_string()); }
        if let Some(e) = text_of(&t, "maxLengthEnforcement") {
            field(fields, "maxLengthEnforcement", VarType::String, if e == "ENFORCED" { "enforced" } else { "none" });
        }
        if let Some(h) = flag(&t, "hideMaxLengthCounter") { field(fields, "hideCounter", VarType::Boolean, h.to_string()); }
        if let Some(m) = number(&t, "minLinesValue").filter(|m| *m > 0.0) { field(fields, "minLines", VarType::Integer, (m as i64).to_string()); }
        if let Some(m) = number(&t, "maxLinesValue").filter(|m| *m > 0.0) { field(fields, "maxLines", VarType::Integer, (m as i64).to_string()); }
        // Update Page On Text Change (with its delay) and On Focus Change.
        if let Some(x) = flag(&t, "setStateOnChanged") { field(fields, "updateOnChange", VarType::Boolean, x.to_string()); }
        if let Some(ms) = number(&t, "debounceTimeValue").filter(|_| flag(&t, "setStateOnChanged") == Some(true)) {
            field(fields, "updateDelay", VarType::Double, crate::codegen::dart_f32(ms));
        }
        if let Some(x) = flag(&t, "setStateOnFocusChanged") { field(fields, "updateOnFocus", VarType::Boolean, x.to_string()); }
        // Autocomplete: its options, the list's height, elevation, background and highlight colours.
        if autocomplete {
            field(fields, "autocomplete", VarType::Boolean, "true");
            let options: Vec<String> = at(&t, "options.texts").and_then(Value::as_array).into_iter().flatten()
                .filter_map(|o| text_of(o, "textValue.inputValue").or_else(|| text_of(o, "translatableText.textValue.inputValue"))).collect();
            if !options.is_empty() { field(fields, "autocompleteOptions", VarType::String, serde_json::to_string(&options).unwrap_or_default()); }
            if let Some(h) = number(&t, "optionsOverlayHeight.pixelsValue").filter(|h| h.is_finite() && *h > 0.0) { field(fields, "autocompleteHeight", VarType::Double, crate::codegen::dart_f32(h)); }
            if let Some(e) = number(&t, "optionElevationValue") { field(fields, "autocompleteElevation", VarType::Double, crate::codegen::dart_f32(e)); }
            if let Some(c) = colour(&t, "optionBackgroundColorValue") { field(fields, "autocompleteColor", VarType::String, crate::widget_specs::encode_color(&c)); }
            if let Some(c) = colour(&t, "optionHighlightColorValue") { field(fields, "autocompleteHighlightColor", VarType::String, crate::widget_specs::encode_color(&c)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::*;
    use std::collections::BTreeMap;

    /// A page whose body is `widget` (its file's JSON), imported.
    fn imported(ty: &str, props: &str) -> Node {
        let mut files = BTreeMap::new();
        files.insert("app-details.yaml".to_string(), "name: Sample\n".to_string());
        files.insert("page/id-Scaffold_p1.yaml".to_string(), "name: Home\n".to_string());
        files.insert("page/id-Scaffold_p1/page-widget-tree-outline.yaml".to_string(), format!("node:\n  key: Scaffold_p1\n  body:\n    key: {ty}_w1\n"));
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        files.insert(format!("{dir}/id-Scaffold_p1.yaml"), "key: Scaffold_p1\ntype: Scaffold\n".to_string());
        let props = props.split_whitespace().collect::<Vec<_>>().join(" ");
        files.insert(format!("{dir}/id-{ty}_w1.yaml"), format!(r#"{{"key": "{ty}_w1", "type": "{ty}", "props": {props}}}"#));
        let (project, _) = crate::ff_import::project_from(&files).unwrap();
        project.pages[0].root.clone()
    }

    #[test]
    fn a_text_keeps_its_selection_size_decorations_and_gradient() {
        let n = imported("Text", r#"{"text": {"textValue": {"inputValue": "Hi"}, "themeStyle": "BODY_MEDIUM", "selectable": true, "autoSize": true,
            "minFontSizeValue": {"inputValue": 11}, "underline": true, "strikethrough": true, "fontWeightValue": {"inputValue": "w700"},
            "shadows": [{"blurRadius": {"inputValue": {"serializedValue": "2"}}, "color": {"inputValue": {"color": {"themeColor": "SECONDARY_TEXT"}}},
                "dx": {"inputValue": {"serializedValue": "1"}}, "dy": {"inputValue": {"serializedValue": "3"}}}],
            "animation": {"curve": "EASE_IN_OUT", "durationMs": {"inputValue": {"serializedValue": "400"}}}}}"#);
        let p = &n.props;
        assert!(p.selectable() && p.auto_size() && p.underline() && p.button().strikethrough);
        assert_eq!((p.min_font_size(), p.button().font_weight, p.bold()), (Some(11.0), 700, false));
        assert_eq!((p.button().text_shadows.clone(), p.button().text_shadow_colors.clone()), (vec![[1.0, 3.0, 2.0]], vec![ColorRef::theme("Secondary Text")]));
        assert_eq!(p.text_animation().clone(), Some(TextAnimation { duration_ms: 400.0, curve: Some("Ease In Out".into()) }));
        let g = imported("Text", r#"{"text": {"textValue": {"inputValue": "Hi"}, "autoSize": true, "gradient": {"colors": [{"themeColor": "PRIMARY"}, {"value": "4278190080"}],
            "direction": "DIRECTION_TTB", "radius": 1, "type": "TYPE_LINEAR"}}}"#);
        let tg = g.props.text_gradient().clone().unwrap();
        assert_eq!((tg.colors, tg.direction, g.props.auto_size()), (vec![ColorRef::theme("Primary"), ColorRef::Custom([0, 0, 0, 255])], GradientDirection::Ttb, false));
    }

    #[test]
    fn a_container_keeps_its_animation_safe_area_clip_and_corners() {
        let n = imported("Container", r#"{"container": {"animated": true, "animationDurationValue": {"inputValue": 300}, "animationCurve": "EASE_IN",
            "safeArea": true, "safeAreaEdges": {"bottom": true, "left": true, "right": true, "top": false}, "clipContent": true,
            "childAlignment": {"xValue": {"inputValue": 1}},
            "boxDecoration": {"borderRadius": {"topLeftValue": {"inputValue": 24}, "topRightValue": {"inputValue": 24}}}}}"#);
        let p = &n.props;
        assert!(p.container().implicit_animated && p.container().safe_area && p.container().clip);
        assert_eq!((p.spec.get("anim_duration").map(String::as_str), p.spec.get("anim_curve").map(String::as_str)), (Some("300"), Some("Ease In")));
        assert_eq!(p.spec.get("safe_edges").map(String::as_str), Some("0,1,1,1"));
        assert_eq!((p.spec.get("radii").map(String::as_str), p.radius()), (Some("24,24,0,0"), 24.0));
        // One axis written: the other is 0, and the panel shows it set.
        assert_eq!((p.align(), p.spec.get("child_align").map(String::as_str)), (Align9 { x: 1, y: 0 }, Some("set")));
    }

    #[test]
    fn a_text_field_keeps_its_style_decoration_and_additional_properties() {
        let n = imported("TextField", r#"{"textField": {"width": {"pixelsValue": {"inputValue": 200}},
            "textStyle": {"themeStyle": "BODY_LARGE", "fontSizeValue": {"inputValue": 17}, "colorValue": {"inputValue": {"themeColor": "PRIMARY"}}},
            "initialText": {"textValue": {"inputValue": "Ada"}},
            "inputDecoration": {"inputBorderType": "underline", "hintText": {"textValue": {"inputValue": "Email"}},
                "hintStyle": {"themeStyle": "LABEL_MEDIUM", "fontSizeValue": {"inputValue": 15}, "colorValue": {"inputValue": {"themeColor": "SECONDARY_TEXT"}}},
                "errorTextStyle": {"themeStyle": "BODY_SMALL", "colorValue": {"inputValue": {"themeColor": "ERROR"}}},
                "filledValue": {"inputValue": false}, "borderWidthValue": {"inputValue": 1}, "borderColorValue": {"inputValue": {"themeColor": "ALTERNATE"}},
                "focusBorderColorValue": {"inputValue": {"themeColor": "PRIMARY"}}, "errorBorderColorValue": {"inputValue": {"themeColor": "ERROR"}},
                "borderRadius": {"allValue": {"inputValue": 12}, "type": "FF_BORDER_RADIUS_ALL"},
                "contentPadding": {"leftValue": {"inputValue": 16}, "topValue": {"inputValue": 15}, "rightValue": {"inputValue": 16}, "bottomValue": {"inputValue": 15}},
                "denseValue": {"inputValue": true}},
            "autofocusValue": {"inputValue": true}, "cursorColorValue": {"inputValue": {"themeColor": "PRIMARY_TEXT"}}, "submitType": "NEXT",
            "keyboardType": "EMAIL_ADDRESS", "capitalization": "SENTENCES", "maxLengthValue": {"inputValue": 10}, "maxLengthEnforcement": "ENFORCED",
            "hideMaxLengthCounter": true, "maxLinesValue": {"inputValue": 3}, "minLinesValue": {"inputValue": 2}, "showClearButton": true,
            "autoFillHint": "EMAIL", "passwordField": false}}"#);
        let p = &n.props;
        assert_eq!((p.width_mode, p.width), (SizeMode::Fixed, 200.0));
        assert_eq!((p.style().as_str(), p.font_size(), p.color()), ("Body Large", 17.0, &ColorRef::theme("Primary")));
        assert_eq!((p.text_field().initial_value.as_str(), p.label().as_str(), p.hint().as_str()), ("Ada", "", "Email"));
        assert_eq!((p.spec.get("hint.custom").map(String::as_str), p.spec.get("hint.size").map(String::as_str), p.spec.get("hint.color").map(String::as_str)), (Some("true"), Some("15"), Some("Secondary Text")));
        assert_eq!(p.spec.get("error.style").map(String::as_str), Some("Body Small"));
        assert!(!p.spec.contains_key("label.custom"));
        let tf = p.text_field();
        assert_eq!((tf.border_type.as_str(), tf.not_filled, tf.dense, tf.content_padding), ("Underline", true, true, [16.0, 15.0, 16.0, 15.0]));
        assert_eq!((&tf.focus_border_color, &tf.error_border_color, p.border_color(), p.border_width(), p.radius()), (&ColorRef::theme("Primary"), &ColorRef::theme("Error"), &ColorRef::theme("Alternate"), 1.0, 12.0));
        let f = |k: &str| n.inspector.widget_fields.get(k).map(|i| i.value.clone()).unwrap_or_default();
        assert_eq!([f("autofocus"), f("cursorColor"), f("textInputAction"), f("keyboardType"), f("textCapitalization"), f("maxLength"), f("maxLengthEnforcement"), f("hideCounter"), f("maxLines"), f("minLines"), f("showClearIcon"), f("autofillHints")],
            ["true", "Primary Text", "next", "emailAddress", "sentences", "10", "enforced", "true", "3", "2", "true", "AutofillHints.email"].map(String::from));
        assert!(p.icon().is_empty());
    }

    #[test]
    fn a_button_keeps_its_corners_states_and_icon_position() {
        let n = imported("Button", r#"{"button": {"text": {"textValue": {"inputValue": "Go"}}, "borderRadius": {"topLeftValue": {"inputValue": 8}, "bottomRightValue": {"inputValue": 8}},
            "disabledColorValue": {"inputValue": {"themeColor": "ALTERNATE"}}, "showLoadingIndicatorValue": {"inputValue": false}, "iconPosition": "TRAILING",
            "hasHoverStyle": true, "hoverColorValue": {"inputValue": {"themeColor": "PRIMARY_BACKGROUND"}}}}"#);
        let b = n.props.button();
        assert_eq!((n.props.spec.get("radii").map(String::as_str), &b.disabled_color, b.show_loading, b.icon_trailing, b.hover_style), (Some("8,0,0,8"), &ColorRef::theme("Alternate"), false, true, true));
    }

    /// A project's files: a page whose outline is `outline` (its body's YAML), each widget's file by its key.
    fn project_of(outline: &str, widgets: &[(&str, &str)], scaffold: &str) -> crate::model::Project {
        let mut files = BTreeMap::new();
        files.insert("app-details.yaml".to_string(), "name: Sample\n".to_string());
        files.insert("page/id-Scaffold_p1.yaml".to_string(), "name: Home\n".to_string());
        files.insert("page/id-Scaffold_p1/page-widget-tree-outline.yaml".to_string(), format!(r#"{{"node": {{"key": "Scaffold_p1", {outline}}}}}"#));
        let dir = "page/id-Scaffold_p1/page-widget-tree-outline/node";
        files.insert(format!("{dir}/id-Scaffold_p1.yaml"), format!(r#"{{"key": "Scaffold_p1", "type": "Scaffold", "props": {scaffold}}}"#));
        for (key, props) in widgets {
            let ty = key.split('_').next().unwrap();
            files.insert(format!("{dir}/id-{key}.yaml"), format!(r#"{{"key": "{key}", "type": "{ty}", "props": {props}}}"#));
        }
        crate::ff_import::project_from(&files).unwrap().0
    }

    /// Saved (the project's file) and read back from the YAML archive, the same widget.
    fn kept(project: &crate::model::Project, id: u64) -> (Node, Node) {
        let back = crate::model::project_from_json(&crate::model::project_to_json(project)).unwrap();
        let archive = crate::project_yaml::files(&back);
        let read = crate::project_yaml_read::read(&archive.into_iter().collect()).unwrap();
        (crate::app::find_node(&back, id).unwrap().clone(), crate::app::find_node(&read, id).unwrap().clone())
    }

    #[test]
    fn a_text_field_keeps_its_suffix_icon_corners_styles_and_autocomplete() {
        let p = project_of(r#""body": {"key": "TextField_w1"}"#, &[("TextField_w1", r#"{"textField": {
            "leadingIconValue": {"inputValue": {"iconDataValue": {"inputValue": {"name": "search", "family": "MaterialIcons"}}, "sizeValue": {"inputValue": 20}, "colorValue": {"inputValue": {"themeColor": "PRIMARY"}}}},
            "trailingIconValue": {"inputValue": {"iconDataValue": {"inputValue": {"name": "mic_none", "family": "MaterialIcons"}}, "sizeValue": {"inputValue": 22}, "colorValue": {"inputValue": {"value": "4285887861"}}}},
            "inputDecoration": {"borderRadius": {"topLeftValue": {"inputValue": 12}, "bottomRightValue": {"inputValue": 12}},
                "hintStyle": {"themeStyle": "BODY_SMALL", "fontWeightValue": {"inputValue": "w600"}, "heightValue": {"inputValue": 1.4}, "fontFamily": "Inter", "letterSpacingValue": {"inputValue": 0.5}}},
            "autocomplete": true, "options": {"texts": [{"textValue": {"inputValue": "Paris"}}, {"textValue": {"inputValue": "Lyon"}}]},
            "optionsOverlayHeight": {"pixelsValue": {"inputValue": 180}}, "optionElevationValue": {"inputValue": 6},
            "optionBackgroundColorValue": {"inputValue": {"themeColor": "PRIMARY_BACKGROUND"}}, "optionHighlightColorValue": {"inputValue": {"themeColor": "ALTERNATE"}},
            "optionTextStyle": {"themeStyle": "BODY_LARGE"}, "optionSubstringStyle": {"themeStyle": "BODY_LARGE", "fontWeightValue": {"inputValue": "w700"}}}}"#)], "{}");
        let id = p.pages[0].root.id;
        let n = &p.pages[0].root;
        let s = |k: &str| n.props.spec.get(k).cloned().unwrap_or_default();
        assert_eq!([s("trailing_icon"), s("trailing_size"), s("trailing_color"), s("prefix_size"), s("prefix_color"), s("radii")],
            ["mic_none", "22", "#757575ff", "20", "Primary", "12,0,0,12"].map(String::from));
        assert_eq!([s("hint.weight"), s("hint.line_height"), s("hint.family"), s("hint.letter_spacing"), s("option.style"), s("substring.weight")],
            ["600", "1.4", "Inter", "0.5", "Body Large", "700"].map(String::from));
        let f = |k: &str| n.inspector.widget_fields.get(k).map(|i| i.value.clone()).unwrap_or_default();
        assert_eq!([f("autocomplete"), f("autocompleteOptions"), f("autocompleteHeight"), f("autocompleteElevation"), f("autocompleteColor"), f("autocompleteHighlightColor")],
            ["true", r#"["Paris","Lyon"]"#, "180.0", "6.0", "Primary Background", "Alternate"].map(String::from));
        let (saved, read) = kept(&p, id);
        assert_eq!((&saved.props.spec, &saved.inspector.widget_fields), (&n.props.spec, &n.inspector.widget_fields));
        assert_eq!(read.props.spec, n.props.spec);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        for part in ["prefixIcon: Icon(Icons.search, color: context.appColors.primary, size: 20.0)", "suffixIcon: Icon(Icons.mic_none, color: Color(0xFF757575), size: 22.0)",
            "borderRadius: BorderRadius.only(topLeft: Radius.circular(12.0), topRight: Radius.circular(0.0), bottomLeft: Radius.circular(0.0), bottomRight: Radius.circular(12.0))",
            "RawAutocomplete<String>(", "<String>['Paris', 'Lyon'].where((option) =>", "maxHeight: 180.0", "elevation: 6.0", "controller: controller,", "AutocompleteHighlightedOption.of(context)"] {
            assert!(code.contains(part), "{part} in\n{code}");
        }
        assert!(!code.contains("initialValue:"), "a controller, no initial value: {code}");
    }

    #[test]
    fn a_form_keeps_its_fields_rules() {
        let p = project_of(r#""body": {"key": "Form_f1", "children": [{"key": "Column_c1", "children": [{"key": "TextField_t1"}, {"key": "PinCode_p1"}, {"key": "DropDown_d1"}]}]}"#, &[
            ("Form_f1", r#"{"form": {"autovalidateMode": "ALWAYS", "validations": [
                {"isRequired": true, "nodeKeyRef": {"key": "TextField_t1"}, "text": {"isRequiredFailMsg": {"textValue": {"inputValue": "Email please"}}, "emailRegex": true, "invalidTextFailMsg": {"textValue": {"inputValue": "Not an email"}}}},
                {"isRequired": true, "nodeKeyRef": {"key": "PinCode_p1"}, "pinCode": {"isRequiredFailMsg": {"textValue": {"inputValue": "Enter the code"}}}},
                {"isRequired": true, "nodeKeyRef": {"key": "DropDown_d1"}, "dropDown": {}}]}}"#),
            ("Column_c1", "{}"), ("TextField_t1", "{}"), ("PinCode_p1", "{}"), ("DropDown_d1", r#"{"dropDown": {"options": [{"textValue": {"inputValue": "A"}}]}}"#)], "{}");
        let form = &p.pages[0].root;
        assert_eq!(form.kind, Kind::Form);
        let rules = crate::form_validation::rules(&form.props);
        assert_eq!((rules.len(), rules[0].rule.as_str(), rules[1].required_message.as_str(), form.props.spec.get("auto_validate").map(String::as_str)), (3, "Email", "Enter the code", Some("true")));
        let (saved, read) = kept(&p, form.id);
        assert_eq!((crate::form_validation::rules(&saved.props), crate::form_validation::rules(&read.props)), (rules.clone(), rules.clone()));
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("validator: (val) { if (val == null || val.isEmpty) { return 'Email please'; } if (!RegExp("), "{code}");
        assert!(code.contains("return 'Not an email'; } return null; }"), "{code}");
        assert!(code.contains("validator: (val) { if (val == null || val.isEmpty) { return 'Enter the code'; } return null; }"), "the PinCode's: {code}");
    }

    #[test]
    fn dark_pictures_header_alignment_and_image_settings_are_read() {
        let p = project_of(r#""body": {"key": "Column_c1", "children": [{"key": "Image_i1"}, {"key": "Container_b1"}, {"key": "Expandable_e1"}]}"#, &[
            ("Column_c1", "{}"),
            ("Image_i1", r#"{"image": {"type": "FF_IMAGE_TYPE_ASSET", "pathValue": {"inputValue": "light.png"}, "hasDarkModeAsset": true, "darkModePath": "dark.png",
                "hero": {"enabled": true, "tagValue": {"inputValue": "photo"}}, "imageAlignment": {"xValue": {"inputValue": -1}}, "useBlurHashValue": {"inputValue": true},
                "blurHashStringValue": {"inputValue": "LER3cxof~qt7"}, "cacheWidthValue": {"inputValue": 200}}}"#),
            ("Container_b1", r#"{"container": {"boxDecoration": {"image": {"type": "FF_IMAGE_TYPE_ASSET", "pathValue": {"inputValue": "bg.png"}, "hasDarkModeAsset": true, "darkModePath": "bg-dark.png",
                "cached": true, "imageAlignment": {"yValue": {"inputValue": 1}}}}}}"#),
            ("Expandable_e1", r#"{"expandable": {"headerAlignment": "CENTER"}}"#)], "{}");
        let kids = &p.pages[0].root.children;
        let s = |n: &Node, k: &str| n.props.spec.get(k).cloned().unwrap_or_default();
        let (image, container, expandable) = (&kids[0], &kids[1], &kids[2]);
        assert_eq!([s(image, "dark_mode"), s(image, "dark_path"), s(image, "hero_tag"), s(image, "image_align"), s(image, "blur_hash"), s(image, "blur_hash_string"), s(image, "mem_w")],
            ["true", "dark.png", "photo", "-1,0", "true", "LER3cxof~qt7", "200"].map(String::from));
        assert!(image.props.form().hero);
        assert_eq!([s(container, "bg_dark"), s(container, "bg_cached"), s(container, "bg_type"), s(container, "bg_align")],
            ["bg-dark.png", "true", "asset", "0,1"].map(String::from));
        assert_eq!(s(expandable, "header_align"), "Center");
        for n in [image, container] {
            let (saved, read) = kept(&p, n.id);
            assert_eq!((&saved.props.spec, &read.props.spec), (&n.props.spec, &n.props.spec));
        }
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Image.asset(Theme.of(context).brightness == Brightness.dark ? 'assets/images/dark") && code.contains(" : 'assets/images/light"), "{code}");
        assert!(code.contains("Image.asset(Theme.of(context).brightness == Brightness.dark ? 'assets/images/bg-dark.png' : 'assets/images/bg.png').image"), "{code}");
        assert!(code.contains("headerAlignment: ExpandablePanelHeaderAlignment.center"), "{code}");
    }

    #[test]
    fn an_app_bar_keeps_its_behaviour_and_flexible_title() {
        let p = project_of(r#""appBar": {"key": "AppBar_a1"}, "body": {"key": "Column_c1"}"#, &[
            ("AppBar_a1", r#"{"appBar": {"isSliver": true, "pinnedValue": {"inputValue": true}, "floating": true, "snapValue": {"inputValue": true},
                "expandedHeight": {"pixelsValue": {"inputValue": 220}}, "titleInFlexibleSpaceBar": true, "titlePadding": {"leftValue": {"inputValue": 24}, "bottomValue": {"inputValue": 12}}}}"#),
            ("Column_c1", "{}")], r#"{"scaffold": {"navBarItem": {"show": true, "navIcon": {"iconDataValue": {"inputValue": {"name": "home"}}, "colorValue": {"inputValue": {"value": "4288585374"}}},
                "navActiveIcon": {"colorValue": {"inputValue": {"themeColor": "PRIMARY"}}}}}}"#);
        let page = &p.pages[0];
        let o = &page.app_bar.as_ref().unwrap().options;
        assert!(o.collapsible && o.pinned && o.floating && o.snap && o.flexible_space);
        assert_eq!((o.expanded_height, o.title_padding), (Some(220.0), Some([24.0, 0.0, 0.0, 12.0])));
        assert_eq!((page.nav_style.icon_color.clone(), page.nav_style.active_icon_color.clone()), (Some(ColorRef::Custom([158, 158, 158, 255])), Some(ColorRef::theme("Primary"))));
        let back = crate::model::project_from_json(&crate::model::project_to_json(&p)).unwrap();
        assert_eq!((&back.pages[0].app_bar, &back.pages[0].nav_style), (&page.app_bar, &page.nav_style));
        let code = crate::codegen::page_file(&p, page).text;
        assert!(code.contains("pinned: true,") && code.contains("floating: true,") && code.contains("snap: true,") && code.contains("flexibleSpace: FlexibleSpaceBar("), "{code}");
    }

    #[test]
    fn a_pin_code_writes_the_rows_its_canvas_and_code_read() {
        let n = imported("PinCode", r#"{"pinCode": {"keyboardType": "NUMBER", "shape": "SHAPE_CIRCLE", "mainAxisAlignment": "main_axis_space_evenly",
            "fieldHeightValue": {"inputValue": 50}, "activeColorValue": {"inputValue": {"themeColor": "PRIMARY_TEXT"}}, "showCursor": true, "autoFocus": false}}"#);
        let s = |k: &str| n.props.spec.get(k).cloned().unwrap_or_default();
        assert_eq!([s("keyboard"), s("shape"), s("align"), s("field_h"), s("active"), s("cursor"), s("autofocus")],
            ["Number", "Circle", "Space Evenly", "50", "Primary Text", "true", "false"].map(String::from));
    }
}

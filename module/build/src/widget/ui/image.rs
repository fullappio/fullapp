pub(crate) use crate::widget::image::*;
use crate::editor::tone::ff;
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::core::model::{Node, SizeMode, VarType, WidgetProps};
use egui::{Id, Rect, Ui, pos2, vec2};
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::Image, panel: &PANEL, sections: &[], build: Some(build) };
pub(crate) static CIRCLE: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi { kind: crate::core::model::Kind::CircleImage, panel: &CIRCLE_PANEL, sections: &[], build: Some(build_circle) };

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(image_panel))];
static CIRCLE_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(circle_panel))];
fn image_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD, HALF};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    fr::stored_size(ui, ctx, &mut f, true);
    let cap = f.line();
    for (c, (label, key, bind)) in [("Mem Width", "mem_w", "mem_width"), ("Mem Height", "mem_h", "mem_height")].into_iter().enumerate() {
        let x = if c == 0 { f.x } else { f.right_x() };
        fr::label_var(ui, x, cap, &ff(label), Some((bind, VarType::Integer)), id, ctx.bindings, ctx.choices);
        let cell = Rect::from_min_size(pos2(x, cap + 19.0), vec2(HALF, FIELD));
        if fr::bound_chip(ui, cell, bind, VarType::Integer, ctx.bindings) { continue; }
        let shown = ctx.props.spec.get(key).cloned().unwrap_or_default();
        if let Some(t) = fr::number_field(ui, cell, Id::new(("img-mem", id, key)), &shown, 0.0) {
            if t.is_empty() { ctx.props.spec.remove(key); } else { ctx.props.spec.insert(key.into(), t); }
        }
    }
    radius(ui, ctx, &mut f);
    let kind = image_type(ui, ctx, &mut f, None);
    if kind == 0 { cached_rows(ui, ctx, &mut f, false); }
    if kind == 1 {
        switch_row(ui, ctx, &mut f, "Set Dark Mode", None, "dark_mode");
        dark_rows(ui, ctx, &mut f);
    }
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Image Format"), color(ui, Role::FormTextMuted));
    let format = ctx.props.spec.get("image_format").and_then(|v| IMAGE_FORMATS.iter().position(|x| x == v)).unwrap_or(0);
    let formats: Vec<String> = IMAGE_FORMATS.iter().map(|x| ff(x)).collect();
    let formats: Vec<&str> = formats.iter().map(String::as_str).collect();
    if let Some(i) = fr::dropdown(ui, Id::new(("img-format", id)), f.full(cap + 19.0), &formats, format) {
        if i == 0 { ctx.props.spec.remove("image_format"); } else { ctx.props.spec.insert("image_format".into(), IMAGE_FORMATS[i].into()); }
    }
    f.space(8.0);
    if kind == 0 && ctx.props.form().cached { cache_fade_row(ui, ctx, &mut f); }
    match kind {
        1 => asset_rows(ui, ctx, &mut f),
        2 => { uploaded_rows(ui, ctx, &mut f); error_switch(ui, ctx, &mut f); }
        _ => {
            error_switch(ui, ctx, &mut f);
            blur_rows(ui, ctx, &mut f);
            path_rows(ui, ctx, &mut f);
        }
    }
    let cap = f.custom(12.0, 24.0 + 30.0, 11.0);
    fr::label(ui, f.x, cap, &ff("Box Fit"), color(ui, Role::FormTextMuted));
    let fit = FIT_VALUES.iter().position(|v| *v == ctx.props.image_fit()).unwrap_or(2);
    if let Some(i) = fr::fit_bar(ui, Id::new(("img-fit", id)), f.x, cap + 24.0, fit) { *ctx.props.image_fit_mut() = FIT_VALUES[i]; }
    let cap = f.custom(13.0, 15.0 + 122.0, 10.0);
    fr::label(ui, f.x, cap, &ff("Image Alignment"), color(ui, Role::FormTextMuted));
    let area = Rect::from_min_size(pos2(f.x, cap + 15.0), vec2(f.w, 122.0));
    let mut value = image_alignment_value(ctx.props);
    let before = value;
    crate::editor::property::common_props::alignment_area(ui, Id::new(("img-align", id)), area, &mut value);
    if value != before { set_image_alignment(ctx.props, value); }
    switch_row(ui, ctx, &mut f, "Make Expandable", None, "form.expandable");
    switch_row(ui, ctx, &mut f, "Use Hero Animation", None, "form.hero");
    if ctx.props.form().hero {
        let cap = f.line();
        fr::label_var(ui, f.x, cap, &ff("Hero Tag"), Some(("hero_tag", VarType::String)), id, ctx.bindings, ctx.choices);
        let cell = f.full(cap + 19.0);
        if !fr::bound_chip(ui, cell, "hero_tag", VarType::String, ctx.bindings) {
            let mut tag = ctx.props.spec.get("hero_tag").cloned().unwrap_or_default();
            if fr::text_field(ui, cell, Id::new(("img-hero-tag", id)), &mut tag, &ff("Unset"), 0.0).changed() {
                if tag.trim().is_empty() { ctx.props.spec.remove("hero_tag"); } else { ctx.props.spec.insert("hero_tag".into(), tag); }
            }
            ui.painter().text(pos2(cell.right() - 15.0, cell.center().y), egui::Align2::CENTER_CENTER, fullapp_ui::control::icon::CHEVRON_DOWN.to_string(), fr::lucide(14.0), color(ui, Role::FormTextMuted));
        }
    }
    load_error_at(ui, ctx, &mut f);
    f.finish(ui);
}
fn circle_panel(ui: &mut Ui, ctx: &mut PanelCtx) {
    use super::ff_rows::{self as fr, Form, FIELD};
    let id = ctx.id;
    let mut f = Form::begin(ui);
    let cap = f.line_of(20.0, FIELD);
    fr::label_var(ui, f.x, cap, &ff("Diameter"), Some(("width", VarType::Double)), id, ctx.bindings, ctx.choices);
    let mut percent = ctx.props.spec.get("width_unit").is_some_and(|u| u == "%");
    if fr::units(ui, Id::new(("circle-units", id)), f.x + f.w, cap, &mut percent) {
        if percent { ctx.props.spec.insert("width_unit".into(), "%".into()); } else { ctx.props.spec.remove("width_unit"); }
    }
    let cell = f.full(cap + 20.0);
    if !fr::bound_chip(ui, cell, "width", VarType::Double, ctx.bindings) {
        let p = &mut *ctx.props;
        if let Some(Some(v)) = fr::size_field(ui, cell, Id::new(("circle-diameter", id)), Some(p.width), true, &t!("build-panel-form-b-infinite-width")) {
            if v.is_finite() { p.width = v; p.height = v; }
        }
    }
    let kind = image_type(ui, ctx, &mut f, Some("Cached"));
    match kind {
        1 => asset_rows(ui, ctx, &mut f),
        2 => { uploaded_rows(ui, ctx, &mut f); error_switch(ui, ctx, &mut f); }
        _ => {
            error_switch(ui, ctx, &mut f);
            if ctx.props.form().cached { cache_fade_row(ui, ctx, &mut f); }
            path_rows_boxed(ui, ctx, &mut f, true);
        }
    }
    switch_row(ui, ctx, &mut f, "Make Expandable", None, "form.expandable");
    load_error_at(ui, ctx, &mut f);
    f.finish(ui);
}
fn radius(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    const KEY: &str = "radius";
    let before = ctx.props.radius();
    ctx.props.spec.insert(KEY.into(), super::ff_rows::decimal(before as f64));
    super::ff_rows::border_radius(ui, ctx, f, KEY, true, true);
    let after = ctx.props.spec.remove(KEY).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    if after != before { *ctx.props.radius_mut() = after; }
}
fn image_type(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, beside: Option<&str>) -> usize {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let kind = image_type_of(ctx.props, ctx.assets);
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Image Type"), color(ui, Role::FormTextMuted));
    let rect = if beside.is_some() { f.left(cap + 19.0) } else { f.full(cap + 19.0) };
    let types: Vec<String> = IMAGE_TYPES.iter().map(|x| ff(x)).collect();
    let types: Vec<&str> = types.iter().map(String::as_str).collect();
    if let Some(i) = fr::dropdown(ui, Id::new(("img-type", id)), rect, &types, kind) {
        let p = &mut *ctx.props;
        p.spec.insert("image_type".into(), IMAGE_TYPES[i].into());
        match i {
            1 => { *p.image_path_mut() = ctx.assets.first().cloned().unwrap_or_default(); }
            2 => { p.image_path_mut().clear(); ui.data_mut(|d| d.insert_temp(Id::new(("img-uploaded-open", id)), true)); }
            _ => { if !crate::render::media::is_remote(p.image_path()) { p.image_path_mut().clear(); } }
        }
    }
    if let Some(name) = beside {
        let x = f.right_x();
        fr::label(ui, x, cap, &ff(name), color(ui, Role::FormTextMuted));
        if kind == 0 {
            let mut on = ctx.props.form().cached;
            if fr::switch(ui, Id::new(("img-cached-beside", id)), x + 80.0, cap + 34.0, &mut on).changed() { ctx.props.form_mut().cached = on; }
        }
    }
    image_type_of(ctx.props, ctx.assets)
}
fn switch_row(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, label: &str, bind: Option<(&'static str, VarType)>, field: &str) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let cap = f.switch();
    fr::label_var(ui, f.x, cap, &ff(label), bind, id, ctx.bindings, ctx.choices);
    let p = &mut *ctx.props;
    let mut on = match field {
        "form.cached" => p.form().cached,
        "form.expandable" => p.form().expandable,
        "form.hero" => p.form().hero,
        "form.error_image" => p.form().error_image,
        key => p.spec.get(key).is_some_and(|v| v == "true"),
    };
    if fr::switch(ui, Id::new(("img-switch", id, field)), f.x + f.w, cap + 4.5, &mut on).changed() {
        match field {
            "form.cached" => p.form_mut().cached = on,
            "form.expandable" => p.form_mut().expandable = on,
            "form.hero" => p.form_mut().hero = on,
            "form.error_image" => p.form_mut().error_image = on,
            key => { if on { p.spec.insert(key.into(), "true".into()); } else { p.spec.remove(key); } }
        }
    }
}
fn cached_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, _circle: bool) {
    switch_row(ui, ctx, f, "Cached", None, "form.cached");
}
fn cache_fade_row(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr, FIELD};
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Cache Fade Duration (ms)"), color(ui, Role::FormTextMuted));
    let v = cache_fade(ctx.props);
    if let Some(n) = fr::slider(ui, Id::new(("img-fade-slider", id)), f.x + 9.0, 152.0, cap + 19.0 + FIELD / 2.0, v, 0.0..=3000.0) {
        ctx.props.spec.insert("cache_fade".into(), fr::decimal((n / 50.0).round() as f64 * 50.0));
    }
    let cell = Rect::from_min_size(pos2(f.x + f.w - 96.0, cap + 19.0), vec2(96.0, FIELD));
    if let Some(t) = fr::number_field(ui, cell, Id::new(("img-fade", id)), &fr::decimal(v as f64), 0.0) {
        if t.is_empty() { ctx.props.spec.remove("cache_fade"); } else { ctx.props.spec.insert("cache_fade".into(), t); }
    }
}
fn error_switch(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    switch_row(ui, ctx, f, "Show Error Image on Failure", Some(("error_image", VarType::Boolean)), "form.error_image");
}
fn blur_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    switch_row(ui, ctx, f, "Use Blur Hash", Some(("use_blur_hash", VarType::Boolean)), "blur_hash");
    let on = ctx.props.spec.get("blur_hash").is_some_and(|v| v == "true");
    if !(on || ctx.bindings.contains_key("use_blur_hash")) { return; }
    let cap = f.line();
    fr::label_var(ui, f.x, cap, &ff("Blur Hash String"), Some(("blur_hash_string", VarType::String)), id, ctx.bindings, ctx.choices);
    let cell = f.full(cap + 19.0);
    if fr::bound_chip(ui, cell, "blur_hash_string", VarType::String, ctx.bindings) { return; }
    let mut hash = ctx.props.spec.get("blur_hash_string").cloned().unwrap_or_default();
    if fr::text_field(ui, cell, Id::new(("img-blur-hash", id)), &mut hash, "", 0.0).changed() { ctx.props.spec.insert("blur_hash_string".into(), hash); }
}
fn path_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) { path_rows_boxed(ui, ctx, f, false) }
fn path_rows_boxed(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form, boxed: bool) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let w = f.w - if boxed { 44.0 } else { 41.0 };
    let seed = ctx.props.image_seed();
    let mut text = if ctx.props.image_path().is_empty() { format!("https://picsum.photos/seed/{seed}/600") } else { ctx.props.image_path().clone() };
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    let galley = ui.painter().layout(text.clone(), fr::font(13.0), ink, w - 52.0);
    let h = (galley.size().y + 8.0).max(32.0).round();
    let cap = f.line_of(19.0, h);
    fr::label_var(ui, f.x, cap, &ff("Path"), Some(("image_path", VarType::ImagePath)), id, ctx.bindings, ctx.choices);
    let cell = Rect::from_min_size(pos2(f.x, cap + 19.0), vec2(w, h));
    if fr::bound_chip(ui, cell, "image_path", VarType::ImagePath, ctx.bindings) { return; }
    let edit_id = Id::new(("img-path", id));
    let focused = ui.memory(|m| m.has_focus(edit_id));
    fr::frame(ui, cell, egui::Color32::TRANSPARENT, focused);
    let inner = Rect::from_min_max(pos2(cell.left() + 10.0, cell.top() + 4.0), pos2(cell.left() + 10.0 + w - 52.0, cell.bottom() - 4.0));
    if ui.put(inner, egui::TextEdit::multiline(&mut text).id(edit_id).frame(false).font(fr::font(13.0)).text_color(ink).margin(egui::Margin::ZERO).desired_rows(1).desired_width(w - 52.0)).changed() {
        *ctx.props.image_path_mut() = text.replace(['\n', '\r'], "");
    }
    let c = pos2(f.x + f.w - 16.5, cell.center().y);
    let pick = ui.interact(Rect::from_center_size(c, vec2(24.0, 24.0)), Id::new(("img-pick", id)), egui::Sense::click()).on_hover_text(t!("build-panel-image-choose"));
    if boxed {
        let b = Rect::from_min_max(pos2(f.x + f.w - 32.0, cell.top()), pos2(f.x + f.w, cell.bottom()));
        fr::frame(ui, b, egui::Color32::TRANSPARENT, false);
        ui.painter().text(b.center(), egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(), fr::lucide(16.0), if pick.hovered() { ink } else { muted });
    } else {
    ui.painter().text(c, egui::Align2::CENTER_CENTER, '\u{e151}'.to_string(), fr::lucide(14.0), if pick.hovered() { ink } else { muted });
    }
    if pick.clicked() {
        if let Some(file) = crate::render::media::pick_files().and_then(|v| v.into_iter().next()) {
            let imported = crate::render::media::import_file(&file, ctx.media_directory);
            if let Ok(source) = &imported { *ctx.props.image_path_mut() = source.clone(); }
            ctx.imported = Some(imported);
        }
    }
}
fn asset_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr, FIELD};
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Asset Image"), color(ui, Role::FormTextMuted));
    let top = cap + 19.0;
    if ctx.assets.contains(ctx.props.image_path()) {
        let names: Vec<String> = ctx.assets.iter().map(|a| crate::render::media::name(a)).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let at = ctx.assets.iter().position(|a| a == ctx.props.image_path()).unwrap_or(0);
        if let Some(i) = fr::dropdown(ui, Id::new(("img-asset", id)), f.full(top), &refs, at) { *ctx.props.image_path_mut() = ctx.assets[i].clone(); }
        return;
    }
    let button = Rect::from_min_size(pos2(f.x, top), vec2(140.0, FIELD - 1.0));
    let response = ui.interact(button, Id::new(("img-upload", id)), egui::Sense::click());
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    ui.painter().rect(button, 8, if response.hovered() { color(ui, Role::BuildPanelImageUploadHover) } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, color(ui, Role::BuildPanelEdge)), egui::StrokeKind::Inside);
    ui.painter().text(pos2(button.left() + 22.0, button.center().y), egui::Align2::CENTER_CENTER, '\u{e19e}'.to_string(), fr::lucide(14.0), ink);
    ui.painter().text(pos2(button.left() + 38.0, button.center().y), egui::Align2::LEFT_CENTER, t!("build-panel-image-upload"), fr::font(13.0), ink);
    let c = pos2(f.x + f.w - 15.5, button.center().y);
    let other = ui.interact(Rect::from_center_size(c, vec2(24.0, 24.0)), Id::new(("img-upload-icon", id)), egui::Sense::click());
    ui.painter().text(c, egui::Align2::CENTER_CENTER, '\u{e19e}'.to_string(), fr::lucide(14.0), if other.hovered() { ink } else { muted });
    if response.clicked() || other.clicked() {
        if let Some(file) = crate::render::media::pick_files().and_then(|v| v.into_iter().next()) {
            let imported = crate::render::media::import_file(&file, ctx.media_directory);
            if let Ok(source) = &imported { *ctx.props.image_path_mut() = source.clone(); }
            ctx.imported = Some(imported);
        }
    }
}
fn dark_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr};
    if !ctx.props.spec.get("dark_mode").is_some_and(|v| v == "true") { return; }
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Dark Mode Image"), color(ui, Role::FormTextMuted));
    let current = ctx.props.spec.get("dark_path").cloned().unwrap_or_default();
    let mut choices: Vec<String> = ctx.assets.to_vec();
    if !current.is_empty() && !choices.contains(&current) { choices.push(current.clone()); }
    let names: Vec<String> = std::iter::once(ff("None")).chain(choices.iter().map(|a| crate::render::media::name(a))).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let at = choices.iter().position(|a| *a == current).map_or(0, |i| i + 1);
    if let Some(i) = fr::dropdown(ui, Id::new(("img-dark", id)), f.full(cap + 19.0), &refs, at) {
        if i == 0 { ctx.props.spec.remove("dark_path"); } else { ctx.props.spec.insert("dark_path".into(), choices[i - 1].clone()); }
    }
}
fn uploaded_rows(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    use super::ff_rows::{self as fr};
    let id = ctx.id;
    let cap = f.line();
    fr::label(ui, f.x, cap, &ff("Uploaded File"), color(ui, Role::FormTextMuted));
    let cell = f.full(cap + 19.0);
    if fr::bound_chip(ui, cell, "uploaded_file", VarType::UploadedFile, ctx.bindings) { return; }
    let response = ui.interact(cell, Id::new(("img-uploaded", id)), egui::Sense::click());
    fr::frame(ui, cell, egui::Color32::TRANSPARENT, false);
    let (ink, muted) = (color(ui, Role::FormText), color(ui, Role::FormTextMuted));
    ui.painter().text(pos2(cell.left() + 16.0, cell.center().y), egui::Align2::CENTER_CENTER, '\u{e0c9}'.to_string(), fr::lucide(13.0), muted);
    ui.painter().text(pos2(cell.left() + 32.0, cell.center().y), egui::Align2::LEFT_CENTER, t!("build-panel-image-unset"), fullapp_ui::control::semibold(13.0), color(ui, Role::BuildPanelWarm));
    ui.painter().text(pos2(cell.right() - 16.0, cell.center().y), egui::Align2::CENTER_CENTER, '\u{e1f9}'.to_string(), fr::lucide(14.0), if response.hovered() { ink } else { muted });
    if ui.data_mut(|d| d.remove_temp::<bool>(Id::new(("img-uploaded-open", id)))).unwrap_or(false) {
        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&response));
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("variable_search_autofocus"), true));
    }
    crate::core::bindings::variable_popup(ui, &response, id, "uploaded_file", VarType::UploadedFile, ctx.bindings, ctx.choices);
}
fn load_error_at(ui: &mut Ui, ctx: &mut PanelCtx, f: &mut super::ff_rows::Form) {
    let path = ctx.props.image_path().trim().to_string();
    if path.is_empty() { return; }
    if let crate::render::media::ImageState::Error(e) = crate::render::media::load(ui.ctx(), &path) {
        let cap = f.custom(12.0, 14.0, 10.0);
        ui.painter().text(pos2(f.x, cap - 3.0), egui::Align2::LEFT_TOP, e, egui::FontId::proportional(11.5), color(ui, Role::BuildEditorRed));
    }
}
pub(crate) struct ImageBox {
    pub(crate) width: Option<f64>,
    pub(crate) height: Option<f64>,
    pub(crate) natural: Option<crate::render::layout::Size>,
}
impl ImageBox {
    fn size_for(&self, c: crate::render::layout::Constraints) -> crate::render::layout::Size {
        let c = crate::render::layout::Constraints::tight_for(self.width, self.height).enforce(c);
        match self.natural {
            Some(s) => c.constrain_size_and_attempt_to_preserve_aspect_ratio(s),
            None => c.smallest(),
        }
    }
}
impl crate::render::layout::prim::CustomBox for ImageBox {
    fn name(&self) -> &'static str {
        "RenderImage"
    }
    fn dry_layout(&self, c: crate::render::layout::Constraints) -> crate::render::layout::Size {
        self.size_for(c)
    }
    fn intrinsic(&self, dim: crate::render::layout::prim::Intrinsic, extent: f64) -> f64 {
        use crate::render::layout::prim::Intrinsic;
        let c = |w: f64, h: f64| crate::render::layout::Constraints::tight_for_finite(w, h);
        match dim {
            Intrinsic::MinWidth | Intrinsic::MaxWidth => self.size_for(c(f64::INFINITY, extent)).w,
            Intrinsic::MinHeight | Intrinsic::MaxHeight => self.size_for(c(extent, f64::INFINITY)).h,
        }
    }
}
fn picture_source(cx: &crate::render::layout::BuildCx, p: &WidgetProps) -> (Option<String>, Option<crate::render::layout::Size>) {
    let label = |v: &str| v.trim().starts_with('[') && v.trim().ends_with(']');
    let builder = cx.mode == crate::render::layout::Mode::Builder;
    let mut shown = if (p.image_path().trim().is_empty() || label(p.image_path())) && builder { p.spec.get("builder_image").cloned().unwrap_or_default() } else { p.image_path().clone() };
    if builder && shown.trim().is_empty() && p.spec.contains_key("image_unset") {
        return (None, None);
    }
    if shown.trim().is_empty() && p.image_path().trim().is_empty() && !p.bindings.contains_key("image_path") && !p.spec.contains_key(crate::render::layout::build::IMAGE_FROM_VARIABLE) {
        shown = sample_photo(p);
    }
    if cx.dark {
        if let Some(dark) = dark_picture(p).filter(|d| crate::render::media::is_remote(d) == crate::render::media::is_remote(shown.trim())) { shown = dark.to_string(); }
    }
    let source = cx.rt.resolve(&shown).trim().to_string();
    if source.is_empty() || label(&source) {
        return (None, None);
    }
    let natural = match crate::render::media::load(&cx.ctx, &source) {
        crate::render::media::ImageState::Ready(_, [w, h]) if w > 0 && h > 0 => Some(crate::render::layout::Size::new(w as f64, h as f64)),
        _ if builder => Some(crate::render::layout::Size::new(200.0, 140.0)),
        _ => None,
    };
    (Some(source), natural)
}
fn image_leaf(cx: &mut crate::render::layout::BuildCx, p: &WidgetProps, width: Option<f64>, height: Option<f64>, radius: f64) -> crate::render::layout::BoxId {
    if p.spec.get("image_type").is_some_and(|t| t == "Uploaded file") && cx.mode == crate::render::layout::Mode::Builder {
        return uploaded_placeholder(cx, width, height);
    }
    let (source, natural) = picture_source(cx, p);
    if let Some(error) = source.as_deref().and_then(|s| crate::render::layout::reserved::image_error(cx, s, p.form().error_image)) {
        return error;
    }
    let unset = |v: &str| v.trim().is_empty() || (v.trim().starts_with('[') && v.trim().ends_with(']'));
    if source.is_none() && cx.preview() && p.spec.contains_key(crate::render::layout::build::IMAGE_FROM_VARIABLE) && unset(p.image_path()) {
        if p.form().error_image {
            let icon = crate::widget::ui::icon::icon_box(cx, "broken_image_outlined", 24.0, 0xDD00_0000);
            return crate::render::layout::compose::center(&mut cx.tree, Some(icon));
        }
        return crate::render::layout::reserved::error_box(cx, "Unable to load asset: \"\".\nThe asset does not exist or has empty data.".into());
    }
    let b = crate::render::layout::compose::single(&mut cx.tree, crate::render::layout::Prim::Custom(std::rc::Rc::new(ImageBox { width, height, natural })), None, "Image");
    if let Some(source) = source {
        cx.special.insert(b, crate::render::layout::build::Special::Image { source, fit: p.image_fit(), radius });
    }
    b
}
fn uploaded_placeholder(cx: &mut crate::render::layout::BuildCx, width: Option<f64>, height: Option<f64>) -> crate::render::layout::BoxId {
    use crate::render::layout::{compose, sketch::{self, Cap, Path, SketchPaint}};
    let primary = 0xFF4B_39EF;
    let lines = compose::leaf(&mut cx.tree, crate::render::layout::prim::LeafRule::Biggest);
    let cross: crate::render::layout::sketch::SketchFn = std::rc::Rc::new(move |r: crate::render::layout::geom::Rect| {
        let mut path = Path::new();
        path.add_rect(r).move_to(r.right(), r.y).line_to(r.x, r.bottom()).move_to(r.x, r.y).line_to(r.right(), r.bottom());
        vec![sketch::path(path, SketchPaint::stroke(primary, 1.5, Cap::Butt))]
    });
    cx.special.insert(lines, crate::render::layout::build::Special::Sketch(cross));
    let lines = compose::positioned(&mut cx.tree, crate::render::layout::tree::Positioned::FILL, lines);
    let span = crate::render::layout::text::Span { text: "Uploaded File Image Placeholder".into(), font_family: "Inter".into(), font_size: 12.0, font_weight: 400, color: Some(primary), ..Default::default() };
    let label = crate::render::layout::forms::text(cx, span, crate::render::layout::text::TextAlign::Center, None, true, crate::render::layout::prim::TextOverflow::Clip);
    let stack = compose::stack(&mut cx.tree, crate::render::layout::prim::StackSpec { alignment: crate::render::layout::geom::Alignment::CENTER, ..Default::default() }, &[lines, label]);
    compose::sized_box(&mut cx.tree, width.filter(|w| w.is_finite()).or(Some(200.0)), height.filter(|h| h.is_finite()).or(Some(200.0)), Some(stack))
}
pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose;
    use crate::render::layout::tree::Paint;
    let p = &n.props;
    let (width, height) = (cx.dimension(p, "width", p.width_mode, p.width), cx.dimension(p, "height", p.height_mode, p.height));
    let radius = super::container::radii(p);
    let image = image_leaf(cx, p, width, height, radius[0]);
    let mut b = compose::proxy(&mut cx.tree, Paint::Clip { radius: Some(radius), oval: false }, Some(image), "ClipRRect");
    if p.form().hero {
        b = compose::proxy(&mut cx.tree, Paint::None, Some(b), "Hero");
    }
    if p.form().expandable {
        b = compose::proxy(&mut cx.tree, Paint::None, Some(b), "InkWell");
    }
    b
}
pub fn build_circle(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::render::layout::compose::{self, ContainerSpec};
    use crate::render::layout::tree::{BoxShape, Decoration};
    let p = &n.props;
    let d = cx.dimension(p, "width", SizeMode::Fixed, p.width).unwrap_or(0.0);
    let image = image_leaf(cx, p, Some(f64::INFINITY), Some(f64::INFINITY), f64::INFINITY);
    let decoration = Decoration { shape: BoxShape::Circle, ..Decoration::default() };
    let mut b = compose::container(&mut cx.tree, ContainerSpec { width: Some(d), height: Some(d), decoration: Some(decoration), clip: true, child: Some(image), ..ContainerSpec::default() });
    if p.form().expandable {
        b = compose::proxy(&mut cx.tree, crate::render::layout::tree::Paint::None, Some(b), "InkWell");
    }
    b
}
#[cfg(test)]
mod tests {
    use crate::core::model::{ImageFit, Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn a_picture_that_fails_to_load_shows_its_error() {
        use crate::render::layout::Mode;
        let url = "https://pictures.test/missing-picture.png";
        let mut p = Project::blank("Pictures");
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = url.into();
        p.pages[0].root.children.push(image);
        let rt = crate::editor::canvas::editor_runtime(&p);
        let ctx = egui::Context::default();
        crate::render::media::preset(&ctx, url, crate::render::media::ImageState::Error("Could not download image.".into()));
        crate::render::media::preset_status(url, Some(404));
        let (texts, _, names) = crate::render::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(names.contains(&"Placeholder") && names.contains(&"FittedBox"), "{names:?}");
        assert_eq!(texts, [format!("HTTP request failed, statusCode: 404, {url}")]);
        p.pages[0].root.children[0].props.form_mut().error_image = true;
        let (texts, icons, names) = crate::render::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert!(texts.is_empty() && icons == ["broken_image_outlined"] && !names.contains(&"Placeholder"), "{texts:?} {icons:?} {names:?}");
    }

    #[test]
    fn a_missing_picture_shows_the_apps_asset_error() {
        use crate::render::layout::Mode;
        let path = "assets/images/doctor-nobody.jpg";
        let mut p = Project::blank("Pictures");
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = path.into();
        p.pages[0].root.children.push(image);
        let rt = crate::editor::canvas::editor_runtime(&p);
        let ctx = egui::Context::default();
        let (texts, _, _) = crate::render::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert_eq!(texts, [format!("Unable to load asset: \"{}\".\nThe asset does not exist or has empty data.", crate::render::media::export_path(path))]);
        assert!(crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text.contains(&format!("Image.asset('{}'", crate::render::media::export_path(path))));
    }

    #[test]
    fn an_image_without_a_path_shows_its_sample_photo() {
        use crate::render::layout::Mode;
        let mut p = Project::blank("Pictures");
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = String::new();
        *image.props.image_seed_mut() = 42;
        p.pages[0].root.children.push(image.clone());
        let url = super::sample_photo(&image.props);
        assert_eq!(url, "https://picsum.photos/seed/42/600");
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains(&format!("Image.network('{url}'")), "{code}");
        let rt = crate::editor::canvas::editor_runtime(&p);
        let ctx = egui::Context::default();
        crate::render::media::preset(&ctx, &url, crate::render::media::ImageState::Error("Could not download image.".into()));
        crate::render::media::preset_status(&url, Some(404));
        let (texts, _, _) = crate::render::layout::built_in(&ctx, &p, &rt, Mode::Exact);
        assert_eq!(texts, [format!("HTTP request failed, statusCode: 404, {url}")]);
    }

    #[test]
    fn the_schema_tells_every_prop() {
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::Image).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::image::SPEC.props.len());
        assert_eq!(props["fit"]["default"], json!("cover"));
        assert_eq!(props["fit"]["choices"], json!(["fill", "contain", "cover", "fitWidth", "fitHeight", "none", "scaleDown"]));
        assert_eq!(props["path"]["bindable"], json!("image_path"));
        assert_eq!(props["borderRadius"]["default"], json!(8.0));
        assert_eq!(props["cacheWidth"]["default"], serde_json::Value::Null);
        assert_eq!(props["useBlurHash"]["nullable"], json!(true));
        assert_eq!(props["alignment"]["default"], json!("center"));
        assert_eq!(props["hero"]["default"], json!(false));
        let schema = crate::widget::schema(&crate::export::codegen::Names::STANDARD, Kind::CircleImage).unwrap();
        let props = schema["props"].as_object().unwrap();
        assert_eq!(props.len(), crate::widget::image::CIRCLE.props.len());
        assert_eq!(props["diameter"]["default"], json!(200.0));
        assert_eq!(props["diameter"]["bindable"], json!("width"));
        assert!(!props.contains_key("hero") && !props.contains_key("borderRadius"));
    }

    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Image");
        let image = Node::new(Kind::Image);
        let circle = Node::new(Kind::CircleImage);
        let (id, circle_id) = (image.id, circle.id);
        p.pages[0].root.children = vec![image, circle];
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::core::commands::apply(p, crate::core::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, id, json!({ "path": "https://example.com/a.png", "fit": "contain", "borderRadius": 12, "cacheWidth": 300, "cacheHeight": 150.5, "useBlurHash": true,
            "blurHash": "LEHV6nWB2yk8", "alignment": "bottomLeft", "showErrorImage": true, "hero": true, "width": 120.0 })).unwrap();
        set(&mut p, circle_id, json!({ "path": "https://example.com/b.png", "diameter": "40%", "fit": "fitHeight", "cacheWidth": 64 })).unwrap();
        let n = p.pages[0].root.find(id).unwrap();
        assert_eq!((n.props.image_fit(), n.props.spec.get("mem_h").map(String::as_str), n.props.form().image_align), (ImageFit::Contain, Some("150.5"), crate::core::model::Align9 { x: -1, y: 1 }));
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        let expected = "            Hero(tag: 'image{id}', transitionOnUserGestures: true, child:
            ClipRRect(borderRadius: BorderRadius.circular(12.0), child: OctoImage(placeholderBuilder: (context) => 'LEHV6nWB2yk8'.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage('LEHV6nWB2yk8'), fit: BoxFit.cover)), image: NetworkImage('https://example.com/a.png'), memCacheWidth: 300, memCacheHeight: 151,
              width: 120.0,
              height: 200.0,
              fit: BoxFit.contain,
              alignment: Alignment(-1.0, 1.0),
              errorBuilder: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined)),
            )),
            ),
            Container(width: MediaQuery.sizeOf(context).width * 0.40, height: MediaQuery.sizeOf(context).width * 0.40, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
              child: Image.network('https://example.com/b.png', cacheWidth: 64, width: double.infinity, height: double.infinity, fit: BoxFit.fitHeight),
            ),
".replace("{id}", &id.to_string());
        assert!(code.contains(&expected), "{code}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(id).unwrap());
        assert_eq!((&view["props"]["cacheHeight"], &view["props"]["useBlurHash"], &view["props"]["alignment"]), (&json!(150.5), &json!(true), &json!("bottomLeft")));
        assert!(view["props"].get("spec").is_none() && view["props"].get("form").is_none(), "{view}");
        let view = crate::ai::builder::compact_node(p.pages[0].root.find(circle_id).unwrap());
        assert_eq!((&view["props"]["diameter"], &view["props"]["cacheWidth"]), (&json!("40%"), &json!(64)));
        set(&mut p, id, json!({ "cacheWidth": null, "cacheHeight": null, "useBlurHash": null, "blurHash": null })).unwrap();
        assert!(p.pages[0].root.find(id).unwrap().props.spec.is_empty());
        let e = set(&mut p, id, json!({ "fit": "stretch" })).unwrap_err();
        assert!(e.contains("\"fit\" is one of fill, contain"), "{e}");
        let e = set(&mut p, id, json!({ "alignment": "middle" })).unwrap_err();
        assert!(e.contains("\"alignment\" is one of topLeft"), "{e}");
    }

    #[test]
    fn a_percent_diameter_is_exported() {
        let mut p = Project::blank("Circle");
        let mut circle = Node::new(Kind::CircleImage);
        circle.props.width = 30.0;
        circle.props.spec.insert("width_unit".into(), "%".into());
        p.pages[0].root.children.push(circle);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Container(width: MediaQuery.sizeOf(context).width * 0.30, height: MediaQuery.sizeOf(context).width * 0.30, clipBehavior"), "{code}");
    }

    #[test]
    fn bound_memory_sizes_are_exported() {
        let mut p = Project::blank("Image");
        p.app_state.push(crate::core::model::Variable::new("w", crate::core::model::VarType::Integer, "64"));
        let mut image = Node::new(Kind::Image);
        *image.props.image_path_mut() = "https://example.com/a.png".into();
        image.props.spec.insert("mem_h".into(), "32".into());
        for key in ["mem_width", "mem_height"] {
            image.props.bindings.insert(key.into(), serde_json::from_value(json!({ "source": "AppState", "name": "w", "ty": "Integer" })).unwrap());
        }
        p.pages[0].root.children.push(image);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("Image.network('https://example.com/a.png', cacheWidth: (w).toInt(), cacheHeight: (w).toInt(),"), "{code}");
    }

    #[test]
    fn circle_settings_are_exported() {
        let mut p = Project::blank("Circle");
        p.app_state.push(crate::core::model::Variable::new("flag", crate::core::model::VarType::Boolean, "true"));
        let mut cached = Node::new(Kind::CircleImage);
        *cached.props.image_path_mut() = "https://example.com/c.png".into();
        cached.props.form_mut().cached = true;
        cached.props.form_mut().error_image = true;
        cached.props.form_mut().expandable = true;
        let mut plain = Node::new(Kind::CircleImage);
        *plain.props.image_path_mut() = "https://example.com/p.png".into();
        let mut bound = Node::new(Kind::CircleImage);
        *bound.props.image_path_mut() = "https://example.com/b.png".into();
        bound.props.bindings.insert("error_image".into(), serde_json::from_value(json!({ "source": "AppState", "name": "flag", "ty": "Boolean" })).unwrap());
        p.pages[0].root.children.extend([cached, plain, bound]);
        let code = crate::export::codegen::widgets_page_file(&p, &p.pages[0]).text;
        assert!(code.contains("child: CachedNetworkImage(fadeInDuration: Duration(milliseconds: 500), fadeOutDuration: Duration(milliseconds: 500), imageUrl: 'https://example.com/c.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorWidget: (context, error, stackTrace) => const Center(child: Icon(Icons.broken_image_outlined))),"), "{code}");
        assert!(code.contains("InkWell(splashColor: Colors.transparent, onTap: () => Navigator.push(") && code.contains("Image.network('https://example.com/c.png', fit: BoxFit.contain)"), "{code}");
        assert!(code.contains("child: Image.network('https://example.com/p.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover),"), "{code}");
        assert!(code.contains("child: Image.network('https://example.com/b.png', width: double.infinity, height: double.infinity, fit: BoxFit.cover, errorBuilder: (flag) ? (context"), "{code}");
        assert!(crate::export::codegen::pubspec(&p).text.contains("cached_network_image"));
    }
}

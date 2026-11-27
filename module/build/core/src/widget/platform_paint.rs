use crate::core::model::*;

pub(crate) fn video_source(p: &WidgetProps) -> String {
    if p.spec.contains_key("path") { crate::editor::property::widget_specs::text(p, Kind::VideoPlayer, "path") }
    else if (p.label().starts_with("http") || std::path::Path::new(p.label()).exists()) && !p.label().contains("example.com") { p.label().clone() }
    else { crate::editor::property::widget_specs::text(p, Kind::VideoPlayer, "path") }
}

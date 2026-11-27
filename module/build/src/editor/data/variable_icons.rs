//! Pictured source glyphs use their own original font, not a Material fallback.
//! Source roots: original-controls.json; modern substitutions: 0x16152f8 and
//! 0x14a6f44. Picture 2 supplies the modern shapes where a legacy root differs.
//! Lucide300 is copied byte for byte from the installed bundle.
use crate::render::widget_icons::IconPaint;
use crate::{core::bindings::Source, render::widget_icons::WidgetIcon};

pub fn paint(source: Source, painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    if source == Source::RemoteConfig {
        // _variableSourceV2Leading/closure 0x161508c/0x1615494 use this asset
        // with srcIn tint; the Material flame is only its legacy identifier.
        let id=egui::Id::new(("remote_config_source_icon",color));
        let texture=painter.ctx().data_mut(|data|data.get_temp::<egui::TextureHandle>(id));
        let texture=texture.unwrap_or_else(|| {
            let tree=resvg::usvg::Tree::from_data(include_bytes!("../../../../../assets/firebase_remote_config_mono.svg"),&resvg::usvg::Options::default()).unwrap();
            let mut pixmap=resvg::tiny_skia::Pixmap::new(32,32).unwrap();
            resvg::render(&tree,resvg::tiny_skia::Transform::from_scale(32.0/tree.size().width(),32.0/tree.size().height()),&mut pixmap.as_mut());
            let pixels=pixmap.data().chunks_exact(4).map(|pixel|
                egui::Color32::from_rgba_unmultiplied(color.r(),color.g(),color.b(),pixel[3])).collect();
            let image=egui::ColorImage::new([32,32],pixels);
            let texture=painter.ctx().load_texture("original-firebase-source",image,egui::TextureOptions::LINEAR);
            painter.ctx().data_mut(|data|data.insert_temp(id,texture.clone()));
            texture
        });
        painter.image(texture.id(),egui::Rect::from_center_size(center,egui::vec2(16.0,16.0)),
            egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.0,1.0)),egui::Color32::WHITE);
    } else {
        let icon=for_source(source);
        icon.paint(painter,center,if icon.family=="lucide-light" {16.0}else{14.0},color);
    }
}

pub fn for_source(source: Source) -> WidgetIcon {
    use Source::*;
    let (family, glyph) = match source {
        Responsive => ("lucide-light", '\u{e3a2}'),
        PageParameter | ComponentParameter => ("lucide-light", '\u{e29a}'),
        DesignToken => ("lucide-light", '\u{e0f3}'),
        Global => ("lucide-light", '\u{e0e8}'),
        WidgetState => ("lucide-light", '\u{e30c}'),
        WidgetFocus => ("lucide-light", '\u{e0ba}'),
        Conditional => ("lucide-light", '\u{e36a}'),
        InlineFunction => ("lucide-light", '\u{e093}'),
        CustomFunction => ("lucide-light", '\u{e206}'),
        CustomExpression => ("lucide-light", '\u{e093}'),
        RevenueCat => ("lucide-light", '\u{e0aa}'),
        Internationalization => ("lucide-light", '\u{e0fe}'),
        Random => ("lucide-light", '\u{e15e}'),
        Sample => ("lucide-light", '\u{e326}'),
        RemoteConfig => ("material", '\u{e547}'),
        Constant => ("lucide-light", '\u{e10b}'),
        CombineText => ("lucide-light", '\u{e198}'),
        // These additional local groups were not present in supplied picture 2.
        AppState | PageState | ComponentState | Environment | BackendQuery | DynamicItem =>
            ("navigation-material", '\u{f3ec}'),
    };
    WidgetIcon::new(family, glyph)
}

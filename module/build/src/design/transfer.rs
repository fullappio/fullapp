use crate::design::layout;
use crate::design::model::Design;
use crate::design::theme::FontRole;
use fullapp_module::design::DesignFrame;
use std::collections::HashMap;

pub fn frame_for_build(design: &Design, frame: u64) -> Result<DesignFrame, String> {
    let document = serde_json::to_string(design).map_err(|error| error.to_string())?;
    Ok(DesignFrame {
        document,
        frame,
        sizes: sizes(design, frame),
    })
}

fn sizes(design: &Design, frame: u64) -> Vec<Option<[f32; 2]>> {
    let Some(frame) = design.frame(frame) else {
        return Vec::new();
    };
    if frame.pending || !(frame.w.is_finite() && frame.h.is_finite() && frame.w > 0.0 && frame.h > 0.0) {
        return Vec::new();
    }
    let expanded = layout::expand(&frame.root, &design.components);
    let ctx = egui::Context::default();
    ctx.set_fonts(measurement_fonts());
    let mut theme = design.theme.clone();
    for role in FontRole::ALL {
        *theme.font_mut(role) = "Inter".into();
    }
    let mut measures = HashMap::new();
    let _ = ctx.run(Default::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let cx = layout::Cx {
            painter: &painter,
            theme: &theme,
        };
        for item in layout::layout(&expanded, egui::vec2(frame.w, frame.h), &cx) {
            measures.insert(std::ptr::from_ref(item.node), item.rect.size());
        }
    });
    let mut sizes = Vec::new();
    expanded.walk_mut_ref(&mut |node| {
        sizes.push(measures.get(&std::ptr::from_ref(node)).map(|size| [size.x, size.y]));
    });
    sizes
}

fn measurement_fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let fallbacks = fonts.families[&egui::FontFamily::Proportional].clone();
    for (name, bytes) in [
        ("design:design-400", &include_bytes!("asset/font/Inter-Regular.ttf")[..]),
        ("design:design-500", &include_bytes!("asset/font/Inter-Medium.ttf")[..]),
        ("design:design-600", &include_bytes!("asset/font/Inter-SemiBold.ttf")[..]),
        ("design:design-700", &include_bytes!("asset/font/Inter-Bold.ttf")[..]),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
        let family = std::iter::once(name.to_owned())
            .chain(fallbacks.iter().cloned())
            .collect();
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), family);
    }
    fonts
}

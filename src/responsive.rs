//! Responsive export helper recovered from the original App's template at
//! 0x3d498c0; the generator function itself is unresolved (see MECHANICS.md).
//! Default thresholds 600/900/1200 still come from official documentation.
use crate::model::*;
use egui::{RichText, Ui};
use serde::{Deserialize, Serialize};

pub const LABELS: [&str; 4] = ["Mobile", "Tablet", "Tablet (landscape)", "Desktop"];

// Keep the recovered helper intact so imported FlutterFlow custom code can
// use its named context, optional flags, isMobileWidth and breakpoint constants.
pub const DART_HELPER: &str = include_str!("../evidence/responsive-original-helper.dart");

pub fn dart_helpers(breakpoints: Breakpoints) -> String {
    let b = breakpoints.normalized();
    format!("\nconst kBreakpointSmall = {:?};\nconst kBreakpointMedium = {:?};\nconst kBreakpointLarge = {:?};\n{}", b.small, b.medium, b.large, DART_HELPER)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Breakpoints {
    pub small: f32,
    pub medium: f32,
    pub large: f32,
}

impl Default for Breakpoints {
    /// The original's Breakpoints flyout: Mobile up to 479, Tablet up to 767, Tablet
    /// (landscape) up to 991, Desktop everything wider (theme/17-breakpoints.png).
    fn default() -> Self { Self { small: 479.0, medium: 767.0, large: 991.0 } }
}

impl Breakpoints {
    /// Older or hand-edited projects cannot supply unordered/non-finite limits.
    pub fn normalized(self) -> Self {
        let defaults = Self::default();
        let clean = |value: f32, fallback: f32| if value.is_finite() && value >= 1.0 { value } else { fallback };
        let small = clean(self.small, defaults.small).min(99997.0);
        let medium = clean(self.medium, defaults.medium).min(99998.0).max(small + 1.0);
        let large = clean(self.large, defaults.large).min(99999.0).max(medium + 1.0);
        Self { small, medium, large }
    }

    pub fn category(self, width: f32) -> usize {
        let b = self.normalized();
        if width < b.small { 0 } else if width < b.medium { 1 } else if width < b.large { 2 } else { 3 }
    }

    pub fn range(self, category: usize) -> String {
        let b = self.normalized();
        match category {
            0 => format!("< {} px", b.small),
            1 => format!("{}–<{} px", b.small, b.medium),
            2 => format!("{}–<{} px", b.medium, b.large),
            _ => format!("≥ {} px", b.large),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Visibility {
    pub mobile: bool,
    pub tablet: bool,
    pub tablet_landscape: bool,
    pub desktop: bool,
}

impl Default for Visibility {
    fn default() -> Self { Self { mobile: true, tablet: true, tablet_landscape: true, desktop: true } }
}

impl Visibility {
    pub fn values(self) -> [bool; 4] { [self.mobile, self.tablet, self.tablet_landscape, self.desktop] }
    pub fn allows(self, breakpoints: Breakpoints, width: f32) -> bool { self.values()[breakpoints.category(width)] }
    pub fn all(self) -> bool { self.values().into_iter().all(|v| v) }

    pub fn dart(self) -> String {
        if self.all() { return "true".into(); }
        format!("responsiveVisibility(context: context, phone: {}, tablet: {}, tabletLandscape: {}, desktop: {})",
            self.mobile, self.tablet, self.tablet_landscape, self.desktop)
    }
}

/// A device button's tooltip, as the original words it (03-column/52…55-hover-responsive-*).
pub fn tip(i: usize, b: Breakpoints) -> String {
    match i {
        0 => format!("Visibility on phone\n\n[screen width smaller than {:.1}px]", b.small),
        1 => format!("Visibility on tablet\n\n[screen width between {:.1} and {:.1}px]", b.small, b.medium),
        2 => format!("Visible on tablet (landscape)\n\n[screen width between {:.1} and {:.1}px]", b.medium, b.large),
        _ => format!("Visible on large screens (desktop/laptop)\n\n[screen width greater than {:.1}px]", b.large),
    }
}

pub fn visibility_ui(ui: &mut Ui, visibility: &mut Visibility, breakpoints: Breakpoints, width: f32) -> Vec<egui::Rect> {
    let active = breakpoints.category(width);
    let mut rects = vec![];
    // "Responsive" on the left, four 32×32 device buttons 8 apart ending 5 before the content's edge; on: #23282E edged
    // #2A2E35, off: the bare grey glyph (03-column/01-panneau-haut, 70-responsive-1-off).
    let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());
    let label = ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, "Responsive", egui::FontId::proportional(crate::right::ROW_LABEL), crate::app::MUTED);
    crate::right::panel_tip_wrapped(ui, ui.id().with("responsive-label"), label, ui.rect_contains_pointer(label), "Control whether this node is visible on different screen sizes.", 270.0, true);
    for (i, value) in [&mut visibility.mobile, &mut visibility.tablet, &mut visibility.tablet_landscape, &mut visibility.desktop].into_iter().enumerate() {
        let rect = egui::Rect::from_min_size(egui::pos2(row.right() - 5.0 - 32.0 * (4 - i) as f32 - 8.0 * (3 - i) as f32, row.top()), egui::vec2(32.0, 32.0));
        let response = ui.interact(rect, ui.id().with(("responsive", i)), egui::Sense::click());
        rects.push(response.rect);
        if response.clicked() { *value = !*value; }
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, LABELS[i]));
        let color = if *value { crate::app::TEXT } else { crate::app::MUTED };
        if *value { ui.painter().rect(rect, 6, egui::Color32::from_rgb(0x23, 0x28, 0x2E), egui::Stroke::new(1.0, egui::Color32::from_rgb(0x2A, 0x2E, 0x35)), egui::StrokeKind::Inside); }
        let glyph = ['\u{e163}', '\u{e17e}', '\u{e50a}', '\u{e11d}'][i];
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph.to_string(), egui::FontId::new(16.0, egui::FontFamily::Name("lucide-light".into())), color);
        crate::right::panel_tip_wrapped(ui, response.id, rect, response.hovered(), &tip(i, breakpoints), 230.0, false);
    }
    let _ = active;
    if !visibility.values().into_iter().any(|v| v) {
        ui.label(RichText::new("Hidden at every screen size. Select it in the Widget Tree to edit.").color(crate::app::MUTED).size(11.0));
    }
    rects
}

pub fn breakpoints_ui(ui: &mut Ui, b: &mut Breakpoints) {
    *b = b.normalized();
    ui.label(RichText::new("Screen width in logical pixels").color(crate::app::MUTED).size(11.0));
    let mut limits = [b.small - 1.0, b.medium - 1.0, b.large - 1.0];
    for i in 0..3 {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} up to", LABELS[i])).size(12.0));
            let min = if i == 0 { 0.0 } else { limits[i - 1] + 1.0 };
            let max = if i == 2 { 99999.0 } else { limits[i + 1] - 1.0 };
            ui.add(egui::DragValue::new(&mut limits[i]).range(min..=max).suffix(" px"));
        });
    }
    *b = Breakpoints { small: limits[0] + 1.0, medium: limits[1] + 1.0, large: limits[2] + 1.0 }.normalized();
    ui.label(RichText::new(format!("Desktop: {}", b.range(3))).color(crate::app::MUTED).size(11.0));
    if ui.small_button("Reset breakpoints").clicked() { *b = Breakpoints::default(); }
}

/// Exported through the same runtime as the editor, for responsive regression review.
pub fn sample_project() -> Project {
    let mut p = Project::blank("Responsive Visibility");
    p.theme.heading_font = "Roboto".into();
    p.theme.body_font = "Roboto".into();
    p.pages[0].app_bar = None;
    p.pages[0].root.props.padding = [24.0; 4];
    *p.pages[0].root.props.cross_axis_mut() = CrossAxis::Start;
    *p.pages[0].root.props.spacing_mut() = 16.0;
    let text = |label: &str| Node::new(Kind::Text).with(|v| { *v.text_mut() = label.into(); *v.font_size_mut() = 22.0; });
    p.pages[0].root.children.push(text("Responsive visibility"));
    for (i, label) in LABELS.iter().enumerate() {
        let mut node = text(&format!("{label} content"));
        node.props.responsive_visibility = Visibility { mobile: i == 0, tablet: i == 1, tablet_landscape: i == 2, desktop: i == 3 };
        p.pages[0].root.children.push(node);
    }
    p.pages[0].root.children.push(text("Always visible"));
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoints_include_every_boundary_and_use_custom_thresholds() {
        let b = Breakpoints::default();
        for (width, category) in [(0.0, 0), (478.9, 0), (479.0, 1), (766.9, 1), (767.0, 2), (990.9, 2), (991.0, 3), (2000.0, 3)] {
            assert_eq!(b.category(width), category, "{width}");
        }
        let custom = Breakpoints { small: 480.0, medium: 768.0, large: 1024.0 };
        assert_eq!(custom.category(500.0), 1);
        assert_eq!(custom.category(1024.0), 3);
        let bad = Breakpoints { small: f32::NAN, medium: 100.0, large: -10.0 }.normalized();
        assert!(bad.small < bad.medium && bad.medium < bad.large);
    }

    #[test]
    fn older_projects_default_to_all_sizes_and_keep_builder_visibility() {
        let mut json = serde_json::to_value(Project::blank("Old")).unwrap();
        json["theme"].as_object_mut().unwrap().remove("breakpoints");
        let props = json["pages"][0]["root"]["props"].as_object_mut().unwrap();
        props.remove("responsive_visibility"); props.remove("show_in_builder");
        let project: Project = serde_json::from_value(json).unwrap();
        assert!(project.pages[0].root.props.responsive_visibility.all());
        assert!(project.pages[0].root.props.show_in_builder);
        assert_eq!(project.theme.breakpoints, Breakpoints::default());
    }

    #[test]
    fn inspector_checkbox_click_changes_saved_visibility() {
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let mut v = Visibility::default();
        let mut point = egui::Pos2::ZERO;
        for frame in 0..3 {
            let events = if frame == 0 { vec![] } else { vec![egui::Event::PointerMoved(point), egui::Event::PointerButton { pos: point, button: egui::PointerButton::Primary, pressed: frame == 1, modifiers: Default::default() }] };
            let _ = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 400.0))), events, ..Default::default() }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| { point = visibility_ui(ui, &mut v, Breakpoints::default(), 402.0)[0].center(); });
            });
        }
        assert!(!v.mobile); assert!(v.tablet && v.tablet_landscape && v.desktop);
        assert_eq!(serde_json::from_str::<Visibility>(&serde_json::to_string(&v).unwrap()).unwrap(), v);
    }

    #[test]
    fn real_layout_filters_children_at_viewport_width_independent_of_zoom_and_parent_width() {
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let mut project = sample_project();
        // This width is deliberately narrower than every viewport.
        project.pages[0].root.props.width_mode = SizeMode::Fixed;
        project.pages[0].root.props.width = 280.0;
        let rt = crate::render::Runtime::from_project(&project);
        for (width, category) in [(402.0, 0), (600.0, 1), (850.0, 2), (1280.0, 3)] {
            for scale in [0.25, 1.0, 2.0] {
                let mut placed = vec![];
                let _ = ctx.run(Default::default(), |ctx| {
                    let painter = ctx.layer_painter(egui::LayerId::background());
                    let device = crate::screen::Device { name: "Review", w: width, h: 800.0, kind: crate::screen::DeviceKind::Desktop, island: false };
                    placed = crate::screen::draw_screen(&painter, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 800.0) * scale), &crate::screen::ScreenArgs {
                        chrome: None,
                        project: &project, root: &project.pages[0].root, page: None, rt: &rt,
                        dark: false, preview: true, time: 0.0, anim_t0: 0.0,
                        viewport: egui::vec2(width, 800.0),
                        s: scale, scroll: 0.0, can_go_back: false, device: &device,
                    }).placed;
                });
                let children = &project.pages[0].root.children;
                for i in 0..4 {
                    assert_eq!(placed.iter().any(|v| v.id == children[i + 1].id), i == category, "width {width}, zoom {scale}, child {i}");
                }
                let first = placed.iter().find(|v| v.id == children[category + 1].id).unwrap();
                let last = placed.iter().find(|v| v.id == children[5].id).unwrap();
                assert!(((last.rect.top() - first.rect.bottom()) / scale - 16.0).abs() < 0.1);
            }
        }
    }

    #[test]
    fn builder_only_visibility_does_not_change_runtime_and_constants_resolve() {
        let ctx = egui::Context::default();
        let mut project = sample_project();
        project.constants.push(Variable::new("showDetails", VarType::Boolean, "true"));
        let mut node = Node::new(Kind::Text);
        node.props.visible_if = "showDetails".into();
        node.props.show_in_builder = false;
        let mut rt = crate::render::Runtime::from_project(&project);
        // The canvas's rule (`layout::wrap::shown`): the editor (Builder) hides it, the preview (Exact) reads the constant.
        use crate::layout::{wrap::{shown, Shown}, BuildCx, Edges, Media, Mode, Platform, Size};
        let engine = crate::layout::text::fixed::FixedTextEngine;
        let media = Media { size: Size::new(402.0, 874.0), padding: Edges::ZERO, text_scale: 1.0 };
        let shown_in = |rt: &crate::render::Runtime, mode: Mode| shown(&BuildCx::new(&project, rt, media, Platform::Android, mode, false, &engine, ctx.clone()), &node);
        assert_eq!(shown_in(&rt, Mode::Builder), Shown::No);
        assert_eq!(shown_in(&rt, Mode::Exact), Shown::Yes);
        rt.constants.insert("showDetails".into(), "false".into());
        assert_eq!(shown_in(&rt, Mode::Exact), Shown::No);
    }

    #[test]
    fn export_keeps_conditions_and_filters_before_spacing_for_pages_and_components() {
        let mut p = sample_project();
        p.theme.breakpoints = Breakpoints { small: 480.0, medium: 768.0, large: 1024.0 };
        p.pages[0].state.push(Variable::new("showDetails", VarType::Boolean, "true"));
        p.pages[0].root.children[1].props.visible_if = "showDetails".into();
        p.pages[0].root.children[1].props.show_in_builder = false;
        let text = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(text.contains("if (showDetails && responsiveVisibility(context: context"));
        assert!(!text.contains("AppState().showDetails"));
        let util = crate::codegen::util_file(&p).text;
        assert!(util.contains("const kBreakpointSmall = 480.0;"));
        assert!(util.contains("const kBreakpointMedium = 768.0;"));
        assert!(util.contains("const kBreakpointLarge = 1024.0;"));
        assert!(util.contains("bool isMobileWidth(BuildContext context)"));
        assert!(util.contains("bool phone = true"));
        assert!(util.contains("bool tablet = true"));
        assert!(util.contains("bool tabletLandscape = true"));
        assert!(util.contains("bool desktop = true"));
        assert!(text.contains("].divide(SizedBox(height: 16.0))"));
        assert!(!text.contains("Visibility(visible:"));
        let component = Component { id: new_id(), name: "ResponsiveHeader".into(), root: p.pages[0].root.clone() };
        // Components use the same responsive generator (without a page state reference).
        p.pages[0].root.children[1].props.visible_if.clear();
        let mut component = component;
        component.root.children[1].props.visible_if.clear();
        assert!(crate::codegen::component_file(&p, &component).text.contains("if (responsiveVisibility(context: context"));

        let fixture = sample_project();
        let dir = std::path::Path::new("target/responsive-check");
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("project.json"), serde_json::to_vec_pretty(&fixture).unwrap()).unwrap();
    }

    #[test]
    fn imported_original_api_exports_with_project_breakpoints() {
        let mut fixture = sample_project();
        let source = crate::sources::SourceFile {
            name: "OriginalResponsiveCard".into(),
            category: "Widgets".into(),
            source: r#"import 'package:flutter/material.dart';
import '/core/util.dart';

class OriginalResponsiveCard extends StatelessWidget {
  const OriginalResponsiveCard({super.key, this.width, this.height});
  final double? width;
  final double? height;

  @override
  Widget build(BuildContext context) {
    final defaults = responsiveVisibility(context: context);
    final partial = responsiveVisibility(context: context, phone: false);
    final mobile = isMobileWidth(context);
    final width = MediaQuery.sizeOf(context).width;
    final category = width < kBreakpointSmall ? 'Mobile'
        : width < kBreakpointMedium ? 'Tablet'
        : width < kBreakpointLarge ? 'Tablet (landscape)' : 'Desktop';
    return SizedBox(width: this.width, height: height,
      child: Text('Original API: $category\nDefaults: $defaults\nPhone disabled: $partial\nisMobileWidth: $mobile'));
  }
}
"#.into(),
            ..Default::default()
        };
        assert!(crate::sources::source_error(&source, std::slice::from_ref(&source)).is_none());
        fixture.custom_code.push(source);
        fixture.pages[0].root.children.push(Node::new(Kind::CustomWidget).with(|props| {
            *props.custom_name_mut() = "OriginalResponsiveCard".into();
            props.width_mode = SizeMode::Fixed;
            props.width = 320.0;
            props.height_mode = SizeMode::Fixed;
            props.height = 140.0;
        }));
        let dir = std::path::Path::new("target/responsive-original-api");
        crate::codegen::export(&fixture, dir).unwrap();
        std::fs::write(dir.join("project.json"), serde_json::to_vec_pretty(&fixture).unwrap()).unwrap();
    }
}

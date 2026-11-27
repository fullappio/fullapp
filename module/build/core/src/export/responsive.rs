//! Responsive export helper recovered from the original App's template at
//! 0x3d498c0; the generator function itself is unresolved (see MECHANICS.md).
//! Default thresholds 600/900/1200 still come from official documentation.
use crate::core::model::*;

pub use crate::core::model::responsive::*;

pub const LABELS: [&str; 4] = ["Mobile", "Tablet", "Tablet (landscape)", "Desktop"];

// Keep the recovered helper intact so imported FlutterFlow custom code can
// use its named context, optional flags, isMobileWidth and breakpoint constants.
pub const DART_HELPER: &str = include_str!("../../../../../evidence/responsive-original-helper.dart");

pub fn dart_helpers(breakpoints: Breakpoints) -> String {
    let b = breakpoints.normalized();
    format!("\nconst kBreakpointSmall = {:?};\nconst kBreakpointMedium = {:?};\nconst kBreakpointLarge = {:?};\n{}", b.small, b.medium, b.large, DART_HELPER)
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

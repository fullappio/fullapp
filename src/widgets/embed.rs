//! MuxBroadcast and AdBanner in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): widgets of online services
//! that the export can't reproduce offline (RESTE_A_FAIRE.md, « Impossible hors ligne »), written as the stand-in
//! FFEmbed of flutter_flow_widgets.dart (a dark box naming what it is). ChatPage and GenUIChat use it too
//! (crate::widgets::chat). FFEmbed is always in flutter_flow_widgets.dart (codegen::WIDGETS_BODY); none of these adds
//! a package.
//!
//! A MuxBroadcast's stand-in has its height (fixed, a share of the screen, its variable, filling; 16:9 of the width
//! while unset, as the canvas); an AdBanner's its width and height. The Mux tokens and the AdMob keys of the settings
//! (`mux.*`, `admob.*`, crate::settings) aren't read by the export (online services).

use super::panel::{Editor, PanelCtx, Row};
use super::WidgetSpec;
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use egui::{RichText, Ui};

pub static MUX: WidgetSpec = WidgetSpec {
    kind: Kind::MuxBroadcast,
    description: "A Mux live stream (MuxBroadcast). Offline, the export writes a stand-in box \"Live broadcast\" (FFEmbed) of the widget's height (16:9 of its width while unset); the Mux access tokens are in Settings › Mux Livestream. No props of its own: its size is the widget's width / height.",
    props: &[],
    rules: super::no_rules,
    panel: &MUX_PANEL,
    sections: &[],
    build: Some(build_mux),
};

pub static AD_BANNER: WidgetSpec = WidgetSpec {
    kind: Kind::AdBanner,
    description: "An AdMob banner ad (AdBanner). Offline, the export writes a stand-in box \"Ad banner\" (FFEmbed) of the widget's width and height; the AdMob app keys are in Settings › AdMob. No props of its own: its size is the widget's width / height (50 high when new).",
    props: &[],
    rules: super::no_rules,
    panel: &AD_PANEL,
    sections: &[],
    build: Some(build_ad),
};

/// The MuxBroadcast Properties section: a note.
static MUX_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(mux_panel))];

/// The AdBanner Properties section: a note.
static AD_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(ad_panel))];

fn mux_panel(ui: &mut Ui, _: &mut PanelCtx) {
    ui.label(RichText::new("Live streaming needs an online video account; Preview shows a stand-in.").color(MUTED).size(12.0));
}

fn ad_panel(ui: &mut Ui, _: &mut PanelCtx) {
    ui.label(RichText::new("Ads need an ad account; the canvas and the export show a stand-in of the banner's size.").color(MUTED).size(12.0));
}

/// `FFEmbed(kind: '…', url: '', height: …)` on one line: the stand-in of a widget of an online service.
pub fn stand_in(g: &Gen, kind: &str, height: f32) -> Call {
    stand_in_box(g, kind).arg("height", format!("{height:.1}"))
}

/// `FFEmbed(kind: '…', url: ''` without its size.
fn stand_in_box(g: &Gen, kind: &str) -> Call {
    Call::new("FFEmbed").one_line().arg("kind", format!("'{kind}'")).arg("url", g.text(""))
}

/// A MuxBroadcast's stand-in: "Live broadcast", its height (a fixed one, a share of the screen, its variable, or the
/// space it fills); an unset height is the canvas' 16:9 of the width (an AspectRatio around it).
pub fn mux_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    match g.dimension(p, "height", p.height_mode, p.height) {
        Some(height) => stand_in_box(g, "Live broadcast").arg("height", height),
        None => Call::new("AspectRatio").one_line().arg("aspectRatio", "16 / 9").arg_call("child", stand_in_box(g, "Live broadcast").arg("height", "null")),
    }
}

/// An AdBanner's stand-in: "Ad banner" of the banner's width and height (across the page, 50 high when new).
pub fn ad_code(g: &Gen, n: &Node) -> Call {
    let p = &n.props;
    let size = |key: &str, mode, value| g.dimension(p, key, mode, value).unwrap_or_else(|| "null".into());
    stand_in_box(g, "Ad banner").arg("width", size("width", p.width_mode, p.width)).arg("height", size("height", p.height_mode, p.height))
}

/// `FFEmbed(kind:, url: '', width:, height:)` (codegen.rs `FFEmbed`): `Container(width:, height:, decoration:
/// BoxDecoration(color: Colors.black87, borderRadius: BorderRadius.circular(8)), child: Center(child: Column(mainAxisSize:
/// min, children: [Text(kind, style: TextStyle(color: Colors.white, fontSize: 16))])))`, the text in the Material's
/// `bodyMedium`; the url is always empty (no « Open » button).
pub fn stand_in_layout(cx: &mut crate::layout::BuildCx, n: &Node, width: Option<f64>, height: Option<f64>) -> crate::layout::BoxId {
    use crate::layout::geom::Axis;
    use crate::layout::prim::{FlexSpec, MainAxisSize};
    use crate::layout::text::TextAlign;
    use crate::layout::tree::Decoration;
    use crate::layout::{compose, reserved, style};
    let kind = match n.kind {
        Kind::MuxBroadcast => "Live broadcast",
        Kind::AdBanner => "Ad banner",
        Kind::ChatPage => "Chat",
        _ => "AI chat",
    };
    let span = style::material_span(kind.into(), style::BODY_MEDIUM, Some(16.0), 400, Some(0xFFFF_FFFF));
    let label = reserved::span_text(cx, span, TextAlign::Start, None);
    let column = compose::flex(&mut cx.tree, FlexSpec { direction: Axis::Vertical, main_axis_size: MainAxisSize::Min, ..FlexSpec::default() }, &[label]);
    let center = compose::center(&mut cx.tree, Some(column));
    let decoration = Decoration { color: Some(0xDD00_0000), border_radius: Some([8.0; 4]), ..Decoration::default() };
    compose::container(&mut cx.tree, compose::ContainerSpec { width, height, decoration: Some(decoration), child: Some(center), ..Default::default() })
}

pub fn build_mux(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let p = &n.props;
    match cx.dimension(p, "height", p.height_mode, p.height) {
        Some(h) => stand_in_layout(cx, n, None, Some(h)),
        None => {
            let b = stand_in_layout(cx, n, None, None);
            crate::layout::compose::aspect_ratio(&mut cx.tree, 16.0 / 9.0, Some(b))
        }
    }
}

/// `code()` lowered (docs/phase5/conception_mise_en_page.md § 3.5, step 7): an AdBanner's stand-in of its width and
/// height.
pub fn build_ad(cx: &mut crate::layout::BuildCx, n: &Node) -> crate::layout::BoxId {
    let (w, h) = crate::layout::reserved::dims(cx, &n.props);
    stand_in_layout(cx, n, w, h)
}

#[cfg(test)]
mod tests {
    use crate::model::{Kind, Node, Project};
    use serde_json::json;

    #[test]
    fn the_schema_tells_there_is_no_prop() {
        for kind in [Kind::MuxBroadcast, Kind::AdBanner] {
            let schema = crate::widgets::schema(kind).unwrap();
            assert_eq!(schema["props"].as_object().unwrap().len(), 0, "{schema}");
            assert!(schema["description"].as_str().unwrap().contains("FFEmbed"), "{schema}");
        }
    }

    /// Neither takes a prop of its own: the agent's height reaches both stand-ins (the banner's width too); an unknown
    /// name is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Embeds");
        let (mux, ad) = (Node::new(Kind::MuxBroadcast), Node::new(Kind::AdBanner));
        let (mux_id, ad_id) = (mux.id, ad.id);
        p.pages[0].root.children.extend([mux, ad]);
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, mux_id, json!({ "height": 300.0 })).unwrap();
        set(&mut p, ad_id, json!({ "height": 90.0, "width": 320.0, "width_mode": "Fixed" })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFEmbed(kind: 'Live broadcast', url: '', height: 300.0),") && code.contains("FFEmbed(kind: 'Ad banner', url: '', width: 320.0, height: 90.0),"), "{code}");
        assert!(set(&mut p, ad_id, json!({ "adUnitId": "x" })).is_err());
    }

    /// A broadcast whose height fills is double.infinity, one unset 16:9 of its width (as the canvas); a new banner
    /// spans the page, 50 high.
    #[test]
    fn stand_ins_take_their_size_modes() {
        use crate::model::SizeMode;
        let mut p = Project::blank("Embeds");
        let (mut fill, mut unset) = (Node::new(Kind::MuxBroadcast), Node::new(Kind::MuxBroadcast));
        fill.props.height_mode = SizeMode::Fill;
        unset.props.height_mode = SizeMode::Auto;
        p.pages[0].root.children.extend([fill, unset, Node::new(Kind::AdBanner)]);
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFEmbed(kind: 'Live broadcast', url: '', height: double.infinity),"), "{code}");
        assert!(code.contains("AspectRatio(aspectRatio: 16 / 9, child: FFEmbed(kind: 'Live broadcast', url: '', height: null)),"), "{code}");
        assert!(code.contains("FFEmbed(kind: 'Ad banner', url: '', width: double.infinity, height: 50.0),"), "{code}");
    }
}

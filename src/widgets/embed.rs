//! MuxBroadcast and AdBanner in the widget registry (PLAN_MIGRATION.md, phase 4, family 6): widgets of online services
//! that the export can't reproduce offline (RESTE_A_FAIRE.md, « Impossible hors ligne »), written as the stand-in
//! FFEmbed of flutter_flow_widgets.dart (a dark box naming what it is). ChatPage and GenUIChat use it too
//! (crate::widgets::chat). FFEmbed is always in flutter_flow_widgets.dart (codegen::WIDGETS_BODY); none of these adds
//! a package.
//!
//! Kept as they were (PLAN_MIGRATION.md, bugs): the stand-in's height is the stored height whatever its mode (a
//! MuxBroadcast whose height fills or is unset still writes it), an AdBanner's is always 50; the Mux tokens and the
//! AdMob keys of the settings (`mux.*`, `admob.*`, crate::settings) aren't read by the export.

use super::panel::{Editor, PanelCtx, Row};
use super::WidgetSpec;
use crate::app::MUTED;
use crate::codegen::Gen;
use crate::dart::Call;
use crate::model::{Kind, Node};
use egui::{RichText, Ui};

pub static MUX: WidgetSpec = WidgetSpec {
    kind: Kind::MuxBroadcast,
    description: "A Mux live stream (MuxBroadcast). Offline, the export writes a stand-in box \"Live broadcast\" (FFEmbed) of the widget's stored height; the Mux access tokens are in Settings › Mux Livestream. No props of its own: its size is the widget's width / height.",
    props: &[],
    rules: super::no_rules,
    panel: &MUX_PANEL,
    sections: &[],
};

pub static AD_BANNER: WidgetSpec = WidgetSpec {
    kind: Kind::AdBanner,
    description: "An AdMob banner ad (AdBanner). Offline, the export writes a stand-in box \"Ad banner\" (FFEmbed) 50 high; the AdMob app keys are in Settings › AdMob. No props of its own: its size is the widget's width / height (50 high when new).",
    props: &[],
    rules: super::no_rules,
    panel: &AD_PANEL,
    sections: &[],
};

/// The MuxBroadcast Properties section: a note.
static MUX_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(mux_panel))];

/// The AdBanner Properties section: a note.
static AD_PANEL: [Row; 1] = [Row::Editor(Editor::Custom(ad_panel))];

fn mux_panel(ui: &mut Ui, _: &mut PanelCtx) {
    ui.label(RichText::new("Live streaming needs an online video account; Preview shows a stand-in.").color(MUTED).size(12.0));
}

fn ad_panel(ui: &mut Ui, _: &mut PanelCtx) {
    ui.label(RichText::new("Ads need an ad account; the canvas shows a 320×50 stand-in.").color(MUTED).size(12.0));
}

/// `FFEmbed(kind: '…', url: '', height: …)` on one line: the stand-in of a widget of an online service.
pub fn stand_in(g: &Gen, kind: &str, height: f32) -> Call {
    Call::new("FFEmbed").one_line().arg("kind", format!("'{kind}'")).arg("url", g.text("")).arg("height", format!("{height:.1}"))
}

/// A MuxBroadcast's stand-in: "Live broadcast", its stored height.
pub fn mux_code(g: &Gen, n: &Node) -> Call {
    stand_in(g, "Live broadcast", n.props.height)
}

/// An AdBanner's stand-in: "Ad banner", 50 high.
pub fn ad_code(g: &Gen, _: &Node) -> Call {
    stand_in(g, "Ad banner", 50.0)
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

    /// Neither takes a prop of its own: the agent's height reaches the broadcast's stand-in, not the banner's; an
    /// unknown name is refused.
    #[test]
    fn set_props_takes_flutter_names() {
        let mut p = Project::blank("Embeds");
        let (mux, ad) = (Node::new(Kind::MuxBroadcast), Node::new(Kind::AdBanner));
        let (mux_id, ad_id) = (mux.id, ad.id);
        p.pages[0].root.children.extend([mux, ad]);
        let set = |p: &mut Project, id: u64, props: serde_json::Value| crate::commands::apply(p, crate::commands::Command::SetProps { page: "HomePage".into(), widget_id: id, props });
        set(&mut p, mux_id, json!({ "height": 300.0 })).unwrap();
        set(&mut p, ad_id, json!({ "height": 90.0 })).unwrap();
        let code = crate::codegen::page_file(&p, &p.pages[0]).text;
        assert!(code.contains("FFEmbed(kind: 'Live broadcast', url: '', height: 300.0),") && code.contains("FFEmbed(kind: 'Ad banner', url: '', height: 50.0),"), "{code}");
        assert!(set(&mut p, ad_id, json!({ "adUnitId": "x" })).is_err());
    }
}

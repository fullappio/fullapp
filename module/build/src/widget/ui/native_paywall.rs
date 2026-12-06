use crate::core::model::{Kind, Node};
use super::panel::{Editor, PanelCtx, Row};

pub(crate) static SPEC: crate::widget::ui::WidgetUi = crate::widget::ui::WidgetUi {
    kind: Kind::NativePaywall,
    panel: &PANEL,
    sections: &[],
    build: Some(build),
};

fn paywall_panel(ui: &mut egui::Ui, ctx: &mut PanelCtx) {
    super::ff_rows::draw(ui, ctx);
    ui.add_space(2.0);
}

static PANEL: [Row; 1] = [Row::Editor(Editor::Custom(paywall_panel))];

pub fn build(cx: &mut crate::render::layout::BuildCx, n: &Node) -> crate::render::layout::BoxId {
    use crate::editor::property::widget_specs as ws;
    use crate::render::layout::geom::{Axis, Edges};
    use crate::render::layout::prim::{CrossAxisAlignment, FlexSpec, MainAxisAlignment, MainAxisSize};
    use crate::render::layout::text::TextAlign;
    use crate::render::layout::tree::Decoration;
    use crate::render::layout::{compose, reserved, style};

    let p = &n.props;
    let k = Kind::NativePaywall;
    let offering = ws::text(p, k, "offering");
    let show_close = ws::on(p, k, "display_close_button");
    let (w, h) = reserved::dims(cx, p);

    let span = |text: String, size: f64, weight: u16, color: u32| {
        style::material_span(text, style::BODY_MEDIUM, Some(size), weight, Some(color))
    };

    // Header row: badge + optional close icon
    let badge_text = reserved::span_text(cx, span("FULLREVENUE PAYWALL".into(), 10.5, 700, 0xFF4B_39EF), TextAlign::Start, Some(1));
    let badge = compose::container(
        &mut cx.tree,
        compose::ContainerSpec {
            padding: Some(Edges::symmetric(10.0, 4.0)),
            decoration: Some(Decoration {
                color: Some(0x1F4B_39EF),
                border_radius: Some([99.0; 4]),
                ..Decoration::default()
            }),
            child: Some(badge_text),
            ..Default::default()
        },
    );
    let mut top_items = vec![badge];
    if show_close {
        let close_icon = super::icon::icon_box(cx, "close", 18.0, 0xFF64_748B);
        top_items.push(close_icon);
    }
    let header = compose::flex(
        &mut cx.tree,
        FlexSpec {
            direction: Axis::Horizontal,
            main_axis_size: MainAxisSize::Max,
            main_axis_alignment: MainAxisAlignment::SpaceBetween,
            cross_axis_alignment: CrossAxisAlignment::Center,
            ..FlexSpec::default()
        },
        &top_items,
    );

    let title = reserved::span_text(cx, span("Unlock Pro Access".into(), 20.0, 700, 0xFF0F_172A), TextAlign::Center, Some(2));
    let subtitle_str = if offering.trim().is_empty() {
        "Native PaywallView · Current Offering".to_string()
    } else {
        format!("Native PaywallView · {}", offering.trim())
    };
    let subtitle = reserved::span_text(cx, span(subtitle_str, 12.5, 400, 0xFF64_748B), TextAlign::Center, Some(2));

    let plan_row = |cx: &mut crate::render::layout::BuildCx, name: &str, price: &str, selected: bool| {
        let left = reserved::span_text(cx, span(name.into(), 13.5, 600, 0xFF0F_172A), TextAlign::Start, Some(1));
        let right = reserved::span_text(cx, span(price.into(), 13.5, 700, if selected { 0xFF4B_39EF } else { 0xFF33_4155 }), TextAlign::End, Some(1));
        let row = compose::flex(
            &mut cx.tree,
            FlexSpec {
                direction: Axis::Horizontal,
                main_axis_size: MainAxisSize::Max,
                main_axis_alignment: MainAxisAlignment::SpaceBetween,
                cross_axis_alignment: CrossAxisAlignment::Center,
                ..FlexSpec::default()
            },
            &[left, right],
        );
        compose::container(
            &mut cx.tree,
            compose::ContainerSpec {
                padding: Some(Edges::symmetric(14.0, 12.0)),
                decoration: Some(Decoration {
                    color: Some(if selected { 0x124B_39EF } else { 0xFFF8_FAFC }),
                    border_radius: Some([10.0; 4]),
                    ..Decoration::default()
                }),
                child: Some(row),
                ..Default::default()
            },
        )
    };

    let annual = plan_row(cx, "Annual Plan", "$49.99 / yr", true);
    let monthly = plan_row(cx, "Monthly Plan", "$6.99 / mo", false);

    let cta_label = reserved::span_text(cx, span("Continue".into(), 14.5, 600, 0xFFFF_FFFF), TextAlign::Center, Some(1));
    let cta_center = compose::center(&mut cx.tree, Some(cta_label));
    let cta = compose::container(
        &mut cx.tree,
        compose::ContainerSpec {
            height: Some(44.0),
            decoration: Some(Decoration {
                color: Some(0xFF4B_39EF),
                border_radius: Some([10.0; 4]),
                ..Decoration::default()
            }),
            child: Some(cta_center),
            ..Default::default()
        },
    );

    let restore = reserved::span_text(cx, span("Restore Purchases".into(), 12.0, 500, 0xFF64_748B), TextAlign::Center, Some(1));

    let g8 = compose::sized_box(&mut cx.tree, None, Some(8.0), None);
    let g8b = compose::sized_box(&mut cx.tree, None, Some(8.0), None);
    let g12a = compose::sized_box(&mut cx.tree, None, Some(12.0), None);
    let g12b = compose::sized_box(&mut cx.tree, None, Some(12.0), None);
    let g14 = compose::sized_box(&mut cx.tree, None, Some(14.0), None);
    let g10 = compose::sized_box(&mut cx.tree, None, Some(10.0), None);

    let col = compose::flex(
        &mut cx.tree,
        FlexSpec {
            direction: Axis::Vertical,
            main_axis_size: MainAxisSize::Min,
            cross_axis_alignment: CrossAxisAlignment::Stretch,
            ..FlexSpec::default()
        },
        &[header, g12a, title, g8, subtitle, g14, annual, g10, monthly, g12b, cta, g8b, restore],
    );

    compose::container(
        &mut cx.tree,
        compose::ContainerSpec {
            width: w,
            height: Some(h.unwrap_or(340.0)),
            padding: Some(Edges::all(18.0)),
            decoration: Some(Decoration {
                color: Some(0xFFFF_FFFF),
                border_radius: Some([16.0; 4]),
                ..Decoration::default()
            }),
            child: Some(col),
            ..Default::default()
        },
    )
}

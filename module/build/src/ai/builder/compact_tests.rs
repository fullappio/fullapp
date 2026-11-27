use super::*;

/// A stored photo with the seed a new widget would get, and a StaggeredView with no children left, read back as
/// they were (the seed was left out and came back as another photo; the children came back as the 6 defaults).
#[test]
fn seeded_photos_and_emptied_children_read_back_the_same() {
    use crate::core::model::{Kind, Node};
    let read_back = |n: &Node| {
        let mut v = compact_node(n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        serde_json::from_value::<Node>(v).unwrap()
    };
    let mut image = Node::new(Kind::Image);
    // The seed a new photo gets comes from the next ids (model::default_photo), and compact_node / fix_node make
    // new widgets to compare with: a photo with one of the next few seeds used to come back as another one.
    for offset in 1..=8 {
        for _ in 0..10 {
            *image.props.image_path_mut() = format!("https://picsum.photos/seed/{}/600", (crate::core::model::new_id() + offset) % 1000);
            assert!(read_back(&image) == image, "the photo changed (seed offset {offset})");
        }
    }
    let mut empty = Node::new(Kind::StaggeredView);
    empty.children.clear();
    assert!(read_back(&empty) == empty, "the emptied StaggeredView got children back");
}

/// A page's root as the agent's views show it, against a new page's root, reads back the same (fix_page_root) for
/// every page of every test project; a new page's root shows nothing but its id and kind.
#[test]
fn page_roots_read_back_the_same_against_a_new_pages_root() {
    let mut projects = vec![crate::export::codegen::kitchen_sink()];
    for f in std::fs::read_dir(crate::repo::root().join("golden/projects")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
        projects.push(crate::core::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap());
    }
    let (mut pages, mut quieter) = (0, 0);
    for p in &projects {
        for pg in &p.pages {
            let mut v = compact_page_root(&pg.root);
            if compact_node(&pg.root).pointer("/props/width_mode").is_some() && v.pointer("/props/width_mode").is_none() {
                quieter += 1;
            }
            fix_page_root(&mut v, &mut Default::default()).unwrap();
            let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == pg.root, "{} › {}: the root changed:\n{}", p.name, pg.name, crate::widget::node_diff(&back, &pg.root));
            pages += 1;
        }
    }
    assert!(pages >= 47 && quieter >= 40, "{pages} pages, {quieter} without Fill / Fill");
    let fresh = crate::core::model::Page::new("New");
    let v = compact_page_root(&fresh.root);
    assert_eq!(v.as_object().unwrap().keys().collect::<Vec<_>>(), ["id", "kind"], "{v}");
}

/// A new page the agent writes in project.json has a root of its own kind, completed as a new page's root of that
/// kind (as the Dart reader and add_page do), never from a new page's Column; a page without a root gets the new
/// page's.
#[test]
fn a_new_page_root_is_completed_from_its_own_kind() {
    let base = crate::export::codegen::kitchen_sink();
    let mut v = serde_json::to_value(&base).unwrap();
    v["pages"].as_array_mut().unwrap().push(serde_json::json!({ "name": "Stacked", "root": { "kind": "Stack", "children": [{ "kind": "Text" }] } }));
    v["pages"].as_array_mut().unwrap().push(serde_json::json!({ "name": "Rootless" }));
    let p = load_agent_project(&v.to_string(), &base).unwrap();
    let stacked = p.pages.iter().find(|pg| pg.name == "Stacked").unwrap();
    let expected: crate::core::model::Node = serde_json::from_value(crate::core::storage::page_root_template(crate::core::model::Kind::Stack)).unwrap();
    assert!(stacked.root.props == expected.props, "{}", compact_node(&stacked.root));
    assert!(stacked.root.children[0].props == crate::widget::template(crate::core::model::Kind::Text).props);
    let rootless = p.pages.iter().find(|pg| pg.name == "Rootless").unwrap();
    assert!(rootless.root.kind == crate::core::model::Kind::Column && rootless.root.props == crate::core::model::Page::new("Rootless").root.props);
}

/// Every widget of every test project comes back the same after compact_node → fix_node.
#[test]
fn compact_widgets_read_back_the_same() {
    let mut projects = vec![crate::export::codegen::kitchen_sink()];
    for f in std::fs::read_dir(crate::repo::root().join("golden/projects")).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
        projects.push(crate::core::model::project_from_json(&std::fs::read_to_string(f.path()).unwrap()).unwrap());
    }
    let (mut full, mut short) = (0, 0);
    for p in &projects {
        for root in p.roots().into_iter() {
            let mut v = compact_node(root);
            short += v.to_string().len();
            full += serde_json::to_string(root).unwrap().len();
            fix_node(&mut v, &mut Default::default()).unwrap();
            let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
            assert!(back == *root, "{}: {:?} #{} changed:\n{}", p.name, root.kind, root.id, crate::widget::node_diff(&back, root));
        }
    }
    // The point of it: far less to read.
    assert!(short * 10 < full, "{short} vs {full}");
}

/// Icon, IconButton, ToggleIcon and Badge with their registry props changed (a % size, an off icon left empty,
/// a hidden badge at the start…) come back the same.
#[test]
fn icon_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node};
    let mut icon = Node::new(Kind::Icon);
    *icon.props.icon_mut() = "fa:house".into();
    *icon.props.color_mut() = ColorRef::None;
    let mut button = Node::new(Kind::IconButton);
    button.props.width = 20.0;
    button.props.spec.insert("width_unit".into(), "%".into());
    button.props.spec.insert("other".into(), "kept".into());
    button.props.button_mut().hover_style = true;
    button.props.button_mut().hover_text_color = ColorRef::Custom([1, 2, 3, 4]);
    button.props.button_mut().font_weight = 700;
    let mut toggle = Node::new(Kind::ToggleIcon);
    toggle.props.form_mut().off_icon = String::new();
    toggle.props.form_mut().off_icon_size = Some(18.5);
    *toggle.props.checked_mut() = true;
    let mut badge = Node::new(Kind::Badge);
    badge.props.form_mut().show_badge = false;
    badge.props.form_mut().badge_start = true;
    badge.props.form_mut().badge_padding = [4.0, 2.0, 4.0, 2.0];
    *badge.props.text_overflow_mut() = Some(crate::core::model::TextOverflowMode::Fade);
    badge.children.push(Node::new(Kind::Text));
    for n in [icon, button, toggle, badge] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// Checkbox, CheckboxListTile, Switch and SwitchListTile with their registry props changed (a density, the
/// disabled colours, an unset inactive colour, each corner or all of them, no padding, the title and subtitle
/// looks, the platform) and other fields of the same stored structs come back the same.
#[test]
fn form_toggles_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, TextAlignment, TextOverflowMode};
    let bind = |n: &mut Node, key: &str, ty: &str| {
        n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
    };
    let mut check = Node::new(Kind::Checkbox);
    *check.props.checked_mut() = false;
    *check.props.color_mut() = ColorRef::Custom([1, 2, 3, 4]);
    check.props.form_mut().check_radius = 6.5;
    check.props.form_mut().circular_check = true;
    check.props.form_mut().density = "Standard".into();
    check.props.form_mut().disable_options = true;
    check.props.form_mut().disable_preview = true;
    check.props.form_mut().disabled_colors[0] = ColorRef::theme("Alternate");
    check.props.form_mut().step = Some(2.0);
    bind(&mut check, "disabled", "Boolean");
    bind(&mut check, "radius", "Double");
    let mut tile = Node::new(Kind::CheckboxListTile);
    tile.props.label_mut().clear();
    *tile.props.fill_mut() = ColorRef::None;
    tile.props.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
    tile.props.list_tile_mut().content_padding = None;
    tile.props.list_tile_mut().leading = true;
    tile.props.list_tile_mut().dense = true;
    tile.props.list_tile_mut().title.align = TextAlignment::Justify;
    tile.props.list_tile_mut().title.overflow = Some(TextOverflowMode::Visible);
    tile.props.list_tile_mut().title.shadows = vec![[1.0, 2.0, 3.5]];
    tile.props.list_tile_mut().subtitle.color = ColorRef::None;
    tile.props.list_tile_mut().subtitle.weight = 300;
    tile.props.form_mut().check_border_color = ColorRef::None;
    bind(&mut tile, "title_text_color", "Color");
    let mut switch = Node::new(Kind::Switch);
    switch.props.form_mut().platform_android = true;
    switch.props.form_mut().inactive_thumb_color = ColorRef::None;
    switch.props.form_mut().disable_options = true;
    switch.props.form_mut().disabled_colors = [ColorRef::theme("Alternate"), ColorRef::None, ColorRef::Custom([4, 5, 6, 255]), ColorRef::theme("Primary")];
    let mut switch_tile = Node::new(Kind::SwitchListTile);
    *switch_tile.props.checked_mut() = false;
    switch_tile.props.list_tile_mut().radius = Some([12.0; 4]);
    switch_tile.props.list_tile_mut().content_padding = Some([16.0, 0.0, 16.0, 0.0]);
    switch_tile.props.list_tile_mut().subtitle.italic = true;
    switch_tile.props.list_tile_mut().subtitle.style = "Body Small".into();
    switch_tile.props.form_mut().inactive_track_color = ColorRef::theme("Alternate");
    switch_tile.props.form_mut().disabled_colors[3] = ColorRef::theme("Secondary Text");
    let mut zero = Node::new(Kind::SwitchListTile);
    zero.props.list_tile_mut().radius = Some([0.0; 4]);
    for n in [check, tile, switch, switch_tile, zero] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// ListTile, SlidableListTile and SlidableActionWidget with their registry props changed (Border Radius apart from
/// the corners, corners never set or all the same, no padding, an empty leading icon, no trailing icon or colour,
/// a ListTile made slidable keeping its own props, an action without icon or colour) come back the same.
#[test]
fn list_tiles_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, TextAlignment};
    let bind = |n: &mut Node, key: &str, ty: &str| {
        n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
    };
    let mut tile = Node::new(Kind::ListTile);
    *tile.props.radius_mut() = 5.0;
    tile.props.list_tile_mut().radius = Some([4.0, 8.0, 12.0, 16.0]);
    tile.props.list_tile_mut().content_padding = Some([16.0, 4.0, 8.0, 2.0]);
    tile.props.list_tile_mut().dense = true;
    tile.props.list_tile_mut().leading = true;
    tile.props.list_tile_mut().title.align = TextAlignment::End;
    tile.props.spec.insert("leading_icon".into(), "home".into());
    *tile.props.icon_size_mut() = 0.0;
    *tile.props.color_mut() = ColorRef::None;
    *tile.props.fill_mut() = ColorRef::Custom([1, 2, 3, 4]);
    bind(&mut tile, "leading_icon", "String");
    bind(&mut tile, "radius_tl", "Double");
    let mut same = Node::new(Kind::ListTile);
    same.props.list_tile_mut().radius = Some([8.0; 4]);
    same.props.icon_mut().clear();
    same.props.label_mut().clear();
    same.props.spec.insert("leading_icon".into(), String::new());
    let mut slidable = Node::new(Kind::SlidableListTile);
    slidable.props.list_tile_mut().title.style = "Headline Small".into();
    slidable.props.list_tile_mut().subtitle.style = "Body Small".into();
    slidable.props.list_tile_mut().dense = true;
    *slidable.props.icon_mut() = "arrow_forward_ios".into();
    *slidable.props.fill_mut() = ColorRef::None;
    *slidable.props.radius_mut() = 12.0;
    slidable.children[0].props.icon_mut().clear();
    *slidable.children[0].props.color_mut() = ColorRef::None;
    *slidable.children[0].props.text_mut() = "Archive".into();
    let mut made = Node::new(Kind::ListTile);
    made.kind = Kind::SlidableListTile;
    made.children = vec![Node::new(Kind::SlidableActionWidget)];
    made.props.list_tile_mut().content_padding = Some([1.0; 4]);
    for n in [tile, same, slidable, made] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// ListViews with their registry props changed (a component separator with one size, no spacing, Start / End
/// Spacing, a custom drag handle, Start at End, the Empty List Widget unset, a component or an image, sizes and
/// centre), their Additional Properties fields and a variable on the spacing, come back the same.
#[test]
fn list_views_with_their_props_read_back_the_same() {
    use crate::core::model::{DragHandle, Kind, Node, SeparatorType, VarType};
    let mut separated = Node::new(Kind::ListView);
    separated.props.list_view_mut().separator = SeparatorType::Component;
    separated.props.list_view_mut().separator_component = 77;
    separated.props.list_view_mut().separator_height = Some(12.0);
    separated.props.list_view_mut().apply_to_start_end = true;
    *separated.props.spacing_mut() = 0.0;
    separated.children.push(Node::new(Kind::Text));
    let mut reorderable = Node::new(Kind::ListView);
    reorderable.props.list_view_mut().reorderable = true;
    reorderable.props.list_view_mut().drag_handle = DragHandle::Custom;
    reorderable.props.list_view_mut().drag_component = 78;
    reorderable.props.list_view_mut().start_at_end = true;
    reorderable.props.list_view_mut().start_spacing = Some(4.5);
    reorderable.props.list_view_mut().end_spacing = Some(0.0);
    crate::widget::field::write(&mut reorderable.props, "scrollDirection", crate::core::bindings::Input::literal(VarType::String, "horizontal"));
    crate::widget::field::write(&mut reorderable.props, "shrinkWrap", crate::core::bindings::Input::literal(VarType::Boolean, "false"));
    reorderable.props.bindings.insert("spacing".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": "Double" })).unwrap());
    let mut component = Node::new(Kind::ListView);
    component.props.list_view_mut().show_empty = true;
    component.props.list_view_mut().empty_kind = "Component".into();
    component.props.list_view_mut().empty_component = 79;
    component.props.list_view_mut().empty_width = Some(200.0);
    component.props.list_view_mut().empty_center = true;
    let mut image = Node::new(Kind::ListView);
    image.props.list_view_mut().show_empty = true;
    image.props.list_view_mut().empty_kind = "Image".into();
    image.props.list_view_mut().empty_image = "assets/images/empty.png".into();
    image.props.list_view_mut().empty_view_in_builder = true;
    image.props.list_view_mut().empty_height = Some(80.0);
    let mut unset = Node::new(Kind::ListView);
    unset.props.list_view_mut().show_empty = true;
    unset.props.list_view_mut().separator = SeparatorType::Component;
    for n in [separated, reorderable, component, image, unset] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// GridViews and StaggeredViews with their registry props changed (columns, spacings, aspect ratio, Start / End
/// Spacing, a column count of 0 as an agent may write it), a GridView's Additional Properties fields and variables
/// on its numbers, a StaggeredView's spec entries in every form the panel writes (on, off, back to the default)
/// next to another spec entry, come back the same.
#[test]
fn grids_with_their_props_read_back_the_same() {
    use crate::core::model::{Kind, Node, VarType};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut grid = Node::new(Kind::GridView);
    *grid.props.columns_mut() = 3;
    *grid.props.spacing_mut() = 4.5;
    grid.props.form_mut().main_spacing = Some(6.0);
    *grid.props.aspect_mut() = 1.25;
    grid.props.list_view_mut().start_spacing = Some(16.0);
    grid.props.list_view_mut().end_spacing = Some(0.0);
    crate::widget::field::write(&mut grid.props, "scrollDirection", crate::core::bindings::Input::literal(VarType::String, "horizontal"));
    crate::widget::field::write(&mut grid.props, "shrinkWrap", crate::core::bindings::Input::literal(VarType::Boolean, "false"));
    crate::widget::field::write(&mut grid.props, "physics", crate::core::bindings::Input::literal(VarType::String, "BouncingScrollPhysics"));
    grid.children.push(Node::new(Kind::Text));
    let mut bound = Node::new(Kind::GridView);
    bind(&mut bound, "columns", "Integer");
    bind(&mut bound, "aspect", "Double");
    bind(&mut bound, "scroll_horizontal", "Boolean");
    *bound.props.columns_mut() = 0;
    bound.props.form_mut().main_spacing = Some(0.0);
    let mut staggered = Node::new(Kind::StaggeredView);
    (crate::widget::spec(Kind::StaggeredView).unwrap().new)(&mut staggered.props);
    *staggered.props.columns_mut() = 4;
    *staggered.props.spacing_mut() = 0.0;
    staggered.props.list_view_mut().end_spacing = Some(12.5);
    staggered.props.spec.insert("shrink_wrap".into(), "true".into());
    staggered.props.spec.insert("scrollable".into(), "false".into());
    staggered.props.spec.insert("active_page".into(), "1".into());
    let mut written_back = Node::new(Kind::StaggeredView);
    written_back.props.spec.insert("shrink_wrap".into(), "false".into());
    written_back.props.spec.insert("scrollable".into(), "true".into());
    bind(&mut written_back, "cross_axis_spacing", "Double");
    bind(&mut written_back, "main_axis_spacing", "Double");
    let mut unset = Node::new(Kind::StaggeredView);
    unset.props.form_mut().main_spacing = None;
    unset.props.list_view_mut().start_spacing = Some(3.0);
    for n in [grid, bound, staggered, written_back, unset] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// PaginatedDataTable, DataTableHeader and DataTable with their registry props changed (every setting of the
/// table, each size form with its unit: px, %, ∞, ∞ in %, the PX | % switch on an unset size; a header with a
/// width kept while auto, fixed, fill; labels and a row count), their children and another spec entry, come back
/// the same.
#[test]
fn data_tables_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, SizeMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut table = Node::new(Kind::PaginatedDataTable);
    {
        let t = table.props.data_table_mut();
        t.num_rows = Some(30);
        t.builder_rows = 7;
        t.builder_columns = Some(2);
        t.paginated = false;
        t.selectable = true;
        t.rebuild_on_select = true;
        t.hide_paginator = true;
        t.show_first_last = true;
        t.table_width = Some(640.5);
        t.table_height = Some(40.0);
        t.min_width = Some(f32::INFINITY);
        t.heading_row_height = 0.1;
        t.data_row_height = 52.0;
        t.column_spacing = 0.0;
        t.heading_row_color = ColorRef::None;
        t.row_color = ColorRef::Custom([1, 2, 3, 4]);
        t.alternate_row_color = ColorRef::Custom([10, 20, 30, 255]);
        t.sort_icon_color = ColorRef::theme("Error");
        t.border_radius = 3.5;
        t.add_horizontal_dividers = false;
        t.horizontal_divider_color = ColorRef::None;
        t.horizontal_divider_thickness = 0.25;
        t.add_bottom_divider = true;
        t.hide_default_dividers = false;
        t.add_vertical_dividers = true;
        t.vertical_divider_color = ColorRef::theme("Alternate");
        t.vertical_divider_thickness = 3.0;
        t.checkbox_selected_fill = ColorRef::theme("Primary");
        t.checkbox_unselected_fill = ColorRef::None;
        t.checkbox_unselected_border = ColorRef::Custom([0, 0, 0, 0]);
        t.checkbox_selected_border = ColorRef::Custom([255, 255, 255, 255]);
        t.checkbox_check = ColorRef::theme("Info");
    }
    table.props.spec.insert("table_height_unit".into(), "%".into());
    table.props.spec.insert("other".into(), "kept".into());
    bind(&mut table, "num_columns", "Integer");
    *table.children[0].props.sortable_mut() = true;
    table.children[1].props.width_mode = SizeMode::Fixed;
    table.children[1].props.width = 88.5;
    table.children[2].props.width = 140.0;
    let mut odd_sizes = Node::new(Kind::PaginatedDataTable);
    odd_sizes.props.data_table_mut().table_width = Some(f32::INFINITY);
    odd_sizes.props.spec.insert("table_width_unit".into(), "%".into());
    odd_sizes.props.spec.insert("min_width_unit".into(), "%".into());
    odd_sizes.props.data_table_mut().table_height = Some(f32::INFINITY);
    let mut fill_header = Node::new(Kind::DataTableHeader);
    fill_header.props.width_mode = SizeMode::Fill;
    let mut data_table = Node::new(Kind::DataTable);
    *data_table.props.options_mut() = vec!["A".into(), String::new()];
    *data_table.props.columns_mut() = 0;
    bind(&mut data_table, "columns", "Integer");
    let mut bare = Node::new(Kind::DataTable);
    bare.props.options_mut().clear();
    for n in [table, odd_sizes, fill_header, data_table, bare] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// TabBar and Tab with their registry props changed (every bar setting, both label styles with what the panel
/// doesn't show, the button styles, variables on the ⚙ rows, the editor's active tab left out; a tab's icon,
/// colour, Align Horizontally and margin), and a bar of other button settings and a tab without an icon, come back
/// the same.
#[test]
fn tab_bars_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, TabBarStyle, TextAlignment, TextOverflowMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut bar = Node::new(Kind::TabBar);
    {
        let p = &mut bar.props;
        *p.color_mut() = ColorRef::Custom([1, 2, 3, 4]);
        *p.style_mut() = "Body Large".into();
        p.button_mut().font_family = "Inter".into();
        p.button_mut().font_weight = 0;
        *p.bold_mut() = true;
        *p.font_size_mut() = 17.5;
        p.button_mut().line_height = 1.25;
        p.button_mut().letter_spacing = -0.5;
        *p.text_align_mut() = TextAlignment::Justify;
        p.button_mut().text_shadows = vec![[1.0, -2.0, 0.5]];
        *p.text_overflow_mut() = Some(TextOverflowMode::Visible);
        *p.italic_mut() = true;
        *p.underline_mut() = true;
        p.button_mut().strikethrough = true;
        p.button_mut().hover_style = true;
        let t = p.tab_bar_mut();
        t.style = TabBarStyle::ToggleButton;
        t.unselected_label_color = ColorRef::None;
        t.custom_unselected_style = false;
        t.unselected_style = String::new();
        t.unselected_family = "Roboto".into();
        t.unselected_weight = 900;
        t.unselected_size = 0.5;
        t.unselected_line_height = 2.0;
        t.unselected_letter_spacing = 0.125;
        t.unselected_align = TextAlignment::Center;
        t.unselected_shadows = vec![[0.0, 0.0, 0.0], [3.0, 3.0, 9.0]];
        t.unselected_overflow = Some(TextOverflowMode::Clip);
        t.label_padding = Some([0.0, 1.5, 0.0, 1.5]);
        t.indicator_color = ColorRef::theme("Error");
        t.indicator_weight = 0.75;
        t.fill_color = ColorRef::None;
        t.idle_fill_color = ColorRef::Custom([0, 0, 0, 0]);
        t.border_color = ColorRef::theme("Info");
        t.idle_border_color = ColorRef::Custom([255, 255, 255, 255]);
        t.border_width = 0.0;
        t.border_radius = 99.5;
        t.elevation = 4.0;
        t.button_margin = [0.0; 4];
        t.padding = [1.0, 2.0, 3.0, 4.0];
        t.initial_index = 5;
        t.at_bottom = true;
        t.scrollable = true;
        t.alignment = -1.0;
        t.prevent_swipe = true;
        t.keep_alive = true;
    }
    bar.props.spec.insert("other".into(), "kept".into());
    for (key, ty) in [("color", "Color"), ("unselected_size", "Double"), ("initial_tab_index", "Integer"), ("prevent_swipe", "Boolean")] {
        bind(&mut bar, key, ty);
    }
    *bar.children[0].props.icon_mut() = "home".into();
    *bar.children[0].props.icon_size_mut() = 30.5;
    *bar.children[0].props.color_mut() = ColorRef::theme("Primary");
    *bar.children[0].props.icon_inline_mut() = true;
    bar.children[0].props.padding = [0.0, 0.0, 8.0, 0.0];
    bind(&mut bar.children[0], "text", "String");
    bar.children[2].props.text_mut().clear();
    let mut button = Node::new(Kind::TabBar);
    button.props.tab_bar_mut().style = TabBarStyle::Button;
    button.props.tab_bar_mut().alignment = 0.5;
    button.props.tab_bar_mut().label_padding = Some([0.0; 4]);
    let mut tab = Node::new(Kind::Tab);
    *tab.props.icon_size_mut() = 0.0;
    *tab.props.color_mut() = ColorRef::Custom([9, 8, 7, 6]);
    for n in [bar, button, tab] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
    // The editor's active tab isn't saved, and isn't the agent's either.
    let mut active = Node::new(Kind::TabBar);
    active.props.tab_bar_mut().active = 2;
    assert!(!compact_node(&active)["props"].as_object().is_some_and(|o| o.contains_key("tab_bar")));
}

/// PageView, Carousel, Expandable and StickyHeader with their registry props changed (an indicator off the grid,
/// an active page, the negated switches), their spec entries in every form the panel writes (switched off, emptied,
/// "Unset" colours, typed "20.0") with another spec entry and their variables, come back the same.
#[test]
fn navigation_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, SizeMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut view = Node::new(Kind::PageView);
    {
        let v = view.props.page_view_mut();
        v.vertical = true;
        v.allow_swipe = false;
        v.keep_alive = true;
        v.update_on_swipe = true;
        v.margin = [0.0; 4];
        v.initial_index = 4;
        v.show_indicator = false;
        v.indicator_x = 0.5;
        v.indicator_y = -0.25;
        v.indicator_padding = [1.5, 0.0, 0.0, 2.0];
        v.active_color = ColorRef::None;
        v.inactive_color = ColorRef::Custom([1, 2, 3, 4]);
        v.dot_width = 0.1;
        v.dot_height = 16.0;
        v.expansion_factor = 2.5;
        v.spacing = 0.0;
        v.radius = 99.0;
        v.outline = true;
    }
    view.props.width_mode = SizeMode::Fixed;
    view.props.spec.insert("width_unit".into(), "%".into());
    view.props.spec.insert("active_page".into(), "2".into());
    view.props.spec.insert("other".into(), "kept".into());
    for (key, ty) in [("initial_page_index", "Integer"), ("indicator_active", "Color"), ("dot_radius", "Double"), ("width", "Double")] {
        bind(&mut view, key, ty);
    }
    let mut grid_view = Node::new(Kind::PageView);
    grid_view.props.page_view_mut().indicator_x = 1.0;
    grid_view.props.page_view_mut().indicator_y = 0.0;
    grid_view.props.spec.insert("active_page".into(), "".into());
    let mut carousel = Node::new(Kind::Carousel);
    {
        let c = carousel.props.carousel_mut();
        c.vertical = true;
        c.initial_index = 0;
        c.loop_items = false;
        c.center_items = true;
        c.viewport_fraction = 1.0;
        c.shrink_factor = 0.0;
        c.auto_play = true;
        c.auto_play_duration_ms = 0;
        c.auto_play_delay_ms = 12345;
        c.replay = true;
    }
    carousel.props.spec.insert("active_page".into(), "1".into());
    for (key, ty) in [("center_items", "Boolean"), ("auto_play_delay", "Integer")] {
        bind(&mut carousel, key, ty);
    }
    let mut expandable = Node::new(Kind::Expandable);
    *expandable.props.text_mut() = String::new();
    for (key, value) in [("view", "Expanded"), ("initial", "true"), ("tap_header", "false"), ("tap_expand", "true"), ("tap_collapse", "false"), ("background", ""),
        ("header_align", "End"), ("has_icon", "false"), ("collapsed_icon", "add"), ("expanded_icon", ""), ("icon_size", "20.0"), ("icon_color", "Primary"), ("other", "kept")] {
        expandable.props.spec.insert(key.into(), value.into());
    }
    for (key, ty) in [("text", "String"), ("initial", "Boolean"), ("icon_color", "Color")] {
        bind(&mut expandable, key, ty);
    }
    let mut odd = Node::new(Kind::Expandable);
    odd.props.spec.insert("header_align".into(), "Center".into());
    odd.props.spec.insert("icon_color".into(), "#e53935ff".into());
    let mut sticky = Node::new(Kind::StickyHeader);
    sticky.props.spec.insert("overlap".into(), "true".into());
    bind(&mut sticky, "overlap", "Boolean");
    let mut off = Node::new(Kind::StickyHeader);
    off.props.spec.insert("overlap".into(), "false".into());
    for n in [view, grid_view, carousel, expandable, odd, sticky, off] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// ProgressBar, Timer, Tooltip, AspectRatio, Blur and Transform with their registry props changed (a diameter in %,
/// odd times in seconds, spec entries in every form the panel writes, an old Scale value) and
/// another spec entry, come back the same.
#[test]
fn specialised_a_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, SizeMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut nodes = vec![];
    let mut bar = Node::new(Kind::ProgressBar);
    *bar.props.value_mut() = 0.123;
    *bar.props.circular_mut() = false;
    bar.props.form_mut().diameter = 33.3;
    bar.props.spec.insert("diameter_unit".into(), "%".into());
    bar.props.spec.insert("other".into(), "kept".into());
    bar.props.height = 0.0;
    bar.props.form_mut().start_angle = Some(-45.5);
    bar.props.form_mut().animate = false;
    *bar.props.color_mut() = ColorRef::None;
    *bar.props.fill_mut() = ColorRef::Custom([1, 2, 3, 4]);
    bar.props.text_mut().clear();
    bar.props.style_mut().clear();
    bar.props.button_mut().font_weight = 900;
    *bar.props.italic_mut() = true;
    bar.props.width_mode = SizeMode::Fixed;
    bar.props.width = 180.0;
    for (key, ty) in [("value", "Double"), ("diameter", "Double"), ("color", "Color"), ("animate", "Boolean")] {
        bind(&mut bar, key, ty);
    }
    nodes.push(bar);
    let mut circular = Node::new(Kind::ProgressBar);
    circular.props.form_mut().diameter = 0.0;
    circular.props.form_mut().start_angle = Some(0.0);
    nodes.push(circular);
    for seconds in [0.1f32, 1.2345, 90.5, 0.0, 33.333] {
        let mut timer = Node::new(Kind::Timer);
        *timer.props.value_mut() = seconds;
        timer.props.form_mut().count_up = true;
        timer.props.form_mut().timer_format = "hh:mm".into();
        timer.props.form_mut().update_interval_ms = 12.5;
        *timer.props.font_size_mut() = 21.0;
        timer.props.button_mut().text_shadows = vec![[1.0, 2.0, 3.0]];
        nodes.push(timer);
    }
    let mut tooltip = Node::new(Kind::Tooltip);
    *tooltip.props.text_mut() = String::new();
    tooltip.props.form_mut().tooltip_trigger = "Manual".into();
    tooltip.props.form_mut().prefer_above = true;
    for (key, value) in [("focus", "false"), ("tail_w", "30.0"), ("tail_l", ""), ("background", ""), ("offset", "6"), ("radius", "4.5"), ("elevation", "2"), ("wait", ""),
        ("show", "3000"), ("other", "kept")] {
        tooltip.props.spec.insert(key.into(), value.into());
    }
    for (key, ty) in [("text", "String"), ("background", "Color"), ("wait", "Double")] {
        bind(&mut tooltip, key, ty);
    }
    nodes.push(tooltip);
    let mut long_press = Node::new(Kind::Tooltip);
    long_press.props.form_mut().tooltip_trigger = "Long Press".into();
    long_press.props.spec.insert("background".into(), "#e53935ff".into());
    nodes.push(long_press);
    let mut ratio = Node::new(Kind::AspectRatio);
    *ratio.props.aspect_mut() = 16.0 / 9.0;
    ratio.props.spec.insert("ratio".into(), "16:9".into());
    bind(&mut ratio, "aspect", "Double");
    nodes.push(ratio);
    let mut blur = Node::new(Kind::Blur);
    *blur.props.value_mut() = 0.0;
    blur.props.form_mut().sigma_y = Some(7.5);
    blur.props.form_mut().apply_blur = false;
    blur.props.form_mut().backdrop = true;
    *blur.props.radius_mut() = 0.0;
    *blur.props.fill_mut() = ColorRef::None;
    nodes.push(blur);
    let mut transform = Node::new(Kind::Transform);
    *transform.props.value_mut() = 2.0;
    for (key, value) in [("type", "Translate"), ("rotate", "45"), ("scale", ""), ("dx", "12.0"), ("dy", "-4"), ("origin", "Top Left"), ("animate", "true"), ("other", "kept")] {
        transform.props.spec.insert(key.into(), value.into());
    }
    bind(&mut transform, "dx", "Double");
    nodes.push(transform);
    let mut odd = Node::new(Kind::Transform);
    *odd.props.value_mut() = 0.0;
    odd.props.spec.insert("type".into(), "Scale".into());
    odd.props.spec.insert("origin".into(), "Center".into());
    odd.props.spec.insert("animate".into(), "false".into());
    nodes.push(odd);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// Charts with their registry props changed (spec entries in every form the panel writes: switched off, emptied, typed
/// "40.0", "Unset" colours, sizes in % and ∞, series 2 and 3 with some entries, a gap and stale entries, numbered keys
/// that aren't series), an old chart's hint and options, the stored fields no row shows,
/// bindings (a Data Source list, a series' colour) and another spec entry, come back the same.
#[test]
fn charts_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let with = |entries: &[(&str, &str)]| {
        let mut n = Node::new(Kind::Chart);
        for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
        n
    };
    let mut nodes = vec![];
    nodes.push(with(&[("type", "Bar"), ("values", "3, 7, 4"), ("legend", "It's"), ("color", "#123456ff"), ("thickness", "3.0"), ("curved", "false"),
        ("overshoot", "true"), ("dashed", "true"), ("dots", "true"), ("fill_below", "false"), ("fill", "Tertiary"), ("series", "3"), ("values@1", "1, 2"),
        ("legend@1", "B"), ("color@1", "Secondary"), ("thickness@1", "4"), ("curved@1", "false"), ("overshoot@1", "true"), ("dashed@1", "true"), ("dots@1", "true"),
        ("fill_below@1", "false"), ("fill@1", ""), ("color@2", "#00ff00ff"), ("w", "80"), ("w_unit", "%"), ("h", "inf"), ("legend_on", "true"),
        ("background", ""), ("grid", "true"), ("border", "true"), ("tooltip", "true"), ("min_x", "0"), ("min_y", ""), ("max_x", "10.0"), ("max_y", "-1.5"),
        ("other", "kept")]));
    let axes: Vec<(String, String)> = ["x", "y"].iter().flat_map(|a| [("title", "Month"), ("title_style", "Title Small"), ("title_family", "Primary Family"),
        ("title_weight", "700 - Bold"), ("title_size", "16.0"), ("title_color", "Primary"), ("title_align", "Right"), ("title_shadows", "2,2,4;1,1,0"),
        ("title_overflow", "Ellipsis"), ("labels", "true"), ("interval", ""), ("reserved", "40"), ("label_style", "Label Small"), ("label_family", "Secondary Family"),
        ("label_weight", "300 - Light"), ("label_size", "10"), ("label_color", ""), ("label_align", "Justify"), ("label_shadows", "1,1,2"), ("label_overflow", "Clip")]
        .map(|(k, v)| (format!("{a}_{k}"), v.to_string()))).collect();
    let mut chart = with(&[("type", "Pie"), ("series", "1"), ("values@3", "9"), ("values@01", "kept"), ("values@0", "kept"), ("color@x", "kept"), ("h", "50"), ("h_unit", "%")]);
    for (k, v) in &axes { chart.props.spec.insert(k.clone(), v.clone()); }
    nodes.push(chart);
    let mut old = with(&[]);
    *old.props.hint_mut() = "Bar".into();
    *old.props.options_mut() = vec!["1".into(), "x".into()];
    *old.props.color_mut() = ColorRef::theme("Secondary");
    *old.props.fill_mut() = ColorRef::None;
    *old.props.radius_mut() = 4.0;
    old.props.width = 200.0;
    bind(&mut old, "values", "Double");
    bind(&mut old, "color@1", "Color");
    bind(&mut old, "w", "Double");
    nodes.push(old);
    let mut old = with(&[("series", "2"), ("values@1", "")]);
    *old.props.hint_mut() = "Area".into();
    nodes.push(old);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// MuxBroadcast, AdBanner, ChatPage, GenUIChat and ChatPreview with their props changed (hints and colours emptied or
/// custom, a name with a quote, no tile colour), the stored size and fields no row shows (a broadcast's label), bindings
/// and a spec entry, come back the same.
#[test]
fn specialised_g_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, SizeMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut nodes = vec![];
    let mut mux = Node::new(Kind::MuxBroadcast);
    mux.props.height = 320.5;
    *mux.props.label_mut() = "https://stream.example.com/live".into();
    mux.props.spec.insert("other".into(), "kept".into());
    bind(&mut mux, "height", "Double");
    nodes.push(mux);
    let mut ad = Node::new(Kind::AdBanner);
    ad.props.width_mode = SizeMode::Fixed;
    ad.props.width = 320.0;
    ad.props.height = 90.0;
    nodes.push(ad);
    let mut chat = Node::new(Kind::ChatPage);
    *chat.props.hint_mut() = "Say \"hi\"".into();
    *chat.props.fill_mut() = ColorRef::Custom([0x12, 0x34, 0x56, 0xFF]);
    bind(&mut chat, "hint", "String");
    bind(&mut chat, "fill", "Color");
    nodes.push(chat);
    let mut chat = Node::new(Kind::ChatPage);
    chat.props.hint_mut().clear();
    *chat.props.fill_mut() = ColorRef::None;
    nodes.push(chat);
    let mut genui = Node::new(Kind::GenUIChat);
    *genui.props.hint_mut() = "Type message here".into();
    *genui.props.fill_mut() = ColorRef::theme("Tertiary");
    genui.props.height_mode = SizeMode::Fill;
    nodes.push(genui);
    let mut preview = Node::new(Kind::ChatPreview);
    *preview.props.text_mut() = "Élise O'Neil".into();
    preview.props.label_mut().clear();
    *preview.props.fill_mut() = ColorRef::None;
    bind(&mut preview, "text", "String");
    bind(&mut preview, "label", "String");
    bind(&mut preview, "fill", "Color");
    nodes.push(preview);
    let mut preview = Node::new(Kind::ChatPreview);
    preview.props.text_mut().clear();
    *preview.props.label_mut() = "Hi {{name}}".into();
    *preview.props.fill_mut() = ColorRef::Custom([0xAB, 0xCD, 0xEF, 0x80]);
    nodes.push(preview);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// Custom Widgets (a name, parameter values of every form the panel writes: emptied, a variable, a list, a callback's
/// trigger; Enforce Width and Height off, sizes), component instances (a component, values from an import and from
/// the panel's inputs, filled and empty slots), ChildSlots (a name, a preview size) and PlaceholderWidgets (a colour,
/// none, from a variable, a child), with bindings and a spec entry, come back the same.
#[test]
fn components_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, SizeMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut nodes = vec![];
    let mut w = Node::new(Kind::CustomWidget);
    *w.props.custom_name_mut() = "RatingCard".into();
    for (k, v) in [("caption", "Rate \"us\""), ("stars", "{{count}}"), ("note", ""), ("labels", "[\"a\",\"b\"]"), ("onRate", "On Tap")] {
        w.props.custom_args_mut().insert(k.into(), v.into());
    }
    w.props.width_mode = SizeMode::Fixed;
    w.props.width = 50.0;
    w.props.spec.insert("width_unit".into(), "%".into());
    bind(&mut w, "height", "Double");
    nodes.push(w);
    let mut w = Node::new(Kind::CustomWidget);
    *w.props.enforce_custom_widget_dimensions_mut() = false;
    w.props.spec.insert("other".into(), "kept".into());
    nodes.push(w);
    let mut i = Node::new(Kind::ComponentRef);
    *i.props.component_mut() = 9700;
    i.props.custom_args_mut().insert("featured".into(), "true".into());
    i.inspector.component_arguments.insert("title".into(), crate::core::bindings::Input::literal(crate::core::model::VarType::String, "Lamp"));
    let mut slot = Node::new(Kind::PlaceholderWidget);
    slot.name = "content".into();
    slot.children.push(Node::new(Kind::Text));
    i.children = vec![slot, Node::new(Kind::PlaceholderWidget)];
    nodes.push(i);
    let mut i = Node::new(Kind::ComponentRef);
    *i.props.component_mut() = 0;
    i.props.custom_args_mut().insert("".into(), "".into());
    nodes.push(i);
    let mut slot = Node::new(Kind::ChildSlot);
    *slot.props.label_mut() = "old footer".into();
    slot.props.width = 240.5;
    slot.props.height = 64.0;
    nodes.push(slot);
    let mut slot = Node::new(Kind::ChildSlot);
    slot.props.width_mode = SizeMode::Auto;
    bind(&mut slot, "width", "Double");
    nodes.push(slot);
    for color in [ColorRef::None, ColorRef::Custom([1, 2, 3, 4]), ColorRef::theme("Primary")] {
        let mut slot = Node::new(Kind::PlaceholderWidget);
        *slot.props.color_mut() = color;
        nodes.push(slot);
    }
    let mut slot = Node::new(Kind::PlaceholderWidget);
    slot.children.push(Node::new(Kind::Column));
    bind(&mut slot, "color", "Color");
    slot.props.width_mode = SizeMode::Fixed;
    nodes.push(slot);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// ShaderWrapper and ShaderFill with their settings changed (presets of each kind with their parameters, a preset set
/// without its parameters, parameters and colours changed, emptied or added, colours none and translucent, Implicit and
/// Explicit, every tap setting, Cache, custom shaders with uniforms, an unknown preset), the stored size, bindings and a
/// spec entry, come back the same.
#[test]
fn shaders_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, SizeMode};
    use crate::render::shaders::{set_preset, AnimationMode, TapAnimation};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let mut nodes = vec![];
    let mut w = Node::new(Kind::ShaderWrapper);
    set_preset(w.props.shader_mut(), "CLICKABLE_RIPPLE");
    w.props.shader_mut().values[0].1 = 0.125;
    w.props.shader_mut().colors[0].1 = ColorRef::theme("Primary");
    w.props.shader_mut().animation_mode = AnimationMode::Explicit;
    w.props.shader_mut().curve = Some("Bounce Out".into());
    w.props.shader_mut().duration_ms = Some(1500.0);
    w.props.shader_mut().delay_ms = Some(0.0);
    w.props.shader_mut().looping = true;
    w.props.shader_mut().invert = true;
    w.props.shader_mut().range_start = Some(0.1);
    w.props.shader_mut().range_end = Some(0.8);
    w.props.shader_mut().cache = Some(false);
    w.props.shader_mut().interactive = Some(false);
    w.props.shader_mut().persist_taps = Some(true);
    w.props.shader_mut().tap = TapAnimation { curve: Some("Ease In".into()), duration_ms: Some(800.0), delay_ms: Some(120.5), reverse: Some(false), invert: Some(true),
        range_start: Some(0.2), range_end: None };
    w.children.push(Node::new(Kind::Text));
    bind(&mut w, "width", "Double");
    w.props.spec.insert("other".into(), "kept".into());
    nodes.push(w);
    // A preset set without its parameters (the wrapper's Ripple ones kept), Implicit.
    let mut w = Node::new(Kind::ShaderWrapper);
    w.props.shader_mut().preset = "TAPPABLE_BURN".into();
    w.props.shader_mut().animation_mode = AnimationMode::Implicit;
    w.props.shader_mut().time = 0.3;
    nodes.push(w);
    // Parameters emptied, one added, a colour none and one translucent; an unknown preset; a fill's preset.
    let mut w = Node::new(Kind::ShaderWrapper);
    set_preset(w.props.shader_mut(), "BURN");
    w.props.shader_mut().values.clear();
    w.props.shader_mut().values.push(("extra".into(), 2.0));
    w.props.shader_mut().colors.push(("glow".into(), ColorRef::None));
    w.props.shader_mut().colors[0].1 = ColorRef::Custom([1, 2, 3, 4]);
    nodes.push(w);
    let mut w = Node::new(Kind::ShaderWrapper);
    set_preset(w.props.shader_mut(), "");
    nodes.push(w);
    let mut w = Node::new(Kind::ShaderWrapper);
    set_preset(w.props.shader_mut(), "GRITTY_GRADIENT");
    nodes.push(w);
    // Custom shaders.
    let mut w = Node::new(Kind::ShaderWrapper);
    w.props.shader_mut().custom = true;
    w.props.shader_mut().asset = "/tmp/glow.frag".into();
    w.props.shader_mut().uniforms = vec![0.5, 2.0];
    nodes.push(w);
    let mut f = Node::new(Kind::ShaderFill);
    f.props.shader_mut().custom = true;
    f.props.shader_mut().uniforms = vec![1.25];
    f.props.shader_mut().cache = None;
    f.props.width_mode = SizeMode::Fixed;
    f.props.width = 320.5;
    f.props.height_mode = SizeMode::Fill;
    nodes.push(f);
    // Fills: Fur with its tap settings; Metal Smoke with colours changed, Explicit unset; Ripple's preset.
    let mut f = Node::new(Kind::ShaderFill);
    set_preset(f.props.shader_mut(), "FUR_PLANAR");
    f.props.shader_mut().interactive = Some(true);
    f.props.shader_mut().tap.range_end = Some(0.5);
    f.props.shader_mut().cache = Some(false);
    bind(&mut f, "height", "Double");
    nodes.push(f);
    let mut f = Node::new(Kind::ShaderFill);
    set_preset(f.props.shader_mut(), "METAL_SMOKE");
    f.props.shader_mut().colors[0].1 = ColorRef::None;
    f.props.shader_mut().colors[1].1 = ColorRef::Custom([0x12, 0x34, 0x56, 0x80]);
    f.props.shader_mut().animation_mode = AnimationMode::Explicit;
    nodes.push(f);
    let mut f = Node::new(Kind::ShaderFill);
    set_preset(f.props.shader_mut(), "RIPPLE");
    f.props.shader_mut().preset = "PERLIN_GRADIENT".into();
    nodes.push(f);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// GoogleMap, StaticMap, PlacePicker, LanguageSelector and Calendar with their registry props changed (spec entries in
/// every form the panel writes: switched off, emptied, typed "40.0", coordinates with all their digits or a trailing
/// zero, "Unset" colours, sizes in % and ∞, a selection of another form), the text block, the stored size and the stored
/// fields no row shows (a selector's languages, a calendar's colour), bindings and another spec entry, come back the
/// same.
#[test]
fn specialised_e_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, SizeMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let with = |kind: Kind, entries: &[(&str, &str)]| {
        let mut n = Node::new(kind);
        for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
        n
    };
    let mut nodes = vec![];
    nodes.push(with(Kind::GoogleMap, &[("markers", "Multiple"), ("marker_type", "LatLng"), ("marker_latlngs", "13.1, -59.6\nbad"), ("marker_icon", "Image"),
        ("marker_color", "Azure"), ("map_type", "Hybrid"), ("map_style", "Night"), ("lat", "48.856613"), ("lng", "2.35220"), ("zoom", "11.0"), ("interact", "false"),
        ("zooming", "false"), ("zoom_buttons", "false"), ("gestures", "true"), ("user_location", "true"), ("compass", "true"), ("toolbar", "true"), ("traffic", "true"),
        ("center_tap", "false"), ("update_move", "true"), ("other", "kept")]));
    let mut map = with(Kind::GoogleMap, &[("markers", "Single"), ("marker_type", "Data Type"), ("marker_data", "place"), ("marker_document", "a"), ("lat", ""), ("lng", "-59.6131580"),
        ("zoom", "")]);
    map.props.width_mode = SizeMode::Fixed;
    map.props.width = 320.0;
    bind(&mut map, "compass", "Boolean");
    bind(&mut map, "marker_data", "String");
    nodes.push(map);
    let mut map = with(Kind::StaticMap, &[("key", " pk.test "), ("lat", "48.8566"), ("lng", "-0.12"), ("style", "Dark"), ("zoom", "14"), ("tilt", "30.0"), ("rotation", "45"),
        ("marker_color", "#ff0000ff"), ("marker_url", "https://example.com/pin.png"), ("radius", "12"), ("cached", "true"), ("fit", "Contain"), ("other", "kept")]);
    map.props.height_mode = SizeMode::Fill;
    map.props.spec.insert("width_unit".into(), "%".into());
    nodes.push(map);
    let mut map = with(Kind::StaticMap, &[("marker_color", ""), ("radius", ""), ("zoom", "")]);
    bind(&mut map, "zoom", "Integer");
    nodes.push(map);
    let mut picker = with(Kind::PlacePicker, &[("w", "50"), ("w_unit", "%"), ("h", "inf"), ("fill", "Secondary"), ("elevation", "2.0"), ("border", ""), ("border_w", "2"),
        ("radius", "12"), ("max_lines", "2"), ("icon", "map"), ("icon_size", "20"), ("icon_color", "#00ff0080"), ("btn_pad", "4,0,8,0"), ("other", "kept")]);
    *picker.props.text_mut() = "It's here".into();
    *picker.props.style_mut() = "Body Medium".into();
    *picker.props.italic_mut() = true;
    picker.props.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
    picker.props.width = 120.0;
    bind(&mut picker, "icon", "String");
    bind(&mut picker, "max_lines", "Integer");
    nodes.push(picker);
    let mut picker = with(Kind::PlacePicker, &[("w", ""), ("h", "30"), ("h_unit", "%"), ("icon", ""), ("max_lines", "")]);
    picker.props.style_mut().clear();
    nodes.push(picker);
    let mut selector = with(Kind::LanguageSelector, &[("background", "#123456ff"), ("radius", "12"), ("border", "Primary"), ("items", ""), ("icon", "Tertiary"), ("flag", "28"),
        ("gap", "6"), ("hide_flags", "false"), ("other", "kept")]);
    *selector.props.options_mut() = vec!["English".into(), "Kiswahili".into()];
    *selector.props.font_size_mut() = 13.0;
    selector.props.button_mut().font_weight = 700;
    selector.props.spec.insert("height_unit".into(), "%".into());
    bind(&mut selector, "gap", "Double");
    nodes.push(selector);
    let mut selector = with(Kind::LanguageSelector, &[("gap", ""), ("flag", ""), ("hide_flags", "true")]);
    selector.props.width_mode = SizeMode::Auto;
    *selector.props.fill_mut() = ColorRef::None;
    nodes.push(selector);
    nodes.push(with(Kind::Calendar, &[("style", "Material"), ("selection", "Date Range"), ("initial", "  2026-11-13  "), ("color", "#123456ff"), ("icon_color", "Tertiary"),
        ("week", "true"), ("monday", "true"), ("row_h", "48.0"), ("header", "Hidden"), ("months", "2"), ("cell_radius", "4.5"), ("outside", "false"), ("fixed", "true"),
        ("week_numbers", "true"), ("nav", "false"), ("booked", "2026-11-20, 2026-11-21"), ("title_style", "Headline Small"), ("dow_style", "Label Small"),
        ("date_style", "Body Large"), ("selected_style", "Title Large"), ("today_style", "Body Small"), ("booked_style", "Label Large"), ("inactive_style", "Body Small"),
        ("other", "kept")]));
    let mut calendar = with(Kind::Calendar, &[("selection", "Sometimes"), ("header", "Label"), ("color", ""), ("months", ""), ("initial", "")]);
    *calendar.props.color_mut() = ColorRef::theme("Secondary");
    *calendar.props.radius_mut() = 4.0;
    bind(&mut calendar, "booked", "String");
    bind(&mut calendar, "week", "Boolean");
    nodes.push(calendar);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// VideoPlayer, AudioPlayer, YoutubePlayer, MediaDisplay, WebView and PdfViewer with their registry props changed
/// (spec entries in every form the panel writes: switched off, emptied, typed "40.0", "Unset" colours, a source of
/// another form), their stored size (fixed, ∞, in %), the text block, the stored fields no row shows (an old
/// player's label, a photo seed) and another spec entry, come back the same.
#[test]
fn specialised_d_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{Kind, Node, SizeMode};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let with = |kind: Kind, entries: &[(&str, &str)]| {
        let mut n = Node::new(kind);
        for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
        n
    };
    let mut nodes = vec![];
    let mut video = with(Kind::VideoPlayer, &[("aspect", "1.78"), ("source", "Asset"), ("path", "assets/a.mp4"), ("autoplay", "true"), ("loop", "false"), ("controls", "false"),
        ("fullscreen", "false"), ("speed", "true"), ("preload", "false"), ("pause_nav", "false"), ("other", "kept")]);
    video.props.width_mode = SizeMode::Fixed;
    video.props.width = 80.0;
    video.props.height_mode = SizeMode::Fill;
    video.props.spec.insert("width_unit".into(), "%".into());
    nodes.push(video);
    let mut video = with(Kind::VideoPlayer, &[("aspect", ""), ("source", "Somewhere"), ("path", ""), ("loop", "true")]);
    *video.props.label_mut() = "https://example.com/old.mp4".into();
    for key in ["width", "height", "path", "autoplay", "loop"] { bind(&mut video, key, if key.len() > 6 { "Double" } else { "Boolean" }); }
    nodes.push(video);
    let mut audio = with(Kind::AudioPlayer, &[("title", "It's on"), ("source", "Asset"), ("path", "assets/a.mp3"), ("pause_nav", "false"), ("background", "Enabled"),
        ("fill", "#123456ff"), ("button", ""), ("active", "Tertiary"), ("inactive", ""), ("elevation", "4.0"), ("duration.style", "Body Small"), ("duration.size", ""),
        ("duration.color", "Primary"), ("other", "kept")]);
    *audio.props.style_mut() = "Title Medium".into();
    *audio.props.font_size_mut() = 18.0;
    audio.props.button_mut().font_weight = 700;
    *audio.props.italic_mut() = true;
    audio.props.button_mut().text_shadows = vec![[2.0, 2.0, 4.0]];
    *audio.props.text_mut() = "Old title".into();
    bind(&mut audio, "title", "String");
    bind(&mut audio, "duration.color", "Color");
    nodes.push(audio);
    let mut audio = with(Kind::AudioPlayer, &[("background", "Disabled, pause"), ("duration.size", "13")]);
    audio.props.style_mut().clear();
    nodes.push(audio);
    nodes.push(with(Kind::YoutubePlayer, &[("url", "https://youtu.be/x"), ("mute", "true"), ("controls", "false"), ("fullscreen", "false"), ("pause_nav", "false"),
        ("strict", "false"), ("other", "kept")]));
    let mut youtube = with(Kind::YoutubePlayer, &[("url", "")]);
    bind(&mut youtube, "fullscreen", "Boolean");
    nodes.push(youtube);
    let mut media = with(Kind::MediaDisplay, &[("path", "https://example.com/a.mp4"), ("view", "Video Player"), ("radius", "12.0"), ("fit", "Fit Width"), ("cached", "true"),
        ("aspect", "2"), ("autoplay", "true"), ("loop", "false"), ("controls", "false"), ("fullscreen", "false"), ("speed", "true"), ("pause_nav", "false"), ("other", "kept")]);
    *media.props.image_seed_mut() = 42;
    media.props.width = 120.0;
    media.props.spec.insert("height_unit".into(), "%".into());
    nodes.push(media);
    let mut media = with(Kind::MediaDisplay, &[("radius", ""), ("fit", "Fill"), ("view", "Image")]);
    *media.props.label_mut() = "https://picsum.photos/seed/123/600".into();
    bind(&mut media, "radius", "Double");
    nodes.push(media);
    nodes.push(with(Kind::WebView, &[("url", "https://example.com"), ("html_on", "true"), ("html", "<p>It's\nhere</p>"), ("bypass", "true"), ("vertical", "true"),
        ("horizontal", "true"), ("other", "kept")]));
    let mut web = with(Kind::WebView, &[("html_on", "false"), ("html", ""), ("url", "")]);
    web.props.height_mode = SizeMode::Auto;
    bind(&mut web, "html", "String");
    nodes.push(web);
    nodes.push(with(Kind::PdfViewer, &[("source", "Asset"), ("path", "assets/a.pdf"), ("horizontal", "true"), ("proxy", "false"), ("custom_proxy", "true"),
        ("proxy_url", "  https://proxy.example/?url=  "), ("other", "kept")]));
    let mut pdf = with(Kind::PdfViewer, &[("source", "Network"), ("path", ""), ("custom_proxy", "false"), ("proxy_url", "")]);
    bind(&mut pdf, "proxy_url", "String");
    nodes.push(pdf);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// Markdown, HtmlView, Barcode, LottieAnimation and RiveAnimation with their registry props changed (spec entries in
/// every form the panel writes: switched off, emptied, typed "40.0", sizes in % and ∞, "Unset" colours, animations
/// without the panel's spaces, an Animation Type of another form), the stored fields the export still reads (an old
/// project's path, a Barcode's text) and another spec entry, come back the same.
#[test]
fn specialised_c_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{Kind, Node};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let with = |kind: Kind, entries: &[(&str, &str)]| {
        let mut n = Node::new(kind);
        for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
        n
    };
    let mut nodes = vec![];
    let mut md = Node::new(Kind::Markdown);
    *md.props.text_mut() = "It's *here*\n- one".into();
    md.props.form_mut().selectable = false;
    bind(&mut md, "text", "String");
    bind(&mut md, "selectable", "Boolean");
    nodes.push(md);
    let mut md = Node::new(Kind::Markdown);
    md.props.text_mut().clear();
    nodes.push(md);
    let mut html = Node::new(Kind::HtmlView);
    *html.props.text_mut() = "<p>Hi</p>".into();
    bind(&mut html, "text", "String");
    nodes.push(html);
    nodes.push(with(Kind::Barcode, &[("dims", "1D Barcode"), ("type", "Aztec"), ("type1", "UPC-A"), ("value", ""), ("w", "40.0"), ("h", "inf"), ("fg", ""), ("bg", "#123456ff"),
        ("show_text", "false"), ("other", "kept")]));
    let mut bc = with(Kind::Barcode, &[("dims", "2D Barcode"), ("type", "PDF417"), ("w", "50"), ("w_unit", "%"), ("h", ""), ("h_unit", "%"), ("fg", "Primary"), ("bg", "")]);
    bc.props.text_mut().clear();
    bind(&mut bc, "value", "String");
    bind(&mut bc, "w", "Double");
    bind(&mut bc, "fg", "Color");
    bind(&mut bc, "show_text", "Boolean");
    nodes.push(bc);
    let mut bc = with(Kind::Barcode, &[("w", "")]);
    *bc.props.text_mut() = "legacy".into();
    bind(&mut bc, "text", "String");
    nodes.push(bc);
    nodes.push(with(Kind::LottieAnimation, &[("source", "Asset"), ("path", "assets/a.json"), ("auto", "false"), ("type", "Once"), ("frame_rate", "30.0"), ("w", "25"), ("w_unit", "%"),
        ("h", "inf"), ("fit", "Fit Height"), ("other", "kept")]));
    nodes.push(with(Kind::LottieAnimation, &[("type", "Sometimes"), ("frame_rate", ""), ("path", ""), ("fit", "Fill")]));
    let mut lottie = with(Kind::LottieAnimation, &[("type", "Loop"), ("source", "Network")]);
    *lottie.props.label_mut() = "https://example.com/old.json".into();
    bind(&mut lottie, "auto", "Boolean");
    bind(&mut lottie, "path", "String");
    nodes.push(lottie);
    nodes.push(with(Kind::RiveAnimation, &[("source", "Asset"), ("path", "assets/a.riv"), ("artboard", "  Board 2 "), ("animations", "Intro,Idle"), ("type", "Continuous"), ("auto", "false"),
        ("preview", "true"), ("w", "300.0"), ("h", "60"), ("h_unit", "%"), ("fit", "None"), ("other", "kept")]));
    nodes.push(with(Kind::RiveAnimation, &[("animations", ""), ("artboard", ""), ("preview", "false"), ("type", "Once")]));
    nodes.push(with(Kind::RiveAnimation, &[("animations", "Intro, Main Loop")]));
    let mut rive = Node::new(Kind::RiveAnimation);
    *rive.props.label_mut() = "https://example.com/old.riv".into();
    bind(&mut rive, "h", "Double");
    nodes.push(rive);
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// Form, ConditionalBuilder, MouseRegion, Draggable, DragTarget, SwipeableStack and FlippableCard with their registry
/// props changed (spec entries in every form the panel writes: switched off, emptied, typed "40.0", a padding, the
/// panel's bookkeeping of a builder's branches) and another spec entry, come back the same.
#[test]
fn specialised_b_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node};
    let bind = |n: &mut Node, key: &str, ty: &str| { n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap()); };
    let with = |kind: Kind, entries: &[(&str, &str)]| {
        let mut n = Node::new(kind);
        for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
        n
    };
    let mut nodes = vec![];
    let mut form = Node::new(Kind::Form);
    *form.props.spacing_mut() = 0.25;
    bind(&mut form, "spacing", "Double");
    nodes.push(form);
    let mut builder = with(Kind::ConditionalBuilder, &[("else_if", "ready\n\nflag"), ("cb_branches", "4"), ("cb_show", "3"), ("other", "kept")]);
    *builder.props.label_mut() = "flag".into();
    nodes.push(builder);
    nodes.push(with(Kind::ConditionalBuilder, &[("else_if", ""), ("cb_show", "0")]));
    nodes.push(with(Kind::MouseRegion, &[("opaque", "false"), ("cursor", "Grabbing"), ("other", "kept")]));
    let mut mouse = with(Kind::MouseRegion, &[("cursor", "Automatic")]);
    bind(&mut mouse, "opaque", "Boolean");
    nodes.push(mouse);
    nodes.push(with(Kind::Draggable, &[("type", "Double"), ("value", "2.50"), ("child_when_dragging", "false"), ("custom_feedback", "true"), ("other", "kept")]));
    nodes.push(with(Kind::Draggable, &[("type", "Boolean"), ("value", "")]));
    let mut target = Node::new(Kind::DragTarget);
    *target.props.border_color_mut() = ColorRef::None;
    *target.props.radius_mut() = 0.5;
    nodes.push(target);
    let mut tinted = Node::new(Kind::DragTarget);
    *tinted.props.border_color_mut() = ColorRef::Custom([1, 2, 3, 4]);
    bind(&mut tinted, "border_color", "Color");
    nodes.push(tinted);
    nodes.push(with(Kind::SwipeableStack, &[("loop", "true"), ("direction", "Horizontal"), ("count", "4.0"), ("scale", "0.75"), ("threshold", ""), ("max_angle", "12.5"),
        ("offset_x", "-3"), ("offset_y", ""), ("card_pad", "1,2,3,4"), ("active_page", "2"), ("other", "kept")]));
    nodes.push(with(Kind::SwipeableStack, &[("loop", "false"), ("card_pad", "0,0,0,0"), ("count", "")]));
    nodes.push(with(Kind::FlippableCard, &[("back", "true"), ("flip_tap", "false"), ("direction", "Vertical"), ("duration", "750"), ("other", "kept")]));
    nodes.push(with(Kind::FlippableCard, &[("back", "false"), ("direction", "Horizontal"), ("duration", "400.0")]));
    for n in nodes {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// DropDown, RadioButton, ChoiceChips and CheckboxGroup with their registry props changed, their spec entries
/// stored in every form the panel writes (switched off, emptied, typed "40.0", "Unset" colours, keys with dots)
/// and another spec entry, come back the same.
#[test]
fn form_options_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, TextAlignment};
    let spec = |n: &mut Node, entries: &[(&str, &str)]| {
        for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
    };
    let mut drop = Node::new(Kind::DropDown);
    *drop.props.options_mut() = vec!["A".into(), "It's".into()];
    drop.props.form_mut().initial_option = "A".into();
    drop.props.hint_mut().clear();
    drop.props.form_mut().disabled = true;
    *drop.props.border_width_mut() = 3.0;
    drop.props.bindings.insert("options".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "names", "ty": "String" })).unwrap());
    spec(&mut drop, &[("option_labels", "false"), ("option_label_list", ""), ("multi", "true"), ("search_hint", ""), ("max_h", ""), ("max_h_unit", "%"), ("fill", ""),
        ("elevation", "6.50"), ("margin", "4,2,4,2"), ("focus_border", "#e53935ff"), ("offset_x", "4.0"), ("icon", ""), ("icon_color", "Primary"), ("other", "kept")]);
    let mut wide = Node::new(Kind::DropDown);
    spec(&mut wide, &[("max_h", "inf"), ("border_w", "1.5"), ("hides_underline", "false"), ("fill", "#ff5722ff")]);
    let mut radio = Node::new(Kind::RadioButton);
    *radio.props.text_align_mut() = TextAlignment::End;
    spec(&mut radio, &[("selected.custom", "false"), ("selected.size", "17"), ("selected.color", ""), ("height", "40.0"), ("width", "120"), ("axis", "Horizontal"), ("align", "End"),
        ("position", "Right"), ("unselected_color", "#11223380"), ("margin", "8,4,8,4"), ("allow_unselected", "true")]);
    let mut chips = Node::new(Kind::ChoiceChips);
    spec(&mut chips, &[("option_icons", "star\n\nfavorite")]);
    chips.props.chips_mut().row_spacing = None;
    chips.props.chips_mut().alignment = "Space Evenly".into();
    chips.props.chips_mut().selected.text.weight = 600;
    chips.props.chips_mut().selected.color = ColorRef::theme("Accent 1");
    chips.props.chips_mut().unselected.color = ColorRef::None;
    chips.props.chips_mut().unselected.icon_size = Some(14.5);
    *chips.props.fill_mut() = ColorRef::Custom([1, 2, 3, 4]);
    let mut group = Node::new(Kind::CheckboxGroup);
    spec(&mut group, &[("initial", "Option 1\n\nIt's"), ("disabled", "true"), ("item_pad", "4,0,4,0"), ("check", ""), ("unchecked.style", "Label Large"), ("unchecked.size", "")]);
    *group.props.style_mut() = "Body Large".into();
    for n in [drop, wide, radio, chips, group] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
    // A colour written by hand in another form than the panel's keeps its colour, in the panel's form.
    let mut hand = Node::new(Kind::DropDown);
    spec(&mut hand, &[("fill", "#FF5722"), ("icon_color", "#E53935FF")]);
    let mut v = compact_node(&hand);
    assert_eq!((&v["props"]["fillColor"], &v["props"]["iconColor"]), (&serde_json::json!("#FF5722"), &serde_json::json!("#E53935")));
    fix_node(&mut v, &mut Default::default()).unwrap();
    let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
    assert_eq!((back.props.spec["fill"].as_str(), back.props.spec["icon_color"].as_str()), ("#ff5722ff", "#e53935ff"));
}

/// Slider, RatingBar and CountController with their registry props changed (a step, unset colours, rounding off, a
/// half icon count, no icon, the older projects' limits beside Minimum / Maximum, the text block, a variable) and
/// other fields of the same stored structs, then new ones, come back the same.
#[test]
fn form_values_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, TextOverflowMode};
    let bind = |n: &mut Node, key: &str, ty: &str| {
        n.props.bindings.insert(key.into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "value", "ty": ty })).unwrap());
    };
    let mut slider = Node::new(Kind::Slider);
    let p = &mut slider.props;
    *p.value_mut() = 2.5;
    *p.min_mut() = -5.0;
    p.form_mut().step = Some(0.25);
    *p.color_mut() = ColorRef::None;
    p.form_mut().inactive_color = ColorRef::Custom([1, 2, 3, 4]);
    p.form_mut().show_value = true;
    p.form_mut().round_value = false;
    p.form_mut().decimals = 0;
    p.form_mut().disabled = true;
    p.form_mut().platform_android = false;
    *p.step_mut() = 3.0;
    bind(&mut slider, "max", "Double");
    let mut rating = Node::new(Kind::RatingBar);
    let p = &mut rating.props;
    *p.max_mut() = 7.5;
    p.icon_mut().clear();
    p.form_mut().interactive = false;
    p.form_mut().icon_padding = [4.0, 0.5, 4.0, 0.0];
    p.form_mut().vertical = true;
    p.form_mut().unrated_color = ColorRef::None;
    p.form_mut().count_min = Some(2.0);
    let mut counter = Node::new(Kind::CountController);
    let p = &mut counter.props;
    *p.value_mut() = 3.0;
    *p.step_mut() = 0.0;
    *p.limit_mut() = true;
    *p.min_mut() = 2.0;
    *p.max_mut() = 8.0;
    p.form_mut().count_max = Some(9.0);
    p.form_mut().increment_icon.clear();
    p.form_mut().disabled_icon_color = ColorRef::None;
    p.form_mut().content_padding = [8.0, 2.0, 8.0, 2.5];
    p.style_mut().clear();
    p.button_mut().font_weight = 400;
    *p.bold_mut() = true;
    *p.text_overflow_mut() = Some(TextOverflowMode::Clip);
    *p.fill_mut() = ColorRef::None;
    *p.radius_mut() = 0.0;
    *p.elevation_mut() = 1.5;
    p.form_mut().vertical = true;
    bind(&mut counter, "decrement_icon", "String");
    // The agent reads them under their Flutter names.
    let (s, r, c) = (compact_node(&slider), compact_node(&rating), compact_node(&counter));
    assert_eq!((&s["props"]["stepSize"], &s["props"]["platformType"], &r["props"]["itemCount"], &r["props"]["ignoreGestures"]), (&serde_json::json!(0.25), &serde_json::json!("adaptive"), &serde_json::json!(7.5), &serde_json::json!(true)));
    assert_eq!((&c["props"]["stepSize"], &c["props"]["maximum"], &c["props"]["limit"], &c["props"]["min"]), (&serde_json::json!(0), &serde_json::json!(9.0), &serde_json::json!(true), &serde_json::json!(2.0)));
    for n in [slider, rating, counter, Node::new(Kind::Slider), Node::new(Kind::RatingBar), Node::new(Kind::CountController)] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// PinCode, CreditCardForm and Signature with their registry props changed (spec rows as the panel stores them, an
/// explicit "Unset" curve, an emptied duration, a hand-written colour, the text block, unset colours, a pen width of
/// 0) and other stored fields and spec entries come back the same.
#[test]
fn form_specialised_widgets_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, TextOverflowMode};
    let spec = |n: &mut Node, entries: &[(&str, &str)]| for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); };
    let mut pin = Node::new(Kind::PinCode);
    *pin.props.columns_mut() = 4;
    spec(&mut pin, &[("keyboard", "Email"), ("curve", "Unset"), ("duration", ""), ("obscuring", "•"), ("hint", "false"), ("align", "Space Between"), ("shape", "Circle"),
        ("field_h", "56.0"), ("radius", "8"), ("active", "#e53935ff"), ("selected", ""), ("error_w", "3"), ("cursor_color", "Primary"), ("other", "kept")]);
    *pin.props.font_size_mut() = 18.0;
    *pin.props.text_overflow_mut() = Some(TextOverflowMode::Fade);
    *pin.props.border_color_mut() = ColorRef::None;
    let mut card = Node::new(Kind::CreditCardForm);
    spec(&mut card, &[("obscure_number", "false"), ("spacing", "16"), ("border_type", "None"), ("fill", ""), ("content_pad", "8,4,8,4"), ("dense", "true")]);
    card.props.style_mut().clear();
    *card.props.italic_mut() = true;
    *card.props.spacing_mut() = 3.0;
    *card.props.gradient_to_mut() = ColorRef::None;
    let mut signature = Node::new(Kind::Signature);
    *signature.props.color_mut() = ColorRef::Custom([1, 2, 3, 4]);
    *signature.props.fill_mut() = ColorRef::None;
    *signature.props.pen_stroke_width_mut() = 0.0;
    *signature.props.export_background_mut() = ColorRef::theme("Primary");
    signature.props.width = 50.0;
    signature.props.spec.insert("width_unit".into(), "%".into());
    let (pv, cv, sv) = (compact_node(&pin), compact_node(&card), compact_node(&signature));
    assert_eq!((&pv["props"]["length"], &pv["props"]["animationCurve"], &pv["props"]["animationDuration"], &pv["props"]["mainAxisAlignment"]), (&serde_json::json!(4), &serde_json::json!("unset"), &serde_json::json!(""), &serde_json::json!("spaceBetween")));
    // `spacing` (a stored field of other kinds) isn't the card's: format 5 leaves it out.
    assert_eq!((&cv["props"]["borderType"], &cv["props"]["lineSpacing"], &cv["props"]["spacing"]), (&serde_json::json!("none"), &serde_json::json!(16), &serde_json::Value::Null));
    assert_eq!((&sv["props"]["penColor"], &sv["props"]["penStrokeWidth"]), (&serde_json::json!("#04010203"), &serde_json::json!(0.0)));
    for n in [pin, card, signature, Node::new(Kind::PinCode), Node::new(Kind::CreditCardForm), Node::new(Kind::Signature)] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

/// TextFields with every registry prop changed (decoration, custom styles in each form the panel stores, password,
/// text block, each border type as stored), Additional Properties fields and another spec entry, come back the same.
#[test]
fn text_fields_with_their_props_read_back_the_same() {
    use crate::core::model::{ColorRef, Kind, Node, TextAlignment, TextOverflowMode};
    let spec = |n: &mut Node, entries: &[(&str, &str)]| {
        for (key, value) in entries { n.props.spec.insert((*key).into(), (*value).into()); }
    };
    let mut full = Node::new(Kind::TextField);
    let p = &mut full.props;
    *p.text_field_mut() = crate::core::model::TextFieldExtras { initial_value: "It's".into(), align_label_with_hint: true, border_type: "Underline".into(), not_filled: true,
        focus_border_color: ColorRef::theme("Secondary"), error_border_color: ColorRef::Custom([1, 2, 3, 4]), hover_color: ColorRef::theme("Accent 1"),
        content_padding: [8.5, 4.0, 8.0, 0.1], dense: true };
    p.label_mut().clear();
    *p.hint_mut() = "Hint".into();
    *p.icon_mut() = "email".into();
    *p.obscure_mut() = true;
    *p.password_toggle_mut() = true;
    *p.password_icon_traversal_mut() = false;
    *p.border_color_mut() = ColorRef::None;
    *p.fill_mut() = ColorRef::Custom([0x11, 0x22, 0x33, 0x80]);
    *p.border_width_mut() = 1.5;
    *p.radius_mut() = 0.0;
    *p.style_mut() = "Title Small".into();
    p.button_mut().font_family = "Inter".into();
    p.button_mut().font_weight = 700;
    *p.bold_mut() = true;
    *p.italic_mut() = true;
    p.button_mut().strikethrough = true;
    *p.font_size_mut() = 15.5;
    *p.color_mut() = ColorRef::None;
    p.button_mut().line_height = 1.4;
    p.button_mut().letter_spacing = 0.5;
    *p.text_align_mut() = TextAlignment::Justify;
    *p.text_overflow_mut() = Some(TextOverflowMode::Fade);
    p.button_mut().text_shadows = vec![[1.0, 2.0, 3.0]];
    p.bindings.insert("label".into(), serde_json::from_value(serde_json::json!({ "source": "AppState", "name": "name", "ty": "String" })).unwrap());
    spec(&mut full, &[("label.custom", "true"), ("label.style", "Title Small"), ("label.size", "12.0"), ("label.color", "Primary"), ("hint.custom", "false"), ("hint.size", ""),
        ("hint.color", ""), ("error.custom", "true"), ("error.color", "#e53935ff"), ("other", "kept")]);
    crate::widget::field::write(&mut full.props, "maxLength", crate::core::bindings::Input::literal(crate::core::model::VarType::Integer, "20"));
    let mut outline = Node::new(Kind::TextField);
    outline.props.text_field_mut().border_type = "Outline".into();
    outline.props.icon_mut().clear();
    let mut none = Node::new(Kind::TextField);
    none.props.text_field_mut().border_type = "None".into();
    none.props.style_mut().clear();
    for n in [full, outline, none] {
        let mut v = compact_node(&n);
        fix_node(&mut v, &mut Default::default()).unwrap();
        let back: crate::core::model::Node = serde_json::from_value(v).unwrap();
        assert!(back == crate::widget::own_only(&n), "{:?} changed:
{}", n.kind, crate::widget::node_diff(&back, &crate::widget::own_only(&n)));
    }
}

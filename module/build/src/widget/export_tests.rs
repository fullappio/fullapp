//! The widgets' exports (moved from codegen.rs with the split of the generator): each widget's code as the original
//! generator writes it, its rules and how old projects read.

use crate::export::codegen::tests::balanced;
use crate::export::codegen::*;
use crate::core::model::*;

#[test]
fn nested_dynamic_children_warn_beyond_three_levels() {
    let level = |kind: Kind, child: Option<Node>| {
        let mut n = Node::new(kind);
        n.inspector.dynamic = Some(Default::default());
        if let Some(c) = child { n.children.push(c); }
        n
    };
    let three = level(Kind::Flex, Some(level(Kind::Column, Some(level(Kind::Row, None)))));
    assert_eq!(crate::widget::rules::nested_dynamic_levels(&three), 3);
    let four = level(Kind::Flex, Some(three.clone()));
    let mut project = Project::blank("Nested");
    project.pages[0].root.children.push(three);
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test(&ctx, project.clone());
    assert!(!app.issues().iter().any(|i| i.1.contains("has a lot of nested widgets")));
    project.pages[0].root.children = vec![four];
    app.open_project(project, None);
    assert!(app.issues().iter().any(|i| i.0 == 1 && i.1 == "Flex has a lot of nested widgets with dynamic children. Too many levels of nesting can cause performance issues."));
}

#[test]
fn flex_exports_its_direction_like_the_original_generator() {
    let mut project = Project::blank("Flex");
    let mut flex = Node::new(Kind::Flex);
    flex.children.push(Node::new(Kind::Text));
    *flex.props.spacing_mut() = 4.0;
    project.pages[0].root.children.push(flex.clone());
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("Flex(\n") && source.contains("direction: Axis.vertical,") && source.contains("SizedBox(height: 4.0)"));
    *flex.props.flex_horizontal_mut() = true;
    project.pages[0].root.children = vec![flex];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("direction: Axis.horizontal,") && source.contains("SizedBox(width: 4.0)"));
    assert!(balanced(&source));
    assert_eq!(Kind::Flex.label(), "Flex");
    assert!(crate::core::model::PALETTE.iter().any(|c| c.name == "Layout Elements" && c.kinds.last() == Some(&Kind::Flex)));
}

#[test]
fn rich_text_is_made_of_spans_like_the_original() {
    // Default proto 0xee9eb4: seven RichTextSpan children made by _createFFText 0xeea46c.
    let rich = Node::new(Kind::RichText);
    assert_eq!(rich.props.style(), "Body Medium");
    let texts: Vec<&str> = rich.children.iter().map(|c| c.props.text().as_str()).collect();
    assert_eq!(texts.concat(), "RichText allows for various styles and features to be customized within one set of text, such as bold, italics, and underline, unlike plain text.");
    assert!(rich.children.iter().all(|c| c.kind == Kind::RichTextSpan && c.props.style() == "Body Medium"));
    assert!(rich.children[1].props.bold() && rich.children[3].props.italic() && rich.children[5].props.underline());
    assert_eq!(rich.children.iter().filter(|c| c.props.bold() || c.props.italic() || c.props.underline()).count(), 3);
    assert_eq!(Node::new(Kind::RichTextSpan).props.text(), "Hello World ");
    assert_eq!(Kind::RichTextSpan.label(), "RichTextSpan");
    assert!(!crate::core::model::PALETTE.iter().any(|c| c.kinds.contains(&Kind::RichTextSpan)));
    // shouldAddChildInternal 0xb9e500, shouldBeAdded 0xc8d4ac and allowedParents 0x121c778.
    assert!(rich.can_take(Kind::RichTextSpan) && !rich.can_take(Kind::Text));
    assert_eq!(rich.refusal(Kind::Text).as_deref(), Some("RichText does not accept children."));
    let column = Node::new(Kind::Column);
    assert_eq!(column.refusal(Kind::RichTextSpan).as_deref(), Some("Text span can not be added to other widgets."));
    assert!(column.can_take(Kind::Text));
}

#[test]
fn rich_text_exports_like_the_original_generator() {
    let mut project = Project::blank("Rich");
    let mut rich = Node::new(Kind::RichText);
    *rich.props.text_align_mut() = TextAlignment::Center;
    *rich.props.max_lines_mut() = 2;
    rich.children[1] = rich.children[1].clone().on_tap(Action::NavigateBack);
    project.pages[0].root.children.push(rich);
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // requiredImportsInternal 0x409edc, textWidgetCode 0x46e078, textSpanCodeBuild 0x46e2b4.
    assert!(source.contains("import 'package:flutter/gestures.dart';"));
    assert!(source.contains("RichText(\n") && source.contains("textScaler: MediaQuery.of(context).textScaler,"));
    assert!(source.contains("text: TextSpan(\n") && source.contains("children: ["));
    assert!(source.contains("text: 'bold',") && source.contains("fontWeight: FontWeight.w700"));
    assert!(source.contains("fontStyle: FontStyle.italic") && source.contains("decoration: TextDecoration.underline"));
    assert!(source.contains("mouseCursor: SystemMouseCursors.click,") && source.contains("recognizer: TapGestureRecognizer()..onTap = () async {"));
    assert_eq!(source.matches("recognizer:").count(), 1);
    assert!(source.contains("textAlign: TextAlign.center,") && source.contains("maxLines: 2,"));
    assert!(balanced(&source));
    project.pages[0].root.children.clear();
    assert!(!widgets_page_file(&project, &project.pages[0]).text.contains("gestures.dart"));
}

#[test]
fn tab_bar_is_made_of_tabs_and_pages_like_the_original() {
    // FFTabBarClass.defaultProto 0xeee874, createDefaultTab 0xeeed80, createDefaultTabView 0xeeec98.
    let bar = Node::new(Kind::TabBar);
    assert_eq!(bar.children.len(), 6);
    let (tabs, pages) = crate::core::model::tab_bar_parts(&bar);
    assert_eq!(tabs.iter().map(|t| t.props.text().as_str()).collect::<Vec<_>>(), ["Tab 1", "Tab 2", "Tab 3"]);
    assert!(tabs.iter().all(|t| t.kind == Kind::Tab));
    assert!(pages.iter().all(|p| p.kind == Kind::PlaceholderWidget && p.children.len() == 1 && p.children[0].kind == Kind::Column));
    let t = bar.props.tab_bar();
    assert_eq!((bar.props.color().clone(), bar.props.style().as_str()), (ColorRef::theme("Primary Text"), "Title Medium"));
    assert_eq!((t.unselected_label_color.clone(), t.indicator_color.clone()), (ColorRef::theme("Secondary Text"), ColorRef::theme("Primary")));
    assert_eq!((t.fill_color.clone(), t.idle_fill_color.clone()), (ColorRef::theme("Accent 1"), ColorRef::theme("Alternate")));
    assert_eq!((t.border_color.clone(), t.idle_border_color.clone()), (ColorRef::theme("Primary"), ColorRef::theme("Alternate")));
    assert_eq!((t.style, t.border_width, t.border_radius), (crate::core::model::TabBarStyle::Indicator, 2.0, 8.0));
    assert_eq!(Node::new(Kind::Tab).props.text(), "Example Tab");
    assert!(Node::new(Kind::Tab).props.icon().is_empty());
    assert!(!crate::core::model::PALETTE.iter().any(|c| c.kinds.contains(&Kind::Tab)));
    // shouldAddChildInternal 0xb9eb1c and shouldBeAdded 0xc8d5b0.
    assert_eq!(bar.refusal(Kind::Text).as_deref(), Some("Add a tab in the \"Active Tab\" selector"));
    let mut root = Node::new(Kind::Column);
    root.children.push(bar.clone());
    let page = crate::core::model::tab_bar_parts(&root.children[0]).1[0].children[0].id;
    assert!(crate::core::model::nests_tab_bar(&root, page, &Node::new(Kind::TabBar)));
    assert!(!crate::core::model::nests_tab_bar(&root, page, &Node::new(Kind::Text)));
    assert!(!crate::core::model::nests_tab_bar(&root, root.id, &Node::new(Kind::TabBar)));
}

#[test]
fn tab_bar_exports_like_the_original_generator() {
    let mut project = Project::blank("Tabs");
    let mut bar = Node::new(Kind::TabBar);
    *bar.children[0].props.icon_mut() = "home".into();
    *bar.children[2].props.icon_mut() = "star".into();
    *bar.children[2].props.icon_inline_mut() = true;
    bar.children[2].props.padding = [0.0, 0.0, 8.0, 0.0];
    bar.children[4] = bar.children[4].clone().on_tap(Action::NavigateBack);
    bar.children[1].children[0].children.push(Node::new(Kind::Text));
    project.pages[0].root.children.push(bar.clone());
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // TabBarCodeGen.internalGenerateCode 0x47ab14 and TabCodeGen 0x47a544.
    assert!(source.contains("DefaultTabController(\n") && source.contains("length: 3,") && source.contains("initialIndex: 0,"));
    assert!(source.contains("alignment: Alignment(0.0, 0),") && source.contains("child: TabBar(\n"));
    assert!(source.contains("labelColor: context.appColors.primaryText,"));
    assert!(source.contains("unselectedLabelColor: context.appColors.secondaryText,"));
    assert!(source.contains("labelStyle: context.appTextStyles.titleMedium,") && source.contains("unselectedLabelStyle: context.appTextStyles.titleMedium,"));
    assert!(source.contains("indicatorColor: context.appColors.primary,") && !source.contains("indicatorWeight"));
    assert!(source.contains("text: 'Tab 1',") && source.contains("icon: Icon(Icons.home, size: 24.0),"));
    assert!(source.contains("mainAxisAlignment: MainAxisAlignment.center,") && source.contains("Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 8.0, 0.0), child: Icon(Icons.star, size: 24.0)),") && source.contains("Tab(text: 'Tab 2',),"));
    assert!(source.contains("onTap: (i) async {") && source.contains("][i]();"));
    assert!(source.contains("child: TabBarView(") && source.contains("Expanded("));
    assert!(!source.contains("NeverScrollableScrollPhysics") && !source.contains("full_button_tab_bar.dart"));
    assert!(source.find("child: TabBar(").unwrap() < source.find("child: TabBarView(").unwrap());
    assert!(balanced(&source));
    bar.props.tab_bar_mut().style = crate::core::model::TabBarStyle::ToggleButton;
    bar.props.tab_bar_mut().at_bottom = true;
    bar.props.tab_bar_mut().prevent_swipe = true;
    bar.props.tab_bar_mut().initial_index = 7;
    project.pages[0].root.children = vec![bar];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("import '/core/widgets/full_button_tab_bar.dart';") && source.contains("child: FullButtonTabBar(") && source.contains("useToggleButtonStyle: true,"));
    assert!(source.contains("backgroundColor: context.appColors.accent1,") && source.contains("unselectedBorderColor: context.appColors.alternate,"));
    assert!(source.contains("borderWidth: 2.0,") && source.contains("borderRadius: 8.0,") && source.contains("physics: const NeverScrollableScrollPhysics(),"));
    assert!(source.contains("initialIndex: 2,"));
    assert!(source.find("child: TabBarView(").unwrap() < source.find("child: FullButtonTabBar(").unwrap());
    assert!(balanced(&source));
    assert!(all_files(&project).iter().any(|f| f.path == "lib/core/widgets/full_button_tab_bar.dart"));
}

#[test]
fn tab_bar_rules_follow_the_original() {
    let mut project = Project::blank("Tab rules");
    let mut bar = Node::new(Kind::TabBar);
    bar.props.tab_bar_mut().keep_alive = true;
    let bar_id = bar.id;
    let (second_tab, first_page) = (bar.children[2].id, bar.children[1].id);
    project.pages[0].root.children.push(bar);
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // shouldWrapInKeepAliveWidget 0x18d9e8 / wrapInKeepAliveWidget 0x18d980.
    assert_eq!(source.matches("KeepAliveWidgetWrapper(").count(), 3);
    assert!(source.contains("builder: (context) =>") && balanced(&source));
    assert!(util_file(&project).text.contains("class KeepAliveWidgetWrapper extends StatefulWidget"));
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test(&ctx, project);
    // deleteChild 0xba12fc: a page alone can't go; a tab takes its page with it.
    app.selected = Some(first_page);
    app.delete_selected();
    assert_eq!(app.root().unwrap().find(bar_id).unwrap().children.len(), 6);
    app.selected = Some(second_tab);
    app.delete_selected();
    let bar = app.root().unwrap().find(bar_id).unwrap();
    assert_eq!(bar.children.len(), 4);
    assert_eq!(crate::core::model::tab_bar_parts(bar).0.iter().map(|t| t.props.text().as_str()).collect::<Vec<_>>(), ["Tab 1", "Tab 3"]);
    let last = bar.children[2].id;
    app.selected = Some(last);
    app.delete_selected();
    let only = app.root().unwrap().find(bar_id).unwrap().children[0].id;
    app.selected = Some(only);
    app.delete_selected();
    assert_eq!(app.root().unwrap().find(bar_id).unwrap().children.len(), 2);
    assert!(!app.issues().iter().any(|i| i.1.starts_with("TabBar")));
    // projectErrorsInternal 0x4e4544.
    app.root_mut().unwrap().find_mut(bar_id).unwrap().children.swap(0, 1);
    assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "TabBar is improperly configured. You may need to delete and rebuild it."));
    app.root_mut().unwrap().find_mut(bar_id).unwrap().children.clear();
    assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "TabBar has no tabs"));
}

#[test]
fn data_table_is_made_of_headers_and_cells_like_the_original() {
    // createDefaultChildren 0xee8d70, _createDefaultHeader 0xd06f70, _createDefaultDataRowCell 0xd06dbc.
    let mut table = Node::new(Kind::PaginatedDataTable);
    let (headers, cells) = crate::core::model::data_table_parts(&table);
    assert!(headers.iter().all(|h| h.kind == Kind::DataTableHeader && h.children.len() == 1 && h.children[0].props.style() == "Label Large"));
    assert_eq!(headers.iter().map(|h| h.children[0].props.text().as_str()).collect::<Vec<_>>(), ["Edit Header 1", "Edit Header 2", "Edit Header 3"]);
    assert_eq!(cells.iter().map(|c| (c.props.text().as_str(), c.props.style().as_str())).collect::<Vec<_>>(), [("Edit Column 1", "Body Medium"), ("Edit Column 2", "Body Medium"), ("Edit Column 3", "Body Medium")]);
    // defaultProto 0xee8874.
    let t = table.props.data_table();
    assert_eq!((t.heading_row_color.clone(), t.row_color.clone(), t.alternate_row_color.clone(), t.sort_icon_color.clone()),
        (ColorRef::theme("Primary"), ColorRef::theme("Secondary Background"), ColorRef::theme("Primary Background"), ColorRef::theme("Primary")));
    assert!(t.add_horizontal_dividers && !t.add_bottom_divider && t.hide_default_dividers && !t.add_vertical_dividers);
    assert_eq!(t.builder_rows, 4);
    // shouldAddChildInternal 0xb9e4d4.
    assert_eq!(table.refusal(Kind::Text).as_deref(), Some("Cannot add a widget directly to the Paginated Data Table widget."));
    assert!(!Node::new(Kind::Column).can_take(Kind::DataTableHeader));
    crate::widget::data_table::resize_table_columns(&mut table, 4);
    let (headers, cells) = crate::core::model::data_table_parts(&table);
    assert_eq!((headers.len(), cells.len()), (4, 4));
    assert_eq!(headers[3].children[0].props.text(), "Edit Header 4");
    crate::widget::data_table::resize_table_columns(&mut table, 2);
    assert_eq!(table.children.len(), 4);
}

#[test]
fn data_table_exports_its_headers_and_cells() {
    let mut project = Project::blank("Table");
    let mut table = Node::new(Kind::PaginatedDataTable);
    *table.children[0].props.sortable_mut() = true;
    table.children[1].props.width_mode = SizeMode::Fixed;
    table.children[1].props.width = 120.0;
    table.props.data_table_mut().selectable = true;
    let header = table.children[2].id;
    project.pages[0].root.children.push(table);
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // PaginatedDataTableCodeGen.internalGenerateCode 0x464bc0 and the column closure 0x4672c4.
    assert!(source.contains("FullDataTable<dynamic>(\n") && source.contains("columnsBuilder: (onSortChanged) => [") && source.contains("DataColumn2(\n") && source.contains("'Edit Header 1'") && source.contains("labelLarge"));
    assert!(source.contains("label: DefaultTextStyle.merge(") && source.contains("softWrap: true,"));
    assert!(source.contains("onSort: onSortChanged,") && source.contains("fixedWidth: 120.0,"));
    assert!(source.contains("dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(") && source.contains("'Edit Column 3'") && source.contains("bodyMedium"));
    assert!(source.contains("].map((c) => DataCell(c)).toList(),"));
    assert!(source.contains("color: WidgetStateProperty.all(index % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),"));
    assert!(source.contains("headingRowColor: context.appColors.primary,") && source.contains("selectable: true,"));
    assert!(source.contains("import '/core/widgets/full_data_table.dart';") && source.contains("FullDataTableController<dynamic>> _dataTableControllers = {};"));
    assert!(balanced(&source));
    assert!(all_files(&project).iter().any(|f| f.path == "lib/core/widgets/full_data_table.dart"));
    // deleteChild 0xba0ce4: headers and cells stay.
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test(&ctx, project);
    app.selected = Some(header);
    app.delete_selected();
    assert!(app.root().unwrap().find(header).is_some());
}

#[test]
fn data_table_columns_can_follow_a_variable_like_the_original() {
    // areDataTableColumnsDynamic 0x3f7c00: "Number of Columns" set from a variable.
    let mut project = Project::blank("Columns");
    project.app_state.push(crate::core::model::Variable::new("columnCount", crate::core::model::VarType::Integer, "5"));
    let mut table = Node::new(Kind::PaginatedDataTable);
    let table_id = table.id;
    assert!(!crate::core::model::data_table_columns_dynamic(&table));
    assert_eq!(crate::core::bindings::field(Kind::PaginatedDataTable, "Number of Columns"), Some(("num_columns", crate::core::model::VarType::Integer)));
    let mut count = crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "columnCount");
    count.ty = Some(crate::core::model::VarType::Integer);
    table.props.bindings.insert("num_columns".into(), count);
    assert!(crate::core::model::data_table_columns_dynamic(&table));
    let mut index = crate::core::bindings::Binding::new(crate::core::bindings::Source::WidgetState, &format!("{table_id}:_DynamicColumnIndex_"));
    index.ty = Some(crate::core::model::VarType::String);
    index.operation = "To String".into();
    let label_id = table.children[0].children[0].id;
    table.children[0].children[0].props.bindings.insert("text".into(), index.clone());
    table.children.iter_mut().find(|c| c.kind != Kind::DataTableHeader).unwrap().props.bindings.insert("text".into(), index);
    project.pages[0].root.children.push(table);
    let outside = Node::new(Kind::Text);
    let outside_id = outside.id;
    project.pages[0].root.children.push(outside);
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // 0x464bc0: List.generate(<count>, (columnIndex) => …) for the headers and the cells, from
    // the first header and cell only; stateVarCode 0x3ebac0 reads `columnIndex`.
    assert!(source.contains("columnsBuilder: (onSortChanged) => List.generate(\n"), "{source}");
    assert!(source.contains("(columnIndex) => DataColumn2(") && source.contains("cells: List.generate(") && source.contains("(columnIndex) => DataCell("));
    assert!(source.contains(").toInt(),"));
    assert!(!source.contains("'Edit Header 2'") && !source.contains("'Edit Column 2'") && !source.contains(".map((c) => DataCell(c))"));
    assert!(source.matches("columnIndex").count() >= 4);
    assert!(balanced(&source));
    // canAccessStateVariable 0x3feb34: "Dynamic Column Index" inside the table only.
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test(&ctx, project);
    let name = format!("{table_id}:_DynamicColumnIndex_");
    app.selected = Some(label_id);
    assert!(crate::editor::property::inspector::scoped_choices(&app).iter().any(|c| c.binding.name == name && c.ty == crate::core::model::VarType::Integer));
    app.selected = Some(outside_id);
    assert!(!crate::editor::property::inspector::scoped_choices(&app).iter().any(|c| c.binding.name == name));
    // Builder 0xb6b608: "UI Builder Number of Columns", else the variable's value, else 4.
    let mut t = crate::core::model::DataTableSettings::default();
    assert_eq!(crate::core::model::builder_column_count(&t), 4);
    t.variable_columns = Some(5);
    assert_eq!(crate::core::model::builder_column_count(&t), 5);
    t.builder_columns = Some(2);
    assert_eq!(crate::core::model::builder_column_count(&t), 2);
    let table = app.root().unwrap().find(table_id).unwrap().clone();
    let resolved = crate::core::bindings::resolve(&table.props, &crate::render::Runtime::default());
    assert!(resolved.data_table().columns_dynamic && resolved.bindings.is_empty());
    // Each repeated header carries its column's index.
    let second = crate::editor::property::inspector::bind_column(&table.children[0], table_id, 1);
    let b = &second.children[0].props.bindings["text"];
    assert_eq!(b.source, crate::core::bindings::Source::Sample);
    assert_eq!(b.args["value"].value, "1");
    // Unbound: the static columns and no column index.
    let mut fixed = Project::blank("Fixed");
    fixed.pages[0].root.children.push(Node::new(Kind::PaginatedDataTable));
    let fixed_source = widgets_page_file(&fixed, &fixed.pages[0]).text;
    assert!(fixed_source.contains("columnsBuilder: (onSortChanged) => [") && !fixed_source.contains("columnIndex"));
}

#[test]
fn shader_widgets_export_like_the_original() {
    let mut project = Project::blank("Shaders");
    let mut wrapper = Node::new(Kind::ShaderWrapper);
    assert!(Kind::ShaderWrapper.is_single_child() && wrapper.children.is_empty());
    assert_eq!(wrapper.props.shader().preset, "RIPPLE");
    let mut text = Node::new(Kind::Text);
    *text.props.text_mut() = "Shaded".into();
    wrapper.children.push(text);
    let fill = Node::new(Kind::ShaderFill);
    assert_eq!((fill.props.width, fill.props.height, fill.props.shader().preset.as_str(), fill.props.shader().cache), (200.0, 200.0, "GRITTY_GRADIENT", Some(true)));
    let mut tappable = Node::new(Kind::ShaderWrapper);
    tappable.props.shader_mut().preset = "TAPPABLE_BURN".into();
    tappable.props.shader_mut().interactive = Some(false);
    tappable.props.shader_mut().animation_mode = crate::render::shaders::AnimationMode::Implicit;
    tappable.props.shader_mut().time = 0.5;
    project.pages[0].root.children = vec![wrapper, fill, tappable];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // 0x47421c / 0x47175c / 0x471434 and the property helpers.
    assert!(source.contains("RippleShaderWrap(\n") && source.contains("animationMode: ShaderAnimationMode.continuous,") && source.contains("'Shaded'"), "{source}");
    assert!(source.contains("params: ShaderParams(values: {'frequency': 1.5,") && source.contains("'gradientAngle': 110.41") && source.contains("'bgColor': Color(0xFF202329)"));
    assert!(source.contains("LayoutBuilder(\n") && source.contains("return GrittyGradientShaderFill(") && source.contains("width: 200.0,") && source.contains("cache: true,"));
    assert!(source.contains("TappableBurnShaderWrap(") && source.contains("interactive: false,") && source.contains("time: 0.5,") && source.contains("child: Container(),"));
    assert!(source.contains("import 'package:material_palette/material_palette.dart';"));
    assert!(balanced(&source));
    assert!(pubspec(&project).text.contains("material_palette: ^1.5.0"));
    // Shader Animation (0x113b7dc, 0x49ecb0, 0x470f4c).
    let target = project.pages[0].root.children[0].id;
    let mut reset = crate::action::new_call(crate::action::def("shader_animation").unwrap());
    reset.params.insert("widget".into(), target.to_string());
    reset.params.insert("action".into(), "Reset Shader Animation".into());
    project.pages[0].root.children[2].flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::Do(reset)] });
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains(&format!("animationMode: (_shaderAnimRunning['{target}'] ?? false) ? ShaderAnimationMode.continuous : ShaderAnimationMode.implicit,")), "{source}");
    assert!(source.contains(&format!("safeSetState(() => _shaderAnimRunning['{target}'] = false);")) && source.contains("SchedulerBinding.instance.addPostFrameCallback((_) {"));
    assert!(source.contains("final Map<String, bool> _shaderAnimRunning = {};"));
    // 0x113b7dc: START -> true, STOP -> false, an unset type -> true like START.
    let line_for = |action: &str| {
        let mut call = crate::action::new_call(crate::action::def("shader_animation").unwrap());
        call.params.insert("widget".into(), target.to_string());
        call.params.insert("action".into(), action.into());
        crate::action::dart_lines(&call, &crate::export::codegen::Gen::new(&project)).join("\n")
    };
    assert_eq!(line_for("Start Shader Animation"), format!("safeSetState(() => _shaderAnimRunning['{target}'] = true);"));
    assert_eq!(line_for("Stop Shader Animation"), format!("safeSetState(() => _shaderAnimRunning['{target}'] = false);"));
    assert_eq!(line_for(""), line_for("Start Shader Animation"));
    assert!(balanced(&source));
}

#[test]
fn gradient_and_auto_size_text_follow_the_original() {
    // textCodeBuild 0x41c35c, kTextLinearGradientTemplates 0xe2a4e0, packages 0x40c4a0.
    let mut project = Project::blank("Gradient");
    let mut gradient = Node::new(Kind::Text);
    *gradient.props.text_gradient_mut() = Some(crate::core::model::TextGradient::default());
    *gradient.props.max_lines_mut() = 2;
    let mut radial = Node::new(Kind::Text);
    *radial.props.text_gradient_mut() = Some(crate::core::model::TextGradient { radial: true, radius: 0.5, ..Default::default() });
    let mut auto = Node::new(Kind::Text);
    *auto.props.auto_size_mut() = true;
    *auto.props.min_font_size_mut() = Some(10.0);
    *auto.props.text_animation_mut() = Some(crate::core::model::TextAnimation::default());
    // 0xe2a0f0: switching the gradient on turns Auto Size off and sets the radius to 1.0.
    let mut switched = WidgetProps::default();
    *switched.auto_size_mut() = true;
    crate::core::model::set_text_gradient(&mut switched, true);
    assert!(!switched.auto_size() && switched.text_gradient().as_ref().is_some_and(|g| g.radius == 1.0 && g.direction == crate::core::model::GradientDirection::Ltr && !g.radial));
    crate::core::model::set_text_gradient(&mut switched, false);
    assert!(switched.text_gradient().is_none());
    let mut radius = Node::new(Kind::Text);
    *radius.props.text_gradient_mut() = Some(crate::core::model::TextGradient { radial: true, radius: 1.25, ..Default::default() });
    project.pages[0].root.children = vec![gradient, radial, auto, radius];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("GradientText('") && source.contains("colors: [context.appColors.primary,context.appColors.secondary],"), "{source}");
    assert!(source.contains("gradientDirection: GradientDirection.ltr,") && source.contains("gradientType: GradientType.linear,") && !source.contains("maxLines: 2,"));
    assert!(source.contains("gradientType: GradientType.radial,") && source.contains("radius: 0.5,") && source.contains("radius: 1.25,"));
    assert!(source.contains("AutoSizeText('") && source.contains("minFontSize: 10.0,") && !source.contains("AnimatedDefaultTextStyle("));
    assert!(source.contains("import 'package:auto_size_text/auto_size_text.dart';") && source.contains("import 'package:simple_gradient_text/simple_gradient_text.dart';"));
    assert!(balanced(&source));
    let spec = pubspec(&project).text;
    assert!(spec.contains("auto_size_text: 3.0.0") && spec.contains("simple_gradient_text: ^1.3.0"));
}

#[test]
fn text_overflow_follows_the_original() {
    // _maybeOverflowReplacementCode 0x41d310: nothing when Unset, else overflow: TextOverflow.<x>,
    let mut project = Project::blank("Overflow");
    let mut plain = Node::new(Kind::Text);
    *plain.props.text_mut() = "Plain".into();
    project.pages[0].root.children = vec![plain.clone()];
    assert!(!widgets_page_file(&project, &project.pages[0]).text.contains("overflow: TextOverflow"));
    for (mode, dart) in [(crate::core::model::TextOverflowMode::Clip, "TextOverflow.clip"), (crate::core::model::TextOverflowMode::Ellipsis, "TextOverflow.ellipsis"),
        (crate::core::model::TextOverflowMode::Fade, "TextOverflow.fade"), (crate::core::model::TextOverflowMode::Visible, "TextOverflow.visible")] {
        let mut text = plain.clone();
        *text.props.text_overflow_mut() = Some(mode);
        project.pages[0].root.children = vec![text];
        let source = widgets_page_file(&project, &project.pages[0]).text;
        assert!(source.contains(&format!("overflow: {dart},")), "{source}");
        assert!(balanced(&source));
    }
}

#[test]
fn animated_text_follows_the_original() {
    // 0xe29fb8: 600 ms when switched on; 0x41ccc4: AnimatedDefaultTextStyle, curve only when set.
    assert_eq!(crate::core::model::TextAnimation::default().duration_ms, 600.0);
    let mut project = Project::blank("Animate");
    let mut text = Node::new(Kind::Text);
    *text.props.text_mut() = "Moving".into();
    *text.props.text_animation_mut() = Some(crate::core::model::TextAnimation::default());
    project.pages[0].root.children.push(text.clone());
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("AnimatedDefaultTextStyle(\n") && source.contains("duration: Duration(milliseconds: 600),") && !source.contains("curve: Curves."), "{source}");
    assert!(balanced(&source));
    text.props.text_animation_mut().as_mut().unwrap().curve = Some("Ease In Out".into());
    *text.props.selectable_mut() = true;
    project.pages[0].root.children = vec![text];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("curve: Curves.easeInOut,") && source.contains("SelectionArea(child:"));
    assert!(balanced(&source));
}

#[test]
fn radio_focus_border_follows_the_original() {
    let mut project = Project::blank("Radio");
    let mut radio = Node::new(Kind::RadioButton);
    radio.flows.push(ActionFlow { trigger: Trigger::OnChanged, actions: vec![Action::ShowSnackBar { message: "picked".into(), millis: 4000 }] });
    let mut focus = crate::editor::property::inspector::FocusBorder::default();
    focus.show = true;
    focus.width = Some(2.0);
    focus.color = ColorRef::theme("Primary");
    focus.padding = 4.0;
    radio.inspector.focus_border = Some(focus);
    project.pages[0].root.children = vec![radio.clone()];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("focusBorder: Border.all(color: context.appColors.primary, width: 2.0), focusBorderRadius: BorderRadius.circular(0.0), focusBorderPadding: EdgeInsets.all(4.0), showBorderAroundRadioButtonAndText: false,"), "{source}");
    assert!(!source.contains("FullFocusIndicator("));
    radio.inspector.focus_border.as_mut().unwrap().border_text = true;
    project.pages[0].root.children = vec![radio];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("focusBorderPadding: EdgeInsets.all(4.0), textStyle:") && !source.contains("showBorderAroundRadioButtonAndText"), "{source}");
}

#[test]
fn password_icon_follows_the_original() {
    // decorationFromProp 0x47f494 and the focus indicator at 0x4805f8.
    let mut project = Project::blank("Password");
    let mut field = Node::new(Kind::TextField);
    *field.props.obscure_mut() = true;
    *field.props.password_toggle_mut() = true;
    *field.props.password_icon_traversal_mut() = false;
    let id = field.id;
    project.pages[0].root.children = vec![field.clone()];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains(&format!("obscureText: !(_values['{id}_visibility'] as bool? ?? false),")), "{source}");
    assert!(source.contains("suffixIcon: InkWell(") && source.contains("focusNode: FocusNode(skipTraversal: !(false)),"));
    assert!(source.contains("? Icons.visibility_outlined : Icons.visibility_off_outlined,"));
    assert!(!crate::editor::property::inspector::allow_focus_border(&field));
    // With keyboard traversal the icon may take a focus border.
    *field.props.password_icon_traversal_mut() = true;
    assert!(crate::editor::property::inspector::allow_focus_border(&field));
    let mut focus = crate::editor::property::inspector::FocusBorder::default();
    focus.show = true;
    focus.width = Some(2.0);
    focus.color = ColorRef::theme("Primary");
    field.inspector.focus_border = Some(focus);
    project.pages[0].root.children = vec![field];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("suffixIcon: FullFocusIndicator(") && !source.contains("suffixIcon: InkWell("), "{source}");
    assert!(source.contains("import '/core/widgets/full_focus_indicator.dart';"));
    assert!(balanced(&source));
}

#[test]
fn selectable_rich_text_follows_the_original() {
    // 0x46df44: with Enable Text Selection the RichText registers with the SelectionArea.
    let mut project = Project::blank("Rich");
    project.pages[0].root.children.push(Node::new(Kind::RichText));
    let plain = widgets_page_file(&project, &project.pages[0]).text;
    assert!(!plain.contains("selectionRegistrar"));
    crate::core::project_setting::app::TEXT_SELECTION.set(&mut project, true);
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("final selectionRegistrar = SelectionContainer.maybeOf(context);") && source.contains("final richText = RichText("), "{source}");
    assert!(source.contains("selectionRegistrar: selectionRegistrar,") && source.contains("return MouseRegion(") && source.contains("child: richText,"));
    assert!(balanced(&source));
}

#[test]
fn selectable_text_follows_the_original() {
    // textCodeBuild 0x41c35c / projectErrorsInternal 0x4e4800 / _wrapPageInSelectionAreaCode 0xf81834.
    let mut project = Project::blank("Select");
    let mut text = Node::new(Kind::Text);
    *text.props.text_mut() = "Copy me".into();
    *text.props.selectable_mut() = true;
    project.pages[0].root.children.push(text.clone());
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("SelectionArea(child:\n") && source.contains("'Copy me'"), "{source}");
    assert!(balanced(&source));
    crate::core::project_setting::app::TEXT_SELECTION.set(&mut project, true);
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(!source.contains("SelectionArea(child:"));
    assert!(all_files(&project).iter().any(|f| f.text.contains("SelectionArea(child: HomePage())")));
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    let mut tapped = text;
    tapped.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "Hi".into(), millis: 4000 }] });
    project.pages[0].root.children = vec![tapped];
    app.open_project(project, None);
    assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "Text widget cannot have actions when selectable."));
}

#[test]
fn custom_shaders_export_like_the_original() {
    // _generateCustomCode 0x473f74 / 0x46ffd8, generateCustomUniformsCode 0x47034c.
    let mut project = Project::blank("Custom shaders");
    let mut wrap = Node::new(Kind::ShaderWrapper);
    wrap.props.shader_mut().custom = true;
    wrap.props.shader_mut().asset = "/tmp/glow.frag".into();
    wrap.props.shader_mut().uniforms = vec![0.5, 2.0];
    let mut fill = Node::new(Kind::ShaderFill);
    fill.props.shader_mut().custom = true;
    fill.props.shader_mut().asset = "/tmp/glow.frag".into();
    fill.props.shader_mut().uniforms = vec![1.5];
    project.pages[0].root.children = vec![wrap, fill];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    let path = crate::render::media::export_path("/tmp/glow.frag");
    assert!(path.starts_with("assets/shaders/glow_") && path.ends_with(".frag"));
    assert!(source.contains("ShaderWrap(") && source.contains(&format!("shaderPath: '{path}',")), "{source}");
    assert!(source.contains("..setFloat(time)") && source.contains("..setFloat(0.5)") && source.contains("..setFloat(2.0);"));
    assert!(source.contains("return ShaderFill(") && source.contains("var idx = 0;") && source.contains("shader.setFloat(idx++, time);") && source.contains("shader.setFloat(idx++, 1.5);"));
    assert!(!source.contains("params: ShaderParams("));
    assert!(balanced(&source));
    let spec = pubspec(&project).text;
    assert!(spec.contains("  shaders:\n") && spec.contains(&format!("    - {path}")));
}

#[test]
fn saved_data_tables_become_headers_and_cells() {
    let mut project = Project::blank("Old table");
    let mut table = Node::new(Kind::PaginatedDataTable);
    table.children.clear();
    *table.props.options_mut() = vec!["Name".into(), "Role".into()];
    project.pages[0].root.children.push(table);
    crate::widget::data_table::upgrade_data_tables(&mut project);
    let table = &project.pages[0].root.children[0];
    let (headers, cells) = crate::core::model::data_table_parts(table);
    assert_eq!(headers.iter().map(|h| h.children[0].props.text().as_str()).collect::<Vec<_>>(), ["Name", "Role"]);
    assert_eq!(cells.len(), 2);
}

#[test]
fn slidable_list_tile_follows_the_original() {
    // FFSlidableListTileClass.defaultProto 0xee7280, FFSlidableActionWidgetClass.defaultProto 0xeeaea8.
    let tile = Node::new(Kind::SlidableListTile);
    // A ListTile with Slidable on: its props are the ListTile's.
    assert_eq!((tile.props.text().as_str(), tile.props.list_tile().title.style.as_str()), ("Title", "Title Large"));
    assert_eq!((tile.props.label().as_str(), tile.props.list_tile().subtitle.style.as_str()), ("Subtitle", "Label Medium"));
    assert_eq!(*tile.props.fill(), ColorRef::theme("Secondary Background"));
    assert_eq!(tile.children.len(), 1);
    let action = &tile.children[0];
    assert_eq!((action.kind, action.props.text().as_str(), action.props.icon().as_str()), (Kind::SlidableActionWidget, "Delete", "delete_outline_rounded"));
    assert_eq!(*action.props.color(), ColorRef::theme("Error"));
    assert_eq!(tile.refusal(Kind::Text).as_deref(), Some("Add a SlidableActionWidget in the ListTile \"Slidable Properties\""));
    assert!(!Node::new(Kind::Column).can_take(Kind::SlidableActionWidget));
    // ListTileCodeGen 0x45ab84 and SlidableActionWidgetCodeGen 0x474864.
    let mut project = Project::blank("Slide");
    project.pages[0].root.children.push(tile.clone());
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("Slidable(\n") && source.contains("motion: const ScrollMotion(),") && source.contains("extentRatio: 0.25,"));
    assert!(source.contains("SlidableAction(\n") && source.contains("label: 'Delete',") && source.contains("backgroundColor: context.appColors.error,") && source.contains("icon: Icons.delete_outline_rounded,"));
    assert!(source.contains("onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },"));
    assert!(source.contains("child: Material(") && source.contains("color: Colors.transparent,") && source.contains("title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),"));
    assert!(source.contains("subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),") && balanced(&source));
    // The ListTile's own arguments (round19/code/ListTile.dart).
    assert!(source.contains("tileColor: context.appColors.secondaryBackground,") && source.contains("dense: false,") && source.contains("contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),"));
    let mut two = tile.clone();
    two.children.push(Node::new(Kind::SlidableActionWidget).on_tap(Action::NavigateBack));
    project.pages[0].root.children = vec![two];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("extentRatio: 0.5,") && source.contains("onPressed: (_) async {"));
}

#[test]
fn slidable_list_tile_rules_follow_the_original() {
    let mut project = Project::blank("Slide rules");
    let tile = Node::new(Kind::SlidableListTile);
    let (tile_id, only) = (tile.id, tile.children[0].id);
    project.pages[0].root.children.push(tile);
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test(&ctx, project);
    // deleteChild 0xba0ac8.
    app.selected = Some(only);
    app.delete_selected();
    assert!(app.root().unwrap().find(only).is_some());
    let extra = Node::new(Kind::SlidableActionWidget);
    let extra_id = extra.id;
    app.root_mut().unwrap().find_mut(tile_id).unwrap().children.push(extra);
    app.selected = Some(extra_id);
    app.delete_selected();
    assert!(app.root().unwrap().find(extra_id).is_none());
    // projectErrorsInternal 0x4df14c.
    assert!(!app.issues().iter().any(|i| i.1.contains("Slidable Actions")));
    app.root_mut().unwrap().find_mut(tile_id).unwrap().children.clear();
    assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "ListTile is slidable but has no Slidable Actions"));
    // Projects saved with the built-in action keep it as a child.
    let mut old = Project::blank("Old slide");
    let mut legacy = Node::new(Kind::SlidableListTile);
    legacy.children.clear();
    *legacy.props.icon_mut() = "archive".into();
    *legacy.props.color_mut() = ColorRef::theme("Primary");
    old.pages[0].root.children.push(legacy);
    crate::widget::slidable_list_tile::upgrade_slidable_tiles(&mut old);
    let upgraded = &old.pages[0].root.children[0];
    assert_eq!(upgraded.children.len(), 1);
    assert_eq!((upgraded.children[0].props.icon().as_str(), upgraded.children[0].props.color().clone()), ("archive", ColorRef::theme("Primary")));
    assert!(upgraded.props.icon().is_empty());
}

#[test]
fn child_widget_parameters_follow_the_original() {
    assert!(!VarType::ALL.contains(&VarType::ChildWidget));
    assert_eq!((VarType::ChildWidget.label(), VarType::ChildWidget.dart()), ("Child Widget", "Widget"));
    let mut project = Project::blank("Slots");
    let mut card = Component { id: crate::core::model::new_id(), name: "Card Shell".into(), root: Node::new(Kind::Column) };
    card.root.inspector.component_parameters.push(Variable::new("content", VarType::ChildWidget, ""));
    let mut slot = Node::new(Kind::ChildSlot);
    *slot.props.label_mut() = "content".into();
    card.root.children.push(slot);
    let card_id = card.id;
    project.components.push(card);
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test(&ctx, project);
    // addChildSlotPlaceholders 0x54fb74: the instance gets one slot per Child Widget parameter.
    let root = app.root().unwrap().id;
    app.add_component(card_id, Some((root, 0)));
    let instance = app.root().unwrap().children[0].clone();
    assert_eq!(instance.children.len(), 1);
    assert_eq!((instance.children[0].kind, instance.children[0].name.as_str()), (Kind::PlaceholderWidget, "content"));
    // ChildSlotCodeGen 0x430ae4 and childSlotFieldsCode 0xb81a3c.
    let component = widgets_component_file(&app.project, app.project.component(card_id).unwrap()).text;
    assert!(component.contains("final Widget? content;") && component.contains("widget.content ?? const SizedBox.shrink(),"));
    let page = widgets_page_file(&app.project, &app.project.pages[0]).text;
    assert!(page.contains("CardShell(content: const SizedBox.shrink())"));
    // _generateChildSlotParamsCode 0x188e10: a filled slot passes its widget.
    let slot_id = instance.children[0].id;
    app.root_mut().unwrap().find_mut(slot_id).unwrap().children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Inside".into()));
    let page = widgets_page_file(&app.project, &app.project.pages[0]).text;
    assert!(page.contains("CardShell(content: Text('Inside'"));
    assert!(balanced(&page));
    // childSlotDeleteMessage 0xba1710.
    app.selected = Some(slot_id);
    app.delete_selected();
    assert!(app.root().unwrap().find(slot_id).is_some());
    assert!(!app.issues().iter().any(|i| i.1.contains("no longer exists")));
    // _orphanedChildSlotErrors 0x13f546c.
    app.project.setup().components[0].root.inspector.component_parameters.clear();
    let issues = app.issues();
    assert!(issues.iter().any(|i| i.0 == 2 && i.1 == "Child Widget \"content\" references a parameter that no longer exists. Delete this node or re-add the parameter."));
    assert!(issues.iter().any(|i| i.0 == 2 && i.1 == "Component \"Card Shell\" on HomePage references child widget slot \"content\" that no longer exists."));
}

#[test]
fn page_view_exports_like_the_original_generator() {
    // PageViewCodeGen.internalGenerateCode 0x463644; colours from defaultProto 0xee8484.
    let mut view = Node::new(Kind::PageView);
    assert_eq!((view.props.page_view().active_color.clone(), view.props.page_view().inactive_color.clone()), (ColorRef::theme("Primary"), ColorRef::theme("Accent 1")));
    // A new PageView has Update Page on Swipe off (round14/pageview); on, pages rebuild.
    assert!(!view.props.page_view().update_on_swipe);
    view.props.page_view_mut().update_on_swipe = true;
    // Expansion Factor 1.0 on a new PageView (SlideEffect); above 1, ExpandingDotsEffect.
    assert_eq!(view.props.page_view().expansion_factor, 1.0);
    view.props.page_view_mut().expansion_factor = 3.0;
    let mut project = Project::blank("Pager");
    project.pages[0].root.children.push(view.clone());
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;"));
    assert!(source.contains("Container(\n") && source.contains("child: Stack(") && source.contains("PageView(\n"));
    assert!(source.contains(&format!("controller: _pageControllers['{}'] ??= PageController(initialPage: 0),", view.id)));
    assert!(source.contains("scrollDirection: Axis.horizontal,") && source.contains("onPageChanged: (_) => safeSetState(() {}),"));
    assert!(source.contains("smooth_page_indicator.SmoothPageIndicator(") && source.contains("count: 3,") && source.contains("smooth_page_indicator.ExpandingDotsEffect("));
    assert!(source.contains("dotColor: context.appColors.accent1,") && source.contains("activeDotColor: context.appColors.primary,") && source.contains("paintStyle: PaintingStyle.fill,"));
    assert!(balanced(&source));
    let mut swiping = view.clone();
    swiping.props.page_view_mut().allow_swipe = false;
    swiping.props.page_view_mut().show_indicator = false;
    swiping.props.page_view_mut().keep_alive = true;
    swiping.flows.push(crate::core::model::ActionFlow { trigger: Trigger::OnPageSwipe, actions: vec![Action::NavigateBack] });
    project.pages[0].root.children = vec![swiping];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("physics: const NeverScrollableScrollPhysics(),") && !source.contains("SmoothPageIndicator") && !source.contains("smooth_page_indicator.dart"));
    assert_eq!(source.matches("onPageChanged:").count(), 1);
    assert_eq!(source.matches("KeepAliveWidgetWrapper(").count(), 3);
    let mut sliding = view.clone();
    sliding.props.page_view_mut().expansion_factor = 1.0;
    project.pages[0].root.children = vec![sliding];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("smooth_page_indicator.SlideEffect(") && !source.contains("expansionFactor"));
    assert!(balanced(&source));
}

#[test]
fn scrollable_flex_widgets_export_like_the_original() {
    assert!(Node::new(Kind::Column).props.scroll().primary && !Node::new(Kind::Column).props.scroll().scrollable);
    let mut project = Project::blank("Scroll");
    let mut column = Node::new(Kind::Column);
    column.props.scroll_mut().scrollable = true;
    column.props.scroll_mut().primary = false;
    column.props.scroll_mut().physics = crate::core::model::ScrollPhysics::Bouncing;
    column.props.scroll_mut().intrinsic = true;
    column.children.push(Node::new(Kind::Text));
    let mut row = Node::new(Kind::Row);
    row.props.scroll_mut().scrollable = true;
    row.children.push(Node::new(Kind::Text));
    let mut flex = Node::new(Kind::Flex);
    flex.props.scroll_mut().scrollable = true;
    flex.props.scroll_mut().physics = crate::core::model::ScrollPhysics::Never;
    project.pages[0].root.children = vec![column, row, flex];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // generateInternalCodeFlex 0x4449f8.
    assert_eq!(source.matches("SingleChildScrollView(").count(), 3);
    assert!(source.contains("primary: false,") && source.contains("physics: const BouncingScrollPhysics(),") && source.contains("IntrinsicWidth(child:"));
    assert!(source.contains("scrollDirection: Axis.horizontal,") && source.contains("physics: const NeverScrollableScrollPhysics(),"));
    assert!(balanced(&source));
    // hasPrimaryScroll / hasPrimaryScrollDescendant (0x4ad9fc / 0x4ad5e0).
    let mut outer = Node::new(Kind::Column);
    outer.props.scroll_mut().scrollable = true;
    let mut inner = Node::new(Kind::Column);
    inner.props.scroll_mut().scrollable = true;
    outer.children.push(inner);
    let mut nested = Project::blank("Nested scroll");
    nested.pages[0].root.children.push(outer);
    let ctx = egui::Context::default();
    let app = crate::studio::FlowApp::for_test(&ctx, nested);
    assert!(app.issues().iter().any(|i| i.0 == 1 && i.1 == "Multiple primary scrollable widgets nested within each other. Typically only one should be set as primary."));
}

#[test]
fn scroll_to_exports_like_the_original_generator() {
    let mut project = Project::blank("Scroll to");
    let mut list = Node::new(Kind::ListView);
    list.children.push(Node::new(Kind::Text));
    let list_id = list.id.to_string();
    let mut call = crate::action::new_call(crate::action::def("scroll_to").unwrap());
    call.params.insert("widget".into(), list_id.clone());
    call.params.insert("value".into(), "0.5".into());
    call.params.insert("offset".into(), "20".into());
    call.params.insert("duration".into(), "300".into());
    call.params.insert("curve".into(), "Ease In Out".into());
    let button = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
    project.pages[0].root.children = vec![list, button];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // scrollToPercentageActionCode 0x1159d5c and scrollableControllerCode 0x445b04.
    assert!(source.contains(&format!("controller: _scrollControllers['{list_id}'] ??= ScrollController(),")));
    assert!(source.contains(&format!("await _scrollControllers['{list_id}']?.animateTo(")));
    assert!(source.contains(&format!("(_scrollControllers['{list_id}']!.position.maxScrollExtent * (0.5)) + (20.0),")));
    assert!(source.contains("duration: Duration(milliseconds: 300),") && source.contains("curve: Curves.easeInOut,"));
    let lines = |c: &crate::core::model::ActionCall| crate::action::dart_lines(c, &crate::export::codegen::Gen::new(&project)).join("\n");
    let mut bottom = call.clone();
    bottom.params.insert("value".into(), "1".into());
    bottom.params.insert("offset".into(), "0".into());
    bottom.params.insert("curve".into(), "Unset".into());
    assert!(lines(&bottom).contains(&format!("  _scrollControllers['{list_id}']!.position.maxScrollExtent,")) && lines(&bottom).contains("Curves.ease,"));
    let mut top = bottom.clone();
    top.params.insert("value".into(), "0".into());
    assert!(lines(&top).contains("  0,"));
    let mut pixels = bottom.clone();
    pixels.params.insert("mode".into(), "Pixels".into());
    pixels.params.insert("value".into(), "120".into());
    assert!(lines(&pixels).contains(&format!("(120.0).clamp(0.0, _scrollControllers['{list_id}']!.position.maxScrollExtent),")));
    let mut legacy = crate::core::model::ActionCall { kind: "scroll_to".into(), ..bottom.clone() };
    legacy.params = [("position".to_string(), "Bottom".to_string()), ("widget".to_string(), list_id.clone())].into_iter().collect();
    assert!(lines(&legacy).contains("maxScrollExtent,"));
    assert!(balanced(&source));
}

#[test]
fn scroll_to_index_exports_like_the_original_generator() {
    use crate::core::bindings::{Binding, Source};
    let mut project = Project::blank("Scroll to index");
    let mut items = crate::core::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
    items.is_list = true;
    project.app_state.push(items);
    let mut list = Node::new(Kind::ListView);
    list.children.push(Node::new(Kind::Text));
    *list.props.spacing_mut() = 8.0;
    let mut value = Binding::new(Source::AppState, "items");
    value.ty = Some(VarType::String);
    list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
    crate::widget::field::write(&mut list.props, "primary", crate::core::bindings::Input::literal(VarType::Boolean, "true"));
    crate::widget::field::write(&mut list.props, "reverse", crate::core::bindings::Input::literal(VarType::Boolean, "true"));
    let list_id = list.id.to_string();
    let mut call = crate::action::new_call(crate::action::def("scroll_to_index").unwrap());
    call.params.insert("widget".into(), list_id.clone());
    // A new action (FFScrollToIndex factory 0x11e12c0): alignment START, animated, 250 ms.
    assert_eq!((call.get("alignment"), call.get("animate"), call.get("duration"), call.get("index")), ("Start", "true", "250", "0"));
    call.params.insert("index".into(), "3".into());
    call.params.insert("alignment".into(), "Center".into());
    call.params.insert("animate".into(), "false".into());
    let button = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
    project.pages[0].root.children = vec![list.clone(), button];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // _generatePositionedListViewCode 0x45cb04 and scrollableStateCode 0x496b58.
    assert!(source.contains("return ScrollablePositionedList.separated("));
    assert!(source.contains(&format!("itemScrollController: _itemScrollControllers['{list_id}'] ??= ItemScrollController(),")));
    assert!(source.contains(&format!("itemPositionsListener: _itemPositionsListeners['{list_id}'] ??= ItemPositionsListener.create(),")));
    assert!(source.contains("final Map<String, ItemScrollController> _itemScrollControllers = {};"));
    assert!(source.contains("separatorBuilder: (_, __) => SizedBox(height: 8.0),") && source.contains("reverse: true,") && !source.contains("primary: true,"));
    // scrollToIndexActionCode 0x1159960: jumpTo unless animated; Center aligns at 0.5.
    assert!(source.contains(&format!("if (_itemScrollControllers['{list_id}']?.isAttached ?? false) {{ _itemScrollControllers['{list_id}']!.jumpTo(index: 3, alignment: 0.5); }}")));
    let lines = |c: &crate::core::model::ActionCall| crate::action::dart_lines(c, &crate::export::codegen::Gen::new(&project)).join("\n");
    let mut animated = call.clone();
    animated.params.insert("animate".into(), "true".into());
    animated.params.insert("alignment".into(), "Start".into());
    animated.params.insert("duration".into(), "250".into());
    animated.params.insert("curve".into(), "Bounce Out".into());
    let text = lines(&animated);
    assert!(text.contains(&format!("  await _itemScrollControllers['{list_id}']!.scrollTo(")) && text.contains("    alignment: 0.0,"));
    assert!(text.contains("    duration: Duration(milliseconds: 250),") && text.contains("    curve: Curves.bounceOut,"));
    assert!(balanced(&source));
    // A list that isn't moved by Scroll To Index stays a ListView.
    let mut plain = project.clone();
    plain.pages[0].root.children.truncate(1);
    assert!(!widgets_page_file(&plain, &plain.pages[0]).text.contains("ScrollablePositionedList"));
}

#[test]
fn reorderable_lists_export_like_the_original_generator() {
    use crate::core::bindings::{Binding, Source};
    use crate::core::model::DragHandle;
    let mut project = Project::blank("Reorder");
    let mut items = crate::core::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
    items.is_list = true;
    project.app_state.push(items);
    let grip = Component { id: crate::core::model::new_id(), name: "Grip".into(), root: Node::new(Kind::Container) };
    let grip_id = grip.id;
    project.components.push(grip);
    let list = |handle: DragHandle, start_at_end: bool| {
        let mut list = Node::new(Kind::ListView);
        list.children.push(Node::new(Kind::Text));
        let mut value = Binding::new(Source::AppState, "items");
        value.ty = Some(VarType::String);
        list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
        *list.props.list_view_mut() = crate::core::model::ListViewSettings { reorderable: true, drag_handle: handle, drag_component: grip_id, start_at_end, ..Default::default() };
        list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: vec![Action::NavigateBack] });
        list
    };
    let default = list(DragHandle::Default, false);
    let whole = list(DragHandle::EntireItem, true);
    let custom = list(DragHandle::Custom, false);
    let template = whole.children[0].id;
    let (whole_id, default_template) = (whole.id, default.children[0].id);
    project.pages[0].root.children = vec![default, whole, custom];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // ListViewCodeGen.internalGenerateCode 0x45b400.
    assert_eq!(source.matches("return ReorderableListView.builder(").count(), 3);
    assert_eq!(source.matches("proxyDecorator: (Widget child, int index, Animation<double> animation) => Material(color: Colors.transparent, child: child),").count(), 3);
    assert_eq!(source.matches("buildDefaultDragHandles: false,").count(), 2);
    assert_eq!(source.matches("onReorder: (int reorderableOldIndex, int reorderableNewIndex) async {").count(), 3);
    // internalGeneratedChildCode 0x423b5c.
    assert!(source.contains(&format!("key: ValueKey(\"{default_template}\" + '_' + itemIndex.toString()),")) && source.contains("return Container("));
    assert!(source.contains("return MouseRegion(") && source.contains(&format!("key: ValueKey(\"{template}\" + '_' + itemIndex.toString()),")));
    assert!(source.contains("return Stack(") && source.contains("alignment: AlignmentDirectional.centerEnd,") && source.contains("child: Grip(),"));
    // wrapInStartAtEnd 0x45c628.
    assert!(source.contains(&format!("if (true && !(_startAtEndApplied['{whole_id}'] ?? false) && (_scrollControllers['{whole_id}']?.hasClients ?? false)) {{")));
    assert!(source.contains(&format!("scrollController: _scrollControllers['{whole_id}'] ??= ScrollController(),")));
    assert!(source.contains("final Map<String, bool> _startAtEndApplied = {};"));
    // 0x45bb00: `primary: false,` unless Primary is on; onReorder is the last argument.
    assert_eq!(source.matches("primary: false,").count(), 3);
    let reorder = source.find("onReorder: (int reorderableOldIndex").unwrap();
    assert!(source.find("itemBuilder: (context, itemIndex) {").unwrap() < reorder);
    assert!(balanced(&source));
    // A reorderable list is never a positioned list (scrollTargetSupportsItemBranch 0x4094d0),
    // nor a target Scroll To Index may pick (_supportsScrollToIndex 0xbfd8e4).
    let reorderable = project.pages[0].root.children[0].clone();
    assert!(!crate::action::supports_item_branch(&reorderable) && !crate::action::can_scroll_to_index(&project, &reorderable));
    let mut free = reorderable.clone();
    free.props.list_view_mut().reorderable = false;
    assert!(crate::action::can_scroll_to_index(&project, &free));
    free.props.list_view_mut().start_at_end = true;
    assert!(!crate::action::can_scroll_to_index(&project, &free));
    // A plain list that starts at its end gets a controller and the same jump.
    let mut log = Node::new(Kind::ListView);
    log.children.push(Node::new(Kind::Text));
    log.props.list_view_mut().start_at_end = true;
    let log_id = log.id;
    project.pages[0].root.children = vec![log];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains(&format!("controller: _scrollControllers['{log_id}'] ??= ScrollController(),")) && source.contains(&format!("_scrollControllers['{log_id}']!.jumpTo(_scrollControllers['{log_id}']!.position.maxScrollExtent);")));
    assert!(balanced(&source));
}

#[test]
fn blur_hash_images_export_an_octo_image_placeholder() {
    // right/strips/image "Use Blur Hash" and the App's placeholder template.
    let mut project = Project::blank("Blur");
    let mut image = Node::new(Kind::Image);
    *image.props.image_path_mut() = "https://example.com/a.png".into();
    image.props.spec.insert("blur_hash".into(), "true".into());
    image.props.spec.insert("blur_hash_string".into(), "LEHV6nWB2yk8".into());
    project.pages[0].root.children = vec![image];
    let text = widgets_page_file(&project, &project.pages[0]).text;
    assert!(text.contains("OctoImage(placeholderBuilder: (context) => 'LEHV6nWB2yk8'.length < 6 ? const SizedBox.shrink() : SizedBox.expand(child: Image(image: BlurHashImage('LEHV6nWB2yk8'), fit: BoxFit.cover)), image: NetworkImage('https://example.com/a.png')"), "{text}");
    assert!(!text.contains("Image.network('https://example.com/a.png'"));
    assert!(crate::widget::image::uses_blur_hash(&project));
}

#[test]
fn list_separators_and_padding_follow_the_original_generator() {
    use crate::core::model::SeparatorType;
    let mut project = Project::blank("Separators");
    let divider = Component { id: crate::core::model::new_id(), name: "ItemDivider".into(), root: Node::new(Kind::Container) };
    let divider_id = divider.id;
    project.components.push(divider);
    let list = |configure: &dyn Fn(&mut crate::core::model::ListViewSettings)| {
        let mut list = Node::new(Kind::ListView);
        list.children = vec![Node::new(Kind::Text), Node::new(Kind::Text)];
        *list.props.spacing_mut() = 8.0;
        configure(list.props.list_view_mut());
        list
    };
    let source = |project: &Project, list: Node| {
        let mut project = project.clone();
        project.pages[0].root.children = vec![list];
        widgets_page_file(&project, &project.pages[0]).text
    };
    // 0x45bbd4: Apply to Start & End pads the list's axis with the spacing.
    let both = source(&project, list(&|lv| lv.apply_to_start_end = true));
    assert!(both.contains("padding: EdgeInsets.symmetric(vertical: 8.0),") && both.contains("].divide(SizedBox(height: 8.0)),"));
    let mut horizontal = list(&|lv| lv.apply_to_start_end = true);
    crate::widget::field::write(&mut horizontal.props, "scrollDirection", crate::core::bindings::Input::literal(VarType::String, "horizontal"));
    let across = source(&project, horizontal);
    assert!(across.contains("padding: EdgeInsets.symmetric(horizontal: 8.0),") && across.contains("].divide(SizedBox(width: 8.0)),"));
    // 0x45bc7c: otherwise Start / End Spacing, on the list's axis.
    let ends = source(&project, list(&|lv| { lv.start_spacing = Some(16.0); lv.end_spacing = Some(24.0); }));
    assert!(ends.contains("padding: EdgeInsets.fromLTRB(0, 16.0, 0, 24.0),"));
    assert!(source(&project, list(&|_| {})).contains("padding: EdgeInsets.zero,"));
    // _generateSeparatorComponentCode 0x45e210: the component in a SizedBox, instead of the spacing.
    let component = source(&project, list(&|lv| { lv.separator = SeparatorType::Component; lv.separator_component = divider_id; lv.separator_height = Some(12.0); lv.apply_to_start_end = true; }));
    assert!(component.contains("].divide(SizedBox(width: null, height: 12.0, child: ItemDivider())),"));
    assert!(component.contains("padding: EdgeInsets.zero,"));
    assert!(balanced(&component));
    // ListViewCodeGen.projectErrorsInternal 0x4df278: only for lists that aren't reorderable.
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    let mut errors = project.clone();
    errors.pages[0].root.children = vec![list(&|lv| lv.separator = SeparatorType::Component)];
    app.open_project(errors.clone(), None);
    assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "List View separator requires a component to be selected."));
    errors.pages[0].root.children[0].props.list_view_mut().separator_component = 7;
    app.open_project(errors.clone(), None);
    assert!(app.issues().iter().any(|i| i.1 == "ListView's separator is set to a non-existent component."));
    errors.pages[0].root.children[0].props.list_view_mut().reorderable = true;
    app.open_project(errors, None);
    assert!(!app.issues().iter().any(|i| i.1.contains("separator")));
}

#[test]
fn list_scroll_triggers_export_like_the_original_generator() {
    let mut project = Project::blank("Scroll triggers");
    let mut list = Node::new(Kind::ListView);
    list.children.push(Node::new(Kind::Text));
    list.props.list_view_mut().start_at_end = true;
    let end = Action::ShowSnackBar { message: "end".into(), millis: 4000 };
    list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: vec![end.clone()] });
    list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToStart, actions: vec![end.clone()] });
    list.flows.push(ActionFlow { trigger: Trigger::OnScrollDirectionChanged, actions: vec![end] });
    let id = list.id;
    assert!(crate::editor::property::inspector::triggers(&list).contains(&Trigger::OnScrolledToEnd));
    project.pages[0].root.children = vec![list];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // _wrapInScrollNotificationListener 0x45d174, around the Start at End wrapper.
    let listener = source.find("NotificationListener<ScrollNotification>(").unwrap();
    assert!(listener < source.find("WidgetsBinding.instance.addPostFrameCallback").unwrap());
    assert!(source.contains("notification is ScrollEndNotification && notification.depth == 0 && notification.metrics.maxScrollExtent > 0 && notification.metrics.extentAfter <= 50.0 && notification.metrics.extentAfter <= notification.metrics.extentBefore"));
    assert!(source.contains("notification.metrics.extentBefore <= 50.0 && notification.metrics.extentBefore < notification.metrics.extentAfter"));
    assert!(source.contains(&format!("notification.direction != ScrollDirection.idle && notification.direction != _scrollLastDirections['{id}']) {{")));
    assert!(source.contains(&format!("_scrollLastDirections['{id}'] = notification.direction;")));
    assert_eq!(source.matches("(() async {").count(), 3);
    assert!(source.contains("return false;") && source.contains("final Map<String, ScrollDirection> _scrollLastDirections = {};"));
    assert!(source.contains("import 'package:flutter/rendering.dart';") && source.contains("import '/core/list_scroll_direction.dart';"));
    assert!(balanced(&source));
}

#[test]
fn list_action_inputs_follow_the_original() {
    use crate::core::bindings::{Binding, Source};
    let mut project = Project::blank("Action inputs");
    let mut items = crate::core::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
    items.is_list = true;
    project.app_state.push(items);
    let mut list = Node::new(Kind::ListView);
    list.children.push(Node::new(Kind::Text));
    let mut value = Binding::new(Source::AppState, "items");
    value.ty = Some(VarType::String);
    list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
    list.props.list_view_mut().reorderable = true;
    // hierarchyItems 0x11ef2a0 / displayName 0x111d8dc / generateBaseVariableCode 0x110a230.
    assert_eq!(crate::action::action_inputs(&list, Trigger::OnReorder), vec![("Reorderable ListView", "Old Index", "reorderableOldIndex"), ("Reorderable ListView", "New Index", "reorderableNewIndex")]);
    assert_eq!(crate::action::action_inputs(&list, Trigger::OnScrolledToEnd).len(), 2);
    assert!(crate::action::action_inputs(&list, Trigger::OnTap).is_empty());
    list.flows.push(ActionFlow { trigger: Trigger::OnReorder, actions: vec![Action::ShowSnackBar { message: "Moved {{reorderableOldIndex}} to {{reorderableNewIndex}}".into(), millis: 4000 }] });
    list.flows.push(ActionFlow { trigger: Trigger::OnScrolledToEnd, actions: vec![Action::ShowSnackBar { message: "At {{scrollPixels}}".into(), millis: 4000 }] });
    assert!(crate::action::action_input_errors(&list).is_empty());
    assert_eq!(crate::action::action_inputs(&list, Trigger::OnScrollDirectionChanged), vec![("List View", "Scroll Direction", "scrollDirection")]);
    let mut direction = Node::new(Kind::ListView);
    direction.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "{{scrollDirection}}".into(), millis: 4000 }] });
    assert_eq!(crate::action::action_input_errors(&direction), vec!["Scroll direction is only available for the On Scroll Direction Changed trigger"]);
    direction.flows[0].trigger = Trigger::OnScrollDirectionChanged;
    assert!(crate::action::action_input_errors(&direction).is_empty());
    let mut direction_project = Project::blank("Direction");
    direction_project.pages[0].root.children = vec![direction];
    let direction_source = widgets_page_file(&direction_project, &direction_project.pages[0]).text;
    assert!(direction_source.contains("final scrollDirection = notification.direction.listScrollDirection;"));
    assert!(all_files(&direction_project).iter().any(|f| f.path == "lib/core/list_scroll_direction.dart"));
    project.pages[0].root.children = vec![list.clone()];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("Moved ${reorderableOldIndex} to ${reorderableNewIndex}"));
    assert!(source.contains("final scrollPixels = notification.metrics.pixels;") && source.contains("At ${scrollPixels}"));
    assert!(balanced(&source));
    // baseVariableErrorMessage 0x23f1868.
    let mut wrong = list.clone();
    wrong.flows[1].actions = wrong.flows[0].actions.clone();
    assert_eq!(crate::action::action_input_errors(&wrong), vec!["Action input not valid for the current trigger type"]);
    wrong.props.list_view_mut().reorderable = false;
    assert!(crate::action::action_input_errors(&wrong).contains(&"ListView must be reorderable to use this action input"));
    let mut tap = Node::new(Kind::Button);
    tap.flows.push(ActionFlow { trigger: Trigger::OnTap, actions: vec![Action::ShowSnackBar { message: "{{scrollMaxExtent}}".into(), millis: 4000 }] });
    assert_eq!(crate::action::action_input_errors(&tap), vec!["Scroll properties are only available for the On Scrolled To End and On Scrolled To Start triggers"]);
}

#[test]
fn list_values_are_widget_state_like_the_original() {
    use crate::core::bindings::{Binding, Source};
    let mut project = Project::blank("List values");
    let mut items = crate::core::model::Variable::new("items", VarType::String, "[\"A\",\"B\"]");
    items.is_list = true;
    project.app_state.push(items);
    let mut list = Node::new(Kind::ListView);
    list.children.push(Node::new(Kind::Text));
    let mut value = Binding::new(Source::AppState, "items");
    value.ty = Some(VarType::String);
    list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(value), max_items: 0 });
    let id = list.id;
    // stateVariables 0x4907fc.
    let mut choices = vec![];
    crate::editor::data::variable_sources::extend_widget_choices(Some(&list), &mut choices);
    let names: Vec<String> = choices.iter().filter(|c| c.binding.page == Some(id)).map(|c| c.binding.name.clone()).collect();
    assert_eq!(names.len(), 6);
    assert!(names.contains(&format!("{id}:_FirstVisibleIndex_")) && names.contains(&format!("{id}:_ScrollOffset_")));
    let bound = |state: &str| {
        let mut text = Node::new(Kind::Text);
        let mut binding = Binding::new(Source::WidgetState, &format!("{id}:{state}"));
        binding.ty = Some(VarType::String);
        binding.operation = "To String".into();
        text.props.bindings.insert("text".into(), binding);
        text
    };
    // Reading the visible items makes the list positioned, with the item positions listener (0x45c818).
    project.pages[0].root.children = vec![list.clone(), bound("_FirstVisibleIndex_")];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("return ScrollablePositionedList.separated("));
    assert!(source.contains(&format!("(_itemPositionsListeners['{id}'] ??= ItemPositionsListener.create()).itemPositions.addListener(() {{")));
    assert!(source.contains("final indexes = positions.map((position) => position.index).toList()..sort();"));
    assert!(source.contains("final Map<String, int> _firstVisibleIndexes = {};") && source.contains(&format!("(_firstVisibleIndexes['{id}'] ?? 0)")));
    assert!(balanced(&source));
    // Reading the scroll offset keeps a ListView, with the metrics listener (0x45cfc0) and the update blocks (0x45d344).
    project.pages[0].root.children = vec![list.clone(), bound("_ScrollOffset_"), bound("_FirstVisibleIndex_")];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(!source.contains("ScrollablePositionedList") && source.contains("NotificationListener<ScrollMetricsNotification>("));
    assert!(source.contains("if (notification is ScrollUpdateNotification && notification.depth == 0) {"));
    assert!(source.contains(&format!("_scrollOffsetsRebuilt['{id}'] = _scrollOffsets['{id}'] ?? 0.0;")));
    assert!(balanced(&source));
    // Reading the direction (0x45d454).
    project.pages[0].root.children = vec![list, bound("_ScrollDirection_")];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains(&format!("safeSetState(() => _scrollDirections['{id}'] = notification.direction.listScrollDirection);")));
    assert!(source.contains("import '/core/list_scroll_direction.dart';") && source.contains("final Map<String, ListScrollDirection> _scrollDirections = {};"));
    assert!(balanced(&source));
}

#[test]
fn data_table_rows_can_be_generated_from_a_list() {
    use crate::core::bindings::{Binding, Source};
    let mut project = Project::blank("Table rows");
    let mut people = crate::core::model::Variable::new("people", VarType::String, "[\"Ada\",\"Grace\",\"Linus\"]");
    people.is_list = true;
    project.app_state.push(people);
    let mut table = Node::new(Kind::PaginatedDataTable);
    assert!(crate::editor::property::inspector::dynamic_configurable(&table));
    let mut value = Binding::new(Source::AppState, "people");
    value.ty = Some(VarType::String);
    table.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "person".into(), value: Some(value), max_items: 0 });
    // The first cell shows the row's item.
    let cell_text = table.children.iter().position(|c| c.kind == Kind::Column || c.kind == Kind::Text).unwrap_or(3);
    let mut item = Binding::new(Source::DynamicItem, "person");
    item.page = Some(table.id);
    item.ty = Some(VarType::String);
    table.children[cell_text].walk_mut(&mut |n| if n.kind == Kind::Text { n.props.bindings.insert("text".into(), item.clone()); });
    project.pages[0].root.children = vec![table.clone()];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // PaginatedDataTableCodeGen 0x464bc0: `data: <list>` and the item / index names.
    assert!(source.contains("data: ((people) as List? ?? const []),"));
    assert!(source.contains("dataRowBuilder: (person, personIndex, selected, onSelectChanged) => DataRow("));
    assert!(source.contains("color: WidgetStateProperty.all(personIndex % 2 == 0 ?"));
    assert!(balanced(&source));
    // paginatedDataTableErrors 0x4e058c: rows generated, so no row error; the controller is disposed.
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test(&ctx, project.clone());
    assert!(!app.issues().iter().any(|i| i.1 == "Data Table rows must be generated dynamically."));
    // Opening a project rebuilds missing headers (upgrade_data_tables), so remove them after.
    let table_node = &mut app.project.setup().pages[0].root.children[0];
    table_node.inspector.dynamic = None;
    table_node.children.retain(|c| c.kind != Kind::DataTableHeader);
    let issues: Vec<String> = app.issues().into_iter().filter(|i| i.0 == 2).map(|i| i.1).collect();
    for expected in ["Data Table must have at least 1 header.", "Data Table rows must be generated dynamically.", "Column headers and data are not properly set in Data Table."] {
        assert!(issues.iter().any(|i| i == expected), "missing {expected}");
    }
    assert!(source.contains("for (final controller in _dataTableControllers.values) { controller.dispose(); }"));
    // The table keeps its headers and cells; it isn't expanded like a list.
    let rt = crate::render::Runtime::default();
    assert!(crate::editor::property::inspector::expand_dynamic(&table, &project, &rt).is_none());
}

#[test]
fn data_table_values_are_widget_state_like_the_original() {
    let mut project = Project::blank("Table values");
    let table = Node::new(Kind::PaginatedDataTable);
    let id = table.id;
    let mut choices = vec![];
    crate::editor::data::variable_sources::extend_widget_choices(Some(&table), &mut choices);
    // stateVariables 0x490ffc.
    let names: Vec<String> = choices.iter().filter(|c| c.binding.page == Some(id)).map(|c| c.binding.name.clone()).collect();
    assert_eq!(names, ["_SelectedIndexes_", "_SortColumnIndex_", "_SortedAscending_", "_RowsPerPage_"].map(|s| format!("{id}:{s}")));
    let selected = choices.iter().find(|c| c.binding.name.ends_with("_SelectedIndexes_")).unwrap();
    assert!(selected.is_list && selected.binding.ty == Some(VarType::Integer));
    let mut text = Node::new(Kind::Text);
    let mut binding = selected.binding.clone();
    binding.name = format!("{id}:_RowsPerPage_");
    text.props.bindings.insert("text".into(), binding);
    project.pages[0].root.children = vec![table, text];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    // stateVarCode 0x3ebac0.
    assert!(source.contains(&format!("_dataTableControllers['{id}']?.rowsPerPage ?? 0")));
    assert!(crate::editor::data::variable_sources::dart(&selected.binding, &project).contains(".selectedRows.toList()"));
}

#[test]
fn data_table_action_follows_the_original_generator() {
    let mut project = Project::blank("Table action");
    let table = Node::new(Kind::PaginatedDataTable);
    let id = table.id.to_string();
    project.pages[0].root.children = vec![table];
    let mut call = crate::action::new_call(crate::action::def("data_table").unwrap());
    // initializeAction 0x11df9d8: Control Page, Next.
    assert_eq!((call.get("type"), call.get("action")), ("Control Page", "Next Page"));
    call.params.insert("widget".into(), id.clone());
    let lines = |c: &crate::core::model::ActionCall| crate::action::dart_lines(c, &crate::export::codegen::Gen::new(&project)).join("\n");
    // createDataTableActionCode 0x1146208.
    assert_eq!(lines(&call), format!("_dataTableControllers['{id}']?.paginatorController.goToNextPage();"));
    let mut page = call.clone();
    page.params.insert("action".into(), "Page With Row".into());
    page.params.insert("row".into(), "12".into());
    assert_eq!(lines(&page), format!("_dataTableControllers['{id}']?.paginatorController.goToPageWithRow(12);"));
    let mut sort = call.clone();
    sort.params.insert("type".into(), "Update Sorting".into());
    sort.params.insert("column".into(), "2".into());
    sort.params.insert("ascending".into(), "false".into());
    assert_eq!(lines(&sort), format!("_dataTableControllers['{id}']?.updateSort(columnIndex: 2, ascending: false,);"));
    let mut rows = call.clone();
    rows.params.insert("type".into(), "Update Rows Per Page".into());
    // dataTableActionErrors 0x11b99a0.
    assert!(crate::action::problems(&Action::Do(rows.clone()), &project).contains(&"Rows per page in update Data Table action improperly set.".to_string()));
    rows.params.insert("rows".into(), "25".into());
    assert_eq!(lines(&rows), format!("_dataTableControllers['{id}']?.paginatorController.setRowsPerPage(25);"));
    let mut missing = call.clone();
    missing.params.insert("widget".into(), "9".into());
    assert!(lines(&missing).is_empty());
    assert!(crate::action::problems(&Action::Do(missing), &project)[0].starts_with("Data Table action for {owner} is trying to update a data table that doesn't exist or is dynamic."));
}

#[test]
fn generated_lists_that_shrink_wrap_get_the_optimisation_hint() {
    use crate::core::bindings::{Binding, Source};
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    let mut project = Project::blank("Hint");
    let mut list = Node::new(Kind::ListView);
    list.name = "People".into();
    list.children.push(Node::new(Kind::Text));
    list.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(Binding::new(Source::AppState, "items")), max_items: 0 });
    project.pages[0].root.children = vec![list.clone()];
    app.open_project(project.clone(), None);
    // ListViewCodeGen.projectErrorsInternal 0x4df278 (listViewShrinkWrap).
    assert!(app.issues().iter().any(|i| i.0 == 0 && i.1 == "Go to People."));
    crate::widget::field::write(&mut project.pages[0].root.children[0].props, "shrinkWrap", crate::core::bindings::Input::literal(VarType::Boolean, "false"));
    app.open_project(project, None);
    assert!(!app.issues().iter().any(|i| i.1 == "Go to People."));
}

#[test]
fn list_view_settings_report_the_original_errors() {
    use crate::core::model::DragHandle;
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    let mut project = Project::blank("List errors");
    let mut list = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
    *list.props.list_view_mut() = crate::core::model::ListViewSettings { reorderable: true, drag_handle: DragHandle::Custom, drag_component: 0, start_at_end: true, ..Default::default() };
    list.inspector.backend = Some(crate::editor::property::inspector::BackendQuery { infinite_scroll: true, ..Default::default() });
    project.pages[0].root.children = vec![list.clone()];
    app.open_project(project.clone(), None);
    let issues: Vec<String> = app.issues().into_iter().filter(|i| i.0 == 2).map(|i| i.1).collect();
    for expected in ["Reorderable List View cannot use Infinite Scrolling.", "Start at End isn't supported on infinite-scrolling lists.", "Reorderable List View must have dynamic children.", "Custom drag handle requires a component to be selected."] {
        assert!(issues.iter().any(|i| i == expected), "missing {expected}");
    }
    project.pages[0].root.children[0].props.list_view_mut().drag_component = 42;
    app.open_project(project.clone(), None);
    assert!(app.issues().iter().any(|i| i.1 == "ListView's drag handle is set to a non-existent component."));
    // The ListView gets "On Reorder" once it is reorderable.
    assert!(crate::editor::property::inspector::triggers(&project.pages[0].root.children[0]).contains(&Trigger::OnReorder));
    assert!(!crate::editor::property::inspector::triggers(&Node::new(Kind::ListView)).contains(&Trigger::OnReorder));
    // Scroll To Index errors on such a list (0x11cc2bc).
    let mut call = crate::action::new_call(crate::action::def("scroll_to_index").unwrap());
    call.params.insert("widget".into(), list.id.to_string());
    let mut plain = project.clone();
    plain.pages[0].root.children[0].inspector.backend = None;
    plain.pages[0].root.children[0].inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "items")), max_items: 0 });
    assert_eq!(crate::action::scroll_to_index_error(&call, &plain, &plain.pages[0].root), Some("Scroll To Index isn't supported on reorderable lists."));
    plain.pages[0].root.children[0].props.list_view_mut().reorderable = false;
    assert_eq!(crate::action::scroll_to_index_error(&call, &plain, &plain.pages[0].root), Some("A list can't use both Start at End and Scroll To Index."));
    plain.pages[0].root.children.push(Node::new(Kind::Button).on_tap(Action::Do(call)));
    assert_eq!(crate::action::index_scroll_host(&plain, list.id).as_deref(), Some(plain.pages[0].root.children[1].display_name().as_str()));
}

#[test]
fn scroll_to_index_reports_the_original_errors() {
    let ctx = egui::Context::default();
    let mut app = crate::studio::FlowApp::for_test_sample(&ctx);
    let mut project = Project::blank("Index errors");
    let list = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
    let mut call = crate::action::new_call(crate::action::def("scroll_to_index").unwrap());
    let button = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
    project.pages[0].root.children = vec![list.clone(), button];
    app.open_project(project.clone(), None);
    assert!(app.issues().iter().any(|i| i.0 == 2 && i.1 == "Scroll To Index action improperly set."));
    call.params.insert("widget".into(), list.id.to_string());
    project.pages[0].root.children[1] = Node::new(Kind::Button).on_tap(Action::Do(call.clone()));
    app.open_project(project.clone(), None);
    assert!(app.issues().iter().any(|i| i.1 == "Scroll To Index requires a dynamic (generated) list."));
    let mut scroll = crate::action::new_call(crate::action::def("scroll_to").unwrap());
    scroll.params.insert("widget".into(), list.id.to_string());
    project.pages[0].root.children[0].inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "item".into(), value: Some(crate::core::bindings::Binding::new(crate::core::bindings::Source::AppState, "items")), max_items: 0 });
    project.pages[0].root.children.push(Node::new(Kind::Button).on_tap(Action::Do(scroll)));
    app.open_project(project, None);
    assert!(app.issues().iter().any(|i| i.1 == "A list can't use both Scroll To and Scroll To Index."));
}

#[test]
fn carousel_exports_like_the_original_generator() {
    // FFCarouselClass.defaultProto 0xee1010 and CarouselCodeGen.internalGenerateCode 0x422410.
    let carousel = Node::new(Kind::Carousel);
    let c = carousel.props.carousel();
    assert_eq!((c.initial_index, c.loop_items, c.center_items, c.auto_play, c.replay), (1, true, false, false, false));
    assert_eq!((c.auto_play_duration_ms, c.auto_play_delay_ms, c.vertical), (800, 4000, false));
    let mut project = Project::blank("Slides");
    project.pages[0].root.children.push(carousel.clone());
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("Container(\n") && source.contains("child: CarouselSlider("));
    assert!(source.contains(&format!("carouselController: _carouselControllers['{}'] ??= CarouselSliderController(),", carousel.id)));
    assert!(source.contains("initialPage: 1,") && source.contains("disableCenter: true,") && source.contains("enlargeCenterPage: true,"));
    assert!(source.contains("enableInfiniteScroll: true,") && source.contains("scrollDirection: Axis.horizontal,") && source.contains("autoPlay: false,"));
    assert!(!source.contains("autoPlayInterval") && balanced(&source));
    let mut auto = carousel.clone();
    auto.props.carousel_mut().auto_play = true;
    auto.props.carousel_mut().shrink_factor = 0.0;
    project.pages[0].root.children = vec![auto];
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("autoPlayAnimationDuration: Duration(milliseconds: 800), autoPlayInterval: Duration(milliseconds: (800 + 4000)), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: true,"));
    assert!(source.contains("enlargeCenterPage: false,") && balanced(&source));
}

#[test]
fn page_view_and_carousel_pages_follow_the_original() {
    for kind in [Kind::PageView, Kind::Carousel] {
        let view = Node::new(kind);
        assert_eq!(view.children.len(), 3);
        // A PageView's pages hold a Column; a Carousel's a photo (WidgetsTest capture).
        let inside = if kind == Kind::Carousel { Kind::Image } else { Kind::Column };
        assert!(view.children.iter().all(|page| page.kind == Kind::PlaceholderWidget && page.children.len() == 1 && page.children[0].kind == inside));
        let mut project = Project::blank("Pages");
        let mut single = view.clone();
        single.children.truncate(1);
        let (view_id, only) = (single.id, single.children[0].id);
        project.pages[0].root.children.push(single);
        let source = widgets_page_file(&project, &project.pages[0]).text;
        assert!(balanced(&source));
        let ctx = egui::Context::default();
        let mut app = crate::studio::FlowApp::for_test(&ctx, project);
        app.selected = Some(only);
        app.delete_selected();
        assert!(app.root().unwrap().find(only).is_some(), "{kind:?} kept its only page");
        app.root_mut().unwrap().find_mut(view_id).unwrap().children.push(default_page());
        app.selected = Some(only);
        app.delete_selected();
        assert!(app.root().unwrap().find(only).is_none());
    }
}

fn default_page() -> Node {
    crate::widget::tab_bar::default_tab_page()
}

#[test]
fn saved_tab_bars_become_tabs_and_pages() {
    let mut project = Project::blank("Old tabs");
    let mut bar = Node::new(Kind::TabBar);
    bar.children = vec![Node::new(Kind::Text), Node::new(Kind::Image)];
    *bar.props.options_mut() = vec!["First".into(), "Second".into(), "Third".into()];
    project.pages[0].root.children.push(bar);
    crate::widget::tab_bar::upgrade_tab_bars(&mut project);
    let bar = &project.pages[0].root.children[0];
    let (tabs, pages) = crate::core::model::tab_bar_parts(bar);
    assert_eq!(tabs.iter().map(|t| t.props.text().as_str()).collect::<Vec<_>>(), ["First", "Second", "Third"]);
    assert_eq!(pages.iter().map(|p| p.children[0].kind).collect::<Vec<_>>(), [Kind::Text, Kind::Image, Kind::Column]);
    assert!(bar.props.options().is_empty());
}

#[test]
fn saved_rich_text_spans_become_span_widgets() {
    let mut project = Project::blank("Old");
    let mut rich = Node::new(Kind::RichText);
    rich.children.clear();
    *rich.props.options_mut() = vec!["Hello ".into(), "World".into()];
    *rich.props.color_mut() = ColorRef::theme("Primary");
    project.pages[0].root.children.push(rich);
    crate::widget::rich_text::upgrade_spans(&mut project);
    let rich = &project.pages[0].root.children[0];
    assert!(rich.props.options().is_empty() && *rich.props.color() == ColorRef::None);
    assert_eq!(rich.children.len(), 2);
    assert!(!rich.children[0].props.bold() && rich.children[1].props.bold());
    assert_eq!(*rich.children[1].props.color(), ColorRef::theme("Primary"));
}

#[test]
fn empty_spaced_layout_exports_a_typed_widget_list() {
    let mut project = Project::blank("Empty");
    *project.pages[0].root.props.spacing_mut() = 8.0;
    let source = widgets_page_file(&project, &project.pages[0]).text;
    assert!(source.contains("children: <Widget>["));
    assert!(source.contains("].divide(SizedBox(height: 8.0))"));
}

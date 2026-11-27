# module/build/src/widget/export_tests.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 49 — `let rich = Node::new(Kind::RichText);`

```text
Default proto 0xee9eb4: seven RichTextSpan children made by _createFFText 0xeea46c.
```

## ligne 60 — `assert!(rich.can_take(Kind::RichTextSpan) && !rich.can_take(Kind::Text));`

```text
shouldAddChildInternal 0xb9e500, shouldBeAdded 0xc8d4ac and allowedParents 0x121c778.
```

## ligne 77 — `assert!(source.contains("import 'package:flutter/gestures.dart';"));`

```text
requiredImportsInternal 0x409edc, textWidgetCode 0x46e078, textSpanCodeBuild 0x46e2b4.
```

## ligne 93 — `let bar = Node::new(Kind::TabBar);`

```text
FFTabBarClass.defaultProto 0xeee874, createDefaultTab 0xeeed80, createDefaultTabView 0xeeec98.
```

## ligne 109 — `assert_eq!(bar.refusal(Kind::Text).as_deref(), Some("Add a tab in the \"Active Tab\" selector"));`

```text
shouldAddChildInternal 0xb9eb1c and shouldBeAdded 0xc8d5b0.
```

## ligne 131 — `assert!(source.contains("DefaultTabController(\n") && source.contains("length: 3,") && source.contains("initia…`

```text
TabBarCodeGen.internalGenerateCode 0x47ab14 and TabCodeGen 0x47a544.
```

## ligne 169 — `assert_eq!(source.matches("KeepAliveWidgetWrapper(").count(), 3);`

```text
shouldWrapInKeepAliveWidget 0x18d9e8 / wrapInKeepAliveWidget 0x18d980.
```

## ligne 175 — `app.selected = Some(first_page);`

```text
deleteChild 0xba12fc: a page alone can't go; a tab takes its page with it.
```

## ligne 192 — `app.root_mut().unwrap().find_mut(bar_id).unwrap().children.swap(0, 1);`

```text
projectErrorsInternal 0x4e4544.
```

## ligne 201 — `let mut table = Node::new(Kind::PaginatedDataTable);`

```text
createDefaultChildren 0xee8d70, _createDefaultHeader 0xd06f70, _createDefaultDataRowCell 0xd06dbc.
```

## ligne 207 — `let t = table.props.data_table();`

```text
defaultProto 0xee8874.
```

## ligne 213 — `assert_eq!(table.refusal(Kind::Text).as_deref(), Some("Cannot add a widget directly to the Paginated Data Tabl…`

```text
shouldAddChildInternal 0xb9e4d4.
```

## ligne 235 — `assert!(source.contains("FullDataTable<dynamic>(\n") && source.contains("columnsBuilder: (onSortChanged) => ["…`

```text
PaginatedDataTableCodeGen.internalGenerateCode 0x464bc0 and the column closure 0x4672c4.
```

## ligne 246 — `let ctx = egui::Context::default();`

```text
deleteChild 0xba0ce4: headers and cells stay.
```

## ligne 256 — `let mut project = Project::blank("Columns");`

```text
areDataTableColumnsDynamic 0x3f7c00: "Number of Columns" set from a variable.
```

## ligne 278 — `assert!(source.contains("columnsBuilder: (onSortChanged) => List.generate(\n"), "{source}");`

```text
0x464bc0: List.generate(<count>, (columnIndex) => …) for the headers and the cells, from
the first header and cell only; stateVarCode 0x3ebac0 reads `columnIndex`.
```

## ligne 286 — `let ctx = egui::Context::default();`

```text
canAccessStateVariable 0x3feb34: "Dynamic Column Index" inside the table only.
```

## ligne 294 — `let mut t = crate::core::model::DataTableSettings::default();`

```text
Builder 0xb6b608: "UI Builder Number of Columns", else the variable's value, else 4.
```

## ligne 334 — `assert!(source.contains("RippleShaderWrap(\n") && source.contains("animationMode: ShaderAnimationMode.continuo…`

```text
0x47421c / 0x47175c / 0x471434 and the property helpers.
```

## ligne 342 — `let target = project.pages[0].root.children[0].id;`

```text
Shader Animation (0x113b7dc, 0x49ecb0, 0x470f4c).
```

## ligne 352 — `let line_for = |action: &str| {`

```text
0x113b7dc: START -> true, STOP -> false, an unset type -> true like START.
```

## ligne 367 — `let mut project = Project::blank("Gradient");`

```text
textCodeBuild 0x41c35c, kTextLinearGradientTemplates 0xe2a4e0, packages 0x40c4a0.
```

## ligne 378 — `let mut switched = WidgetProps::default();`

```text
0xe2a0f0: switching the gradient on turns Auto Size off and sets the radius to 1.0.
```

## ligne 401 — `let mut project = Project::blank("Overflow");`

```text
_maybeOverflowReplacementCode 0x41d310: nothing when Unset, else overflow: TextOverflow.<x>,
```

## ligne 420 — `assert_eq!(crate::core::model::TextAnimation::default().duration_ms, 600.0);`

```text
0xe29fb8: 600 ms when switched on; 0x41ccc4: AnimatedDefaultTextStyle, curve only when set.
```

## ligne 461 — `let mut project = Project::blank("Password");`

```text
decorationFromProp 0x47f494 and the focus indicator at 0x4805f8.
```

## ligne 491 — `let mut project = Project::blank("Rich");`

```text
0x46df44: with Enable Text Selection the RichText registers with the SelectionArea.
```

## ligne 505 — `let mut project = Project::blank("Select");`

```text
textCodeBuild 0x41c35c / projectErrorsInternal 0x4e4800 / _wrapPageInSelectionAreaCode 0xf81834.
```

## ligne 529 — `let mut project = Project::blank("Custom shaders");`

```text
_generateCustomCode 0x473f74 / 0x46ffd8, generateCustomUniformsCode 0x47034c.
```

## ligne 568 — `let tile = Node::new(Kind::SlidableListTile);`

```text
FFSlidableListTileClass.defaultProto 0xee7280, FFSlidableActionWidgetClass.defaultProto 0xeeaea8.
```

## ligne 580 — `let mut project = Project::blank("Slide");`

```text
ListTileCodeGen 0x45ab84 and SlidableActionWidgetCodeGen 0x474864.
```

## ligne 606 — `app.selected = Some(only);`

```text
deleteChild 0xba0ac8.
```

## ligne 616 — `assert!(!app.issues().iter().any(|i| i.1.contains("Slidable Actions")));`

```text
projectErrorsInternal 0x4df14c.
```

## ligne 648 — `let root = app.root().unwrap().id;`

```text
addChildSlotPlaceholders 0x54fb74: the instance gets one slot per Child Widget parameter.
```

## ligne 654 — `let component = widgets_component_file(&app.project, app.project.component(card_id).unwrap()).text;`

```text
ChildSlotCodeGen 0x430ae4 and childSlotFieldsCode 0xb81a3c.
```

## ligne 659 — `let slot_id = instance.children[0].id;`

```text
_generateChildSlotParamsCode 0x188e10: a filled slot passes its widget.
```

## ligne 665 — `app.selected = Some(slot_id);`

```text
childSlotDeleteMessage 0xba1710.
```

## ligne 670 — `app.project.setup().components[0].root.inspector.component_parameters.clear();`

```text
_orphanedChildSlotErrors 0x13f546c.
```

## ligne 679 — `let mut view = Node::new(Kind::PageView);`

```text
PageViewCodeGen.internalGenerateCode 0x463644; colours from defaultProto 0xee8484.
```

## ligne 734 — `assert_eq!(source.matches("SingleChildScrollView(").count(), 3);`

```text
generateInternalCodeFlex 0x4449f8.
```

## ligne 739 — `let mut outer = Node::new(Kind::Column);`

```text
hasPrimaryScroll / hasPrimaryScrollDescendant (0x4ad9fc / 0x4ad5e0).
```

## ligne 767 — `assert!(source.contains(&format!("controller: _scrollControllers['{list_id}'] ??= ScrollController(),")));`

```text
scrollToPercentageActionCode 0x1159d5c and scrollableControllerCode 0x445b04.
```

## ligne 809 — `assert_eq!((call.get("alignment"), call.get("animate"), call.get("duration"), call.get("index")), ("Start", "t…`

```text
A new action (FFScrollToIndex factory 0x11e12c0): alignment START, animated, 250 ms.
```

## ligne 817 — `assert!(source.contains("return ScrollablePositionedList.separated("));`

```text
_generatePositionedListViewCode 0x45cb04 and scrollableStateCode 0x496b58.
```

## ligne 823 — `assert!(source.contains(&format!("if (_itemScrollControllers['{list_id}']?.isAttached ?? false) {{ _itemScroll…`

```text
scrollToIndexActionCode 0x1159960: jumpTo unless animated; Center aligns at 0.5.
```

## ligne 869 — `assert_eq!(source.matches("return ReorderableListView.builder(").count(), 3);`

```text
ListViewCodeGen.internalGenerateCode 0x45b400.
```

## ligne 874 — `assert!(source.contains(&format!("key: ValueKey(\"{default_template}\" + '_' + itemIndex.toString()),")) && so…`

```text
internalGeneratedChildCode 0x423b5c.
```

## ligne 878 — `assert!(source.contains(&format!("if (true && !(_startAtEndApplied['{whole_id}'] ?? false) && (_scrollControll…`

```text
wrapInStartAtEnd 0x45c628.
```

## ligne 882 — `assert_eq!(source.matches("primary: false,").count(), 3);`

```text
0x45bb00: `primary: false,` unless Primary is on; onReorder is the last argument.
```

## ligne 887 — `let reorderable = project.pages[0].root.children[0].clone();`

```text
A reorderable list is never a positioned list (scrollTargetSupportsItemBranch 0x4094d0),
nor a target Scroll To Index may pick (_supportsScrollToIndex 0xbfd8e4).
```

## ligne 941 — `let both = source(&project, list(&|lv| lv.apply_to_start_end = true));`

```text
0x45bbd4: Apply to Start & End pads the list's axis with the spacing.
```

## ligne 948 — `let ends = source(&project, list(&|lv| { lv.start_spacing = Some(16.0); lv.end_spacing = Some(24.0); }));`

```text
0x45bc7c: otherwise Start / End Spacing, on the list's axis.
```

## ligne 952 — `let component = source(&project, list(&|lv| { lv.separator = SeparatorType::Component; lv.separator_component …`

```text
_generateSeparatorComponentCode 0x45e210: the component in a SizedBox, instead of the spacing.
```

## ligne 957 — `let ctx = egui::Context::default();`

```text
ListViewCodeGen.projectErrorsInternal 0x4df278: only for lists that aren't reorderable.
```

## ligne 986 — `let listener = source.find("NotificationListener<ScrollNotification>(").unwrap();`

```text
_wrapInScrollNotificationListener 0x45d174, around the Start at End wrapper.
```

## ligne 1012 — `assert_eq!(crate::action::action_inputs(&list, Trigger::OnReorder), vec![("Reorderable ListView", "Old Index",…`

```text
hierarchyItems 0x11ef2a0 / displayName 0x111d8dc / generateBaseVariableCode 0x110a230.
```

## ligne 1035 — `let mut wrong = list.clone();`

```text
baseVariableErrorMessage 0x23f1868.
```

## ligne 1059 — `let mut choices = vec![];`

```text
stateVariables 0x4907fc.
```

## ligne 1073 — `project.pages[0].root.children = vec![list.clone(), bound("_FirstVisibleIndex_")];`

```text
Reading the visible items makes the list positioned, with the item positions listener (0x45c818).
```

## ligne 1081 — `project.pages[0].root.children = vec![list.clone(), bound("_ScrollOffset_"), bound("_FirstVisibleIndex_")];`

```text
Reading the scroll offset keeps a ListView, with the metrics listener (0x45cfc0) and the update blocks (0x45d344).
```

## ligne 1088 — `project.pages[0].root.children = vec![list, bound("_ScrollDirection_")];`

```text
Reading the direction (0x45d454).
```

## ligne 1116 — `assert!(source.contains("data: ((people) as List? ?? const []),"));`

```text
PaginatedDataTableCodeGen 0x464bc0: `data: <list>` and the item / index names.
```

## ligne 1121 — `let ctx = egui::Context::default();`

```text
paginatedDataTableErrors 0x4e058c: rows generated, so no row error; the controller is disposed.
```

## ligne 1146 — `let names: Vec<String> = choices.iter().filter(|c| c.binding.page == Some(id)).map(|c| c.binding.name.clone())…`

```text
stateVariables 0x490ffc.
```

## ligne 1157 — `assert!(source.contains(&format!("_dataTableControllers['{id}']?.rowsPerPage ?? 0")));`

```text
stateVarCode 0x3ebac0.
```

## ligne 1169 — `assert_eq!((call.get("type"), call.get("action")), ("Control Page", "Next Page"));`

```text
initializeAction 0x11df9d8: Control Page, Next.
```

## ligne 1173 — `assert_eq!(lines(&call), format!("_dataTableControllers['{id}']?.paginatorController.goToNextPage();"));`

```text
createDataTableActionCode 0x1146208.
```

## ligne 1186 — `assert!(crate::action::problems(&Action::Do(rows.clone()), &project).contains(&"Rows per page in update Data T…`

```text
dataTableActionErrors 0x11b99a0.
```

## ligne 1208 — `assert!(app.issues().iter().any(|i| i.0 == 0 && i.1 == "Go to People."));`

```text
ListViewCodeGen.projectErrorsInternal 0x4df278 (listViewShrinkWrap).
```

## ligne 1236 — `let mut call = crate::action::new_call(crate::action::def("scroll_to_index").unwrap());`

```text
Scroll To Index errors on such a list (0x11cc2bc).
```

## ligne 1274 — `let carousel = Node::new(Kind::Carousel);`

```text
FFCarouselClass.defaultProto 0xee1010 and CarouselCodeGen.internalGenerateCode 0x422410.
```

## ligne 1301 — `let inside = if kind == Kind::Carousel { Kind::Image } else { Kind::Column };`

```text
A PageView's pages hold a Column; a Carousel's a photo (WidgetsTest capture).
```

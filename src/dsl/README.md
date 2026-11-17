# Pages in Dart

Each page of the FlowCraft project is a Dart file you can read and edit (`flowcraft/dsl/pages/<page>.dart`), and each
component too (`flowcraft/dsl/components/<component>.dart`). It is written like Flutter, but it is not compiled: FlowCraft reads it back into the builder exactly, then
generates the real Flutter code from it. Edit the file, then check it; every problem comes back with its line and
column.

```dart
// FlowCraft page "HomePage" — edit it, then check it (see dsl/README.md).
final homePage = Page(
  id: 12,
  name: 'HomePage',
  route: '/homePage',
  root: Column(
    id: 34,
    mainAxisAlignment: 'spaceBetween',
    children: [
      Text(id: 56, text: 'Hello', color: '#FF5722', fontSize: 24.0),
      Button(
        id: 57,
        text: 'Book now',
        flows: [{'actions': [{'NavigateTo': {'page': 5}}], 'trigger': 'OnTap'}],
      ),
    ],
  ),
);
```

## The file

- One page per file: `final <name> = Page(…);` (a component: `final <name> = Component(id: …, name: …, params: […], root: …);`).
- `Page(…)` takes `id`, `name`, `route`, `root` (its widget tree) and the other page settings that differ from a
  new page, under the names project.json uses (`app_bar`, `on_load`, `params`, `state`, `safe_area`, `background`…).
- Only pages and components are written in Dart. App state, data types, the theme and the settings stay in
  project.json / the MCP tools.
- A new page is a new file in `pages/` (no `id`); it takes its page's file name once applied. Deleting a file doesn't
  delete its page (use delete_page).
- Check your files, then apply them: `--check-dart flowcraft/dsl`, then `--apply-dart flowcraft/dsl` (the commands
  are in AGENTS.md), or the MCP tools get_page_dart / apply_page_dart. Both check the same way: nothing is applied
  while a problem remains, a mistake in a file or an error the change leaves in the project (those listed in
  known-issues.txt as already there don't count).
- On a big page, the MCP tools read and send one part: get_page_dart with `outline: true` lists the widgets and
  their ids, with `widget: <id>` it gives that widget and its children (the same Dart as in the file), and
  apply_page_dart / check_page_dart with the same `widget` put it back, the rest of the page unchanged.
- To try a form you aren't sure of, check it without touching the project: `--check-dart` takes a file anywhere (a
  scratch file is checked against this project), and the MCP tool check_page_dart checks a text as apply_page_dart
  would, writing nothing. Never add test pages to the project.

## Widgets

- A widget is `Kind(…)` with **named arguments only**. The kinds are the builder's (Column, Row, Container, Stack,
  Text, Button, Image, Icon, TextField, ListView…): `get_schema` lists them and describes each one's props.
- Its props use Flutter's names (`fontSize`, `textAlign`, `mainAxisAlignment`…) as `get_schema` gives them. The
  settings every widget has (`padding`, `align`, `width`, `width_mode`, `visible`…) keep the names you see in the
  file: copy them from a widget that has them.
- A widget lists **only what differs from a new widget of its kind**: leave an argument out and it takes its
  default.
- Its other fields, when set: `name`, `inspector`, `animations` (its effects), `flows` (its actions), then
  `children: […]`. `child: Text(…)` is read as a list of one. A kind with a prop of the same name keeps the prop's
  name for the prop, and the field gets `widget` in front: a RiveAnimation's `animations` are the Rive animations it
  plays, its effects are `widgetAnimations`.
- **Ids**: keep the `id` of every widget you keep or change. A new widget has no `id` (or `id: 0`): FlowCraft gives
  it one. Never copy an id: a repeated id is replaced by a new one, with a warning.

## Values

Values are written as Dart literals:

- strings: `'Hello'` or `"Hello"`, escapes as in Dart (`\n`, `\'`, `\u{1F600}`); a dollar sign is `\$`
  (string interpolation `$name` is refused);
- numbers: `24`, `24.0`, `-1.5`, `0.5` (`24` is fine for a decimal prop);
- `true`, `false`, `null`;
- lists `[1, 2]` and maps with string keys `{'key': value}`.

**Colours**: in the props `get_schema` describes, a theme colour's name (`'Primary'`, `'Primary Text'`), `'#RRGGBB'`
or `'#AARRGGBB'`, or `null` for none. In the other fields, the stored form: `{'Theme': 'Primary'}`,
`{'Custom': [255, 87, 34, 255]}` (r, g, b, a), or `{'Hex': '#FF5722'}`.

**Choices** are strings: `mainAxisAlignment: 'spaceBetween'`, not `MainAxisAlignment.spaceBetween`.

## Actions, bindings, generated children, animations, parameters

These are maps, as project.json keeps them. Their full formats, with every action and its fields, every source of a
binding, every effect and every type: **FORMATS.md** next to this file, or the MCP tool get_formats (topics: actions,
bindings, dynamic, animations, page, components, variables). Read it before writing one; one example of each:

- **Actions**: a widget's `flows: [{'trigger': 'OnTap', 'actions': [ … ]}]`, a page's `on_load: [ … ]`. An action is
  `{'NavigateTo': {'page': 12}}`, `{'ShowSnackBar': {'message': 'Saved!', 'millis': 4000}}`,
  `{'UpdateAppState': {'variable': 'items', 'op': 'AddToList', 'value': '{{newItem}}'}}`, `'NavigateBack'`, or any
  action of the builder's catalogue: `{'Do': {'kind': 'navigate_to', 'params': {'page': '12', 'transition': 'Fade'}}}`.
- **A code expression** computes a value: `'{{= count * 2}}'`, `'{{= tasks[reorderableOldIndex]}}'` (names, numbers,
  `+ - * / %`, comparisons, `&& || !`, `? :`, `list[i]`, `.length`). A reorderable list moves its item in its
  `OnReorder` with Update App State alone: Insert at Index `{{reorderableNewIndex}}` the value
  `{{= tasks[reorderableOldIndex]}}`, then Remove from Index
  `{{= reorderableOldIndex < reorderableNewIndex ? reorderableOldIndex : reorderableOldIndex + 1}}`.
- **A widget's value in an action** (what was typed or chosen): `'{{widget:57}}'`, or `'{{widget:emailField}}'` with
  the widget's `name:` (a new widget has no id yet; the file gets the id back); `'widget:57'` as a condition's left.
- **Animations**: `animations: [{'trigger': 'OnPageLoad', 'effect': 'Fade', 'duration_ms': 800}]` (what is left out
  is a new effect's), and how they play by trigger: `animationOptions: {'OnPageLoad': {'looping': true}}`.
- **Bindings** (a prop set from a variable; the key is the prop's "bindable" in get_schema):
  `Text(text: 'Guest', bindings: {'text': {'source': 'AppState', 'name': 'userName'}})`.
- **Generated children** (the first child repeated for each item of a list):
  `ListView(inspector: {'dynamic': {'variable': 'task', 'value': {'source': 'AppState', 'name': 'tasks'}}}, children:
  [Text(bindings: {'text': {'source': 'DynamicItem', 'name': 'task'}})])`.
- **A page's parameters and state**: `params: [{'name': 'productId', 'ty': 'String'}]`,
  `state: [{'name': 'count', 'ty': 'Integer', 'default': '0'}]`.
- **Components**: their parameters and state are written the same way,
  `Component(name: 'Card', params: [{'name': 'title', 'ty': 'String'}], root: …)`; an instance gives them values with
  `ComponentRef(component: 'Card', arguments: {'title': 'Alpine lodge'})` (component: its id, or its name).

## Accepted, as Flutter code often has it

`const` or `new` before a widget or a value, `<Widget>[…]`, comments (`//`, `/* */`), a trailing comma or not,
double quotes, raw strings (`r'…'`), adjacent strings (`'a' 'b'`), `final Page homePage = …` or just `Page(…)`.

## Refused (with a message saying where and what to write instead)

- variables and Flutter constants: `Colors.red`, `MainAxisAlignment.center`, `double.infinity`, `myText`;
- calls other than a widget: `EdgeInsets.all(8)` (write `padding: [8.0, 8.0, 8.0, 8.0]`, start, top, end, bottom),
  `Theme.of(context)`, functions;
- Flutter widgets that are settings here: `Padding`, `Center` / `Align`, `Expanded` / `Flexible`, `SizedBox`,
  `GestureDetector` / `InkWell`, `SingleChildScrollView`, `Scaffold`: set `padding`, `align`, `flex`, `flows`,
  `scrollable` on the widget itself;
- positional arguments (`Text('Hello')`: write `Text(text: 'Hello')`);
- string interpolation, operators (`'a' + b`, `x ?? y`, `a ? b : c`), `if` / `for` / `...` in lists;
- imports, classes, functions, and more than one page in a file.

## Errors

Each problem says where it is, in which widget, and what to do:

```
8:7: unknown widget Txt; did you mean Text?
8:20: Text #56: unknown argument fontsize; did you mean fontSize?
8:30: Text #56: fontSize can't be 'big': expected a number
10:5: found `]` but Text( opened at 8:7 isn't closed: add ) before it
```

Fix them all, then check again.

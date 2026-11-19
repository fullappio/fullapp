# Pages in Dart

Each page of the FullApp project is a Dart file (`fullapp/dsl/pages/<page>.dart`), each component too
(`fullapp/dsl/components/<component>.dart`). Write them in ordinary Flutter: FullApp reads the widget tree back
into the builder, then generates the app from it. Only what differs from Flutter is below.

```dart
// FullApp page "HomePage" — edit it, then check it (see dsl/README.md).
final homePage = Page(
  id: 12,
  name: 'HomePage',
  route: '/homePage',
  root: Scaffold(
    appBar: AppBar(title: Text('Home'), automaticallyImplyLeading: false),
    body: Column(
      id: 34,
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      padding: EdgeInsets.all(16.0),
      children: [
        Text('Hello', id: 56, fontSize: 24.0, fontWeight: FontWeight.bold),
        Button(id: 57, text: 'Book now', onPressed: () => context.pushNamed('DetailsPage')),
      ],
    ),
  ),
);
```

## The file

- One expression: `final <name> = Page(name: …, route: …, root: <widget tree>);` (a component:
  `Component(name: …, params: […], root: …)`). No imports, classes or functions.
- The page's settings are its `Scaffold`: `appBar: AppBar(title: Text('…'), backgroundColor: …, centerTitle: …)`,
  `backgroundColor`, `floatingActionButton: FloatingActionButton(onPressed: () {}, child: Icon(Icons.add))`. The
  app bar has a title and no buttons: its `actions` go in a Row at the top of the body; a floating button that does
  something is a button over the body. A page without an app bar is `root: Column(…)` (or `Scaffold(body: …)`).
- A new page is a new file in `pages/` (no `id`). App state, data types, the theme and the settings stay in
  project.json / the MCP tools.
- Check, then apply: `--check-dart fullapp/dsl`, `--apply-dart fullapp/dsl` (commands in AGENTS.md), or the MCP
  tools check_page_dart / apply_page_dart. Nothing is applied while a problem remains. To try a form, check a scratch
  file (`--check-dart` takes any file; check_page_dart writes nothing); never add test pages to the project.
- A big page can be read and sent one part at a time: get_page_dart with `outline: true` (the widgets and their
  ids), or `widget: <id>`, then apply_page_dart with the same `widget`.

## Widgets

- The builder's widgets (`get_schema` lists them and their props) under their Flutter names: Column, Row, Stack,
  Container, Card, Text, Icon, Image, TextField, ListView, GridView, Switch, Checkbox, Slider, Divider, IconButton,
  ListTile… Flutter's others are read as the nearest: FilledButton / ElevatedButton / OutlinedButton / TextButton
  → Button, Image.network / Image.asset → Image, CircleAvatar → CircleImage, DropdownButton → DropDown,
  ExpansionTile → Expandable, LinearProgressIndicator → ProgressBar, SizedBox(height: 16) → an empty space.
- Padding, Center, Align, Expanded, Flexible, SizedBox(child: …), Opacity, Visibility, SingleChildScrollView,
  GestureDetector / InkWell and ClipRRect are settings of the widget they hold. The file shows them on it:
  `padding: EdgeInsets.all(8.0)`, `flex: 1`, `scrollable: true`, `spec: {'align_self': '0,0'}` (x, y from -1 to 1),
  its taps as `onTap:`.
- Values are Flutter's: `Colors.teal.shade100`, `Color(0xFF…)`, `MainAxisAlignment.center`, `FontWeight.w600`,
  `EdgeInsets…`, `BorderRadius.circular(12)`, `Icons.home`, `TextStyle(…)`, `BoxDecoration(…)`,
  `InputDecoration(…)`, `FilledButton.styleFrom(…)`; they are read into the widget's props (fontSize, color, fillColor,
  borderRadius, labelText…). The theme: `Theme.of(context).colorScheme.primary` and `.textTheme.titleLarge`, which
  the file writes as the project theme's names (`'Primary'`, `'Primary Text'`, `themeStyle: 'Title Large'`).
- Props the builder has beyond Flutter keep their get_schema names: `Button(text: 'OK', fillColor: 'Secondary')`
  (`backgroundColor:` is read as fillColor, `foregroundColor:` as color), `ListTile(title: 'Profile', leadingIcon:
  Icons.person)`. Any colour of the project's theme is also `Theme.of(context).colorScheme.<its name in camelCase>`
  (`secondaryBackground`). A width given is a fixed one; `width: double.infinity`
  takes all the space (`width_mode: 'Fill'`).
- A widget lists only what differs from a new one, and a new one is as Flutter makes it (a Container has no colour
  and the size of its child).
- **Ids**: keep the `id` of every widget you keep or change. A new widget has no `id`; never copy one.

## Actions and variables

- A callback (`onPressed`, `onTap`, `onLongPress`, `onChanged`, `onSubmitted`) is a function of these calls:
  `context.pushNamed('Page')` (or `Navigator.pushNamed(context, '/route')`), `context.goNamed('Page')` (no way back),
  `context.pop()`, `ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Saved!')))`,
  `context.read<AppState>().count = 3` (also `+=`, `++`, `.add(x)`, `.remove(x)`, `.clear()`), `await
  actions.myAction(…)` (a custom action), `launchUrl(Uri.parse('…'))`, `Clipboard.setData(ClipboardData(text: '…'))`,
  `await Future.delayed(Duration(milliseconds: 800))`, `showDialog(… AlertDialog(title: Text('…'), content: …))`,
  an API call `final users = await http.get(Uri.parse('https://…'))` (also `http.post(…, headers: {…}, body: '…')`;
  `{{users.jsonBody}}` afterwards) or one of the API Calls tab `await GetUsersCall.call(userId: '42')`.
- `onChanged: (value) => context.read<AppState>().email = value` stores what was typed or chosen. Elsewhere a
  widget's value is `'{{widget:emailField}}'` with `name: 'emailField'` on it.
- An app state variable in a text: `'Hi {{userName}}'` (or `'Hi ${context.watch<AppState>().userName}'`); a prop
  from a variable is a binding: `Text(text: 'Guest', bindings: {'text': {'source': 'AppState', 'name': 'userName'}})`,
  under the prop's key (get_schema's `bindable`: a ListTile's title is `'text'`); another key is refused.
- Every other action, a condition, a loop: the widget's `flows: [{'trigger': 'OnTap', 'actions': […]}]`, where
  the actions are maps: `{'NavigateTo': {'page': 12}}`, `{'ShowSnackBar': {'message': 'Saved!', 'millis': 4000}}`,
  `{'UpdateAppState': {'variable': 'items', 'op': 'AddToList', 'value': '{{newItem}}'}}`, `'NavigateBack'`,
  `{'Do': {'kind': 'navigate_to', 'params': {'page': '12', 'transition': 'Fade'}}}`; a page's `on_load: [ … ]`.
  A computed value is a code expression `'{{= count * 2}}'`.

## Beyond Flutter

Their full formats: **FORMATS.md** next to this file, or get_formats (topics: actions, bindings, dynamic, animations,
page, components, variables).

- **Generated children** (the first child repeated for each item of a list):
  `ListView(inspector: {'dynamic': {'variable': 'task', 'value': {'source': 'AppState', 'name': 'tasks'}}}, children:
  [Text(bindings: {'text': {'source': 'DynamicItem', 'name': 'task'}})])`.
- **A page's parameters and state**: `params: [{'name': 'productId', 'ty': 'String'}]`,
  `state: [{'name': 'count', 'ty': 'Integer', 'default': '0'}]`.
- **Components**: `Component(name: 'Card', params: [{'name': 'title', 'ty': 'String'}], root: …)`; an instance:
  `ComponentRef(component: 'Card', arguments: {'title': 'Alpine lodge'})`.
- **Animations**: `animations: [{'trigger': 'OnPageLoad', 'effect': 'Fade', 'duration_ms': 800}]`, and how they play:
  `animationOptions: {'OnPageLoad': {'looping': true}}`.

## Refused, with where and what to write instead

Computed values (operators, `a ? b : c`, `.map(…).toList()`, MediaQuery), controllers, `setState`, local variables,
`if` / `for` in a function, your own classes and functions. They are bindings, generated children, a custom action, a
custom function or a custom widget. Each problem comes with its line, column and widget:

```
8:7: unknown widget Txt; did you mean Text?
8:20: Text #56: unknown argument fontsize; did you mean fontSize?
12:9: shareStats = …: an action changes the app state (context.read<AppState>().name = value) …
```

A warning says what was read otherwise (an AppBar's buttons put in the body…). Fix every problem, then check again.

// Lot 4e (PLAN_CODE_PROPRE.md) : chaque widget maison remplacé (ancien FullButton, FullIconButton, ToggleIcon,
// FullDropDown) et le code Flutter que le style standard écrit à sa place, dessinés dans les mêmes états (repos,
// survol, appui, focus, menu ouvert, choix fait, roue de chargement) et comparés pixel par pixel.
import 'dart:async';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:parity/old_widgets.dart';
import 'package:parity/new_widgets.dart';
import 'package:parity/radio_widgets.dart';
import 'package:flutter/services.dart';

typedef Act = Future<void> Function(WidgetTester tester);

final _root = GlobalKey();
final _target = GlobalKey();

Future<Uint8List> _shot(WidgetTester tester, Widget w, Act act) async {
  await tester.pumpWidget(const SizedBox());
  await tester.pumpAndSettle();
  await tester.pumpWidget(RepaintBoundary(
    key: _root,
    child: MaterialApp(
      debugShowCheckedModeBanner: false,
      theme: ThemeData(useMaterial3: true, splashFactory: InkSparkle.constantTurbulenceSeedSplashFactory),
      home: Scaffold(body: Center(child: KeyedSubtree(key: _target, child: w))),
    ),
  ));
  await tester.pump();
  await act(tester);
  final boundary = _root.currentContext!.findRenderObject() as RenderRepaintBoundary;
  final bytes = await tester.runAsync(() async {
    final image = await boundary.toImage();
    return image.toByteData(format: ui.ImageByteFormat.rawRgba);
  });
  return bytes!.buffer.asUint8List();
}

Future<void> _rest(WidgetTester t) async => t.pumpAndSettle();

Future<void> _hover(WidgetTester t) async {
  final g = await t.createGesture(kind: PointerDeviceKind.mouse);
  await g.addPointer(location: Offset.zero);
  await g.moveTo(t.getCenter(find.byKey(_target)));
  await t.pumpAndSettle();
  await g.removePointer();
}

Future<void> _press(WidgetTester t) async {
  await t.startGesture(t.getCenter(find.byKey(_target)));
  await t.pump(const Duration(milliseconds: 120));
}

Future<void> _focus(WidgetTester t) async {
  FocusManager.instance.highlightStrategy = FocusHighlightStrategy.alwaysTraditional;
  await t.sendKeyEvent(LogicalKeyboardKey.tab);
  await t.pumpAndSettle();
}

Future<void> _tap(WidgetTester t) async {
  await t.tap(find.byKey(_target));
  await t.pump(const Duration(milliseconds: 60));
}

Future<void> _tapSettle(WidgetTester t) async {
  await t.tap(find.byKey(_target));
  await t.pumpAndSettle();
}

Future<void> _openAndPick(WidgetTester t) async {
  await t.tap(find.byKey(_target));
  await t.pumpAndSettle();
  await t.tap(find.text('Option 2').last);
  await t.pumpAndSettle();
}

int _diff(Uint8List a, Uint8List b) {
  if (a.length != b.length) return -1;
  var n = 0;
  for (var i = 0; i < a.length; i += 4) {
    if (a[i] != b[i] || a[i + 1] != b[i + 1] || a[i + 2] != b[i + 2] || a[i + 3] != b[i + 3]) n++;
  }
  return n;
}

void _same(String name, Widget Function() old, Widget Function() neu, Map<String, Act> states) {
  for (final e in states.entries) {
    testWidgets('$name · ${e.key}', (t) async {
      final a = await _shot(t, old(), e.value);
      await t.pump(const Duration(seconds: 3));
      final b = await _shot(t, neu(), e.value);
      await t.pump(const Duration(seconds: 3));
      final d = _diff(a, b);
      // ignore: avoid_print
      print('PARITY $name · ${e.key}: ${d == 0 ? 'identique' : '$d pixels différents'}');
      expect(d, 0);
    });
  }
}

const _text = TextStyle(color: Colors.white, fontSize: 14);
final _states = <String, Act>{'repos': _rest, 'survol': _hover, 'appui': _press};

Future _wait() => Future<void>.delayed(const Duration(seconds: 2));

void main() {
  // Contrôles : le même widget deux fois est identique ; deux couleurs différentes ne le sont pas.
  testWidgets('contrôle négatif', (t) async {
    final a = await _shot(t, Container(width: 40, height: 40, color: Colors.red), _rest);
    final b = await _shot(t, Container(width: 40, height: 40, color: Colors.blue), _rest);
    expect(_diff(a, b), greaterThan(0));
  });
  _same('contrôle positif (ancien bouton deux fois)',
      () => FullButton(onPressed: () async {}, text: 'Button', options: FullButtonOptions(height: 40, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), color: Colors.blue, textStyle: _text, elevation: 0, borderRadius: BorderRadius.circular(8))),
      () => FullButton(onPressed: () async {}, text: 'Button', options: FullButtonOptions(height: 40, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), color: Colors.blue, textStyle: _text, elevation: 0, borderRadius: BorderRadius.circular(8))),
      _states);

  // ------------------------------------------------------------------ Button
  _same('bouton simple',
      () => FullButton(onPressed: () async {}, text: 'Button', options: FullButtonOptions(iconPadding: const EdgeInsetsDirectional.fromSTEB(0, 0, 0, 0), height: 40, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), color: Colors.blue, textStyle: _text, elevation: 0, borderRadius: BorderRadius.circular(8))),
      () => SizedBox(height: 40, child: ElevatedButton(
            onPressed: () async {},
            style: ElevatedButton.styleFrom(backgroundColor: Colors.blue, foregroundColor: Colors.white, elevation: 0, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8))),
            child: const Text('Button', style: _text),
          )),
      {..._states, 'focus': _focus});
  _same('bouton icône, bordure, ombre, largeur',
      () => FullButton(onPressed: () async {}, text: 'Pay', icon: const Icon(Icons.star, size: 18), options: FullButtonOptions(iconColor: Colors.yellow, iconPadding: const EdgeInsetsDirectional.fromSTEB(4, 0, 0, 0), iconAlignment: IconAlignment.end, width: 200, height: 44, padding: const EdgeInsetsDirectional.fromSTEB(24, 8, 24, 8), color: Colors.teal, textStyle: _text, elevation: 3, borderSide: const BorderSide(color: Colors.black, width: 1.5), borderRadius: BorderRadius.circular(12))),
      () => SizedBox(width: 200, height: 44, child: ElevatedButton.icon(
            onPressed: () async {},
            style: ElevatedButton.styleFrom(backgroundColor: Colors.teal, foregroundColor: Colors.white, elevation: 3, padding: const EdgeInsetsDirectional.fromSTEB(24, 8, 24, 8), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12), side: const BorderSide(color: Colors.black, width: 1.5))),
            icon: const Padding(padding: EdgeInsetsDirectional.fromSTEB(4, 0, 0, 0), child: Icon(Icons.star, color: Colors.yellow, size: 18)),
            iconAlignment: IconAlignment.end,
            label: const Text('Pay', style: _text),
          )),
      _states);
  _same('bouton survol stylé',
      () => FullButton(onPressed: () async {}, text: 'Hover', options: FullButtonOptions(iconPadding: const EdgeInsetsDirectional.fromSTEB(0, 0, 0, 0), hoverColor: Colors.orange, hoverTextColor: Colors.black, hoverBorderSide: const BorderSide(color: Colors.red, width: 1), hoverElevation: 6, height: 40, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), color: Colors.blue, textStyle: _text, elevation: 1, borderRadius: BorderRadius.circular(8))),
      () => SizedBox(height: 40, child: ElevatedButton(
            onPressed: () async {},
            style: ElevatedButton.styleFrom(backgroundColor: Colors.blue, foregroundColor: Colors.white, elevation: 1, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8))).copyWith(
              overlayColor: const WidgetStatePropertyAll(Colors.orange),
              side: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? const BorderSide(color: Colors.red, width: 1.0) : null),
              elevation: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? 6.0 : 1.0),
              foregroundColor: WidgetStateProperty.resolveWith((states) => states.contains(WidgetState.hovered) ? Colors.black : Colors.white),
            ),
            child: const Text('Hover', style: _text),
          )),
      _states);
  _same('bouton avec roue de chargement (actions qui attendent)',
      () => FullButton(onPressed: () async { await _wait(); }, text: 'Save', options: FullButtonOptions(iconPadding: const EdgeInsetsDirectional.fromSTEB(0, 0, 0, 0), height: 40, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), color: Colors.blue, textStyle: _text, elevation: 0, borderRadius: BorderRadius.circular(8))),
      () => SizedBox(height: 40, child: NewFullButton(
            onPressed: () async { await _wait(); },
            style: ElevatedButton.styleFrom(backgroundColor: Colors.blue, foregroundColor: Colors.white, elevation: 0, padding: const EdgeInsetsDirectional.fromSTEB(16, 0, 16, 0), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8))),
            loadingColor: Colors.white,
            child: const Text('Save', style: _text),
          )),
      {..._states, 'roue (tapé, actions en cours)': (t) async { await _tap(t); }, 'fin des actions': (t) async { await _tap(t); await t.pump(const Duration(seconds: 3)); await t.pumpAndSettle(); }});

  // ------------------------------------------------------------------ IconButton
  _same('icon button',
      () => FullIconButton(borderColor: Colors.black, borderWidth: 2, borderRadius: 8, buttonSize: 40, fillColor: Colors.blue, icon: const Icon(Icons.arrow_back, color: Colors.white, size: 24), onPressed: () async {}),
      () => Material(
            color: Colors.blue,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8), side: const BorderSide(color: Colors.black, width: 2)),
            clipBehavior: Clip.antiAlias,
            child: InkWell(onTap: () async {}, child: const SizedBox(width: 40, height: 40, child: Center(child: Icon(Icons.arrow_back, color: Colors.white, size: 24)))),
          ),
      {..._states, 'focus': _focus});
  _same('icon button sans fond, couleur d\'icône au survol',
      () => FullIconButton(hoverIconColor: Colors.red, borderRadius: 20, buttonSize: 48, fillColor: Colors.transparent, icon: const Icon(Icons.star, color: Colors.black, size: 24), onPressed: () async {}),
      () => Material(
            color: Colors.transparent,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20)),
            clipBehavior: Clip.antiAlias,
            child: InkWell(onTap: () async {}, child: const SizedBox(width: 48, height: 48, child: Center(child: Icon(Icons.star, color: Colors.black, size: 24)))),
          ),
      _states);
  _same('icon button désactivé',
      () => FullIconButton(disabledColor: Colors.grey, disabledIconColor: Colors.white, disabled: true, borderRadius: 8, buttonSize: 40, fillColor: Colors.blue, icon: const Icon(Icons.star, color: Colors.black, size: 24), onPressed: () async {}),
      () => Material(
            color: Colors.grey,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
            clipBehavior: Clip.antiAlias,
            child: const InkWell(onTap: null, child: SizedBox(width: 40, height: 40, child: Center(child: Icon(Icons.star, color: Colors.black, size: 24)))),
          ),
      _states);

  // ------------------------------------------------------------------ ToggleIcon
  var on = false;
  _same('toggle icon',
      () => StatefulBuilder(builder: (context, setState) => ToggleIcon(value: on, onPressed: () => setState(() => on = !on), onIcon: const Icon(Icons.check_box, color: Colors.blue, size: 24), offIcon: const Icon(Icons.check_box_outline_blank, color: Colors.grey, size: 24))),
      () => StatefulBuilder(builder: (context, setState) => IconButton(onPressed: () async { setState(() => on = !on); }, icon: on ? const Icon(Icons.check_box, color: Colors.blue, size: 24) : const Icon(Icons.check_box_outline_blank, color: Colors.grey, size: 24))),
      {..._states, 'basculé': (t) async { on = false; await _tapSettle(t); }});

  // ------------------------------------------------------------------ DropDown
  const style = TextStyle(color: Colors.black87, fontSize: 14);
  InputDecoration deco(Color focus, double width) => InputDecoration(
        filled: true,
        fillColor: Colors.white,
        contentPadding: const EdgeInsetsDirectional.fromSTEB(12, 0, 12, 0),
        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: Colors.grey.shade400, width: width), borderRadius: BorderRadius.circular(8)),
        focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: focus, width: width.clamp(1, 100).toDouble()), borderRadius: BorderRadius.circular(8)),
      );
  final dropStates = <String, Act>{'repos': _rest, 'survol': _hover, 'menu ouvert': _tapSettle, 'choix fait': _openAndPick};
  _same('dropdown',
      () => FullDropDown<String>(options: const ['Option 1', 'Option 2', 'Option 3'], onChanged: (val) async {}, width: 200, hintText: 'Select...', fillColor: Colors.white, borderColor: Colors.grey.shade400, borderRadius: 8, elevation: 2, borderWidth: 0, margin: const EdgeInsetsDirectional.fromSTEB(12, 0, 12, 0), focusBorderColor: Colors.red, icon: const Icon(Icons.keyboard_arrow_down_rounded, color: Colors.grey, size: 24), textStyle: style),
      () => SizedBox(width: 200, child: DropdownButtonFormField<String>(
            hint: const Text('Select...'),
            style: style,
            elevation: 2,
            icon: const Icon(Icons.keyboard_arrow_down_rounded, color: Colors.grey, size: 24),
            items: const [
              DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
              DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
              DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
            ],
            onChanged: (val) async {},
            decoration: deco(Colors.red, 0),
          )),
      dropStates);
  _same('dropdown avec choix de départ, étiquettes, débordement',
      () => FullDropDown<String>(options: const ['fr', 'en', 'de'], optionLabels: const ['French', 'English', 'German'], initialOption: 'en', onChanged: (val) async {}, hintText: 'language...', fillColor: Colors.white, borderColor: Colors.grey.shade400, borderRadius: 8, elevation: 2, borderWidth: 2, margin: const EdgeInsetsDirectional.fromSTEB(12, 0, 12, 0), textOverflow: TextOverflow.ellipsis, icon: const Icon(Icons.keyboard_arrow_down_rounded, color: Colors.grey, size: 24), textStyle: style),
      () => DropdownButtonFormField<String>(
            initialValue: 'en',
            hint: const Text('language...'),
            style: style,
            elevation: 2,
            icon: const Icon(Icons.keyboard_arrow_down_rounded, color: Colors.grey, size: 24),
            items: const [
              DropdownMenuItem(value: 'fr', child: Text('French', overflow: TextOverflow.ellipsis)),
              DropdownMenuItem(value: 'en', child: Text('English', overflow: TextOverflow.ellipsis)),
              DropdownMenuItem(value: 'de', child: Text('German', overflow: TextOverflow.ellipsis)),
            ],
            onChanged: (val) async {},
            decoration: deco(Colors.grey.shade400, 2),
          ),
      {'repos': _rest, 'survol': _hover, 'menu ouvert': _tapSettle});
  _same('dropdown désactivé',
      () => FullDropDown<String>(options: const ['Option 1', 'Option 2'], onChanged: (val) async {}, width: 200, hintText: 'Select...', fillColor: Colors.white, borderColor: Colors.grey.shade400, borderRadius: 8, disabled: true, elevation: 2, borderWidth: 0, margin: const EdgeInsetsDirectional.fromSTEB(12, 0, 12, 0), textStyle: style),
      () => SizedBox(width: 200, child: DropdownButtonFormField<String>(
            hint: const Text('Select...'),
            style: style,
            elevation: 2,
            items: const [DropdownMenuItem(value: 'Option 1', child: Text('Option 1')), DropdownMenuItem(value: 'Option 2', child: Text('Option 2'))],
            onChanged: null,
            decoration: deco(Colors.grey.shade400, 0),
          )),
      {'repos': _rest, 'survol': _hover, 'tapé': _tapSettle});
  _same('dropdown cherchable',
      () => FullDropDown<String>(options: const ['Option 1', 'Option 2', 'Option 3'], onChanged: (val) async {}, width: 200, hintText: 'Select...', fillColor: Colors.white, borderColor: Colors.grey.shade400, borderRadius: 8, searchable: true, searchHintText: 'Search...', maxHeight: 240, elevation: 2, borderWidth: 0, margin: const EdgeInsetsDirectional.fromSTEB(12, 0, 12, 0), textStyle: style),
      () => DropdownMenu<String>(
            width: 200,
            enableFilter: true,
            enableSearch: true,
            hintText: 'Search...',
            menuHeight: 240,
            textStyle: style,
            dropdownMenuEntries: const [DropdownMenuEntry(value: 'Option 1', label: 'Option 1'), DropdownMenuEntry(value: 'Option 2', label: 'Option 2'), DropdownMenuEntry(value: 'Option 3', label: 'Option 3')],
            onSelected: (val) async {},
          ),
      dropStates);

  // ------------------------------------------------------------------ RadioButton (lot 4i : RadioGroup)
  Future<void> pick(WidgetTester t, int i) async { await t.tap(find.byType(Radio<String>).at(i)); await t.pumpAndSettle(); }
  final radioStates = <String, Act>{
    'repos': _rest,
    'survol': (t) async {
      final g = await t.createGesture(kind: PointerDeviceKind.mouse);
      await g.addPointer(location: Offset.zero);
      await g.moveTo(t.getCenter(find.byType(Radio<String>).first));
      await t.pumpAndSettle();
      await g.removePointer();
    },
    'appui': (t) async { await t.press(find.byType(Radio<String>).first); await t.pump(const Duration(milliseconds: 120)); },
    'focus': _focus,
    'choix fait': (t) async => pick(t, 0),
    'choix changé deux fois': (t) async { await pick(t, 0); await pick(t, 2); },
  };
  const radioText = TextStyle(fontSize: 14, color: Colors.black);
  const chosen = TextStyle(fontSize: 14, color: Colors.red, fontWeight: FontWeight.bold);
  _same('radio vertical, option de départ, style choisi',
      () => OldRadioButton(options: const ['One', 'Two', 'Three'], initialValue: 'Two', radioButtonColor: Colors.blue, inactiveRadioButtonColor: Colors.grey, textStyle: radioText, selectedTextStyle: chosen, optionHeight: 32, onChanged: (v) {}),
      () => NewRadioButton(options: const ['One', 'Two', 'Three'], initialValue: 'Two', radioButtonColor: Colors.blue, inactiveRadioButtonColor: Colors.grey, textStyle: radioText, selectedTextStyle: chosen, optionHeight: 32, onChanged: (v) {}),
      // Écart voulu : au clavier, un RadioGroup donne le focus au bouton choisi (Two), l'ancien au premier (One).
      {...radioStates}..remove('focus'));
  _same('radio horizontal, bouton à droite, bordure de focus, désélectionnable',
      () => OldRadioButton(options: const ['Yes', 'No', 'Maybe'], direction: Axis.horizontal, buttonOnRight: true, toggleable: true, spacing: 4, optionWidth: 120, focusBorder: Border.all(color: Colors.orange, width: 2), focusBorderRadius: BorderRadius.circular(4), textStyle: radioText, onChanged: (v) {}),
      () => NewRadioButton(options: const ['Yes', 'No', 'Maybe'], direction: Axis.horizontal, buttonOnRight: true, toggleable: true, spacing: 4, optionWidth: 120, focusBorder: Border.all(color: Colors.orange, width: 2), focusBorderRadius: BorderRadius.circular(4), textStyle: radioText, onChanged: (v) {}),
      {...radioStates, 'désélectionné': (t) async { await pick(t, 1); await pick(t, 1); }});
  _same('radio désactivé',
      () => OldRadioButton(options: const ['A', 'B', 'C'], initialValue: 'A', isDisabled: true, textStyle: radioText, onChanged: (v) {}),
      () => NewRadioButton(options: const ['A', 'B', 'C'], initialValue: 'A', isDisabled: true, textStyle: radioText, onChanged: (v) {}),
      {'repos': _rest, 'tapé': (t) async => pick(t, 1)});
}

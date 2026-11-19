// The guard the export writes after an await (PLAN_CODE_PROPRE.md phase 6): an action whose page was closed while it
// waited stops instead of throwing. The page below is written as the export writes an action (golden/code).
import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

class ActionPage extends StatelessWidget {
  const ActionPage({super.key, required this.wait, required this.guarded, required this.ran});
  final Future<void> Function() wait;
  final bool guarded;
  final List<String> ran;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: ElevatedButton(
        onPressed: () async {
          await wait();
          if (guarded) {
            if (!context.mounted) return;
          }
          ran.add('after the await');
          // What the unguarded action throws, kept for the test (the app would get it as an uncaught error).
          try {
            ScaffoldMessenger.of(context).hideCurrentSnackBar();
            ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Saved')));
            Navigator.of(context).pop();
          } catch (error) {
            ran.add('threw: ${error.toString().split('\n').first}');
          }
        },
        child: const Text('Save'),
      ),
    );
  }
}

Future<(List<String>, Object?)> run(WidgetTester tester, {required bool guarded}) async {
  final gate = Completer<void>();
  final ran = <String>[];
  final navigator = GlobalKey<NavigatorState>();
  await tester.pumpWidget(MaterialApp(navigatorKey: navigator, home: const Scaffold(body: Text('Home'))));
  navigator.currentState!.push(MaterialPageRoute(builder: (_) => ActionPage(wait: () => gate.future, guarded: guarded, ran: ran)));
  await tester.pumpAndSettle();
  await tester.tap(find.text('Save'));
  await tester.pump();
  // The person leaves the page while the action waits (an API call, a dialog…).
  navigator.currentState!.pop();
  await tester.pumpAndSettle();
  gate.complete();
  await tester.pumpAndSettle();
  return (ran, tester.takeException());
}

void main() {
  testWidgets('without the guard, the action reads a closed page\'s context and throws', (tester) async {
    final (ran, error) = await run(tester, guarded: false);
    expect(ran.length, 2);
    expect(ran[1], contains("Looking up a deactivated widget's ancestor is unsafe"));
    debugPrint('without the guard: $ran');
  });

  testWidgets('with the guard, the action stops there', (tester) async {
    final (ran, error) = await run(tester, guarded: true);
    expect(ran, isEmpty);
    expect(error, isNull);
    expect(find.text('Home'), findsOneWidget);
  });
}

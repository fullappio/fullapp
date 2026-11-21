// The exported app's links (RouteArguments, lib/core/navigation.dart): a link's path and query open its page with its
// values converted to each parameter's type. Run in an export of payments::tests::sample() (FULLAPP_SAMPLE_OUT, then
// fullapp --export … --project …), with flutter_test in dev_dependencies: flutter test test/link_test.dart
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:online_actions/core/navigation.dart';

void main() {
  late Map<String, dynamic> seen;
  final routes = <String, WidgetBuilder>{
    '/': (context) => const Text('Home'),
    'HomePage': (context) => const Text('Home'),
    'DetailPage': (context) {
      seen = {
        'count': RouteArguments.integer(context, 'count'),
        'label': RouteArguments.string(context, 'label'),
        'price': RouteArguments.decimal(context, 'price'),
        'ok': RouteArguments.boolean(context, 'ok'),
        'when': RouteArguments.dateTime(context, 'when'),
        'tint': RouteArguments.color(context, 'tint'),
        'tags': RouteArguments.list<String>(context, 'tags', RouteArguments.parseString),
        'scores': RouteArguments.list<int>(context, 'scores', RouteArguments.parseInteger),
        'record': RouteArguments.passed(context, 'record'),
      };
      return const Text('Detail');
    },
  };

  Widget app(String link) => MaterialApp(
        initialRoute: link,
        onGenerateRoute: (settings) => pageRoute(settings, routes),
        onGenerateInitialRoutes: (name) => initialRoutes(name, routes, root: 'HomePage'),
      );

  testWidgets('a link opens its page with its values converted', (tester) async {
    await tester.pumpWidget(app('/DetailPage?count=3&label=Spring%20sale&price=2.5&ok=true&when=2026-11-21&tint=%23FF0000&tags=a&tags=b&scores=1&scores=x&record=r'));
    expect(find.text('Detail'), findsOneWidget);
    expect(seen['count'], 3);
    expect(seen['label'], 'Spring sale');
    expect(seen['price'], 2.5);
    expect(seen['ok'], true);
    expect(seen['when'], DateTime(2026, 11, 21));
    expect(seen['tint'], const Color(0xFFFF0000));
    expect(seen['tags'], ['a', 'b']);
    expect(seen['scores'], [1]);
    expect(seen['record'], isNull);
  });

  testWidgets('a link while the app runs, and a page without a slash', (tester) async {
    await tester.pumpWidget(app('/'));
    expect(find.text('Home'), findsOneWidget);
    tester.state<NavigatorState>(find.byType(Navigator)).pushNamed('DetailPage?count=7');
    await tester.pumpAndSettle();
    expect(seen['count'], 7);
    expect(seen['label'], isNull);
  });

  testWidgets('a navigation keeps its own values', (tester) async {
    await tester.pumpWidget(app('/'));
    tester.state<NavigatorState>(find.byType(Navigator)).pushNamed('DetailPage', arguments: const RouteArguments({'count': 5, 'record': 'kept'}));
    await tester.pumpAndSettle();
    expect(seen['count'], 5);
    expect(seen['record'], 'kept');
  });

  testWidgets('an unknown page opens the entry page', (tester) async {
    await tester.pumpWidget(app('/Nowhere?count=1'));
    expect(find.text('Home'), findsOneWidget);
  });
}

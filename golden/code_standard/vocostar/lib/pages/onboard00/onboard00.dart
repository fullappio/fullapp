import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/components/header_on_boarding.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

/// OnBoard
class Onboard00 extends StatefulWidget {
  const Onboard00({super.key});


  static String routeName = 'Onboard00';
  static String routePath = '/onboard00';

  @override
  State<Onboard00> createState() => _Onboard00State();
}

class _Onboard00State extends State<Onboard00> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    final appBoard = context.select<AppState, List<dynamic>>((s) => s.appBoard);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: Color(0xFF000000),
        appBar: PreferredSize(preferredSize: Size.fromHeight(0.0), child: AppBar(
          backgroundColor: Color(0x00010000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 0.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            HeaderOnBoarding(),
            Flexible(flex: 1, child:
              Container(
                width: MediaQuery.sizeOf(context).width * 1.00,
                height: MediaQuery.sizeOf(context).height * 1.00,
                child: Stack(
                  children: [
                    PageView(
                      controller: _pageControllers['613'] ??= PageController(initialPage: 0),
                      scrollDirection: Axis.horizontal,
                      children:
                        (() {
                          final items613 = (((() { final dynamic v_appBoard = appBoard; return ((List.of(((((v_appBoard) as List? ?? const []).where((e) => (((((e as dynamic)?['space']).toString() == ('onboarding').toString())).toString() == 'true')).toList()) as List? ?? const []))..sort((a, b) => ((x, y) => x is num && y is num ? x.compareTo(y) : '$x'.compareTo('$y'))(((e) => (e as dynamic)?['index'])(a), ((e) => (e as dynamic)?['index'])(b))))); })()) as List? ?? const []);
                          return List<Widget>.generate(items613.length, (appOnBoardIndex) {
                            final appOnBoard = items613[appOnBoardIndex];
                            return [
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.end,
                                crossAxisAlignment: CrossAxisAlignment.center,
                                children: <Widget>[
                                  Expanded(flex: 1, child:
                                    Stack(
                                      alignment: AlignmentDirectional(-1.0, -1.0),
                                      children: <Widget>[
                                        Container(
                                          width: MediaQuery.sizeOf(context).width * 1.00,
                                          decoration: BoxDecoration(
                                            color: Colors.transparent,
                                          ),
                                          alignment: AlignmentDirectional(-1.0, -1.0),
                                          child:
                                            ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image(image: ((appOnBoard['image'])?.toString() ?? '').startsWith('http') ? NetworkImage((appOnBoard['image'])?.toString() ?? '') : AssetImage((appOnBoard['image'])?.toString() ?? '') as ImageProvider,
                                              fit: BoxFit.cover,
                                            )),
                                        ),
                                        Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 450.0, 15.0, 0.0), child:
                                          Column(
                                            mainAxisSize: MainAxisSize.max,
                                            mainAxisAlignment: MainAxisAlignment.start,
                                            crossAxisAlignment: CrossAxisAlignment.start,
                                            children: <Widget>[
                                              Text((appOnBoard['title'])?.toString() ?? '',
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF), fontSize: 32.0, fontWeight: FontWeight.w600),
                                              ),
                                              Text((appOnBoard['text'])?.toString() ?? '',
                                                style: context.appTextStyles.bodyMedium.override(color: Color(0xFF989898), fontSize: 16.0),
                                              ),
                                            ].divide(SizedBox(height: 15.0)).addToEnd(SizedBox(height: 10.0)),
                                          ),
                                        ),
                                      ],
                                    ),
                                  ),
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 15.0), child:
                                    Column(
                                      mainAxisSize: MainAxisSize.max,
                                      mainAxisAlignment: MainAxisAlignment.start,
                                      crossAxisAlignment: CrossAxisAlignment.center,
                                      children: <Widget>[
                                        Align(alignment: AlignmentDirectional(0.0, 1.0), child:
                                          FullButton(
                                            onPressed: () async {
                                            },
                                            text: AppLocalizations.of(context)!.continueText2,
                                            options: FullButtonOptions(
                                              iconPadding: EdgeInsets.all(0.0),
                                              width: double.infinity,
                                              height: 60.0,
                                              padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                              color: context.appColors.tertiary,
                                              textStyle: context.appTextStyles.titleMedium.override(color: context.appColors.alternate, fontWeight: FontWeight.w500),
                                              elevation: 0.0,
                                              borderSide: BorderSide(color: Color(0x00000000), width: 1.0),
                                              borderRadius: BorderRadius.circular(10.0),
                                            ),
                                          ),
                                        ),
                                      ].divide(SizedBox(height: 10.0)),
                                    ),
                                  ),
                                ].divide(SizedBox(height: 10.0)),
                              ),
                            ].first;
                          });
                        })(),
                    ),
                  ],
                ),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/product_card_widget.dart';
import '/components/empty_badge_widget.dart';
import '/components/shell_widget.dart';
import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePageWidget extends StatefulWidget {
  const HomePageWidget({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePageWidget> createState() => _HomePageWidgetState();
}

class _HomePageWidgetState extends State<HomePageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {};
  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, dynamic> _ffCarouselControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    super.dispose();
  }
  @override
  void initState() {
    super.initState();
    ffVariableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
  }

  @override
  Widget build(BuildContext context) {
    context.watch<FFAppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: FlutterFlowTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Container(width: 220.0, height: 100.0, child:
              custom_widgets.RatingCard(width: 220.0, height: 100.0, caption: 'Rate us', stars: 4, ratio: 0.75, enabled: true, note: null, labels: ["a","b"],
                onRate: () async {
                  ScaffoldMessenger.of(context).hideCurrentSnackBar();
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Rated'), duration: Duration(milliseconds: 4000)),
                  );
                },
                onClear: null,
              ),
            ),
            InkWell(
              onTap: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Tapped'), duration: Duration(milliseconds: 4000)),
                );
              },
              onLongPress: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Cleared'), duration: Duration(milliseconds: 4000)),
                );
              },
              child:
              Container(width: 220.0, height: 100.0, child:
                custom_widgets.RatingCard(width: 220.0, height: 100.0, caption: FFAppState().name, stars: FFAppState().count, ratio: 0.0, enabled: false, note: null, labels: [],
                  onRate: null,
                  onClear: () async {
                    ScaffoldMessenger.of(context).hideCurrentSnackBar();
                    ScaffoldMessenger.of(context).showSnackBar(
                      SnackBar(content: Text('Cleared'), duration: Duration(milliseconds: 4000)),
                    );
                  },
                ),
              ),
            ),
            Container(width: 220.0, height: 100.0, child:
              custom_widgets.Blank(width: 220.0, height: 100.0),
            ),
            custom_widgets.Blank(width: 220.0, height: 100.0),
            SizedBox(width: null, height: (FFAppState().value).toDouble(), child:
              Padding(padding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), child:
                Container(width: 50.0, height: 100.0, child:
                  custom_widgets.Blank(width: MediaQuery.sizeOf(context).width * 0.50, height: (FFAppState().value).toDouble()),
                ),
              ),
            ),
            custom_widgets.Blank(width: 220.0, height: null),
            Container(width: 220.0, height: 100.0, child:
              const SizedBox.shrink(), // Missing custom widget definition
            ),
            Container(width: 220.0, height: 100.0, child:
              const SizedBox.shrink(), // Missing custom widget definition
            ),
            Container(width: null, height: null, child:
              const SizedBox.shrink(), // Missing custom widget definition
            ),
            ProductCardWidget(title: 'Product', price: 9.5, count: 1, featured: false, tags: <String>['new'], tint: Color(0xFFFF5722), content: const SizedBox.shrink(), onBuy: null),
            Padding(padding: EdgeInsets.all(4.0), child:
              ProductCardWidget(title: 'Lamp', price: 24.9, count: FFAppState().count, featured: true, tags: <String>['sale', 'lamp'], tint: Color(0xFF123456), content: Text('Inside',
  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
), onBuy: null),
            ),
            const SizedBox.shrink() /* Missing component 9999 */,
            EmptyBadgeWidget(),
            ProductCardWidget(title: 'Product', price: 9.5, count: 1, featured: false, tags: <String>['new'], tint: Color(0xFFFF5722), content: const SizedBox.shrink(), onBuy: null),
            Expanded(flex: 1, child:
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(
                        controller: _ffPageControllers['9401'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                    Align(alignment: AlignmentDirectional(0.0, 1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
                      smooth_page_indicator.SmoothPageIndicator(
                        controller: _ffPageControllers['9401'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _ffPageControllers['9401']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.SlideEffect(
                          spacing: 8.0,
                          radius: 8.0,
                          dotWidth: 8.0,
                          dotHeight: 8.0,
                          dotColor: FlutterFlowTheme.of(context).accent1,
                          activeDotColor: FlutterFlowTheme.of(context).primary,
                          paintStyle: PaintingStyle.fill,
                        ),
                      ),
                    )),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 0,
                child: Column(
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: TabBar(
                        labelColor: FlutterFlowTheme.of(context).primaryText,
                        unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,
                        labelStyle: FlutterFlowTheme.of(context).titleMedium,
                        unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium,
                        indicatorColor: FlutterFlowTheme.of(context).primary,
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
                            () async {
                            },
                            () async {
                            },
                          ][i]();
                        },
                      ),
                    ),
                    Expanded(
                      child: TabBarView(
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Container(
              width: double.infinity,
              height: 200.0,
              child: CarouselSlider(
                items:
                  [
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/31/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/33/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/35/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                  ],
                carouselController: _ffCarouselControllers['9403'] ??= CarouselSliderController(),
                options: CarouselOptions(
                  initialPage: 1,
                  viewportFraction: 0.5,
                  disableCenter: true,
                  enlargeCenterPage: true,
                  enlargeFactor: 0.25,
                  enableInfiniteScroll: true,
                  scrollDirection: Axis.horizontal,
                  autoPlay: false,
                ),
              ),
            ),
            [
              Container(),
              Container(),
            ][true ? 0 : 1],
            Container(),
            Padding(padding: EdgeInsets.all(2.0), child:
              Text('In a slot',
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

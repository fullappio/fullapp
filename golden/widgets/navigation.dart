import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/pages_card_widget.dart';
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
  final Map<String, ExpandableController> _ffExpandableControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    ffVariableServices.removeListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.dispose(); }
    for (final signature in _ffSignatures.values) { signature.dispose(); }
    for (final subscription in _ffEventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _ffPageControllers.values) { controller.dispose(); }
    for (final controller in _ffScrollControllers.values) { controller.dispose(); }
    for (final controller in _ffExpandableControllers.values) { controller.dispose(); }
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
            Expanded(flex: 1, child:
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(
                        controller: _ffPageControllers['7001'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text('First',
                                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                              ),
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
                        controller: _ffPageControllers['7001'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _ffPageControllers['7001']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(4.0, 8.0, 12.0, 16.0), child:
                      PageView(
                        controller: _ffPageControllers['7002'] ??= PageController(initialPage: 2),
                        onPageChanged: (_) => safeSetState(() {}),
                        scrollDirection: Axis.vertical,
                        physics: const NeverScrollableScrollPhysics(),
                        children: [
                          KeepAliveWidgetWrapper(
                            builder: (context) =>
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: <Widget>[
                                ],
                              ),
                          ),
                          KeepAliveWidgetWrapper(
                            builder: (context) =>
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: <Widget>[
                                ],
                              ),
                          ),
                          KeepAliveWidgetWrapper(
                            builder: (context) =>
                              Column(
                                mainAxisSize: MainAxisSize.max,
                                mainAxisAlignment: MainAxisAlignment.start,
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: <Widget>[
                                ],
                              ),
                          ),
                        ],
                      
padEnds: false,
),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    PageView(onPageChanged: (value) async {
safeSetState(() { _ffValues['7003'] = value; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Swiped'), duration: Duration(milliseconds: 4000)),
);
},
                      controller: _ffPageControllers['7003'] ??= PageController(initialPage: 0),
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
                    Align(alignment: AlignmentDirectional(-1.0, -1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(2.0, 4.0, 6.0, 8.0), child:
                      smooth_page_indicator.SmoothPageIndicator(
                        controller: _ffPageControllers['7003'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _ffPageControllers['7003']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.ExpandingDotsEffect(
                          expansionFactor: 3.0,
                          spacing: 4.5,
                          radius: 2.0,
                          dotWidth: 12.0,
                          dotHeight: 6.0,
                          dotColor: FlutterFlowTheme.of(context).secondary,
                          activeDotColor: Color(0xFF123456),
                          paintStyle: PaintingStyle.stroke,
                        ),
                      ),
                    )),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(onPageChanged: (value) async {
safeSetState(() { _ffValues['7004'] = value; });
},
                        controller: _ffPageControllers['7004'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.vertical,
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
                        controller: _ffPageControllers['7004'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.vertical,
                        onDotClicked: (i) async {
                          await _ffPageControllers['7004']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
              SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), child:
                Container(
                  width: (FFAppState().value).toDouble(),
                  height: (FFAppState().value).toDouble(),
                  child: Stack(
                    children: [
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                        PageView(
                          controller: _ffPageControllers['7005'] ??= PageController(initialPage: (FFAppState().count).toInt().clamp(0, 2)),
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
                          controller: _ffPageControllers['7005'] ??= PageController(initialPage: (FFAppState().count).toInt().clamp(0, 2)),
                          count: 3,
                          axisDirection: Axis.horizontal,
                          onDotClicked: (i) async {
                            await _ffPageControllers['7005']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                            safeSetState(() {});
                          },
                          effect: (FFAppState().value) > 1 ? smooth_page_indicator.ExpandingDotsEffect(expansionFactor: (FFAppState().value).toDouble(), spacing: (FFAppState().value).toDouble(), radius: (FFAppState().value).toDouble(), dotWidth: (FFAppState().value).toDouble(), dotHeight: (FFAppState().value).toDouble(), dotColor: FFAppState().tint, activeDotColor: FFAppState().tint, paintStyle: PaintingStyle.fill) : smooth_page_indicator.SlideEffect(spacing: (FFAppState().value).toDouble(), radius: (FFAppState().value).toDouble(), dotWidth: (FFAppState().value).toDouble(), dotHeight: (FFAppState().value).toDouble(), dotColor: FFAppState().tint, activeDotColor: FFAppState().tint, paintStyle: PaintingStyle.fill),
                        ),
                      )),
                    ],
                  ),
                ),
              ),
            ),
            Expanded(flex: 1, child:
              Container(
                width: MediaQuery.sizeOf(context).width * 0.80,
                height: 300.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(
                        controller: _ffPageControllers['7006'] ??= PageController(initialPage: 0),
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
                              Container(
                                child: Stack(
                                  children: [
                                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                                      PageView(
                                        controller: _ffPageControllers['7007'] ??= PageController(initialPage: 0),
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
                                        controller: _ffPageControllers['7007'] ??= PageController(initialPage: 0),
                                        count: 3,
                                        axisDirection: Axis.horizontal,
                                        onDotClicked: (i) async {
                                          await _ffPageControllers['7007']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
                        controller: _ffPageControllers['7006'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _ffPageControllers['7006']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(
                        controller: _ffPageControllers['7008'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children: [
                        ],
                      ),
                    ),
                    Align(alignment: AlignmentDirectional(0.0, 1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
                      smooth_page_indicator.SmoothPageIndicator(
                        controller: _ffPageControllers['7008'] ??= PageController(initialPage: 0),
                        count: 0,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _ffPageControllers['7008']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(
                        controller: _ffPageControllers['7009'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children:
                          (() {
                            final items7009 = ((FFAppState().items) as List? ?? const []);
                            return List<Widget>.generate(items7009.length, (itemIndex) {
                              final item = items7009[itemIndex];
                              return [
                                Column(
                                  mainAxisSize: MainAxisSize.max,
                                  mainAxisAlignment: MainAxisAlignment.start,
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: <Widget>[
                                  ],
                                ),
                              ].first;
                            });
                          })(),
                      ),
                    ),
                    Align(alignment: AlignmentDirectional(0.0, 1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
                      smooth_page_indicator.SmoothPageIndicator(
                        controller: _ffPageControllers['7009'] ??= PageController(initialPage: 0),
                        count: (((FFAppState().items) as List? ?? const [])).length,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _ffPageControllers['7009']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
            Container(
              width: double.infinity,
              height: 200.0,
              child: CarouselSlider(
                items:
                  [
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/11/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/13/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/15/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                  ],
                carouselController: _ffCarouselControllers['7101'] ??= CarouselSliderController(),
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
            Container(
              width: double.infinity,
              height: 200.0,
              child: CarouselSlider(
                items:
                  [
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/21/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/23/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/25/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                  ],
                carouselController: _ffCarouselControllers['7102'] ??= CarouselSliderController(),
                options: CarouselOptions(
                  initialPage: 2,
                  viewportFraction: 0.8,
                  disableCenter: false,
                  enlargeCenterPage: false,
                  enlargeFactor: 0,
                  enableInfiniteScroll: false,
                  scrollDirection: Axis.vertical,
                  autoPlay: false,
                ),
              
disableGesture: true,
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
                carouselController: _ffCarouselControllers['7103'] ??= CarouselSliderController(),
                options: CarouselOptions(
                  initialPage: 1,
                  viewportFraction: 0.5,
                  disableCenter: true,
                  enlargeCenterPage: true,
                  enlargeFactor: 0.25,
                  enableInfiniteScroll: true,
                  scrollDirection: Axis.horizontal,
                  autoPlay: true,
                  autoPlayAnimationDuration: Duration(milliseconds: 1200), autoPlayInterval: Duration(milliseconds: (1200 + 3000)), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: true,
                ),
              ),
            ),
            Container(
              width: double.infinity,
              height: 200.0,
              child: CarouselSlider(
                items:
                  [
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/41/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/43/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/45/600',
                      width: double.infinity,
                      height: double.infinity,
                      fit: BoxFit.cover,
                    )),
                  ],
                carouselController: _ffCarouselControllers['7104'] ??= CarouselSliderController(),
                options: CarouselOptions(
                  initialPage: 1,
                  viewportFraction: 0.5,
                  disableCenter: true,
                  enlargeCenterPage: true,
                  enlargeFactor: 0.25,
                  enableInfiniteScroll: true,
                  scrollDirection: Axis.horizontal,
                  autoPlay: true,
                  autoPlayAnimationDuration: Duration(milliseconds: 800), autoPlayInterval: Duration(milliseconds: (800 + 4000)), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: false,
                ),
              ),
            ),
            SizedBox(width: (FFAppState().value).toDouble(), height: (FFAppState().value).toDouble(), child:
              Container(
                width: (FFAppState().value).toDouble(),
                height: (FFAppState().value).toDouble(),
                child: CarouselSlider(
                  items:
                    [
                      ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/51/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                      ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/53/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                      ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/55/600',
                        width: double.infinity,
                        height: double.infinity,
                        fit: BoxFit.cover,
                      )),
                    ],
                  carouselController: _ffCarouselControllers['7105'] ??= CarouselSliderController(),
                  options: CarouselOptions(
                    initialPage: 1,
                    viewportFraction: (FFAppState().value).toDouble(),
                    disableCenter: !(FFAppState().flag),
                    enlargeCenterPage: (FFAppState().value) != 0,
                    enlargeFactor: (FFAppState().value).toDouble(),
                    enableInfiniteScroll: true,
                    scrollDirection: Axis.horizontal,
                    autoPlay: FFAppState().flag,
                    autoPlayAnimationDuration: Duration(milliseconds: (FFAppState().count).toInt()), autoPlayInterval: Duration(milliseconds: ((FFAppState().count).toInt() + (FFAppState().count).toInt())), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: true,
                  ),
                ),
              ),
            ),
            Container(
              width: double.infinity,
              height: 200.0,
              child: CarouselSlider(
                items:
                  (() {
                    final items7106 = ((FFAppState().items) as List? ?? const []);
                    return List<Widget>.generate(items7106.length, (itemIndex) {
                      final item = items7106[itemIndex];
                      return [
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/61/600',
                          width: double.infinity,
                          height: double.infinity,
                          fit: BoxFit.cover,
                        )),
                      ].first;
                    });
                  })(),
                carouselController: _ffCarouselControllers['7106'] ??= CarouselSliderController(),
                options: CarouselOptions(
                  initialPage: 0,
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
            Container(
              child: CarouselSlider(
                items:
                  [
                  ],
                carouselController: _ffCarouselControllers['7107'] ??= CarouselSliderController(),
                options: CarouselOptions(
                  initialPage: 0,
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
            Expanded(flex: 1, child:
              Container(
                child: ExpandableNotifier(
                  controller: _ffExpandableControllers['7201'] ??= ExpandableController(initialExpanded: false),
                  child: ExpandablePanel(
                    header: Text('Expandable header', style: FlutterFlowTheme.of(context).titleMedium),
                    collapsed: Container(),
                    expanded: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                      ],
                    ),
                    theme: ExpandableThemeData(
                      tapHeaderToExpand: true,
                      tapBodyToExpand: false,
                      tapBodyToCollapse: false,
                      headerAlignment: ExpandablePanelHeaderAlignment.center,
                      hasIcon: true,
                      expandIcon: Icons.expand_more,
                      collapseIcon: Icons.expand_less,
                    ),
                  ),
                ),
              ),
            ),
            Expanded(flex: 1, child:
              Container(
                width: 240.0,
                height: 120.0,
                color: FlutterFlowTheme.of(context).primary,
                child: ExpandableNotifier(
                  controller: _ffExpandableControllers['7202'] ??= ExpandableController(initialExpanded: true),
                  child: ExpandablePanel(
                    header: Text('It\'s here', style: FlutterFlowTheme.of(context).titleMedium),
                    collapsed: Container(),
                    expanded: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Text('Body',
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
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
                    theme: ExpandableThemeData(
                      tapHeaderToExpand: false,
                      tapBodyToExpand: true,
                      tapBodyToCollapse: true,
                      headerAlignment: ExpandablePanelHeaderAlignment.top,
                      hasIcon: false,
                      expandIcon: Icons.add,
                      collapseIcon: Icons.remove,
                      iconSize: 20.0,
                      iconColor: Color(0xFFE53935),
                    ),
                  
maintainState: true,
),
                ),
              ),
            ),
            Expanded(flex: 1, child:
              Container(
                child: ExpandableNotifier(
                  controller: _ffExpandableControllers['7203'] ??= ExpandableController(initialExpanded: false),
                  child: ExpandablePanel(
                    header: Text('Expandable header', style: FlutterFlowTheme.of(context).titleMedium),
                    collapsed: Container(),
                    expanded: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Text('Body',
                          style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                        ),
                      ],
                    ),
                    theme: ExpandableThemeData(
                      tapHeaderToExpand: true,
                      tapBodyToExpand: false,
                      tapBodyToCollapse: false,
                      headerAlignment: ExpandablePanelHeaderAlignment.bottom,
                      hasIcon: true,
                      expandIcon: Icons.expand_more,
                      collapseIcon: Icons.expand_less,
                    ),
                  ),
                ),
              ),
            ),
            Expanded(flex: 1, child:
              SizedBox(width: (FFAppState().value).toDouble(), height: null, child:
                Container(
                  width: (FFAppState().value).toDouble(),
                  color: FFAppState().tint,
                  child: ExpandableNotifier(
                    controller: _ffExpandableControllers['7204'] ??= ExpandableController(initialExpanded: FFAppState().flag),
                    child: ExpandablePanel(
                      header: Text(FFAppState().name, style: FlutterFlowTheme.of(context).titleMedium),
                      collapsed: Container(),
                      expanded: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: <Widget>[
                        ],
                      ),
                      theme: ExpandableThemeData(
                        tapHeaderToExpand: true,
                        tapBodyToExpand: FFAppState().flag,
                        tapBodyToCollapse: false,
                        headerAlignment: ExpandablePanelHeaderAlignment.center,
                        hasIcon: FFAppState().flag,
                        expandIcon: Icons.expand_more,
                        collapseIcon: Icons.expand_less,
                        iconSize: (FFAppState().value).toDouble(),
                        iconColor: FFAppState().tint,
                      ),
                    ),
                  ),
                ),
              ),
            ),
            StickyHeader(overlapHeaders: false,
              header:
                [
                  Container(
                    width: double.infinity,
                    decoration: BoxDecoration(
                      color: FlutterFlowTheme.of(context).primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 10.0, 16.0, 10.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 1', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 2', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 3', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                ],
              ),
            ),
            StickyHeader(overlapHeaders: true,
              header:
                [
                  Container(
                    width: double.infinity,
                    decoration: BoxDecoration(
                      color: FlutterFlowTheme.of(context).primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 10.0, 16.0, 10.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 1', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                  if (FFAppState().flag)
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 2', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 3', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                ],
              ),
            
reverse: true,
),
            StickyHeader(overlapHeaders: false,
              header:
                const SizedBox(),
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                ],
              ),
            ),
            StickyHeader(overlapHeaders: false,
              header:
                [
                  Container(
                    width: double.infinity,
                    decoration: BoxDecoration(
                      color: FlutterFlowTheme.of(context).primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 10.0, 16.0, 10.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                ],
              ),
            ),
            StickyHeader(overlapHeaders: FFAppState().flag,
              header:
                [
                  Container(
                    width: double.infinity,
                    decoration: BoxDecoration(
                      color: FlutterFlowTheme.of(context).primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 10.0, 16.0, 10.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 1', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 2', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                  Material(color: Colors.transparent, child: ListTile(
                    title: Text('Item 3', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                    tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  )),
                ],
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

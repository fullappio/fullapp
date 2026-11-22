import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/pages_card.dart';
import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {};
  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, dynamic> _carouselControllers = {};
  final Map<String, ExpandableController> _expandableControllers = {};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    for (final signature in _signatures.values) { signature.dispose(); }
    for (final subscription in _eventSubscriptions.values) { subscription.cancel(); }
    for (final controller in _pageControllers.values) { controller.dispose(); }
    for (final controller in _scrollControllers.values) { controller.dispose(); }
    for (final controller in _expandableControllers.values) { controller.dispose(); }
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
    final appValue = context.select<AppState, double>((s) => s.value);
    final appCount = context.select<AppState, int>((s) => s.count);
    final tint = context.select<AppState, Color>((s) => s.tint);
    final appItems = context.select<AppState, (List<String>,)>((s) => (s.items,)).$1;
    final flag = context.select<AppState, bool>((s) => s.flag);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
                        controller: _pageControllers['7001'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text('First',
                                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                        controller: _pageControllers['7001'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _pageControllers['7001']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.SlideEffect(
                          spacing: 8.0,
                          radius: 8.0,
                          dotWidth: 8.0,
                          dotHeight: 8.0,
                          dotColor: context.appColors.accent1,
                          activeDotColor: context.appColors.primary,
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
                        controller: _pageControllers['7002'] ??= PageController(initialPage: 2),
                        onPageChanged: (_) => safeSetState(() {}),
                        scrollDirection: Axis.vertical,
                        physics: const NeverScrollableScrollPhysics(),
                        padEnds: false,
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
safeSetState(() { _values['7003'] = value; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Swiped'), duration: Duration(milliseconds: 4000)),
);
},
                      controller: _pageControllers['7003'] ??= PageController(initialPage: 0),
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
                        controller: _pageControllers['7003'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _pageControllers['7003']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.ExpandingDotsEffect(
                          expansionFactor: 3.0,
                          spacing: 4.5,
                          radius: 2.0,
                          dotWidth: 12.0,
                          dotHeight: 6.0,
                          dotColor: context.appColors.secondary,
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
safeSetState(() { _values['7004'] = value; });
},
                        controller: _pageControllers['7004'] ??= PageController(initialPage: 0),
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
                        controller: _pageControllers['7004'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.vertical,
                        onDotClicked: (i) async {
                          await _pageControllers['7004']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.SlideEffect(
                          spacing: 8.0,
                          radius: 8.0,
                          dotWidth: 8.0,
                          dotHeight: 8.0,
                          dotColor: context.appColors.accent1,
                          activeDotColor: context.appColors.primary,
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
                width: (appValue).toDouble(),
                height: (appValue).toDouble(),
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(
                        controller: _pageControllers['7005'] ??= PageController(initialPage: (appCount).toInt().clamp(0, 2)),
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
                        controller: _pageControllers['7005'] ??= PageController(initialPage: (appCount).toInt().clamp(0, 2)),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _pageControllers['7005']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: (appValue) > 1 ? smooth_page_indicator.ExpandingDotsEffect(expansionFactor: (appValue).toDouble(), spacing: (appValue).toDouble(), radius: (appValue).toDouble(), dotWidth: (appValue).toDouble(), dotHeight: (appValue).toDouble(), dotColor: tint, activeDotColor: tint, paintStyle: PaintingStyle.fill) : smooth_page_indicator.SlideEffect(spacing: (appValue).toDouble(), radius: (appValue).toDouble(), dotWidth: (appValue).toDouble(), dotHeight: (appValue).toDouble(), dotColor: tint, activeDotColor: tint, paintStyle: PaintingStyle.fill),
                      ),
                    )),
                  ],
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
                        controller: _pageControllers['7006'] ??= PageController(initialPage: 0),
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
                                        controller: _pageControllers['7007'] ??= PageController(initialPage: 0),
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
                                        controller: _pageControllers['7007'] ??= PageController(initialPage: 0),
                                        count: 3,
                                        axisDirection: Axis.horizontal,
                                        onDotClicked: (i) async {
                                          await _pageControllers['7007']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                                          safeSetState(() {});
                                        },
                                        effect: smooth_page_indicator.SlideEffect(
                                          spacing: 8.0,
                                          radius: 8.0,
                                          dotWidth: 8.0,
                                          dotHeight: 8.0,
                                          dotColor: context.appColors.accent1,
                                          activeDotColor: context.appColors.primary,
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
                        controller: _pageControllers['7006'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _pageControllers['7006']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.SlideEffect(
                          spacing: 8.0,
                          radius: 8.0,
                          dotWidth: 8.0,
                          dotHeight: 8.0,
                          dotColor: context.appColors.accent1,
                          activeDotColor: context.appColors.primary,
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
                        controller: _pageControllers['7008'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children: [
                        ],
                      ),
                    ),
                    Align(alignment: AlignmentDirectional(0.0, 1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
                      smooth_page_indicator.SmoothPageIndicator(
                        controller: _pageControllers['7008'] ??= PageController(initialPage: 0),
                        count: 0,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _pageControllers['7008']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.SlideEffect(
                          spacing: 8.0,
                          radius: 8.0,
                          dotWidth: 8.0,
                          dotHeight: 8.0,
                          dotColor: context.appColors.accent1,
                          activeDotColor: context.appColors.primary,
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
                        controller: _pageControllers['7009'] ??= PageController(initialPage: 0),
                        scrollDirection: Axis.horizontal,
                        children:
                          (() {
                            final items7009 = ((appItems) as List? ?? const []);
                            return List<Widget>.generate(items7009.length, (itemIndex) {
                              // ignore: unused_local_variable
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
                        controller: _pageControllers['7009'] ??= PageController(initialPage: 0),
                        count: (((appItems) as List? ?? const [])).length,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _pageControllers['7009']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                          safeSetState(() {});
                        },
                        effect: smooth_page_indicator.SlideEffect(
                          spacing: 8.0,
                          radius: 8.0,
                          dotWidth: 8.0,
                          dotHeight: 8.0,
                          dotColor: context.appColors.accent1,
                          activeDotColor: context.appColors.primary,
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
                carouselController: _carouselControllers['7101'] ??= CarouselSliderController(),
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
                carouselController: _carouselControllers['7102'] ??= CarouselSliderController(),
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
                carouselController: _carouselControllers['7103'] ??= CarouselSliderController(),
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
                carouselController: _carouselControllers['7104'] ??= CarouselSliderController(),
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
            Container(
              width: (appValue).toDouble(),
              height: (appValue).toDouble(),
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
                carouselController: _carouselControllers['7105'] ??= CarouselSliderController(),
                options: CarouselOptions(
                  initialPage: 1,
                  viewportFraction: (appValue).toDouble(),
                  disableCenter: !(flag),
                  enlargeCenterPage: (appValue) != 0,
                  enlargeFactor: (appValue).toDouble(),
                  enableInfiniteScroll: true,
                  scrollDirection: Axis.horizontal,
                  autoPlay: flag,
                  autoPlayAnimationDuration: Duration(milliseconds: (appCount).toInt()), autoPlayInterval: Duration(milliseconds: ((appCount).toInt() + (appCount).toInt())), autoPlayCurve: Curves.linear, pauseAutoPlayInFiniteScroll: true,
                ),
              ),
            ),
            Container(
              width: double.infinity,
              height: 200.0,
              child: CarouselSlider(
                items:
                  (() {
                    final items7106 = ((appItems) as List? ?? const []);
                    return List<Widget>.generate(items7106.length, (itemIndex) {
                      // ignore: unused_local_variable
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
                carouselController: _carouselControllers['7106'] ??= CarouselSliderController(),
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
                carouselController: _carouselControllers['7107'] ??= CarouselSliderController(),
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
                width: double.infinity,
                height: 200.0,
                child: ExpandableNotifier(
                  controller: _expandableControllers['7201'] ??= ExpandableController(initialExpanded: false),
                  child: ExpandablePanel(
                    header:
                      Text('Header',
                        style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
                      ),
                    collapsed:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text('Collapsed body text',
                            style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                          ),
                        ],
                      ),
                    expanded:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text('Expanded body text',
                            style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                          ),
                        ],
                      ),
                    theme: ExpandableThemeData(
                      tapHeaderToExpand: true,
                      tapBodyToExpand: false,
                      tapBodyToCollapse: false,
                      headerAlignment: ExpandablePanelHeaderAlignment.center,
                      hasIcon: true,
                    ),
                  ),
                ),
              ),
            ),
            Expanded(flex: 1, child:
              Container(
                width: 240.0,
                height: 120.0,
                color: context.appColors.primary,
                child: ExpandableNotifier(
                  controller: _expandableControllers['7202'] ??= ExpandableController(initialExpanded: true),
                  child: ExpandablePanel(
                    header: Text('It\'s here', style: context.appTextStyles.titleMedium),
                    collapsed: Container(),
                    expanded: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Text('Body',
                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                width: double.infinity,
                height: 200.0,
                child: ExpandableNotifier(
                  controller: _expandableControllers['7203'] ??= ExpandableController(initialExpanded: false),
                  child: ExpandablePanel(
                    header: Text('Expandable header', style: context.appTextStyles.titleMedium),
                    collapsed: Container(),
                    expanded: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: <Widget>[
                        Text('Body',
                          style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                        ),
                      ],
                    ),
                    theme: ExpandableThemeData(
                      tapHeaderToExpand: true,
                      tapBodyToExpand: false,
                      tapBodyToCollapse: false,
                      headerAlignment: ExpandablePanelHeaderAlignment.bottom,
                      hasIcon: true,
                    ),
                  ),
                ),
              ),
            ),
            Expanded(flex: 1, child:
              Container(
                width: (appValue).toDouble(),
                height: 200.0,
                color: tint,
                child: ExpandableNotifier(
                  controller: _expandableControllers['7204'] ??= ExpandableController(initialExpanded: flag),
                  child: ExpandablePanel(
                    header:
                      Text('Header',
                        style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
                      ),
                    collapsed:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text('Collapsed body text',
                            style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                          ),
                        ],
                      ),
                    expanded:
                      Column(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text('Expanded body text',
                            style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                          ),
                        ],
                      ),
                    theme: ExpandableThemeData(
                      tapHeaderToExpand: true,
                      tapBodyToExpand: flag,
                      tapBodyToCollapse: false,
                      headerAlignment: ExpandablePanelHeaderAlignment.center,
                      hasIcon: flag,
                      expandIcon: Icons.expand_more,
                      collapseIcon: Icons.expand_less,
                      iconSize: (appValue).toDouble(),
                      iconColor: tint,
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
                      color: context.appColors.primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                    ].divide(SizedBox(height: 4.0)),
                  ),
                ],
              ),
            ),
            StickyHeader(overlapHeaders: true,
              header:
                [
                  Container(
                    width: double.infinity,
                    decoration: BoxDecoration(
                      color: context.appColors.primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                  Visibility(visible: flag, child:
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: context.appColors.secondaryBackground,
                          ),
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Row(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.center,
                              children: <Widget>[
                                Container(
                                  width: 44.0,
                                  height: 44.0,
                                  decoration: BoxDecoration(
                                    color: context.appColors.primary,
                                    borderRadius: BorderRadius.circular(22.0),
                                  ),
                                  alignment: AlignmentDirectional(0.0, 0.0),
                                  child:
                                    Text('A',
                                      style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                    ),
                                ),
                                Expanded(flex: 1, child:
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                    Text('List Item',
                                      style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                    ),
                                  ),
                                ),
                                Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                              ],
                            ),
                        ),
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: context.appColors.secondaryBackground,
                          ),
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Row(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.center,
                              children: <Widget>[
                                Container(
                                  width: 44.0,
                                  height: 44.0,
                                  decoration: BoxDecoration(
                                    color: context.appColors.primary,
                                    borderRadius: BorderRadius.circular(22.0),
                                  ),
                                  alignment: AlignmentDirectional(0.0, 0.0),
                                  child:
                                    Text('A',
                                      style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                    ),
                                ),
                                Expanded(flex: 1, child:
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                    Text('List Item',
                                      style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                    ),
                                  ),
                                ),
                                Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                              ],
                            ),
                        ),
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: context.appColors.secondaryBackground,
                          ),
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Row(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.center,
                              children: <Widget>[
                                Container(
                                  width: 44.0,
                                  height: 44.0,
                                  decoration: BoxDecoration(
                                    color: context.appColors.primary,
                                    borderRadius: BorderRadius.circular(22.0),
                                  ),
                                  alignment: AlignmentDirectional(0.0, 0.0),
                                  child:
                                    Text('A',
                                      style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                    ),
                                ),
                                Expanded(flex: 1, child:
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                    Text('List Item',
                                      style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                    ),
                                  ),
                                ),
                                Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                              ],
                            ),
                        ),
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: context.appColors.secondaryBackground,
                          ),
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Row(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.center,
                              children: <Widget>[
                                Container(
                                  width: 44.0,
                                  height: 44.0,
                                  decoration: BoxDecoration(
                                    color: context.appColors.primary,
                                    borderRadius: BorderRadius.circular(22.0),
                                  ),
                                  alignment: AlignmentDirectional(0.0, 0.0),
                                  child:
                                    Text('A',
                                      style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                    ),
                                ),
                                Expanded(flex: 1, child:
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                    Text('List Item',
                                      style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                    ),
                                  ),
                                ),
                                Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                              ],
                            ),
                        ),
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: context.appColors.secondaryBackground,
                          ),
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Row(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.center,
                              children: <Widget>[
                                Container(
                                  width: 44.0,
                                  height: 44.0,
                                  decoration: BoxDecoration(
                                    color: context.appColors.primary,
                                    borderRadius: BorderRadius.circular(22.0),
                                  ),
                                  alignment: AlignmentDirectional(0.0, 0.0),
                                  child:
                                    Text('A',
                                      style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                    ),
                                ),
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                                Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                              ],
                            ),
                        ),
                        Container(
                          width: double.infinity,
                          decoration: BoxDecoration(
                            color: context.appColors.secondaryBackground,
                          ),
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Row(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.center,
                              children: <Widget>[
                                Container(
                                  width: 44.0,
                                  height: 44.0,
                                  decoration: BoxDecoration(
                                    color: context.appColors.primary,
                                    borderRadius: BorderRadius.circular(22.0),
                                  ),
                                  alignment: AlignmentDirectional(0.0, 0.0),
                                  child:
                                    Text('A',
                                      style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                    ),
                                ),
                                Expanded(flex: 1, child:
                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                    Text('List Item',
                                      style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                    ),
                                  ),
                                ),
                                Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                              ],
                            ),
                        ),
                      ].divide(SizedBox(height: 4.0)),
                    ),
                  ),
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
                      color: context.appColors.primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                ],
              ),
            ),
            StickyHeader(overlapHeaders: flag,
              header:
                [
                  Container(
                    width: double.infinity,
                    decoration: BoxDecoration(
                      color: context.appColors.primaryBackground,
                    ),
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                    alignment: AlignmentDirectional(-1.0, 0.0),
                    child:
                      Text('Header',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                  ),
                ][0],
              content: Column(mainAxisSize: MainAxisSize.min, children:
                [
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: context.appColors.secondaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 44.0,
                                height: 44.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.primary,
                                  borderRadius: BorderRadius.circular(22.0),
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Text('A',
                                    style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                                  ),
                              ),
                              Expanded(flex: 1, child:
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                                  Text('List Item',
                                    style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                                  ),
                                ),
                              ),
                              Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
                            ],
                          ),
                      ),
                    ].divide(SizedBox(height: 4.0)),
                  ),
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

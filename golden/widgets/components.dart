import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/product_card.dart';
import '/components/empty_badge.dart';
import '/components/shell.dart';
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

  final Map<String, FocusNode> _focus = {};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, dynamic> _carouselControllers = {};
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
    final name = context.select<AppState, String>((s) => s.name);
    final appCount = context.select<AppState, int>((s) => s.count);
    final value = context.select<AppState, double>((s) => s.value);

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
            Container(width: 220.0, height: 100.0, child:
              custom_widgets.RatingCard(width: 220.0, height: 100.0, caption: 'Rate us', stars: 4, ratio: 0.75, enabled: true, note: null, labels: ["a","b"],
                onRate: () async {
                  ScaffoldMessenger.of(context).hideCurrentSnackBar();
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Rated'), duration: Duration(milliseconds: 4000)),
                  );
                },
                onClear: () async {},
              ),
            ),
            InkWell(
              onTap: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Tapped'), duration: Duration(milliseconds: 4000)),
                );
              },
              child:
              Container(width: 220.0, height: 100.0, child:
                custom_widgets.RatingCard(width: 220.0, height: 100.0, caption: name, stars: appCount, ratio: 0.0, enabled: false, note: null, labels: [],
                  onRate: () async {},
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
            Padding(padding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), child:
              Container(width: MediaQuery.sizeOf(context).width * 0.50, height: (value).toDouble(), child:
                custom_widgets.Blank(width: MediaQuery.sizeOf(context).width * 0.50, height: (value).toDouble()),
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
            ProductCard(title: 'Product', price: 9.5, count: 1, featured: false, tags: <String>['new'], tint: Color(0xFFFF5722), content: const SizedBox.shrink(), onBuy: null),
            Padding(padding: EdgeInsets.all(4.0), child:
              ProductCard(title: 'Lamp', price: 24.9, count: appCount, featured: true, tags: <String>['sale', 'lamp'], tint: Color(0xFF123456), content: Text('Inside',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ), onBuy: null),
            ),
            const SizedBox.shrink() /* Missing component 9999 */,
            EmptyBadge(),
            ProductCard(title: 'Product', price: 9.5, count: 1, featured: false, tags: <String>['new'], tint: Color(0xFFFF5722), content: const SizedBox.shrink(), onBuy: null),
            Expanded(flex: 1, child:
              Container(
                width: double.infinity,
                height: 500.0,
                child: Stack(
                  children: [
                    Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                      PageView(
                        controller: _pageControllers['9401'] ??= PageController(initialPage: 0),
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
                        controller: _pageControllers['9401'] ??= PageController(initialPage: 0),
                        count: 3,
                        axisDirection: Axis.horizontal,
                        onDotClicked: (i) async {
                          await _pageControllers['9401']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
              DefaultTabController(
                length: 3,
                initialIndex: 0,
                child: Column(
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: TabBar(
                        labelColor: context.appColors.primaryText,
                        unselectedLabelColor: context.appColors.secondaryText,
                        labelStyle: context.appTextStyles.titleMedium,
                        unselectedLabelStyle: context.appTextStyles.titleMedium,
                        indicatorColor: context.appColors.primary,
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
                carouselController: _carouselControllers['9403'] ??= CarouselSliderController(),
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
            ][0],
            Container(),
            Padding(padding: EdgeInsets.all(2.0), child:
              Text('In a slot',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

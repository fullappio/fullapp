import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/sheet_body_widget.dart';
import 'package:flutter/gestures.dart';
import 'package:material_palette/material_palette.dart';
import '/flutter_flow/flutter_flow_data_table.dart';
import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;
import 'package:badges/badges.dart' as badges;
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

  final Map<String, dynamic> _ffValues = {'59': '', '60': '', '129': false, '167': '', '168': '', '169': true, '170': true, '171': true, '172': true, '173': '', '174': '', '175': 5, '176': 3, '178': 0, '179': '', '183': '', '184': ''};
  final Map<String, FocusNode> _ffFocus = {'59': FocusNode(), '60': FocusNode(), '167': FocusNode(), '174': FocusNode()};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, dynamic> _ffCarouselControllers = {};
  final Map<String, FlutterFlowDataTableController<dynamic>> _ffDataTableControllers = {};
  final Map<String, bool> _ffShaderAnimRunning = {};
  final Map<String, FlutterFlowTimerController> _ffTimerControllers = {};
  final Map<String, GlobalKey<FormState>> _ffFormKeys = {};
  final Map<String, FFSwipeableStackController> _ffSwipeableStackControllers = {};
  final Map<String, FlipCardController> _ffFlipCardControllers = {};
  final Map<String, List<RiveAnimationController>> _ffRiveControllers = {};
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
    for (final controller in _ffDataTableControllers.values) { controller.dispose(); }
    for (final controller in _ffExpandableControllers.values) { controller.dispose(); }
    super.dispose();
  }
  int pageCount = 0;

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
        drawer: Drawer(child: ListView(children: [
          ListTile(title: Text('HomePage'), onTap: () => context.pushNamed(HomePageWidget.routeName)),
        ])),
        endDrawer: Drawer(child: ListView(children: [
          ListTile(title: Text('HomePage'), onTap: () => context.pushNamed(HomePageWidget.routeName)),
        ])),
        floatingActionButton: FloatingActionButton(onPressed: () {}, backgroundColor: FlutterFlowTheme.of(context).primary, child: Icon(Icons.add)),
        body: SafeArea(
          top: true,
          child:
        ListView(
          padding: EdgeInsets.zero,
          primary: false,
          shrinkWrap: true,
          scrollDirection: Axis.vertical,
          children: <Widget>[
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Text('Hello World',
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                  ],
                ),
                Row(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                  ],
                ),
                Container(
                  width: 100.0,
                  height: 100.0,
                  decoration: BoxDecoration(
                    color: FlutterFlowTheme.of(context).secondaryBackground,
                  ),
                ),
                ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/17/600',
                  width: 200.0,
                  height: 200.0,
                  fit: BoxFit.cover,
                )),
                FFButtonWidget(
                  onPressed: () async {
                  },
                  text: 'Button',
                  options: FFButtonOptions(
                    iconPadding: EdgeInsets.all(0.0),
                    height: 40.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    color: FlutterFlowTheme.of(context).primary,
                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                    elevation: 0.0,
                    borderRadius: BorderRadius.circular(8.0),
                  ),
                ),
                Stack(
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  children: <Widget>[
                  ],
                ),
                Card(
                  clipBehavior: Clip.antiAliasWithSaveLayer,
                  color: FlutterFlowTheme.of(context).secondaryBackground,
                  elevation: 0.0,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                ),
                ListView(
                  padding: EdgeInsets.zero,
                  primary: false,
                  shrinkWrap: true,
                  scrollDirection: Axis.vertical,
                  children: <Widget>[
                  ].divide(SizedBox(height: 8.0)),
                ),
                Expanded(flex: 1, child:
                  GridView(
                    padding: EdgeInsets.zero,
                    gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                    shrinkWrap: true,
                    children: <Widget>[
                    ],
                  ),
                ),
                Spacer(flex: 1),
                Divider(thickness: 2.0, color: FlutterFlowTheme.of(context).alternate),
                SizedBox(height: 100.0, child: VerticalDivider(thickness: 2.0, color: FlutterFlowTheme.of(context).alternate)),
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
                Expanded(flex: 1, child:
                  Container(
                    width: double.infinity,
                    height: 500.0,
                    child: Stack(
                      children: [
                        Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                          PageView(
                            controller: _ffPageControllers['43'] ??= PageController(initialPage: 0),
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
                            controller: _ffPageControllers['43'] ??= PageController(initialPage: 0),
                            count: 3,
                            axisDirection: Axis.horizontal,
                            onDotClicked: (i) async {
                              await _ffPageControllers['43']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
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
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/47/600',
                          width: double.infinity,
                          height: double.infinity,
                          fit: BoxFit.cover,
                        )),
                        ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/51/600',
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
                    carouselController: _ffCarouselControllers['56'] ??= CarouselSliderController(),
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
                Expanded(flex: 1, child:
                  Container(
                    child: ExpandableNotifier(
                      controller: _ffExpandableControllers['57'] ??= ExpandableController(initialExpanded: false),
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
                Wrap(spacing: 8.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                  children: <Widget>[
                  ],
                ),
                Form(
                  key: _ffFormKeys['62'] ??= GlobalKey<FormState>(),
                  autovalidateMode: AutovalidateMode.disabled,
                  child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      TextFormField(
                        initialValue: (_ffValues['59'] ?? '').toString(),
                        focusNode: _ffFocus['59'],
                        onChanged: (v) async {
safeSetState(() { _ffValues['59'] = v; });
},
                        obscureText: false,
                        decoration: InputDecoration(
                          labelText: 'Name',
                          labelStyle: FlutterFlowTheme.of(context).labelMedium,
                          enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          filled: true,
                          fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                        ),
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                      TextFormField(
                        initialValue: (_ffValues['60'] ?? '').toString(),
                        focusNode: _ffFocus['60'],
                        onChanged: (v) async {
safeSetState(() { _ffValues['60'] = v; });
},
                        obscureText: false,
                        decoration: InputDecoration(
                          labelText: 'Email',
                          labelStyle: FlutterFlowTheme.of(context).labelMedium,
                          enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          filled: true,
                          fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                        ),
                        style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                      ),
                      FFButtonWidget(
                        onPressed: () async {
                        },
                        text: 'Submit',
                        options: FFButtonOptions(
                          iconPadding: EdgeInsets.all(0.0),
                          width: double.infinity,
                          height: 40.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          color: FlutterFlowTheme.of(context).primary,
                          textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                          elevation: 0.0,
                          borderRadius: BorderRadius.circular(8.0),
                        ),
                      ),
                    ].divide(SizedBox(height: 12.0)),
                  ),
                ),
                Expanded(flex: 1, child:
                  Builder(builder: (context) {
                    final children =
                      [
                        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/65/600',
                          width: double.infinity,
                          height: 120.0,
                          fit: BoxFit.cover,
                        )),
                        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/68/600',
                          width: double.infinity,
                          height: 180.0,
                          fit: BoxFit.cover,
                        )),
                        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/71/600',
                          width: double.infinity,
                          height: 150.0,
                          fit: BoxFit.cover,
                        )),
                        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/74/600',
                          width: double.infinity,
                          height: 110.0,
                          fit: BoxFit.cover,
                        )),
                        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/77/600',
                          width: double.infinity,
                          height: 170.0,
                          fit: BoxFit.cover,
                        )),
                        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/80/600',
                          width: double.infinity,
                          height: 130.0,
                          fit: BoxFit.cover,
                        )),
                      ];
                    return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, itemCount: children.length, itemBuilder: (context,index) => children[index]);
                  }),
                ),
                SizedBox(
                  width: 100.0,
                  height: 100.0,
                  child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _ffFlipCardControllers['86'] ??= FlipCardController(),
                    front:
                      [
                        Container(
                          width: double.infinity,
                          height: double.infinity,
                          decoration: BoxDecoration(
                            color: FlutterFlowTheme.of(context).primary,
                            borderRadius: BorderRadius.circular(8.0),
                          ),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Text('Front',
                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                            ),
                        ),
                      ][0],
                    back:
                      [
                        Container(
                          width: double.infinity,
                          height: double.infinity,
                          decoration: BoxDecoration(
                            color: FlutterFlowTheme.of(context).secondary,
                            borderRadius: BorderRadius.circular(8.0),
                          ),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Text('Back',
                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                            ),
                        ),
                      ][0],
                  ),
                ),
                Expanded(flex: 1, child:
                  FFSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _ffSwipeableStackControllers['99'] ??= FFSwipeableStackController(), children:
                    [
                      Card(
                        clipBehavior: Clip.antiAliasWithSaveLayer,
                        color: FlutterFlowTheme.of(context).secondaryBackground,
                        elevation: 4.0,
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                        child:
                          ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/90/600',
                            width: double.infinity,
                            height: double.infinity,
                            fit: BoxFit.cover,
                          )),
                      ),
                      Card(
                        clipBehavior: Clip.antiAliasWithSaveLayer,
                        color: FlutterFlowTheme.of(context).secondaryBackground,
                        elevation: 4.0,
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                        child:
                          ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/94/600',
                            width: double.infinity,
                            height: double.infinity,
                            fit: BoxFit.cover,
                          )),
                      ),
                      Card(
                        clipBehavior: Clip.antiAliasWithSaveLayer,
                        color: FlutterFlowTheme.of(context).secondaryBackground,
                        elevation: 4.0,
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
                        child:
                          ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/98/600',
                            width: double.infinity,
                            height: double.infinity,
                            fit: BoxFit.cover,
                          )),
                      ),
                    ],
                  ),
                ),
                FlutterFlowDataTable<dynamic>(
                  controller: _ffDataTableControllers['109'] ??= FlutterFlowDataTableController<dynamic>(),
                  data: List.generate(4, (index) => index),
                  columnsBuilder: (onSortChanged) => [
                    DataColumn2(
                      label: DefaultTextStyle.merge(
                        softWrap: true,
                        child:
                          Text('Edit Header 1',
                            style: FlutterFlowTheme.of(context).labelLarge,
                          ),
                      ),
                    ),
                    DataColumn2(
                      label: DefaultTextStyle.merge(
                        softWrap: true,
                        child:
                          Text('Edit Header 2',
                            style: FlutterFlowTheme.of(context).labelLarge,
                          ),
                      ),
                    ),
                    DataColumn2(
                      label: DefaultTextStyle.merge(
                        softWrap: true,
                        child:
                          Text('Edit Header 3',
                            style: FlutterFlowTheme.of(context).labelLarge,
                          ),
                      ),
                    ),
                  ],
                  dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                    color: MaterialStateProperty.all(index % 2 == 0 ? FlutterFlowTheme.of(context).secondaryBackground : FlutterFlowTheme.of(context).primaryBackground,),
                    selected: selected,
                    onSelectChanged: onSelectChanged,
                    cells: [
                      Text('Edit Column 1',
                        style: FlutterFlowTheme.of(context).bodyMedium,
                      ),
                      Text('Edit Column 2',
                        style: FlutterFlowTheme.of(context).bodyMedium,
                      ),
                      Text('Edit Column 3',
                        style: FlutterFlowTheme.of(context).bodyMedium,
                      ),
                    ].map((c) => DataCell(c)).toList(),
                  ),
                  paginated: true,
                  selectable: false,
                  hidePaginator: false,
                  showFirstLastButtons: false,
                  headingRowHeight: 56.0,
                  dataRowHeight: 48.0,
                  columnSpacing: 20.0,
                  headingRowColor: FlutterFlowTheme.of(context).primary,
                  borderRadius: BorderRadius.circular(8.0),
                  addHorizontalDivider: true,
                  addTopAndBottomDivider: false,
                  hideDefaultHorizontalDivider: true,
                  horizontalDividerColor: FlutterFlowTheme.of(context).secondaryBackground,
                  horizontalDividerThickness: 1.0,
                  addVerticalDivider: false,
                ),
                Flex(
                  direction: Axis.vertical,
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                  ],
                ),
                RichText(
                  textScaler: MediaQuery.of(context).textScaler,
                  text: TextSpan(
                    children: [
                      TextSpan(
                        text: 'RichText allows for various styles and features to be customized within one set of text, such as ',
                        style: FlutterFlowTheme.of(context).bodyMedium,
                      ),
                      TextSpan(
                        text: 'bold',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(fontWeight: FontWeight.w700),
                      ),
                      TextSpan(
                        text: ', ',
                        style: FlutterFlowTheme.of(context).bodyMedium,
                      ),
                      TextSpan(
                        text: 'italics',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(fontStyle: FontStyle.italic),
                      ),
                      TextSpan(
                        text: ', and ',
                        style: FlutterFlowTheme.of(context).bodyMedium,
                      ),
                      TextSpan(
                        text: 'underline',
                        style: FlutterFlowTheme.of(context).bodyMedium.override(decoration: TextDecoration.underline),
                      ),
                      TextSpan(
                        text: ', unlike plain text.',
                        style: FlutterFlowTheme.of(context).bodyMedium,
                      ),
                    ],
                    style: FlutterFlowTheme.of(context).bodyMedium,
                  ),
                ),
                Container(width: 200.0, height: 200.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                  child: Image.network('https://picsum.photos/seed/119/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                ),
                Icon(Icons.arrow_back, color: FlutterFlowTheme.of(context).primaryText, size: 24.0),
                FlutterFlowIconButton(
                  borderRadius: 8.0,
                  buttonSize: 40.0,
                  fillColor: FlutterFlowTheme.of(context).primary,
                  icon: Icon(Icons.arrow_back, color: FlutterFlowTheme.of(context).info, size: 24.0),
                  onPressed: () async {
                  },
                ),
                Material(color: Colors.transparent, child: ListTile(
                  title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                  trailing: Icon(Icons.arrow_forward_ios_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                  tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                )),
                Slidable(
                  endActionPane: ActionPane(
                    motion: const ScrollMotion(),
                    extentRatio: 0.25,
                    children: [
                      SlidableAction(
                        label: 'Delete',
                        backgroundColor: FlutterFlowTheme.of(context).error,
                        icon: Icons.delete_outline_rounded,
                        onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                      ),
                    ],
                  ),
                  child: Material(
                    color: Colors.transparent,
                    child: ListTile(
                      title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                      subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                      tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                      dense: false,
                      contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                    ),
                  ),
                ),
                FFVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
                FFYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
                FFCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _ffValues['128'] = range; })),
                ToggleIcon(
                  value: (_ffValues['129'] as bool? ?? false),
                  onPressed: () async {
                    safeSetState(() { _ffValues['129'] = !(_ffValues['129'] as bool? ?? false); });
                  },
                  onIcon: Icon(Icons.check_box, color: FlutterFlowTheme.of(context).primary, size: 24.0),
                  offIcon: Icon(Icons.check_box_outline_blank, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                ),
                FFAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: FlutterFlowTheme.of(context).labelMedium, fillColor: FlutterFlowTheme.of(context).secondaryBackground, playbackButtonColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate),
                FFWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
                ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
                Expanded(flex: 1, child:
                  FFGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
                ),
                FlutterFlowAdBanner(width: double.infinity, height: 50.0, showsTestAd: true),
                Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
                ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 4.0, sigmaY: 4.0),
                  child:
                    const SizedBox(),
                ),
                AspectRatio(aspectRatio: 1.000,
                  child:
                    const SizedBox(),
                ),
                RippleShaderWrap(
                  params: ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, 'amplitude': 1.0, 'speed': 1.0, 'origin1X': 1.0, 'origin1Y': -1.0, 'origin2X': -1.0, 'origin2Y': 1.0, 'originScale': 1.5}, colors: {'bgColor': Color(0xFF202329)}),
                  animationMode: ShaderAnimationMode.continuous,
                  child: Container(),
                ),
                LayoutBuilder(
                  builder: (context, constraints) {
                    return GrittyGradientShaderFill(
                      width: 200.0,
                      height: 200.0,
                      params: ShaderParams(values: {'gradientAngle': 110.41, 'gradientScale': 0.6, 'gradientOffset': -0.24, 'noiseDensity': 160.7, 'noiseIntensity': 0.65, 'stippleStrength': 0.0, 'ditherStrength': 3.66, 'ditherScale': 0.4, 'animSpeed': 0.0, 'colorCount': 2.0, 'softness': 0.0, 'exposure': 1.0, 'contrast': 1.0}, colors: {'color0': Color(0xFFEBC8D8), 'color1': Color(0xFF738CBF), 'color2': Color(0x00808080), 'color3': Color(0x00808080), 'color4': Color(0x00808080), 'color5': Color(0x00808080), 'color6': Color(0x00808080), 'color7': Color(0x00808080), 'color8': Color(0x00808080), 'color9': Color(0x00808080)}),
                      animationMode: ShaderAnimationMode.continuous,
                      cache: true,
                    );
                  },
                ),
                Transform.rotate(angle: 0.00000,
                  child:
                    const SizedBox(),
                ),
                ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/141/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
                Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _ffRiveControllers['143'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
                FFPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
                CircularPercentIndicator(percent: 0.50, radius: 60.0, lineWidth: 12.0, animation: true, animateFromLastPercent: true, center: Text('50%', style: FlutterFlowTheme.of(context).headlineSmall), progressColor: FlutterFlowTheme.of(context).primary, backgroundColor: FlutterFlowTheme.of(context).accent4),
                Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: FlutterFlowTheme.of(context).bodyMedium, value: FFLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: FFLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(locale.toString()))).toList()))),
                badges.Badge(badgeContent: Text('1', style: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: FlutterFlowTheme.of(context).primary, elevation: 4.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),
                Container(width: 370.0, height: 230.0, color: null, child: LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), lineBarsData: [LineChartBarData(spots: [FlSpot(0, 4.00), FlSpot(1, 7.00), FlSpot(2, 3.00), FlSpot(3, 8.00), FlSpot(4, 6.00), FlSpot(5, 9.00)], isCurved: true, preventCurveOverShooting: false, color: FlutterFlowTheme.of(context).primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: FlutterFlowTheme.of(context).accent1))]))),
                FFEmbed(kind: 'Live broadcast', url: '', height: 200.0),
                FlutterFlowTimer(initialTime: 60000, style: FlutterFlowTheme.of(context).headlineSmall.override(color: FlutterFlowTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _ffTimerControllers['150'] ??= FlutterFlowTimerController()),
                MouseRegion(cursor: MouseCursor.defer, opaque: false,
                  child:
                    const SizedBox(),
                ),
                BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://flutterflow.io/', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
                AlignedTooltip(
                  content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: FlutterFlowTheme.of(context).bodyLarge)),
                  triggerMode: TooltipTriggerMode.tap,
                  preferredDirection: AxisDirection.down,
                  backgroundColor: FlutterFlowTheme.of(context).secondaryBackground,
                  elevation: 4.0,
                  borderRadius: BorderRadius.circular(8.0),
                  offset: 4.0,
                  tailBaseWidth: 24.0,
                  tailLength: 12.0,
                  waitDuration: const Duration(milliseconds: 100),
                  showDuration: const Duration(milliseconds: 1500),
                  child: const SizedBox(),
                ),
                [
                  Container(),
                  Container(),
                ][true ? 0 : 1],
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
                Expanded(flex: 1, child:
                  MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: true),
                ),
                Draggable<String>(data: '',
                  feedback: const SizedBox(),
                  child: const SizedBox(),
                ),
                DragTarget<Object>(
                  onAcceptWithDetails: (details) {},
                  builder: (context, candidates, rejected) =>
                    Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: FlutterFlowTheme.of(context).primary), borderRadius: BorderRadius.circular(12.0))),
                ),
                FFChat(ai: true, hintText: 'Ask me anything...', bubbleColor: FlutterFlowTheme.of(context).primary, height: 420.0),
                TextFormField(
                  initialValue: (_ffValues['167'] ?? '').toString(),
                  focusNode: _ffFocus['167'],
                  onChanged: (v) async {
safeSetState(() { _ffValues['167'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: 'Label here...',
                    labelStyle: FlutterFlowTheme.of(context).labelMedium,
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    filled: true,
                    fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                  ),
                  style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                FlutterFlowDropDown<String>(
                  options: ['Option 1', 'Option 2', 'Option 3'],
                  onChanged: (val) async {
safeSetState(() { _ffValues['168'] = val; });
},
                  width: 200.0,
                  hintText: 'Select...',
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                  borderColor: FlutterFlowTheme.of(context).alternate,
                  borderRadius: 8.0,
                  elevation: 2.0,
                  borderWidth: 0.0,
                  margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  icon: Icon(Icons.keyboard_arrow_down_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                  textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                Checkbox(value: (_ffValues['169'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _ffValues['169'] = v; });
}, activeColor: FlutterFlowTheme.of(context).primary, checkColor: FlutterFlowTheme.of(context).info, side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)), visualDensity: VisualDensity.compact, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),
                Material(color: Colors.transparent, child:
                CheckboxListTile(
                  value: (_ffValues['170'] as bool? ?? true),
                  onChanged: (v) async {
safeSetState(() { _ffValues['170'] = v; });
},
                  title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                  tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                  activeColor: FlutterFlowTheme.of(context).primary,
                  checkColor: FlutterFlowTheme.of(context).info,
                  side: BorderSide(width: 2, color: FlutterFlowTheme.of(context).alternate),
                  visualDensity: VisualDensity.compact,
                  dense: false,
                  controlAffinity: ListTileControlAffinity.trailing,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(8.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(8.0), bottomRight: Radius.circular(8.0))),
                )),
                Switch.adaptive(value: (_ffValues['171'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _ffValues['171'] = v; });
}, activeColor: FlutterFlowTheme.of(context).primary, activeTrackColor: FlutterFlowTheme.of(context).primary, inactiveTrackColor: FlutterFlowTheme.of(context).alternate, inactiveThumbColor: FlutterFlowTheme.of(context).secondaryBackground),
                Material(color: Colors.transparent, child:
                SwitchListTile.adaptive(
                  value: (_ffValues['172'] as bool? ?? true),
                  onChanged: (v) async {
safeSetState(() { _ffValues['172'] = v; });
},
                  title: Text('Title', style: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText)),
                  tileColor: FlutterFlowTheme.of(context).secondaryBackground,
                  activeThumbColor: FlutterFlowTheme.of(context).alternate,
                  activeTrackColor: FlutterFlowTheme.of(context).primary,
                  dense: false,
                  controlAffinity: ListTileControlAffinity.trailing,
                )),
                FlutterFlowRadioButton(options: ['Option 1', 'Option 2', 'Option 3'].toList(), onChanged: (val) async {
safeSetState(() { _ffValues['173'] = val; });
}, radioButtonColor: FlutterFlowTheme.of(context).primary, direction: Axis.vertical, initialValue: 'Option 1', textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), selectedTextStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText), inactiveRadioButtonColor: FlutterFlowTheme.of(context).secondaryText, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.start, buttonOnRight: false,),
                PinCodeTextField(
                  appContext: context,
                  focusNode: _ffFocus['174'],
                  length: 6,
                  textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  keyboardType: TextInputType.number,
                  animationType: AnimationType.slide,
                  obscureText: false,
                  obscuringCharacter: '*',
                  blinkWhenObscuring: false,
                  blinkDuration: const Duration(milliseconds: 500),
                  hintCharacter: '●',
                  autoFocus: true,
                  enablePinAutofill: false,
                  mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                  readOnly: false,
                  useHapticFeedback: false,
                  enableActiveFill: false,
                  showCursor: true,
                  errorTextSpace: 16.0,
                  pinTheme: PinTheme(shape: PinCodeFieldShape.box, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: FlutterFlowTheme.of(context).primaryText, inactiveColor: FlutterFlowTheme.of(context).alternate, selectedColor: FlutterFlowTheme.of(context).primary),
                  onChanged: (v) async {
safeSetState(() { _ffValues['174'] = v; });
},
                ),
                Slider(min: 0.0, max: 10.0, value: ((_ffValues['175'] as num?)?.toDouble() ?? 5), activeColor: FlutterFlowTheme.of(context).primary, inactiveColor: FlutterFlowTheme.of(context).alternate, onChanged: (v) => safeSetState(() { _ffValues['175'] = double.parse(v.toStringAsFixed(2)); })),
                RatingBar.builder(onRatingUpdate: (v) async {
safeSetState(() { _ffValues['176'] = v; });
}, itemBuilder: (context, index) => Icon(Icons.star_rounded, color: FlutterFlowTheme.of(context).primary), direction: Axis.horizontal, initialRating: ((_ffValues['176'] as num?)?.toDouble() ?? 3), unratedColor: FlutterFlowTheme.of(context).accent1, itemCount: 5, itemSize: 24.0, glowColor: FlutterFlowTheme.of(context).primary,),
                FFCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: FlutterFlowTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: FlutterFlowTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
                Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: FlutterFlowTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: FlutterFlowTheme.of(context).alternate, width: 2.0)), child:
                  FlutterFlowCountController(count: (_ffValues['178'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _ffValues['178'] = c; });
}, stepSize: 1, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: FlutterFlowTheme.of(context).secondaryText, incrementColor: FlutterFlowTheme.of(context).primary, disabledColor: FlutterFlowTheme.of(context).alternate, textStyle: FlutterFlowTheme.of(context).titleLarge.override(color: FlutterFlowTheme.of(context).primary, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
                ),
                FlutterFlowChoiceChips(options: [ChipData('Option 1'), ChipData('Option 2'), ChipData('Option 3')], onChanged: (val) async {
safeSetState(() { _ffValues['179'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).info)), unselectedChipStyle: ChipStyle(backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: FlutterFlowTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).secondaryText))),
                FFPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _ffValues['180'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: FlutterFlowTheme.of(context).info, size: 16.0), buttonOptions: FFButtonOptions(width: 200.0, height: 40.0, color: FlutterFlowTheme.of(context).primary, textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
                FFCheckboxGroup(options: ['Option 1', 'Option 2', 'Option 3'], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), uncheckedTextStyle: FlutterFlowTheme.of(context).bodyMedium, activeColor: FlutterFlowTheme.of(context).primary, checkboxBorderColor: FlutterFlowTheme.of(context).secondaryText, checkColor: FlutterFlowTheme.of(context).info, onChanged: (vals) => safeSetState(() { _ffValues['181'] = vals; })),
                ClipRect(child: Signature(controller: _ffSignatures['182'] ??= SignatureController(penStrokeWidth: 2.0, penColor: FlutterFlowTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, height: 120.0,),),
                FlutterFlowDropDown<String>(
                  options: ['Option 1', 'Option 2', 'Option 3'],
                  onChanged: (val) async {
safeSetState(() { _ffValues['183'] = val; });
},
                  width: 200.0,
                  hintText: 'Select...',
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                  borderColor: FlutterFlowTheme.of(context).alternate,
                  borderRadius: 8.0,
                  multiSelect: true,
                  onMultiChanged: (vals) => safeSetState(() { _ffValues['183'] = vals; }),
                  searchable: true, searchHintText: 'Search...',
                  maxHeight: 240.0,
                  elevation: 2.0,
                  borderWidth: 0.0,
                  margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  focusBorderColor: Color(0xFFE53935),
                  menuOffset: const Offset(4.0, 8.0),
                  icon: Icon(Icons.keyboard_arrow_down_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                  textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                FlutterFlowDropDown<String>(
                  options: ['Option 1', 'Option 2', 'Option 3'],
                  onChanged: (val) async {
safeSetState(() { _ffValues['184'] = val; });
},
                  width: 200.0,
                  hintText: 'Select...',
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                  borderColor: FlutterFlowTheme.of(context).alternate,
                  borderRadius: 8.0,
                  elevation: 2.0,
                  borderWidth: 0.0,
                  margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  focusBorderColor: Color(0xFFE53935),
                  menuOffset: const Offset(0.0, 8.0),
                  icon: Icon(Icons.keyboard_arrow_down_rounded, color: FlutterFlowTheme.of(context).secondaryText, size: 24.0),
                  textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                ),
                FFCalendar(rangeSelection: true, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 2, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: true, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: FlutterFlowTheme.of(context).titleMedium, dayOfWeekStyle: FlutterFlowTheme.of(context).labelMedium, dateStyle: FlutterFlowTheme.of(context).bodyMedium, selectedDateStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: FlutterFlowTheme.of(context).bodyMedium, bookedDateStyle: FlutterFlowTheme.of(context).bodyMedium, inactiveDateStyle: FlutterFlowTheme.of(context).bodyMedium, color: FlutterFlowTheme.of(context).primary, iconColor: FlutterFlowTheme.of(context).secondaryText, classic: true, onChange: (range) => safeSetState(() { _ffValues['185'] = range; })),
                Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, gridData: FlGridData(show: true), borderData: FlBorderData(show: true), titlesData: FlTitlesData(bottomTitles: AxisTitles(axisNameWidget: Text('Month', style: FlutterFlowTheme.of(context).bodyMedium.override(fontSize: 16.0)), axisNameSize: 28.0, sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: FlutterFlowTheme.of(context).bodyMedium.override()))), leftTitles: AxisTitles(axisNameWidget: Text('Sales', style: FlutterFlowTheme.of(context).bodyMedium.override()), axisNameSize: 26.0, sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: FlutterFlowTheme.of(context).bodyMedium.override()))), topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)), rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false))), lineBarsData: [LineChartBarData(spots: [FlSpot(0, 4.00), FlSpot(1, 7.00), FlSpot(2, 3.00), FlSpot(3, 8.00), FlSpot(4, 6.00), FlSpot(5, 9.00)], isCurved: true, preventCurveOverShooting: false, color: FlutterFlowTheme.of(context).primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: FlutterFlowTheme.of(context).accent1))])), Align(alignment: const AlignmentDirectional(1.0, -1.0), child: Container(padding: const EdgeInsets.all(5.0), decoration: BoxDecoration(border: Border.all(color: Colors.black, width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: FlutterFlowTheme.of(context).primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('2026'))])])))])),
                Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [BarChart(BarChartData(barTouchData: BarTouchData(enabled: false), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 4.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 1, barRods: [BarChartRodData(toY: 7.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 3.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 3, barRods: [BarChartRodData(toY: 8.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 4, barRods: [BarChartRodData(toY: 6.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 5, barRods: [BarChartRodData(toY: 9.00, color: FlutterFlowTheme.of(context).primary, width: 12.0)])])), Align(alignment: const AlignmentDirectional(1.0, -1.0), child: Container(padding: const EdgeInsets.all(5.0), decoration: BoxDecoration(border: Border.all(color: Colors.black, width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: FlutterFlowTheme.of(context).primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('Bars'))])])))])),
                FFButtonWidget(
                  onPressed: () async {
                    final apiResult = await FFApi.call('GET', 'https://', body: '');
                    // Create Document(collection: items, fields: name: )  — needs its online service set up in the exported project
                    dynamic createdDocument;
                    // Update Document()  — needs its online service set up in the exported project
                    // Delete Document()  — needs its online service set up in the exported project
                    // Insert Row(table: items)  — needs its online service set up in the exported project
                    dynamic insertedRow;
                    // Update Row(filter: id = 1, table: items)  — needs its online service set up in the exported project
                    // Delete Row(filter: id = 1, table: items)  — needs its online service set up in the exported project
                    // Query Rows(limit: 10, table: items)  — needs its online service set up in the exported project
                    dynamic rows;
                    // SQLite Query(query: SELECT * FROM items)  — needs its online service set up in the exported project
                    dynamic sqliteResult;
                    // Refresh Database Request()  — needs its online service set up in the exported project
                    // Algolia Search(index: items, max: 20)  — needs its online service set up in the exported project
                    dynamic algoliaResults;
                    // Simple Search()  — needs its online service set up in the exported project
                    dynamic searchResults;
                    // Login(provider: Email)  — needs its online service set up in the exported project
                    // Log Out()  — needs its online service set up in the exported project
                    // Create Account()  — needs its online service set up in the exported project
                    // Reset Password()  — needs its online service set up in the exported project
                    // Phone Sign In(phone: +1)  — needs its online service set up in the exported project
                    // Verify SMS Code()  — needs its online service set up in the exported project
                    // Update Email()  — needs its online service set up in the exported project
                    // Update Password()  — needs its online service set up in the exported project
                    // Delete User()  — needs its online service set up in the exported project
                    context.pushNamed(HomePageWidget.routeName, transition: TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                    context.safePop();
                    await launchURL('https://');
                    scaffoldKey.currentState!.openDrawer();
                    if (scaffoldKey.currentState!.isDrawerOpen || scaffoldKey.currentState!.isEndDrawerOpen) {
                      Navigator.pop(context);
                    }
                    await showModalBottomSheet(isScrollControlled: true, isDismissible: true, context: context, builder: (context) => SheetBodyWidget());
                    // Expand Image()  — needs its online service set up in the exported project
                    // Launch Map(latitude: 48.8566, longitude: 2.3522)  — needs its online service set up in the exported project
                    ScaffoldMessenger.of(context).hideCurrentSnackBar();
                    ScaffoldMessenger.of(context).showSnackBar(
                      SnackBar(content: Text('Saved!'), duration: Duration(milliseconds: 4000)),
                    );
                    ScaffoldMessenger.of(context).hideCurrentSnackBar();
                    await showDialog(
                      context: context,
                      builder: (alertDialogContext) => AlertDialog(
                        title: Text('Heads up'),
                        content: Text(''),
                        actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))],
                      ),
                    );
                    var confirmDialogResponse = await showDialog<bool>(
                      context: context,
                      builder: (alertDialogContext) => AlertDialog(
                        title: Text('Are you sure?'),
                        content: Text(''),
                        actions: [
                          TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: Text('Cancel')),
                          TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: Text('Confirm')),
                        ],
                      ),
                    ) ?? false;
                    await showDialog(
                      context: context,
                      builder: (alertDialogContext) => AlertDialog(title: Text('Info'), content: Text(''), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: Text('Ok'))]),
                    );
                    await showDialog(barrierDismissible: true, context: context, builder: (dialogContext) => Dialog(child: SheetBodyWidget()));
                    Navigator.pop(context);
                    // Page View: no page view selected
                    // Tab Bar(index: 0)  — needs its online service set up in the exported project
                    // Carousel: no carousel selected
                    // Toggle Expandable: no expandable selected
                    // Clear Text Fields()  — needs its online service set up in the exported project
                    // Set Form Field()  — needs its online service set up in the exported project
                    // Reset Form Fields()  — needs its online service set up in the exported project
                    final formValid = false;
                    FocusScope.of(context).unfocus();
                    // Multiselect(action: Select All)  — needs its online service set up in the exported project
                    // Color Picker(initial: #4B39EF)  — needs its online service set up in the exported project
                    dynamic colorPicked;
                    // Walkthrough(action: Start)  — needs its online service set up in the exported project
                    // Google Map(latitude: 48.8566, longitude: 2.3522, zoom: 12)  — needs its online service set up in the exported project
                    FFAppState().count = FFAppState().count + 0;
                    safeSetState(() {});
                    pageCount = pageCount + 1;
                    safeSetState(() {});
                    pageCount = pageCount + 1;
                    safeSetState(() {});
                    safeSetState(() {});
                    setDarkModeSetting(context, ThemeMode.dark);
                    await setAppLanguage(context, 'en');
                    // Update Text Scaling(factor: 1.0)  — needs its online service set up in the exported project
                    // Update App Badge Count(count: 0)  — needs its online service set up in the exported project
                    await Future.delayed(const Duration(milliseconds: 1000));
                    await Clipboard.setData(ClipboardData(text: ''));
                    HapticFeedback.lightImpact();
                    if (!kIsWeb) { await Permission.camera.request(); }
                    debugPrint('');
                    SemanticsService.announce('', TextDirection.ltr);
                    _ffEventSubscriptions['Page']?.cancel();
                    await launchUrl(Uri(scheme: 'tel', path: '',));
                    await launchUrl(Uri(scheme: 'mailto', path: '', query: {'subject': '', 'body': '',}.entries.map((MapEntry<String, String> e) => '${Uri.encodeComponent(e.key)}=${Uri.encodeComponent(e.value)}').join('&'),));
                    if (isiOS) { await launchUrl(Uri.parse("sms:${''}&body=${Uri.encodeComponent('')}")); }
                    else { await launchUrl(Uri(scheme: 'sms', path: '', queryParameters: <String, String>{'body': '',},)); }
                    final datePicked = await showDatePicker(context: context, initialDate: getCurrentTimestamp, firstDate: DateTime(1900), lastDate: DateTime(2050));
                    ffPeriodicTimers['periodicAction']?.cancel();
                    ffPeriodicTimers['periodicAction'] = InstantTimer.periodic(duration: Duration(milliseconds: 1000), callback: (timer) async { }, startImmediately: true,);
                    ffPeriodicTimers['periodicAction']?.cancel();
                    final scannedCode = await FlutterBarcodeScanner.scanBarcode('#C62828', 'Cancel', true, ScanMode.QR,);
                    bool biometricVerified = false;
                    final _localAuth = LocalAuthentication();
                    bool _isBiometricSupported = await _localAuth.isDeviceSupported();
                    bool canCheckBiometrics = await _localAuth.canCheckBiometrics;
                    if (_isBiometricSupported && canCheckBiometrics) {
                      try { biometricVerified = await _localAuth.authenticate(localizedReason: ''); } on PlatformException { biometricVerified = false; }
                      safeSetState(() {});
                    }
                    // Download File(filename: file.pdf, url: https://)  — needs its online service set up in the exported project
                    // Log Firebase Event(event: button_clicked)  — needs its online service set up in the exported project
                    // Upload/Save Media(max_width: 0, media: Image, source: Camera or Gallery)  — needs its online service set up in the exported project
                    dynamic uploadedFileUrl;
                    // Clear Uploaded Data()  — needs its online service set up in the exported project
                    soundPlayer ??= AudioPlayer();
                    if (soundPlayer!.playing) { await soundPlayer!.stop(); }
                    soundPlayer!.setUrl('').then((_) => soundPlayer!.play());
                    soundPlayer?.stop();
                    safeSetState(() { _ffSignatures['']?.clear(); });
                    final uploadedSignatureUrlImage = await _ffSignatures['']?.toPngBytes();
                    if (uploadedSignatureUrlImage == null) { showSnackbar(context, 'Signature is empty.'); return; }
                    // Uploading needs the online storage service; the PNG bytes are in uploadedSignatureUrlImage.
                    String? uploadedSignatureUrl;
                    // Start Audio Recording()  — needs its online service set up in the exported project
                    // Stop Audio Recording()  — needs its online service set up in the exported project
                    dynamic recordedAudio;
                    // Trigger Push Notification(page: 1)  — needs its online service set up in the exported project
                    // OneSignal Notification()  — needs its online service set up in the exported project
                    await Share.share('');
                    // Stripe Payment(amount: 1000, currency: usd)  — needs its online service set up in the exported project
                    dynamic paymentId;
                    // Braintree Payment(amount: 10, currency: USD)  — needs its online service set up in the exported project
                    dynamic transactionId;
                    // Razorpay Payment(amount: 1000, currency: INR)  — needs its online service set up in the exported project
                    dynamic razorpayPaymentId;
                    // RevenueCat(action: Purchase)  — needs its online service set up in the exported project
                    dynamic didPurchase;
                    // AdMob Interstitial()  — needs its online service set up in the exported project
                    // Gemini()  — needs its online service set up in the exported project
                    dynamic geminiResponse;
                    // AI Agent(agent: assistant)  — needs its online service set up in the exported project
                    dynamic agentResponse;
                    // Generate Image()  — needs its online service set up in the exported project
                    dynamic generatedImage;
                    // Generate Video()  — needs its online service set up in the exported project
                    dynamic generatedVideo;
                    // Text to Speech()  — needs its online service set up in the exported project
                    // Speech to Text()  — needs its online service set up in the exported project
                    dynamic transcript;
                    await actions.uppercaseMessage(context, 'All widgets');
                    functions.greeting('Ada');
                    await action_blocks.myActionBlock(context,);
                    // Execute Callback: onSubmit (a component's callback parameter)
                    if ((FFAppState().flag == true) || (FFAppState().count > 1)) {
                      context.safePop();
                    } else if (FFAppState().count == 0) {
                      await Future.delayed(const Duration(milliseconds: 10));
                    } else {
                      return;
                    }
                    while (FFAppState().count < 3) {
                      break;
                    }
                    await Future.wait([
                      Future(() async {
                        await Future.delayed(const Duration(milliseconds: 1));
                      }),
                      Future(() async {
                      }),
                    ]);
                    try {
                      await Future.delayed(const Duration(milliseconds: 1));
                    } catch (e) {
                    }
                  },
                  text: 'Button',
                  options: FFButtonOptions(
                    iconPadding: EdgeInsets.all(0.0),
                    height: 40.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    color: FlutterFlowTheme.of(context).primary,
                    textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                    elevation: 0.0,
                    borderRadius: BorderRadius.circular(8.0),
                  ),
                ),
              ],
            ),
          ].divide(SizedBox(height: 8.0)),
        ),
        ),
      ),
    );
  }
}

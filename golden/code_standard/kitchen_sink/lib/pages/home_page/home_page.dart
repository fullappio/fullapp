import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/sheet_body.dart';
import 'package:material_palette/material_palette.dart';
import '/core/widgets/full_data_table.dart';
import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;
import 'package:badges/badges.dart' as badges;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';
import '/core/api.dart';
import '/core/languages.dart';
import '/core/navigation.dart';
import '/core/widgets/full_ad_banner.dart';
import '/core/widgets/full_audio_player.dart';
import '/core/widgets/full_button.dart';
import '/core/widgets/full_calendar.dart';
import '/core/widgets/full_chat.dart';
import '/core/widgets/full_checkbox_group.dart';
import '/core/widgets/full_choice_chips.dart';
import '/core/widgets/full_count_controller.dart';
import '/core/widgets/full_credit_card_form.dart';
import '/core/widgets/full_drop_down.dart';
import '/core/widgets/full_embed.dart';
import '/core/widgets/full_google_map.dart';
import '/core/widgets/full_pdf_viewer.dart';
import '/core/widgets/full_place_picker.dart';
import '/core/widgets/full_radio_button.dart';
import '/core/widgets/full_swipeable_stack.dart';
import '/core/widgets/full_timer.dart';
import '/core/widgets/full_video_player.dart';
import '/core/widgets/full_web_view.dart';
import '/core/widgets/full_youtube_player.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'59': '', '60': '', '129': false, '167': '', '168': '', '169': true, '170': true, '171': true, '172': true, '173': '', '174': '', '175': 5, '176': 3, '178': 0, '179': '', '183': '', '184': ''};
  final Map<String, FocusNode> _focus = {'59': FocusNode(), '60': FocusNode(), '167': FocusNode(), '174': FocusNode()};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, dynamic> _carouselControllers = {};
  final Map<String, FullDataTableController<dynamic>> _dataTableControllers = {};
  final Map<String, FullTimerController> _timerControllers = {};
  final Map<String, GlobalKey<FormState>> _formKeys = {};
  final Map<String, FullSwipeableStackController> _swipeableStackControllers = {};
  final Map<String, FlipCardController> _flipCardControllers = {};
  final Map<String, List<RiveAnimationController>> _riveControllers = {};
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
    for (final controller in _dataTableControllers.values) { controller.dispose(); }
    for (final controller in _expandableControllers.values) { controller.dispose(); }
    super.dispose();
  }
  int pageCount = 0;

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
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: AppTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        drawer: Drawer(child: ListView(children: [
          ListTile(title: Text('HomePage'), onTap: () => context.pushNamed(HomePage.routeName)),
        ])),
        endDrawer: Drawer(child: ListView(children: [
          ListTile(title: Text('HomePage'), onTap: () => context.pushNamed(HomePage.routeName)),
        ])),
        floatingActionButton: FloatingActionButton(onPressed: () {}, backgroundColor: AppTheme.of(context).primary, child: Icon(Icons.add)),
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
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                    color: AppTheme.of(context).secondaryBackground,
                  ),
                ),
                ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/17/600',
                  width: 200.0,
                  height: 200.0,
                  fit: BoxFit.cover,
                )),
                SizedBox(height: 40.0, child: ElevatedButton(
                  onPressed: () async {
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.of(context).primary,
                    foregroundColor: Color(0xFFFFFFFF),
                    elevation: 0.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  ),
                  child: Text('Button', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
                )),
                Stack(
                  alignment: AlignmentDirectional(-1.0, -1.0),
                  children: <Widget>[
                  ],
                ),
                Card(
                  clipBehavior: Clip.antiAliasWithSaveLayer,
                  color: AppTheme.of(context).secondaryBackground,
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
                Divider(thickness: 2.0, color: AppTheme.of(context).alternate),
                SizedBox(height: 100.0, child: VerticalDivider(thickness: 2.0, color: AppTheme.of(context).alternate)),
                Expanded(flex: 1, child:
                  DefaultTabController(
                    length: 3,
                    initialIndex: 0,
                    child: Column(
                      children: [
                        Align(
                          alignment: Alignment(0.0, 0),
                          child: TabBar(
                            labelColor: AppTheme.of(context).primaryText,
                            unselectedLabelColor: AppTheme.of(context).secondaryText,
                            labelStyle: AppTheme.of(context).titleMedium,
                            unselectedLabelStyle: AppTheme.of(context).titleMedium,
                            indicatorColor: AppTheme.of(context).primary,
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
                            controller: _pageControllers['43'] ??= PageController(initialPage: 0),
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
                            controller: _pageControllers['43'] ??= PageController(initialPage: 0),
                            count: 3,
                            axisDirection: Axis.horizontal,
                            onDotClicked: (i) async {
                              await _pageControllers['43']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                              safeSetState(() {});
                            },
                            effect: smooth_page_indicator.SlideEffect(
                              spacing: 8.0,
                              radius: 8.0,
                              dotWidth: 8.0,
                              dotHeight: 8.0,
                              dotColor: AppTheme.of(context).accent1,
                              activeDotColor: AppTheme.of(context).primary,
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
                    carouselController: _carouselControllers['56'] ??= CarouselSliderController(),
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
                      controller: _expandableControllers['57'] ??= ExpandableController(initialExpanded: false),
                      child: ExpandablePanel(
                        header: Text('Expandable header', style: AppTheme.of(context).titleMedium),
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
                  key: _formKeys['62'] ??= GlobalKey<FormState>(),
                  autovalidateMode: AutovalidateMode.disabled,
                  child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      TextFormField(
                        key: ValueKey('59-${_values['59#'] ?? 0}'),
                        initialValue: (_values['59'] ?? '').toString(),
                        focusNode: _focus['59'],
                        onChanged: (v) async {
safeSetState(() { _values['59'] = v; });
},
                        obscureText: false,
                        decoration: InputDecoration(
                          labelText: 'Name',
                          labelStyle: AppTheme.of(context).labelMedium,
                          enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          filled: true,
                          fillColor: AppTheme.of(context).secondaryBackground,
                        ),
                        style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                      ),
                      TextFormField(
                        key: ValueKey('60-${_values['60#'] ?? 0}'),
                        initialValue: (_values['60'] ?? '').toString(),
                        focusNode: _focus['60'],
                        onChanged: (v) async {
safeSetState(() { _values['60'] = v; });
},
                        obscureText: false,
                        decoration: InputDecoration(
                          labelText: 'Email',
                          labelStyle: AppTheme.of(context).labelMedium,
                          enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                          filled: true,
                          fillColor: AppTheme.of(context).secondaryBackground,
                        ),
                        style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                      ),
                      SizedBox(width: double.infinity, height: 40.0, child: ElevatedButton(
                        onPressed: () async {
                        },
                        style: ElevatedButton.styleFrom(
                          backgroundColor: AppTheme.of(context).primary,
                          foregroundColor: Color(0xFFFFFFFF),
                          elevation: 0.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                        ),
                        child: Text('Submit', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
                      )),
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
                  child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['86'] ??= FlipCardController(),
                    front:
                      [
                        Container(
                          width: double.infinity,
                          height: double.infinity,
                          decoration: BoxDecoration(
                            color: AppTheme.of(context).primary,
                            borderRadius: BorderRadius.circular(8.0),
                          ),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Text('Front',
                              style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                            ),
                        ),
                      ][0],
                    back:
                      [
                        Container(
                          width: double.infinity,
                          height: double.infinity,
                          decoration: BoxDecoration(
                            color: AppTheme.of(context).secondary,
                            borderRadius: BorderRadius.circular(8.0),
                          ),
                          alignment: AlignmentDirectional(0.0, 0.0),
                          child:
                            Text('Back',
                              style: AppTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF)),
                            ),
                        ),
                      ][0],
                  ),
                ),
                Expanded(flex: 1, child:
                  FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _swipeableStackControllers['99'] ??= FullSwipeableStackController(), children:
                    [
                      Card(
                        clipBehavior: Clip.antiAliasWithSaveLayer,
                        color: AppTheme.of(context).secondaryBackground,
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
                        color: AppTheme.of(context).secondaryBackground,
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
                        color: AppTheme.of(context).secondaryBackground,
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
                Expanded(flex: 1, child:
                  FullDataTable<dynamic>(
                    controller: _dataTableControllers['109'] ??= FullDataTableController<dynamic>(),
                    data: List.generate(4, (index) => index),
                    columnsBuilder: (onSortChanged) => [
                      DataColumn2(
                        label: DefaultTextStyle.merge(
                          softWrap: true,
                          child:
                            Text('Edit Header 1',
                              style: AppTheme.of(context).labelLarge,
                            ),
                        ),
                      ),
                      DataColumn2(
                        label: DefaultTextStyle.merge(
                          softWrap: true,
                          child:
                            Text('Edit Header 2',
                              style: AppTheme.of(context).labelLarge,
                            ),
                        ),
                      ),
                      DataColumn2(
                        label: DefaultTextStyle.merge(
                          softWrap: true,
                          child:
                            Text('Edit Header 3',
                              style: AppTheme.of(context).labelLarge,
                            ),
                        ),
                      ),
                    ],
                    dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                      color: MaterialStateProperty.all(index % 2 == 0 ? AppTheme.of(context).secondaryBackground : AppTheme.of(context).primaryBackground,),
                      selected: selected,
                      onSelectChanged: onSelectChanged,
                      cells: [
                        Text('Edit Column 1',
                          style: AppTheme.of(context).bodyMedium,
                        ),
                        Text('Edit Column 2',
                          style: AppTheme.of(context).bodyMedium,
                        ),
                        Text('Edit Column 3',
                          style: AppTheme.of(context).bodyMedium,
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
                    headingRowColor: AppTheme.of(context).primary,
                    borderRadius: BorderRadius.circular(8.0),
                    addHorizontalDivider: true,
                    addTopAndBottomDivider: false,
                    hideDefaultHorizontalDivider: true,
                    horizontalDividerColor: AppTheme.of(context).secondaryBackground,
                    horizontalDividerThickness: 1.0,
                    addVerticalDivider: false,
                  ),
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
                        style: AppTheme.of(context).bodyMedium,
                      ),
                      TextSpan(
                        text: 'bold',
                        style: AppTheme.of(context).bodyMedium.override(fontWeight: FontWeight.w700),
                      ),
                      TextSpan(
                        text: ', ',
                        style: AppTheme.of(context).bodyMedium,
                      ),
                      TextSpan(
                        text: 'italics',
                        style: AppTheme.of(context).bodyMedium.override(fontStyle: FontStyle.italic),
                      ),
                      TextSpan(
                        text: ', and ',
                        style: AppTheme.of(context).bodyMedium,
                      ),
                      TextSpan(
                        text: 'underline',
                        style: AppTheme.of(context).bodyMedium.override(decoration: TextDecoration.underline),
                      ),
                      TextSpan(
                        text: ', unlike plain text.',
                        style: AppTheme.of(context).bodyMedium,
                      ),
                    ],
                    style: AppTheme.of(context).bodyMedium,
                  ),
                ),
                Container(width: 200.0, height: 200.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                  child: Image.network('https://picsum.photos/seed/119/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                ),
                Icon(Icons.arrow_back, color: AppTheme.of(context).primaryText, size: 24.0),
                Material(
                  color: AppTheme.of(context).primary,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  clipBehavior: Clip.antiAlias,
                  child: InkWell(
                    onTap: () async {
                    },
                    child: SizedBox(width: 40.0, height: 40.0, child: Center(child: Icon(Icons.arrow_back, color: AppTheme.of(context).info, size: 24.0))),
                  ),
                ),
                Material(color: Colors.transparent, child: ListTile(
                  title: Text('Title', style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText)),
                  trailing: Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                  tileColor: AppTheme.of(context).secondaryBackground,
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
                        backgroundColor: AppTheme.of(context).error,
                        icon: Icons.delete_outline_rounded,
                        onPressed: (_) { print('SlidableActionWidget pressed ...'); },
                      ),
                    ],
                  ),
                  child: Material(
                    color: Colors.transparent,
                    child: ListTile(
                      title: Text('Title', style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                      subtitle: Text('Subtitle', style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText)),
                      tileColor: AppTheme.of(context).secondaryBackground,
                      dense: false,
                      contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                    ),
                  ),
                ),
                FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
                FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
                FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, onChange: (range) => safeSetState(() { _values['128'] = range; })),
                IconButton(
                  onPressed: () async {
                    safeSetState(() { _values['129'] = !(_values['129'] as bool? ?? false); });
                  },
                  icon: (_values['129'] as bool? ?? false) ? Icon(Icons.check_box, color: AppTheme.of(context).primary, size: 24.0) : Icon(Icons.check_box_outline_blank, color: AppTheme.of(context).secondaryText, size: 24.0),
                ),
                FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText), elevation: 0.0, durationTextStyle: AppTheme.of(context).labelMedium, fillColor: AppTheme.of(context).secondaryBackground, playbackButtonColor: AppTheme.of(context).primary, activeTrackColor: AppTheme.of(context).primary, inactiveTrackColor: AppTheme.of(context).alternate),
                FullWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
                ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
                Expanded(flex: 1, child:
                  FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
                ),
                FullAdBanner(width: double.infinity, height: 50.0, showsTestAd: true),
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
                Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _riveControllers['143'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
                FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
                CircularPercentIndicator(percent: 0.50, radius: 60.0, lineWidth: 12.0, animation: true, animateFromLastPercent: true, center: Text('50%', style: AppTheme.of(context).headlineSmall), progressColor: AppTheme.of(context).primary, backgroundColor: AppTheme.of(context).accent4),
                Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, style: AppTheme.of(context).bodyMedium, value: AppLocalizations.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLocalizations.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
                badges.Badge(badgeContent: Text('1', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: AppTheme.of(context).primary, elevation: 4.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),
                Container(width: 370.0, height: 230.0, color: null, child: LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: AppTheme.of(context).secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), lineBarsData: [LineChartBarData(spots: [FlSpot(0, 4.00), FlSpot(1, 7.00), FlSpot(2, 3.00), FlSpot(3, 8.00), FlSpot(4, 6.00), FlSpot(5, 9.00)], isCurved: true, preventCurveOverShooting: false, color: AppTheme.of(context).primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: AppTheme.of(context).accent1))]))),
                FullEmbed(kind: 'Live broadcast', url: '', height: 200.0),
                FullTimer(initialTime: 60000, style: AppTheme.of(context).headlineSmall.override(color: AppTheme.of(context).primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['150'] ??= FullTimerController()),
                MouseRegion(cursor: MouseCursor.defer, opaque: false,
                  child:
                    const SizedBox(),
                ),
                BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://flutterflow.io/', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
                AlignedTooltip(
                  content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: AppTheme.of(context).bodyLarge)),
                  triggerMode: TooltipTriggerMode.tap,
                  preferredDirection: AxisDirection.down,
                  backgroundColor: AppTheme.of(context).secondaryBackground,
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
                ][0],
                StickyHeader(overlapHeaders: false,
                  header:
                    [
                      Container(
                        width: double.infinity,
                        decoration: BoxDecoration(
                          color: AppTheme.of(context).primaryBackground,
                        ),
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 10.0, 16.0, 10.0),
                        alignment: AlignmentDirectional(-1.0, 0.0),
                        child:
                          Text('Header',
                            style: AppTheme.of(context).titleMedium.override(color: AppTheme.of(context).primaryText),
                          ),
                      ),
                    ][0],
                  content: Column(mainAxisSize: MainAxisSize.min, children:
                    [
                      Material(color: Colors.transparent, child: ListTile(
                        title: Text('Item 1', style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                        trailing: Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                        tileColor: AppTheme.of(context).secondaryBackground,
                        dense: false,
                        contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                      )),
                      Material(color: Colors.transparent, child: ListTile(
                        title: Text('Item 2', style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                        trailing: Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                        tileColor: AppTheme.of(context).secondaryBackground,
                        dense: false,
                        contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                      )),
                      Material(color: Colors.transparent, child: ListTile(
                        title: Text('Item 3', style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                        trailing: Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                        tileColor: AppTheme.of(context).secondaryBackground,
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
                    Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: AppTheme.of(context).primary), borderRadius: BorderRadius.circular(12.0))),
                ),
                FullChat(ai: true, hintText: 'Ask me anything...', bubbleColor: AppTheme.of(context).primary, height: 420.0),
                TextFormField(
                  key: ValueKey('167-${_values['167#'] ?? 0}'),
                  initialValue: (_values['167'] ?? '').toString(),
                  focusNode: _focus['167'],
                  onChanged: (v) async {
safeSetState(() { _values['167'] = v; });
},
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: 'Label here...',
                    labelStyle: AppTheme.of(context).labelMedium,
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    filled: true,
                    fillColor: AppTheme.of(context).secondaryBackground,
                  ),
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
                SizedBox(width: 200.0, child: DropdownButtonFormField<String>(
                  hint: Text('Select...'),
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  elevation: 2,
                  icon: Icon(Icons.keyboard_arrow_down_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                  items: [
                    DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
                    DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
                    DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
                  ],
                  onChanged: (val) async {
safeSetState(() { _values['168'] = val; });
},
                  decoration: InputDecoration(
                    filled: true,
                    fillColor: AppTheme.of(context).secondaryBackground,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 0.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 1.0), borderRadius: BorderRadius.circular(8.0)),
                  ),
                )),
                Checkbox(value: (_values['169'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _values['169'] = v; });
}, activeColor: AppTheme.of(context).primary, checkColor: AppTheme.of(context).info, side: BorderSide(width: 2, color: AppTheme.of(context).alternate), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)), visualDensity: VisualDensity.compact, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),
                Material(color: Colors.transparent, child:
                CheckboxListTile(
                  value: (_values['170'] as bool? ?? true),
                  onChanged: (v) async {
safeSetState(() { _values['170'] = v; });
},
                  title: Text('Title', style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText)),
                  tileColor: AppTheme.of(context).secondaryBackground,
                  activeColor: AppTheme.of(context).primary,
                  checkColor: AppTheme.of(context).info,
                  side: BorderSide(width: 2, color: AppTheme.of(context).alternate),
                  visualDensity: VisualDensity.compact,
                  dense: false,
                  controlAffinity: ListTileControlAffinity.trailing,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(8.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(8.0), bottomRight: Radius.circular(8.0))),
                )),
                Switch.adaptive(value: (_values['171'] as bool? ?? true), onChanged: (v) async {
safeSetState(() { _values['171'] = v; });
}, activeColor: AppTheme.of(context).primary, activeTrackColor: AppTheme.of(context).primary, inactiveTrackColor: AppTheme.of(context).alternate, inactiveThumbColor: AppTheme.of(context).secondaryBackground),
                Material(color: Colors.transparent, child:
                SwitchListTile.adaptive(
                  value: (_values['172'] as bool? ?? true),
                  onChanged: (v) async {
safeSetState(() { _values['172'] = v; });
},
                  title: Text('Title', style: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primaryText)),
                  subtitle: Text('Subtitle', style: AppTheme.of(context).labelMedium.override(color: AppTheme.of(context).secondaryText)),
                  tileColor: AppTheme.of(context).secondaryBackground,
                  activeThumbColor: AppTheme.of(context).alternate,
                  activeTrackColor: AppTheme.of(context).primary,
                  dense: false,
                  controlAffinity: ListTileControlAffinity.trailing,
                )),
                FullRadioButton(options: ['Option 1', 'Option 2', 'Option 3'].toList(), onChanged: (val) async {
safeSetState(() { _values['173'] = val; });
}, radioButtonColor: AppTheme.of(context).primary, direction: Axis.vertical, initialValue: 'Option 1', textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), selectedTextStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText), inactiveRadioButtonColor: AppTheme.of(context).secondaryText, optionHeight: 32.0, margin: EdgeInsets.all(0.0), alignment: WrapAlignment.start, buttonOnRight: false,),
                PinCodeTextField(
                  appContext: context,
                  focusNode: _focus['174'],
                  length: 6,
                  textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                  pinTheme: PinTheme(shape: PinCodeFieldShape.box, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: AppTheme.of(context).primaryText, inactiveColor: AppTheme.of(context).alternate, selectedColor: AppTheme.of(context).primary),
                  onChanged: (v) async {
safeSetState(() { _values['174'] = v; });
},
                ),
                Slider(min: 0.0, max: 10.0, value: ((_values['175'] as num?)?.toDouble() ?? 5), activeColor: AppTheme.of(context).primary, inactiveColor: AppTheme.of(context).alternate, onChanged: (v) => safeSetState(() { _values['175'] = double.parse(v.toStringAsFixed(2)); })),
                RatingBar.builder(onRatingUpdate: (v) async {
safeSetState(() { _values['176'] = v; });
}, itemBuilder: (context, index) => Icon(Icons.star_rounded, color: AppTheme.of(context).primary), direction: Axis.horizontal, initialRating: ((_values['176'] as num?)?.toDouble() ?? 3), unratedColor: AppTheme.of(context).accent1, itemCount: 5, itemSize: 24.0, glowColor: AppTheme.of(context).primary,),
                FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: AppTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: AppTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
                Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: AppTheme.of(context).secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: AppTheme.of(context).alternate, width: 2.0)), child:
                  FullCountController(count: (_values['178'] as int?) ?? 0, updateCount: (c) async {
safeSetState(() { _values['178'] = c; });
}, stepSize: 1, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: AppTheme.of(context).secondaryText, incrementColor: AppTheme.of(context).primary, disabledColor: AppTheme.of(context).alternate, textStyle: AppTheme.of(context).titleLarge.override(color: AppTheme.of(context).primary, fontWeight: FontWeight.w600), contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
                ),
                FullChoiceChips(options: [FullChipData('Option 1'), FullChipData('Option 2'), FullChipData('Option 3')], onChanged: (val) async {
safeSetState(() { _values['179'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).info)), unselectedChipStyle: FullChipStyle(backgroundColor: AppTheme.of(context).secondaryBackground, elevation: 0.0, borderColor: AppTheme.of(context).alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).secondaryText))),
                FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['180'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: AppTheme.of(context).info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: AppTheme.of(context).primary, textStyle: AppTheme.of(context).titleSmall.override(color: AppTheme.of(context).info), elevation: 0.0, borderSide: BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: EdgeInsets.all(0.0))),
                FullCheckboxGroup(options: ['Option 1', 'Option 2', 'Option 3'], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), uncheckedTextStyle: AppTheme.of(context).bodyMedium, activeColor: AppTheme.of(context).primary, checkboxBorderColor: AppTheme.of(context).secondaryText, checkColor: AppTheme.of(context).info, onChanged: (vals) => safeSetState(() { _values['181'] = vals; })),
                ClipRect(child: Signature(controller: _signatures['182'] ??= SignatureController(penStrokeWidth: 2.0, penColor: AppTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: AppTheme.of(context).secondaryBackground, height: 120.0,),),
                FullDropDown<String>(
                  options: ['Option 1', 'Option 2', 'Option 3'],
                  onChanged: (val) async {
safeSetState(() { _values['183'] = val; });
},
                  width: 200.0,
                  hintText: 'Select...',
                  fillColor: AppTheme.of(context).secondaryBackground,
                  borderColor: AppTheme.of(context).alternate,
                  borderRadius: 8.0,
                  multiSelect: true,
                  onMultiChanged: (vals) => safeSetState(() { _values['183'] = vals; }),
                  searchable: true, searchHintText: 'Search...',
                  maxHeight: 240.0,
                  elevation: 2.0,
                  borderWidth: 0.0,
                  margin: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  focusBorderColor: Color(0xFFE53935),
                  menuOffset: const Offset(4.0, 8.0),
                  icon: Icon(Icons.keyboard_arrow_down_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                  textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
                SizedBox(width: 200.0, child: DropdownButtonFormField<String>(
                  hint: Text('Select...'),
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  elevation: 2,
                  icon: Icon(Icons.keyboard_arrow_down_rounded, color: AppTheme.of(context).secondaryText, size: 24.0),
                  items: [
                    DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
                    DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
                    DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
                  ],
                  onChanged: (val) async {
safeSetState(() { _values['184'] = val; });
},
                  decoration: InputDecoration(
                    filled: true,
                    fillColor: AppTheme.of(context).secondaryBackground,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 0.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0xFFE53935), width: 1.0), borderRadius: BorderRadius.circular(8.0)),
                  ),
                )),
                FullCalendar(rangeSelection: true, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 2, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: true, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: AppTheme.of(context).titleMedium, dayOfWeekStyle: AppTheme.of(context).labelMedium, dateStyle: AppTheme.of(context).bodyMedium, selectedDateStyle: AppTheme.of(context).titleSmall.override(color: Colors.white), todayDateStyle: AppTheme.of(context).bodyMedium, bookedDateStyle: AppTheme.of(context).bodyMedium, inactiveDateStyle: AppTheme.of(context).bodyMedium, color: AppTheme.of(context).primary, iconColor: AppTheme.of(context).secondaryText, classic: true, onChange: (range) => safeSetState(() { _values['185'] = range; })),
                Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: AppTheme.of(context).secondaryBackground, gridData: FlGridData(show: true), borderData: FlBorderData(show: true), titlesData: FlTitlesData(bottomTitles: AxisTitles(axisNameWidget: Text('Month', style: AppTheme.of(context).bodyMedium.override(fontSize: 16.0)), axisNameSize: 28.0, sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: AppTheme.of(context).bodyMedium.override()))), leftTitles: AxisTitles(axisNameWidget: Text('Sales', style: AppTheme.of(context).bodyMedium.override()), axisNameSize: 26.0, sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: AppTheme.of(context).bodyMedium.override()))), topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)), rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false))), lineBarsData: [LineChartBarData(spots: [FlSpot(0, 4.00), FlSpot(1, 7.00), FlSpot(2, 3.00), FlSpot(3, 8.00), FlSpot(4, 6.00), FlSpot(5, 9.00)], isCurved: true, preventCurveOverShooting: false, color: AppTheme.of(context).primary, barWidth: 2.0, dashArray: null, dotData: FlDotData(show: false), belowBarData: BarAreaData(show: true, color: AppTheme.of(context).accent1))])), Align(alignment: const AlignmentDirectional(1.0, -1.0), child: Container(padding: const EdgeInsets.all(5.0), decoration: BoxDecoration(border: Border.all(color: Colors.black, width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: AppTheme.of(context).primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('2026'))])])))])),
                Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [BarChart(BarChartData(barTouchData: BarTouchData(enabled: false), backgroundColor: AppTheme.of(context).secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 4.00, color: AppTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 1, barRods: [BarChartRodData(toY: 7.00, color: AppTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 3.00, color: AppTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 3, barRods: [BarChartRodData(toY: 8.00, color: AppTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 4, barRods: [BarChartRodData(toY: 6.00, color: AppTheme.of(context).primary, width: 12.0)]), BarChartGroupData(x: 5, barRods: [BarChartRodData(toY: 9.00, color: AppTheme.of(context).primary, width: 12.0)])])), Align(alignment: const AlignmentDirectional(1.0, -1.0), child: Container(padding: const EdgeInsets.all(5.0), decoration: BoxDecoration(border: Border.all(color: Colors.black, width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: AppTheme.of(context).primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('Bars'))])])))])),
                SizedBox(height: 40.0, child: FullButton(
                  onPressed: () async {
                    // ignore: unused_local_variable
                    final apiResult = await ApiClient.call('GET', 'https://', body: '');
                    context.pushNamed(HomePage.routeName, transition: TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                    context.safePop();
                    await launchURL('https://');
                    scaffoldKey.currentState!.openDrawer();
                    if (scaffoldKey.currentState!.isDrawerOpen || scaffoldKey.currentState!.isEndDrawerOpen) {
                      Navigator.pop(context);
                    }
                    await showModalBottomSheet(isScrollControlled: true, isDismissible: true, context: context, builder: (context) => SheetBody());
                    await launchMap(location: LatLng(48.8566, 2.3522), title: '',);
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
                    // ignore: unused_local_variable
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
                    await showDialog(barrierDismissible: true, context: context, builder: (dialogContext) => Dialog(child: SheetBody()));
                    Navigator.pop(context);
                    // Page View: no page view selected
                    // Carousel: no carousel selected
                    // Toggle Expandable: no expandable selected
                    safeSetState(() { _values['59'] = ''; _values['59#'] = ((_values['59#'] as int?) ?? 0) + 1; _values['60'] = ''; _values['60#'] = ((_values['60#'] as int?) ?? 0) + 1; _values['167'] = ''; _values['167#'] = ((_values['167#'] as int?) ?? 0) + 1; _values['174'] = ''; _values['174#'] = ((_values['174#'] as int?) ?? 0) + 1; });
                    safeSetState(() { _values.remove('59'); _values['59#'] = ((_values['59#'] as int?) ?? 0) + 1; _values.remove('60'); _values['60#'] = ((_values['60#'] as int?) ?? 0) + 1; _values.remove('167'); _values['167#'] = ((_values['167#'] as int?) ?? 0) + 1; _values.remove('168'); _values.remove('169'); _values.remove('171'); _values.remove('173'); _values.remove('174'); _values['174#'] = ((_values['174#'] as int?) ?? 0) + 1; _values.remove('175'); _values.remove('176'); _values.remove('178'); _values.remove('179'); _values.remove('181'); _values.remove('183'); _values.remove('184'); });
                    // ignore: unused_local_variable
                    final formValid = false;
                    FocusScope.of(context).unfocus();
                    // ignore: unused_local_variable
                    final colorPicked = await showFFColorPicker(context, currentColor: Color(0xFF4B39EF), showRecentColors: true, allowOpacity: true, textColor: AppTheme.of(context).primaryText, secondaryTextColor: AppTheme.of(context).secondaryText, backgroundColor: AppTheme.of(context).secondaryBackground, primaryButtonBackgroundColor: AppTheme.of(context).primary, primaryButtonTextColor: Colors.white, primaryButtonBorderColor: Colors.transparent, displayAsBottomSheet: isMobileWidth(context),);
                    AppState().count = AppState().count + 0;
                    safeSetState(() {});
                    pageCount = pageCount + 1;
                    safeSetState(() {});
                    pageCount = pageCount + 1;
                    safeSetState(() {});
                    safeSetState(() {});
                    setDarkModeSetting(context, ThemeMode.dark);
                    await setAppLanguage(context, 'en');
                    setTextScaleFactorSetting(context, 1.0);
                    if (isiOS) { FlutterAppBadger.updateBadgeCount(0); }
                    await Future.delayed(const Duration(milliseconds: 1000));
                    await Clipboard.setData(ClipboardData(text: ''));
                    HapticFeedback.lightImpact();
                    if (!kIsWeb) { await Permission.camera.request(); }
                    debugPrint('');
                    SemanticsService.announce('', TextDirection.ltr);
                    _eventSubscriptions['Page']?.cancel();
                    await launchUrl(Uri(scheme: 'tel', path: '',));
                    await launchUrl(Uri(scheme: 'mailto', path: '', query: {'subject': '', 'body': '',}.entries.map((MapEntry<String, String> e) => '${Uri.encodeComponent(e.key)}=${Uri.encodeComponent(e.value)}').join('&'),));
                    if (isiOS) { await launchUrl(Uri.parse("sms:${''}&body=${Uri.encodeComponent('')}")); }
                    else { await launchUrl(Uri(scheme: 'sms', path: '', queryParameters: <String, String>{'body': '',},)); }
                    // ignore: unused_local_variable
                    final datePicked = await showDatePicker(context: context, initialDate: getCurrentTimestamp, firstDate: DateTime(1900), lastDate: DateTime(2050));
                    periodicTimers['periodicAction']?.cancel();
                    periodicTimers['periodicAction'] = InstantTimer.periodic(duration: Duration(milliseconds: 1000), callback: (timer) async { }, startImmediately: true,);
                    periodicTimers['periodicAction']?.cancel();
                    // ignore: unused_local_variable
                    final scannedCode = await FlutterBarcodeScanner.scanBarcode('#C62828', 'Cancel', true, ScanMode.QR,);
                    // ignore: unused_local_variable
                    bool biometricVerified = false;
                    final _localAuth = LocalAuthentication();
                    bool _isBiometricSupported = await _localAuth.isDeviceSupported();
                    bool canCheckBiometrics = await _localAuth.canCheckBiometrics;
                    if (_isBiometricSupported && canCheckBiometrics) {
                      try { biometricVerified = await _localAuth.authenticate(localizedReason: ''); } on PlatformException { biometricVerified = false; }
                      safeSetState(() {});
                    }
                    await downloadFile(filename: 'file.pdf', url: 'https://',);
                    soundPlayer ??= AudioPlayer();
                    if (soundPlayer!.playing) { await soundPlayer!.stop(); }
                    soundPlayer!.setUrl('').then((_) => soundPlayer!.play());
                    soundPlayer?.stop();
                    safeSetState(() { _signatures['']?.clear(); });
                    appAudioRecorder ??= AudioRecorder();
                    await startAudioRecording(context, audioRecorder: appAudioRecorder!,);
                    // ignore: unused_local_variable
                    String? recordedAudio;
                    await stopAudioRecording(audioRecorder: appAudioRecorder, audioName: 'recordedFileBytes', onRecordingComplete: (audioFilePath, audioBytes) { recordedAudio = audioFilePath; lastRecordedAudio = audioBytes; },);
                    await Share.share('');
                    // ignore: unused_local_variable
                    final currentPageLink = (() {
                      final uri = Uri.parse(ModalRoute.of(context)?.settings.name ?? '/');
                      return '' + uri.path +
                          (uri.hasQuery ? '?${uri.query}' : '') +
                          (uri.hasFragment ? '#${uri.fragment}' : '');
                    })();
                    await actions.uppercaseMessage(context, 'All widgets');
                    functions.greeting('Ada');
                    await action_blocks.myActionBlock(context,);
                    // Execute Callback: onSubmit (a component's callback parameter)
                    if ((AppState().flag == true) || (AppState().count > 1)) {
                      context.safePop();
                    } else if (AppState().count == 0) {
                      await Future.delayed(const Duration(milliseconds: 10));
                    } else {
                      return;
                    }
                    while (AppState().count < 3) {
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
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.of(context).primary,
                    foregroundColor: Color(0xFFFFFFFF),
                    elevation: 0.0,
                    padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  ),
                  loadingColor: Color(0xFFFFFFFF),
                  child: Text('Button', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
                )),
              ],
            ),
          ].divide(SizedBox(height: 8.0)),
        ),
        ),
      ),
    );
  }
}

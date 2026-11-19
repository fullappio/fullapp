import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/pages/mes_rendez_vous_page/mes_rendez_vous_page.dart';
import '/pages/prise_rendez_vous_page/prise_rendez_vous_page.dart';
import '/core/data_table.dart';
import 'package:smooth_page_indicator/smooth_page_indicator.dart' as smooth_page_indicator;
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key, this.parameter1});
  final String? parameter1;


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'330': '', '331': ''};
  final Map<String, FocusNode> _focus = {'330': FocusNode(), '331': FocusNode()};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
  final Map<String, dynamic> _carouselControllers = {};
  final Map<String, FullDataTableController<dynamic>> _dataTableControllers = {};
  final Map<String, GlobalKey<FormState>> _formKeys = {};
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
  String pageField1 = '';

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      await actions.customAction1(context);
    });
  }

  @override
  Widget build(BuildContext context) {
    final rendezVous = context.select<AppState, List<dynamic>>((s) => s.rendezVous);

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
          title: Text(AppLocalizations.of(context)!.homePage, style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        floatingActionButton: FloatingActionButton(onPressed: () {}, backgroundColor: context.appColors.primary, child: Icon(Icons.add)),
        body: SafeArea(
          top: true,
          child:
        BackendQuery(requestKey: queryRequestKey('4:Api:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
          stream: (limit) => backendStream('4', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
          cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
          loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
          builder: (context, query4) =>
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Padding(padding: EdgeInsets.all(20.0), child:
                ListView(
                  padding: EdgeInsets.zero,
                  primary: false,
                  shrinkWrap: true,
                  scrollDirection: Axis.vertical,
                  children: <Widget>[
                    Container(
                      width: double.infinity,
                      decoration: BoxDecoration(
                        gradient: LinearGradient(colors: [context.appColors.primary, context.appColors.secondary], begin: AlignmentDirectional(0.0, -1.0), end: AlignmentDirectional(0, 1.0)),
                        borderRadius: BorderRadius.circular(20.0),
                      ),
                      padding: EdgeInsets.all(24.0),
                      alignment: AlignmentDirectional(0.0, 0.0),
                      child:
                        Column(
                          mainAxisSize: MainAxisSize.max,
                          mainAxisAlignment: MainAxisAlignment.start,
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: (() {
                            final items273 = ((rendezVous) as List? ?? const []);
                            return List<Widget>.generate(items273.length, (erwIndex) {
                              // ignore: unused_local_variable
                              final erw = items273[erwIndex];
                              return [
                                Icon(Icons.event_available, color: Color(0xFFFFFFFF), size: 48.0),
                              ].first;
                            });
                          })().divide(SizedBox(height: 8.0)),
                        ),
                    ),
                    Text(AppLocalizations.of(context)!.reservezVotreRendezVous,
                      style: context.appTextStyles.bodyLarge.override(color: Color(0xFFFFFFFF)),
                    ),
                    FullButton(
                      onPressed: () async {
                        context.pushNamed(PriseRendezVousPage.routeName, transition: TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
                      },
                      text: AppLocalizations.of(context)!.prendreRendezVous,
                      icon: Icon(Icons.calendar_month, size: 24.0),
                      options: FullButtonOptions(
                        iconPadding: EdgeInsets.all(0.0),
                        width: double.infinity,
                        height: 52.0,
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                        color: context.appColors.primary,
                        textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                        elevation: 0.0,
                        borderRadius: BorderRadius.circular(12.0),
                      ),
                    ),
                    FullButton(
                      onPressed: () async {
                        context.pushNamed(MesRendezVousPage.routeName);
                      },
                      text: AppLocalizations.of(context)!.mesRendezVous,
                      icon: Icon(Icons.list_alt, size: 24.0),
                      options: FullButtonOptions(
                        iconPadding: EdgeInsets.all(0.0),
                        width: double.infinity,
                        height: 52.0,
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                        color: context.appColors.secondaryBackground,
                        textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.primary),
                        elevation: 0.0,
                        borderSide: BorderSide(color: context.appColors.primary, width: 1.0),
                        borderRadius: BorderRadius.circular(12.0),
                      ),
                    ),
                    Text(AppLocalizations.of(context)!.nosServices,
                      style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
                    ),
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: context.appColors.secondaryBackground,
                      elevation: 1.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                      child:
                        Padding(padding: EdgeInsets.all(12.0), child:
                          Material(color: Colors.transparent, child: ListTile(
                            title: Text(AppLocalizations.of(context)!.consultation, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                            subtitle: Text(AppLocalizations.of(context)!.text30MinPremierRendez, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                            trailing: Icon(Icons.medical_services, color: context.appColors.primaryText, size: 24.0),
                            tileColor: context.appColors.secondaryBackground,
                            dense: false,
                            contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                          )),
                        ),
                    ),
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: context.appColors.secondaryBackground,
                      elevation: 1.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                      child:
                        Padding(padding: EdgeInsets.all(12.0), child:
                          FullAnimatedWidget(id: '293', effects: [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
                            Material(color: Colors.transparent, child: ListTile(
                              title: Text(AppLocalizations.of(context)!.bilanComplet, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                              subtitle: Text(AppLocalizations.of(context)!.text60MinExamenApprofondi, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                              trailing: Icon(Icons.assignment, color: context.appColors.primaryText, size: 24.0),
                              tileColor: context.appColors.secondaryBackground,
                              dense: false,
                              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                            )),
                          ),
                        ),
                    ),
                    FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primary), elevation: 0.0, durationTextStyle: context.appTextStyles.labelMedium, fillColor: context.appColors.secondaryBackground, playbackButtonColor: context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate),
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: context.appColors.secondaryBackground,
                      elevation: 1.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                      child:
                        Padding(padding: EdgeInsets.all(12.0), child:
                          Material(color: Colors.transparent, child: ListTile(
                            title: Text(AppLocalizations.of(context)!.urgence, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                            subtitle: Text(AppLocalizations.of(context)!.text15MinCreneauPrioritaire, style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                            trailing: Icon(Icons.bolt, color: context.appColors.primaryText, size: 24.0),
                            tileColor: context.appColors.secondaryBackground,
                            dense: false,
                            contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                          )),
                        ),
                    ),
                  ].divide(SizedBox(height: 16.0)),
                ),
              ),
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.helloWorld,
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  ),
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          FullButton(
                            onPressed: () async {
                            },
                            text: AppLocalizations.of(context)!.button,
                            options: FullButtonOptions(
                              iconPadding: EdgeInsets.all(0.0),
                              height: 40.0,
                              padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                              color: context.appColors.primary,
                              textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                              elevation: 0.0,
                              borderRadius: BorderRadius.circular(8.0),
                            ),
                          ),
                          Row(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: <Widget>[
                              Container(
                                width: 100.0,
                                height: 100.0,
                                decoration: BoxDecoration(
                                  color: context.appColors.secondaryBackground,
                                ),
                                alignment: AlignmentDirectional(0.0, 0.0),
                                child:
                                  Row(
                                    mainAxisSize: MainAxisSize.max,
                                    mainAxisAlignment: MainAxisAlignment.start,
                                    crossAxisAlignment: CrossAxisAlignment.center,
                                    children: <Widget>[
                                      Column(
                                        mainAxisSize: MainAxisSize.max,
                                        mainAxisAlignment: MainAxisAlignment.start,
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: <Widget>[
                                          ListView(
                                            padding: EdgeInsets.zero,
                                            primary: false,
                                            shrinkWrap: true,
                                            scrollDirection: Axis.vertical,
                                            children: <Widget>[
                                              Card(
                                                clipBehavior: Clip.antiAliasWithSaveLayer,
                                                color: context.appColors.secondaryBackground,
                                                elevation: 2.0,
                                                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                                                child:
                                                  Padding(padding: EdgeInsets.all(12.0), child:
                                                    Stack(
                                                      alignment: AlignmentDirectional(-1.0, -1.0),
                                                      children: <Widget>[
                                                        GridView(
                                                          padding: EdgeInsets.zero,
                                                          gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                                                          shrinkWrap: true,
                                                          children: <Widget>[
                                                            Spacer(flex: 1),
                                                            Divider(height: 2.0, thickness: 1.0, color: context.appColors.alternate),
                                                            Container(
                                                              height: 300.0,
                                                              child: Stack(
                                                                children: [
                                                                  Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
                                                                    PageView(
                                                                      controller: _pageControllers['318'] ??= PageController(initialPage: 0),
                                                                      onPageChanged: (_) => safeSetState(() {}),
                                                                      scrollDirection: Axis.horizontal,
                                                                      children: [
                                                                        DefaultTabController(
                                                                          length: 2,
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
                                                                                  padding: EdgeInsets.all(4.0),
                                                                                  tabs: [
                                                                                    Tab(
                                                                                      text: 'Tab 1',
                                                                                    ),
                                                                                    Tab(
                                                                                      text: 'Tab 2',
                                                                                    ),
                                                                                  ],
                                                                                  onTap: (i) async {
                                                                                    [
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
                                                                                    SizedBox(height: 40.0, child: VerticalDivider(thickness: 1.0, color: context.appColors.alternate)),
                                                                                    Container(
                                                                                      child: ExpandableNotifier(
                                                                                        controller: _expandableControllers['321'] ??= ExpandableController(initialExpanded: false),
                                                                                        child: ExpandablePanel(
                                                                                          header: Text(AppLocalizations.of(context)!.expandableHeader, style: context.appTextStyles.titleMedium),
                                                                                          collapsed: Container(),
                                                                                          expanded: Column(
                                                                                            mainAxisSize: MainAxisSize.min,
                                                                                            children: <Widget>[
                                                                                              Wrap(spacing: 8.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                                                                                                children: <Widget>[
                                                                                                  Container(
                                                                                                    width: double.infinity,
                                                                                                    height: 180.0,
                                                                                                    child: CarouselSlider(
                                                                                                      items:
                                                                                                        [
                                                                                                          ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/10/600',
                                                                                                            width: double.infinity,
                                                                                                            height: double.infinity,
                                                                                                            fit: BoxFit.cover,
                                                                                                          )),
                                                                                                          ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/11/600',
                                                                                                            width: double.infinity,
                                                                                                            height: double.infinity,
                                                                                                            fit: BoxFit.cover,
                                                                                                          )),
                                                                                                          ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/12/600',
                                                                                                            width: double.infinity,
                                                                                                            height: double.infinity,
                                                                                                            fit: BoxFit.cover,
                                                                                                          )),
                                                                                                          [
                                                                                                            Text(AppLocalizations.of(context)!.shownWhenTheCondition,
                                                                                                              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                                                                                                            ),
                                                                                                            Form(
                                                                                                              key: _formKeys['333'] ??= GlobalKey<FormState>(),
                                                                                                              autovalidateMode: AutovalidateMode.disabled,
                                                                                                              child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                                                                                                                children: <Widget>[
                                                                                                                  TextFormField(
                                                                                                                    initialValue: (_values['330'] ?? '').toString(),
                                                                                                                    focusNode: _focus['330'],
                                                                                                                    onChanged: (v) async {
safeSetState(() { _values['330'] = v; });
},
                                                                                                                    obscureText: false,
                                                                                                                    decoration: InputDecoration(
                                                                                                                      labelText: AppLocalizations.of(context)!.name,
                                                                                                                      labelStyle: context.appTextStyles.labelMedium,
                                                                                                                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      filled: true,
                                                                                                                      fillColor: context.appColors.secondaryBackground,
                                                                                                                    ),
                                                                                                                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                                                                                                                  ),
                                                                                                                  TextFormField(
                                                                                                                    initialValue: (_values['331'] ?? '').toString(),
                                                                                                                    focusNode: _focus['331'],
                                                                                                                    onChanged: (v) async {
safeSetState(() { _values['331'] = v; });
},
                                                                                                                    obscureText: false,
                                                                                                                    decoration: InputDecoration(
                                                                                                                      labelText: AppLocalizations.of(context)!.email,
                                                                                                                      labelStyle: context.appTextStyles.labelMedium,
                                                                                                                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                                                                                                                      filled: true,
                                                                                                                      fillColor: context.appColors.secondaryBackground,
                                                                                                                    ),
                                                                                                                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                                                                                                                  ),
                                                                                                                  FullButton(
                                                                                                                    onPressed: () async {
                                                                                                                    },
                                                                                                                    text: AppLocalizations.of(context)!.submit,
                                                                                                                    options: FullButtonOptions(
                                                                                                                      iconPadding: EdgeInsets.all(0.0),
                                                                                                                      width: double.infinity,
                                                                                                                      height: 40.0,
                                                                                                                      padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                                                                                                                      color: context.appColors.primary,
                                                                                                                      textStyle: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF)),
                                                                                                                      elevation: 0.0,
                                                                                                                      borderRadius: BorderRadius.circular(8.0),
                                                                                                                    ),
                                                                                                                  ),
                                                                                                                  ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 4.0, sigmaY: 4.0),
                                                                                                                    child:
                                                                                                                      const SizedBox(),
                                                                                                                  ),
                                                                                                                ].divide(SizedBox(height: 12.0)),
                                                                                                              ),
                                                                                                            ),
                                                                                                          ][0],
                                                                                                        ],
                                                                                                      carouselController: _carouselControllers['326'] ??= CarouselSliderController(),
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
                                                                                                ],
                                                                                              ),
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
                                                                                  ],
                                                                                ),
                                                                              ),
                                                                            ],
                                                                          ),
                                                                        ),
                                                                      ],
                                                                    ),
                                                                  ),
                                                                  Align(alignment: AlignmentDirectional(-1.0, 1.0), child: Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 16.0), child:
                                                                    smooth_page_indicator.SmoothPageIndicator(
                                                                      controller: _pageControllers['318'] ??= PageController(initialPage: 0),
                                                                      count: 1,
                                                                      axisDirection: Axis.horizontal,
                                                                      onDotClicked: (i) async {
                                                                        await _pageControllers['318']!.animateToPage(i, duration: Duration(milliseconds: 500), curve: Curves.ease);
                                                                        safeSetState(() {});
                                                                      },
                                                                      effect: smooth_page_indicator.ExpandingDotsEffect(
                                                                        expansionFactor: 3.0,
                                                                        spacing: 8.0,
                                                                        radius: 16.0,
                                                                        dotWidth: 16.0,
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
                                                      ],
                                                    ),
                                                  ),
                                              ),
                                            ].divide(SizedBox(height: 8.0)),
                                          ),
                                        ],
                                      ),
                                    ],
                                  ),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ],
                  ),
                ],
              ),
              Container(width: 370.0, height: 230.0, color: null, child: BarChart(BarChartData(barTouchData: BarTouchData(enabled: false), backgroundColor: context.appColors.secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 4.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 1, barRods: [BarChartRodData(toY: 7.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 3.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 3, barRods: [BarChartRodData(toY: 8.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 4, barRods: [BarChartRodData(toY: 6.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 5, barRods: [BarChartRodData(toY: 9.00, color: context.appColors.primary, width: 12.0)])]))),
              FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: [], titleStyle: context.appTextStyles.titleMedium, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.titleSmall.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['336'] = range; })),
              Container(width: 370.0, height: 230.0, color: null, child: BarChart(BarChartData(barTouchData: BarTouchData(enabled: false), backgroundColor: context.appColors.secondaryBackground, gridData: FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 4.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 1, barRods: [BarChartRodData(toY: 7.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 3.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 3, barRods: [BarChartRodData(toY: 8.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 4, barRods: [BarChartRodData(toY: 6.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 5, barRods: [BarChartRodData(toY: 9.00, color: context.appColors.primary, width: 12.0)])]))),
              FullDataTable<dynamic>(
                controller: _dataTableControllers['338'] ??= FullDataTableController<dynamic>(),
                data: List.generate(4, (index) => index),
                columnsBuilder: (onSortChanged) => [
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context)!.name,
                          style: context.appTextStyles.labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context)!.role,
                          style: context.appTextStyles.labelLarge,
                        ),
                    ),
                  ),
                  DataColumn2(
                    label: DefaultTextStyle.merge(
                      softWrap: true,
                      child:
                        Text(AppLocalizations.of(context)!.status,
                          style: context.appTextStyles.labelLarge,
                        ),
                    ),
                  ),
                ],
                dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
                  color: MaterialStateProperty.all(index % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
                  selected: selected,
                  onSelectChanged: onSelectChanged,
                  cells: [
                    Text(AppLocalizations.of(context)!.editColumn1,
                      style: context.appTextStyles.bodyMedium,
                    ),
                    Text(AppLocalizations.of(context)!.editColumn2,
                      style: context.appTextStyles.bodyMedium,
                    ),
                    Text(AppLocalizations.of(context)!.editColumn3,
                      style: context.appTextStyles.bodyMedium,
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
                headingRowColor: context.appColors.primary,
                borderRadius: BorderRadius.circular(8.0),
                addHorizontalDivider: true,
                addTopAndBottomDivider: false,
                hideDefaultHorizontalDivider: true,
                horizontalDividerColor: context.appColors.secondaryBackground,
                horizontalDividerThickness: 1.0,
                addVerticalDivider: false,
              ),
              FullChat(hintText: 'Type message here', bubbleColor: context.appColors.primary, height: 420.0),
              ListTile(leading: CircleAvatar(child: Text('S')), title: Text(AppLocalizations.of(context)!.sam, style: context.appTextStyles.titleMedium), subtitle: Text(AppLocalizations.of(context)!.seeYouTomorrow), trailing: const Text('12:30'), tileColor: context.appColors.secondaryBackground),
              FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: '', titleStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primary), elevation: 0.0, durationTextStyle: context.appTextStyles.labelMedium, fillColor: context.appColors.secondaryBackground, playbackButtonColor: context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate),
              Text(pageField1,
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: context.appColors.secondaryBackground,
                ),
                alignment: AlignmentDirectional(0.0, 0.0),
                child:
                  Card(
                    clipBehavior: Clip.antiAliasWithSaveLayer,
                    color: context.appColors.secondaryBackground,
                    elevation: 2.0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  ),
              ),
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                width: 300.0,
                height: 200.0,
                fit: BoxFit.cover,
              )),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: context.appColors.secondaryBackground,
                ),
                alignment: AlignmentDirectional(0.0, 0.0),
                child:
                  Container(
                    width: 100.0,
                    height: 100.0,
                    decoration: BoxDecoration(
                      color: context.appColors.secondaryBackground,
                    ),
                    alignment: AlignmentDirectional(0.0, 0.0),
                    child:
                      Text(AppLocalizations.of(context)!.helloWorld,
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                  ),
              ),
            ],
          ),
        ),
        ),
      ),
    );
  }
}

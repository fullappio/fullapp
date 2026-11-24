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
import '/core/widgets/full_checkbox_group.dart';
import '/core/widgets/full_choice_chips.dart';
import '/core/widgets/full_count_controller.dart';
import '/core/widgets/full_credit_card_form.dart';
import '/core/widgets/full_drop_down.dart';
import '/core/widgets/full_gen_u_i_chat.dart';
import '/core/widgets/full_google_map.dart';
import '/core/widgets/full_mux_broadcast.dart';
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

  final Map<String, dynamic> _values = {'122': false, '190': '', '191': '', '192': true, '193': true, '194': true, '195': true, '196': '', '197': '', '198': 5, '199': 3, '201': 0, '202': '', '206': '', '207': ''};
  final Map<String, FocusNode> _focus = {'190': FocusNode(), '197': FocusNode()};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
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
    for (final controller in _dataTableControllers.values) { controller.dispose(); }
    for (final controller in _expandableControllers.values) { controller.dispose(); }
    periodicTimers['periodicAction']?.cancel();
    super.dispose();
  }
  int pageCount = 0;

  @override
  void initState() {
    super.initState();
    variableServices.addListener(_variableChanged);
    for (final node in _focus.values) { node.addListener(_variableChanged); }
  }

  @override
  Widget build(BuildContext context) {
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
          title: Text('Page Title', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
        ),
        drawer: Drawer(elevation: 16.0, child: ListView(children: [
          ListTile(title: const Text('HomePage'), onTap: () => context.pushNamed(HomePage.routeName)),
        ])),
        endDrawer: Drawer(elevation: 16.0, child: ListView(children: [
          ListTile(title: const Text('HomePage'), onTap: () => context.pushNamed(HomePage.routeName)),
        ])),
        floatingActionButton: FloatingActionButton(
          onPressed: () {
            print('FloatingActionButton pressed ...');
          },
          backgroundColor: context.appColors.primary,
          elevation: 8.0,
          shape: const CircleBorder(),
          child: Icon(Icons.add, color: context.appColors.info, size: 24.0),
        ),
        body: SafeArea(
          top: true,
          child:
        ListView(
          padding: EdgeInsets.zero,
          primary: false,
          shrinkWrap: true,
          scrollDirection: Axis.vertical,
          children: <Widget>[
            _buildHelloWorldColumn(context),
          ].divide(const SizedBox(height: 8.0)),
        ),
        ),
      ),
    );
  }

  Widget _buildHelloWorldColumn(BuildContext context) {
    return Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text('Hello World',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    const Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                      ],
                    ),
                    const Row(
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
                        color: context.appColors.secondaryBackground,
                      ),
                    ),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/17/600',
                      width: 200.0,
                      height: 200.0,
                      fit: BoxFit.cover,
                    )),
                    const _ButtonButton2(),
                    const Stack(
                      alignment: AlignmentDirectional(-1.0, -1.0),
                      children: <Widget>[
                      ],
                    ),
                    Card(
                      clipBehavior: Clip.antiAliasWithSaveLayer,
                      color: context.appColors.secondaryBackground,
                      elevation: 0.0,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    ),
                    ListView(
                      padding: EdgeInsets.zero,
                      primary: false,
                      shrinkWrap: true,
                      scrollDirection: Axis.vertical,
                      children: <Widget>[
                      ].divide(const SizedBox(height: 8.0)),
                    ),
                    Expanded(flex: 1, child:
                      GridView(
                        padding: EdgeInsets.zero,
                        gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(crossAxisCount: 2, crossAxisSpacing: 10.0, mainAxisSpacing: 10.0, childAspectRatio: 1.00),
                        shrinkWrap: true,
                        children: const <Widget>[
                        ],
                      ),
                    ),
                    const Spacer(flex: 1),
                    Divider(thickness: 2.0, color: context.appColors.alternate),
                    SizedBox(height: 100.0, child: VerticalDivider(thickness: 2.0, color: context.appColors.alternate)),
                    const Expanded(flex: 1, child:
                      _TabBar2(),
                    ),
                    Expanded(flex: 1, child:
                      _buildPageView2(context),
                    ),
                    _buildCarousel(context),
                    Expanded(flex: 1, child:
                      _buildHeaderExpandable(context),
                    ),
                    const Wrap(spacing: 0.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
                      children: <Widget>[
                      ],
                    ),
                    Form(
                      key: _formKeys['67'] ??= GlobalKey<FormState>(),
                      autovalidateMode: AutovalidateMode.disabled,
                      child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                        ].divide(const SizedBox(height: 12.0)),
                      ),
                    ),
                    Expanded(flex: 1, child:
                      Builder(builder: (context) {
                        final children =
                          [
                          ];
                        return MasonryGridView.count(crossAxisCount: 2, mainAxisSpacing: 10.0, crossAxisSpacing: 10.0, shrinkWrap: false, itemCount: children.length, itemBuilder: (context,index) => children[index]);
                      }),
                    ),
                    _buildFrontFlippableCard(context),
                    Expanded(flex: 1, child:
                      _buildSwipeableStack(context),
                    ),
                    Expanded(flex: 1, child:
                      _buildEditHeader1PaginatedDataTable(context),
                    ),
                    const Flex(
                      direction: Axis.vertical,
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                      ],
                    ),
                    const _RichText2(),
                    Container(width: 200.0, height: 200.0, clipBehavior: Clip.antiAlias, decoration: const BoxDecoration(shape: BoxShape.circle),
                      child: Image.network('https://picsum.photos/seed/112/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                    ),
                    Icon(Icons.arrow_back, color: context.appColors.primaryText, size: 24.0),
                    const _IconButton2(),
                    Material(color: Colors.transparent, child: ListTile(
                      title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                      subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                      trailing: Icon(Icons.arrow_forward_ios_rounded, color: context.appColors.secondaryText, size: 24.0),
                      tileColor: context.appColors.secondaryBackground,
                      dense: false,
                      contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                    )),
                    _buildSlidableListTile(context),
                    const FullVideoPlayer(path: 'https://assets.mixkit.co/videos/529/529-720.mp4', isAsset: false, width: null, height: null, aspectRatio: null, autoPlay: false, looping: true, showControls: true, allowFullScreen: true, allowPlaybackSpeedChanging: false),
                    const FullYoutubePlayer(url: 'https://www.youtube.com/watch?v=GpXjU-ieAKU', width: null, height: null, mute: false, showControls: true, showFullScreen: true, strictRelatedVideos: true),
                    FullCalendar(rangeSelection: false, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 1, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: false, showNavigation: true, showWeekNumbers: false, bookedDates: const [], titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, onChange: (range) => safeSetState(() { _values['121'] = range; })),
                    IconButton(
                      onPressed: () async {
                        safeSetState(() { _values['122'] = !(_values['122'] as bool? ?? false); });
                      },
                      icon: (_values['122'] as bool? ?? false) ? Icon(Icons.check_box, color: context.appColors.primary, size: 24.0) : Icon(Icons.check_box_outline_blank, color: context.appColors.secondaryText, size: 24.0),
                      style: IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap),
                    ),
                    FullAudioPlayer(url: 'https://filesamples.com/samples/audio/mp3/sample3.mp3', isAsset: false, title: 'Title', titleStyle: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText), elevation: 0.0, durationTextStyle: context.appTextStyles.labelMedium, fillColor: context.appColors.secondaryBackground, playbackButtonColor: context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate),
                    const FullWebView(url: 'https://flutter.dev', html: null, width: null, height: 500.0, verticalScroll: false, horizontalScroll: false),
                    ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://api.mapbox.com/styles/v1/mapbox/light-v11/static/-79.891704,9.341465,12,0,0/300x300@2x?access_token=', width: 300.0, height: 300.0, fit: BoxFit.cover)),
                    const Expanded(flex: 1, child:
                      FullGoogleMap(lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
                    ),
                    const FullAdBanner(width: double.infinity, height: 50.0, showsTestAd: true),
                    Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
                    ImageFiltered(imageFilter: ImageFilter.blur(sigmaX: 2.0, sigmaY: 2.0),
                      child:
                        const SizedBox(),
                    ),
                    const AspectRatio(aspectRatio: 1.000,
                      child:
                        SizedBox(),
                    ),
                    RippleShaderWrap(
                      params: const ShaderParams(values: {'frequency': 1.5, 'numWaves': 5.0, 'amplitude': 1.0, 'speed': 1.0, 'origin1X': 1.0, 'origin1Y': -1.0, 'origin2X': -1.0, 'origin2Y': 1.0, 'originScale': 1.5}, colors: {'bgColor': Color(0xFF202329)}),
                      animationMode: ShaderAnimationMode.continuous,
                      child: Container(),
                    ),
                    const _ShaderFill(),
                    Transform.rotate(angle: 0.00000,
                      child:
                        const SizedBox(),
                    ),
                    ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/134/600', width: 300.0, height: 300.0, fit: BoxFit.cover)),
                    SizedBox(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _riveControllers['136'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
                    const FullPdfViewer(path: 'http://www.pdf995.com/samples/pdf.pdf', isAsset: false, width: null, height: 300.0, horizontal: false),
                    CircularPercentIndicator(percent: 0.50, radius: 60.0, lineWidth: 12.0, animation: true, animateFromLastPercent: true, center: Text('50%', style: context.appTextStyles.headlineSmall), progressColor: context.appColors.primary, backgroundColor: context.appColors.accent4),
                    Container(width: 200.0, height: 40.0, padding: const EdgeInsets.symmetric(horizontal: 12.0), decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: const Color(0x00000000))), child: DropdownButtonHideUnderline(child: DropdownButton<String>(isExpanded: true, icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText), style: context.appTextStyles.bodyMedium, value: AppLanguage.resolveCode(Localizations.localeOf(context)), onChanged: (v) { if (v != null) setAppLanguage(context, v); }, items: AppLanguage.supportedLocales.map((locale) => DropdownMenuItem(value: locale.toString(), child: Text(languageName(locale)))).toList()))),
                    badges.Badge(badgeContent: Text('1', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: context.appColors.primary, elevation: 4.0, padding: const EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),
                    Container(width: 370.0, height: 230.0, color: null, child: LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: context.appColors.secondaryBackground, gridData: const FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), lineBarsData: [LineChartBarData(spots: const [FlSpot(0, 2.00), FlSpot(1, 3.60), FlSpot(2, 0.00), FlSpot(3, 4.10), FlSpot(4, 6.10), FlSpot(5, 6.60), FlSpot(6, 9.20), FlSpot(7, 10.00), FlSpot(8, 7.10), FlSpot(9, 3.40)], isCurved: true, preventCurveOverShooting: false, color: context.appColors.primary, barWidth: 2.0, dashArray: null, dotData: const FlDotData(show: false), belowBarData: BarAreaData(show: true, color: context.appColors.accent1))]))),
                    FullMuxBroadcast(startColor: context.appColors.primary),
                    FullTimer(initialTime: 60000, style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText), countUp: false, format: 'mm:ss', updateInterval: 1000, controller: _timerControllers['143'] ??= FullTimerController()),
                    const MouseRegion(cursor: MouseCursor.defer, opaque: false,
                      child:
                        SizedBox(),
                    ),
                    BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: const Color(0x00000000), drawText: true),
                    const _Tooltip(),
                    [
                      Container(),
                      Container(),
                    ][0],
                    const _HeaderStickyHeader(),
                    Expanded(flex: 1, child:
                      MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: true, styleSheet: MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))),
                    ),
                    const Draggable<String>(data: '',
                      feedback: SizedBox(),
                      child: SizedBox(),
                    ),
                    DragTarget<String>(
                      onAcceptWithDetails: (details) {},
                      builder: (context, candidates, rejected) =>
                        Container(height: 100.0, decoration: BoxDecoration(border: Border.all(color: context.appColors.primary), borderRadius: BorderRadius.circular(12.0))),
                    ),
                    const FullGenUIChat(),
                    _buildTextField(context),
                    _buildDropDown2(context),
                    Checkbox(value: (_values['192'] as bool? ?? true), onChanged: (v) async {
    safeSetState(() { _values['192'] = v; });
    }, activeColor: context.appColors.primary, checkColor: context.appColors.info, side: BorderSide(width: 2, color: context.appColors.alternate), shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4.0)), visualDensity: VisualDensity.compact, materialTapTargetSize: MaterialTapTargetSize.shrinkWrap),
                    _buildCheckboxListTile2(context),
                    Switch.adaptive(value: (_values['194'] as bool? ?? true), onChanged: (v) async {
    safeSetState(() { _values['194'] = v; });
    }, activeThumbColor: Theme.of(context).platform == TargetPlatform.iOS || Theme.of(context).platform == TargetPlatform.macOS ? null : context.appColors.primary, activeTrackColor: context.appColors.primary, inactiveTrackColor: context.appColors.alternate, inactiveThumbColor: context.appColors.secondaryBackground),
                    _buildSwitchListTile2(context),
                    FullRadioButton(options: ['Option 1', 'Option 2', 'Option 3'].toList(), onChanged: (val) async {
    safeSetState(() { _values['196'] = val; });
    }, radioButtonColor: context.appColors.primary, direction: Axis.vertical, initialValue: 'Option 1', textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText), selectedTextStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText), inactiveRadioButtonColor: context.appColors.secondaryText, optionHeight: 32.0, margin: const EdgeInsets.all(0.0), alignment: WrapAlignment.start, buttonOnRight: false,),
                    _buildPinCode(context),
                    Slider(min: 0.0, max: 10.0, value: ((_values['198'] as num?)?.toDouble() ?? 5), activeColor: context.appColors.primary, inactiveColor: context.appColors.alternate, onChanged: (v) => safeSetState(() { _values['198'] = double.parse(v.toStringAsFixed(2)); })),
                    RatingBar.builder(onRatingUpdate: (v) async {
    safeSetState(() { _values['199'] = v; });
    }, itemBuilder: (context, index) => Icon(Icons.star_rounded, color: context.appColors.primary), direction: Axis.horizontal, initialRating: ((_values['199'] as num?)?.toDouble() ?? 3), unratedColor: context.appColors.accent1, itemCount: 5, itemSize: 24.0, glowColor: context.appColors.primary,),
                    FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: context.appTextStyles.bodyMedium, borderType: 'Outline', filled: true, fillColor: context.appColors.secondaryBackground, borderRadius: 8.0, dense: false),
                    Container(width: 120.0, height: 40.0, decoration: BoxDecoration(color: context.appColors.secondaryBackground, borderRadius: BorderRadius.circular(8.0), border: Border.all(color: Colors.transparent, width: 0.0)), child:
                      FullCountController(count: (_values['201'] as int?) ?? 0, updateCount: (c) async {
    safeSetState(() { _values['201'] = c; });
    }, stepSize: 1, decrementIcon: Icons.remove_rounded, incrementIcon: Icons.add_rounded, iconSize: 24.0, decrementColor: context.appColors.secondaryText, incrementColor: context.appColors.primary, disabledColor: context.appColors.alternate, textStyle: context.appTextStyles.titleLarge.override(fontWeight: FontWeight.w600), contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0)),
                    ),
                    FullChoiceChips(options: const [FullChipData('Option 1'), FullChipData('Option 2'), FullChipData('Option 3')], onChanged: (val) async {
    safeSetState(() { _values['202'] = val; });
    }, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: null, alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: context.appColors.primary, iconColor: context.appColors.info, iconSize: 16.0, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.info)), unselectedChipStyle: FullChipStyle(backgroundColor: context.appColors.secondaryBackground, iconColor: context.appColors.secondaryText, iconSize: 16.0, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText))),
                    FullPlacePicker(iOSGoogleMapsApiKey: '', androidGoogleMapsApiKey: '', webGoogleMapsApiKey: '', onSelect: (place) async { safeSetState(() => _values['203'] = place); }, defaultText: 'Select Location', icon: Icon(Icons.place, color: context.appColors.info, size: 16.0), buttonOptions: FullButtonOptions(width: 200.0, height: 40.0, color: context.appColors.primary, textStyle: context.appTextStyles.titleSmall.override(color: context.appColors.info), elevation: 0.0, borderSide: const BorderSide(color: Color(0x00000000), width: 1.0), borderRadius: BorderRadius.circular(8.0), iconPadding: const EdgeInsets.all(0.0))),
                    FullCheckboxGroup(options: const ['Option 1', 'Option 2', 'Option 3'], initiallySelected: const [], disabled: false, itemPadding: const EdgeInsets.all(0.0), labelPadding: const EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: context.appTextStyles.bodyMedium, uncheckedTextStyle: context.appTextStyles.bodyMedium, activeColor: context.appColors.primary, checkboxBorderColor: context.appColors.secondaryText, checkColor: context.appColors.info, onChanged: (vals) => safeSetState(() { _values['204'] = vals; })),
                    ClipRect(child: Signature(controller: _signatures['205'] ??= SignatureController(penStrokeWidth: 2.0, penColor: context.appColors.primaryText, exportBackgroundColor: const Color(0xFFFFFFFF),), backgroundColor: context.appColors.secondaryBackground, height: 120.0,),),
                    _buildDropDown(context),
                    _buildDropDown3(context),
                    FullCalendar(rangeSelection: true, weekView: false, startOnMonday: false, rowHeight: 40.0, showHeader: true, monthsShown: 2, cellRadius: 8.0, showOutsideDays: true, fixedWeeks: true, showNavigation: true, showWeekNumbers: false, bookedDates: const [], titleStyle: context.appTextStyles.titleLarge, dayOfWeekStyle: context.appTextStyles.labelMedium, dateStyle: context.appTextStyles.bodyMedium, selectedDateStyle: context.appTextStyles.bodyLarge.override(color: Colors.white), todayDateStyle: context.appTextStyles.bodyMedium, bookedDateStyle: context.appTextStyles.bodyMedium, inactiveDateStyle: context.appTextStyles.bodyMedium, color: context.appColors.primary, iconColor: context.appColors.secondaryText, classic: true, onChange: (range) => safeSetState(() { _values['208'] = range; })),
                    Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [LineChart(LineChartData(lineTouchData: const LineTouchData(enabled: false), backgroundColor: context.appColors.secondaryBackground, gridData: const FlGridData(show: true), borderData: FlBorderData(show: true, border: Border.all(color: context.appColors.secondaryText, width: 1.0)), titlesData: FlTitlesData(bottomTitles: AxisTitles(axisNameWidget: Text('Month', style: context.appTextStyles.bodyMedium.override(fontSize: 16.0)), axisNameSize: 28.0, sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: context.appTextStyles.bodyMedium.override()))), leftTitles: AxisTitles(axisNameWidget: Text('Sales', style: context.appTextStyles.bodyMedium.override()), axisNameSize: 26.0, sideTitles: SideTitles(showTitles: true, interval: 10.0, reservedSize: 32.0, getTitlesWidget: (value, meta) => Text(meta.formattedValue, style: context.appTextStyles.bodyMedium.override()))), topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)), rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false))), lineBarsData: [LineChartBarData(spots: const [FlSpot(0, 2.00), FlSpot(1, 3.60), FlSpot(2, 0.00), FlSpot(3, 4.10), FlSpot(4, 6.10), FlSpot(5, 6.60), FlSpot(6, 9.20), FlSpot(7, 10.00), FlSpot(8, 7.10), FlSpot(9, 3.40)], isCurved: true, preventCurveOverShooting: false, color: context.appColors.primary, barWidth: 2.0, dashArray: null, dotData: const FlDotData(show: false), belowBarData: BarAreaData(show: true, color: context.appColors.accent1))])), Align(alignment: const AlignmentDirectional(1.0, 1.0), child: Container(width: 100.0, height: 50.0, padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), decoration: BoxDecoration(borderRadius: BorderRadius.circular(0.0), border: Border.all(color: const Color(0xFF000000), width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: context.appColors.primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('2026', style: context.appTextStyles.bodyMedium))])])))])),
                    Container(width: 370.0, height: 230.0, color: null, child: Stack(children: [BarChart(BarChartData(barTouchData: const BarTouchData(enabled: false), backgroundColor: context.appColors.secondaryBackground, gridData: const FlGridData(show: false), borderData: FlBorderData(show: false), titlesData: const FlTitlesData(show: false), barGroups: [BarChartGroupData(x: 0, barRods: [BarChartRodData(toY: 2.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 1, barRods: [BarChartRodData(toY: 3.60, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 2, barRods: [BarChartRodData(toY: 0.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 3, barRods: [BarChartRodData(toY: 4.10, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 4, barRods: [BarChartRodData(toY: 6.10, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 5, barRods: [BarChartRodData(toY: 6.60, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 6, barRods: [BarChartRodData(toY: 9.20, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 7, barRods: [BarChartRodData(toY: 10.00, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 8, barRods: [BarChartRodData(toY: 7.10, color: context.appColors.primary, width: 12.0)]), BarChartGroupData(x: 9, barRods: [BarChartRodData(toY: 3.40, color: context.appColors.primary, width: 12.0)])])), Align(alignment: const AlignmentDirectional(1.0, 1.0), child: Container(width: 100.0, height: 50.0, padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 5.0, 0.0), decoration: BoxDecoration(borderRadius: BorderRadius.circular(0.0), border: Border.all(color: const Color(0xFF000000), width: 1.0)), child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [Row(mainAxisSize: MainAxisSize.min, children: [Container(width: 10.0, height: 10.0, color: context.appColors.primary), Padding(padding: const EdgeInsetsDirectional.fromSTEB(5.0, 0.0, 0.0, 0.0), child: Text('Bars', style: context.appTextStyles.bodyMedium))])])))])),
                    _buildButtonButton(context),
                  ],
                );
  }

  Widget _buildPageView2(BuildContext context) {
    return SizedBox(
      width: double.infinity,
      height: 500.0,
      child: Stack(
        children: [
          Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 40.0), child:
            PageView(
              controller: _pageControllers['43'] ??= PageController(initialPage: 0),
              scrollDirection: Axis.horizontal,
              children: const [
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
          Align(alignment: const AlignmentDirectional(0.0, 1.0), child: Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 16.0), child:
            smooth_page_indicator.SmoothPageIndicator(
              controller: _pageControllers['43'] ??= PageController(initialPage: 0),
              count: 3,
              axisDirection: Axis.horizontal,
              onDotClicked: (i) async {
                await _pageControllers['43']!.animateToPage(i, duration: const Duration(milliseconds: 500), curve: Curves.ease);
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
    );
  }

  Widget _buildCarousel(BuildContext context) {
    return SizedBox(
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
    );
  }

  Widget _buildHeaderExpandable(BuildContext context) {
    return SizedBox(
      width: double.infinity,
      height: 200.0,
      child: ExpandableNotifier(
        controller: _expandableControllers['65'] ??= ExpandableController(initialExpanded: false),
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
          theme: const ExpandableThemeData(
            tapHeaderToExpand: true,
            tapBodyToExpand: false,
            tapBodyToCollapse: false,
            headerAlignment: ExpandablePanelHeaderAlignment.center,
            hasIcon: true,
          ),
        ),
      ),
    );
  }

  Widget _buildFrontFlippableCard(BuildContext context) {
    return SizedBox(
      width: 100.0,
      height: 100.0,
      child: FlipCard(flipOnTouch: true, direction: FlipDirection.HORIZONTAL, speed: 400, controller: _flipCardControllers['75'] ??= FlipCardController(),
        front:
          [
            Container(
              width: double.infinity,
              height: double.infinity,
              decoration: BoxDecoration(
                color: context.appColors.primary,
                borderRadius: BorderRadius.circular(8.0),
              ),
              alignment: const AlignmentDirectional(0.0, 0.0),
              child:
                Text('Front',
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF)),
                ),
            ),
          ][0],
        back:
          [
            Container(
              width: double.infinity,
              height: double.infinity,
              decoration: BoxDecoration(
                color: context.appColors.secondary,
                borderRadius: BorderRadius.circular(8.0),
              ),
              alignment: const AlignmentDirectional(0.0, 0.0),
              child:
                Text('Back',
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF)),
                ),
            ),
          ][0],
      ),
    );
  }

  Widget _buildSwipeableStack(BuildContext context) {
    return FullSwipeableStack(height: 280.0, loop: false, direction: 'All', displayCount: 3, nextCardScale: 0.90, maxAngle: 30.0, threshold: 0.50, backCardOffset: const Offset(0.0, 40.0), controller: _swipeableStackControllers['92'] ??= FullSwipeableStackController(), children:
      [
        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/79/600',
          width: double.infinity,
          height: double.infinity,
          fit: BoxFit.cover,
        )),
        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/83/600',
          width: double.infinity,
          height: double.infinity,
          fit: BoxFit.cover,
        )),
        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/87/600',
          width: double.infinity,
          height: double.infinity,
          fit: BoxFit.cover,
        )),
        ClipRRect(borderRadius: BorderRadius.circular(16.0), child: Image.network('https://picsum.photos/seed/91/600',
          width: double.infinity,
          height: double.infinity,
          fit: BoxFit.cover,
        )),
      ],
    );
  }

  Widget _buildEditHeader1PaginatedDataTable(BuildContext context) {
    return FullDataTable<dynamic>(
      controller: _dataTableControllers['102'] ??= FullDataTableController<dynamic>(),
      data: List.generate(4, (index) => index),
      columnsBuilder: (onSortChanged) => [
        DataColumn2(
          label: DefaultTextStyle.merge(
            softWrap: true,
            child:
              Text('Edit Header 1',
                style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
              ),
          ),
        ),
        DataColumn2(
          label: DefaultTextStyle.merge(
            softWrap: true,
            child:
              Text('Edit Header 2',
                style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
              ),
          ),
        ),
        DataColumn2(
          label: DefaultTextStyle.merge(
            softWrap: true,
            child:
              Text('Edit Header 3',
                style: context.appTextStyles.labelLarge.override(color: context.appColors.secondaryText),
              ),
          ),
        ),
      ],
      dataRowBuilder: (item, index, selected, onSelectChanged) => DataRow(
        color: WidgetStateProperty.all(index % 2 == 0 ? context.appColors.secondaryBackground : context.appColors.primaryBackground,),
        selected: selected,
        onSelectChanged: onSelectChanged,
        cells: [
          Text('Edit Column 1',
            style: context.appTextStyles.bodyMedium,
          ),
          Text('Edit Column 2',
            style: context.appTextStyles.bodyMedium,
          ),
          Text('Edit Column 3',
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
    );
  }

  Widget _buildSlidableListTile(BuildContext context) {
    return Slidable(
      endActionPane: ActionPane(
        motion: const ScrollMotion(),
        extentRatio: 0.25,
        children: [
          SlidableAction(
            label: 'Delete',
            backgroundColor: context.appColors.error,
            icon: Icons.delete_outline_rounded,
            onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },
          ),
        ],
      ),
      child: Material(
        color: Colors.transparent,
        child: ListTile(
          title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
          subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
          tileColor: context.appColors.secondaryBackground,
          dense: false,
          contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
        ),
      ),
    );
  }

  Widget _buildTextField(BuildContext context) {
    return TextFormField(
                      key: ValueKey('190-${_values['190#'] ?? 0}'),
                      initialValue: (_values['190'] ?? '').toString(),
                      focusNode: _focus['190'],
                      onChanged: (v) async {
    safeSetState(() { _values['190'] = v; });
    },
                      obscureText: false,
                      decoration: InputDecoration(
                        labelText: 'Label here...',
                        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                        focusedBorder: OutlineInputBorder(borderSide: const BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                        filled: true,
                        fillColor: context.appColors.secondaryBackground,
                      ),
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    );
  }

  Widget _buildDropDown2(BuildContext context) {
    return SizedBox(width: 200.0, child: DropdownButtonFormField<String>(
                      hint: Text('Select...', style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText)),
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      elevation: 2,
                      icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText, size: 24.0),
                      items: const [
                        DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
                        DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
                        DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
                      ],
                      onChanged: (val) async {
    safeSetState(() { _values['191'] = val; });
    },
                      decoration: InputDecoration(
                        filled: true,
                        fillColor: context.appColors.secondaryBackground,
                        contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 0.0), borderRadius: BorderRadius.circular(8.0)),
                        focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 1.0), borderRadius: BorderRadius.circular(8.0)),
                      ),
                    ));
  }

  Widget _buildCheckboxListTile2(BuildContext context) {
    return Material(color: Colors.transparent, child:
                    CheckboxListTile(
                      value: (_values['193'] as bool? ?? true),
                      onChanged: (v) async {
    safeSetState(() { _values['193'] = v; });
    },
                      title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                      subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                      tileColor: context.appColors.secondaryBackground,
                      activeColor: context.appColors.primary,
                      checkColor: context.appColors.info,
                      side: BorderSide(width: 2, color: context.appColors.alternate),
                      visualDensity: VisualDensity.compact,
                      dense: false,
                      controlAffinity: ListTileControlAffinity.trailing,
                      contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                      shape: const RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(8.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(8.0), bottomRight: Radius.circular(8.0))),
                    ));
  }

  Widget _buildSwitchListTile2(BuildContext context) {
    return Material(color: Colors.transparent, child:
                    SwitchListTile.adaptive(
                      value: (_values['195'] as bool? ?? true),
                      onChanged: (v) async {
    safeSetState(() { _values['195'] = v; });
    },
                      title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                      subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                      tileColor: context.appColors.secondaryBackground,
                      activeThumbColor: context.appColors.alternate,
                      activeTrackColor: context.appColors.primary,
                      dense: false,
                      controlAffinity: ListTileControlAffinity.trailing,
                    ));
  }

  Widget _buildPinCode(BuildContext context) {
    return PinCodeTextField(
                      appContext: context,
                      focusNode: _focus['197'],
                      length: 6,
                      textStyle: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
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
                      cursorColor: context.appColors.primary,
                      errorTextSpace: 16.0,
                      pinTheme: PinTheme(shape: PinCodeFieldShape.box, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: context.appColors.primaryText, inactiveColor: context.appColors.alternate, selectedColor: context.appColors.primary),
                      onChanged: (v) async {
    safeSetState(() { _values['197'] = v; });
    },
                    );
  }

  Widget _buildDropDown(BuildContext context) {
    return FullDropDown<String>(
                      options: const ['Option 1', 'Option 2', 'Option 3'],
                      onChanged: (val) async {
    safeSetState(() { _values['206'] = val; });
    },
                      width: 200.0,
                      hintText: 'Select...',
                      fillColor: context.appColors.secondaryBackground,
                      borderColor: context.appColors.alternate,
                      borderRadius: 8.0,
                      multiSelect: true,
                      onMultiChanged: (vals) => safeSetState(() { _values['206'] = vals; }),
                      searchable: true, searchHintText: 'Search...',
                      maxHeight: 240.0,
                      elevation: 2.0,
                      borderWidth: 0.0,
                      margin: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                      focusBorderColor: const Color(0xFFE53935),
                      menuOffset: const Offset(4.0, 8.0),
                      icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText, size: 24.0),
                      textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    );
  }

  Widget _buildDropDown3(BuildContext context) {
    return SizedBox(width: 200.0, child: DropdownButtonFormField<String>(
                      hint: Text('Select...', style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText)),
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      elevation: 2,
                      icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText, size: 24.0),
                      items: const [
                        DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
                        DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
                        DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
                      ],
                      onChanged: (val) async {
    safeSetState(() { _values['207'] = val; });
    },
                      decoration: InputDecoration(
                        filled: true,
                        fillColor: context.appColors.secondaryBackground,
                        contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                        enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 0.0), borderRadius: BorderRadius.circular(8.0)),
                        focusedBorder: OutlineInputBorder(borderSide: const BorderSide(color: Color(0xFFE53935), width: 1.0), borderRadius: BorderRadius.circular(8.0)),
                      ),
                    ));
  }

  Widget _buildButtonButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        final appState = context.read<AppState>();
        // ignore: unused_local_variable
        final apiResult = await ApiClient.call('GET', 'https://', body: '');
        if (!context.mounted) return;
        context.pushNamed(HomePage.routeName, transition: const TransitionInfo(hasTransition: true, transitionType: PageTransitionType.fade, duration: Duration(milliseconds: 300)));
        context.safePop();
        await launchURL('https://');
        scaffoldKey.currentState!.openDrawer();
        if (scaffoldKey.currentState!.isDrawerOpen || scaffoldKey.currentState!.isEndDrawerOpen) {
          if (!context.mounted) return;
          Navigator.pop(context);
        }
        if (!context.mounted) return;
        await showModalBottomSheet(isScrollControlled: true, isDismissible: true, enableDrag: true, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: const SheetBody()));
        await launchMap(location: const LatLng(48.8566, 2.3522), title: '',);
        if (!context.mounted) return;
        ScaffoldMessenger.of(context).hideCurrentSnackBar();
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Saved!'), duration: Duration(milliseconds: 4000)),
        );
        ScaffoldMessenger.of(context).hideCurrentSnackBar();
        await showDialog(
          context: context,
          builder: (alertDialogContext) => AlertDialog(
            title: const Text('Heads up'),
            content: const Text(''),
            actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))],
          ),
        );
        if (!context.mounted) return;
        // ignore: unused_local_variable
        var confirmDialogResponse = await showDialog<bool>(
          context: context,
          builder: (alertDialogContext) => AlertDialog(
            title: const Text('Are you sure?'),
            content: const Text(''),
            actions: [
              TextButton(onPressed: () => Navigator.pop(alertDialogContext, false), child: const Text('Cancel')),
              TextButton(onPressed: () => Navigator.pop(alertDialogContext, true), child: const Text('Confirm')),
            ],
          ),
        ) ?? false;
        if (!context.mounted) return;
        await showDialog(
          context: context,
          builder: (alertDialogContext) => AlertDialog(title: const Text('Info'), content: const Text(''), actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))]),
        );
        if (!context.mounted) return;
        await showDialog(barrierDismissible: true, context: context, builder: (dialogContext) => const Dialog(child: SheetBody()));
        if (!context.mounted) return;
        Navigator.pop(context);
        // Page View: no page view selected
        // Carousel: no carousel selected
        // Toggle Expandable: no expandable selected
        safeSetState(() { _values['190'] = ''; _values['190#'] = ((_values['190#'] as int?) ?? 0) + 1; _values['197'] = ''; _values['197#'] = ((_values['197#'] as int?) ?? 0) + 1; });
        safeSetState(() { _values.remove('190'); _values['190#'] = ((_values['190#'] as int?) ?? 0) + 1; _values.remove('191'); _values.remove('192'); _values.remove('194'); _values.remove('196'); _values.remove('197'); _values['197#'] = ((_values['197#'] as int?) ?? 0) + 1; _values.remove('198'); _values.remove('199'); _values.remove('201'); _values.remove('202'); _values.remove('204'); _values.remove('206'); _values.remove('207'); });
        // ignore: unused_local_variable
        const formValid = false;
        FocusScope.of(context).unfocus();
        // ignore: unused_local_variable
        final colorPicked = await showFFColorPicker(context, currentColor: const Color(0xFF4B39EF), showRecentColors: true, allowOpacity: true, textColor: context.appColors.primaryText, secondaryTextColor: context.appColors.secondaryText, backgroundColor: context.appColors.secondaryBackground, primaryButtonBackgroundColor: context.appColors.primary, primaryButtonTextColor: Colors.white, primaryButtonBorderColor: Colors.transparent, displayAsBottomSheet: isMobileWidth(context),);
        appState.count = appState.count + 0;
        pageCount = pageCount + 1;
        safeSetState(() {});
        pageCount = pageCount + 1;
        safeSetState(() {});
        safeSetState(() {});
        if (!context.mounted) return;
        setDarkModeSetting(context, ThemeMode.dark);
        await setAppLanguage(context, 'en');
        if (!context.mounted) return;
        setTextScaleFactorSetting(context, 1.0);
        if (isiOS) { FlutterAppBadger.updateBadgeCount(0); }
        await Future.delayed(const Duration(milliseconds: 1000));
        await Clipboard.setData(const ClipboardData(text: ''));
        HapticFeedback.lightImpact();
        if (!kIsWeb) { await Permission.camera.request(); }
        debugPrint('');
        if (!context.mounted) return;
        SemanticsService.sendAnnouncement(View.of(context), '', TextDirection.ltr);
        _eventSubscriptions['Page']?.cancel();
        await launchUrl(Uri(scheme: 'tel', path: '',));
        await launchUrl(Uri(scheme: 'mailto', path: '', query: {'subject': '', 'body': '',}.entries.map((MapEntry<String, String> e) => '${Uri.encodeComponent(e.key)}=${Uri.encodeComponent(e.value)}').join('&'),));
        if (isiOS) { await launchUrl(Uri.parse("sms:${''}&body=${Uri.encodeComponent('')}")); }
        else { await launchUrl(Uri(scheme: 'sms', path: '', queryParameters: const <String, String>{'body': '',},)); }
        if (!context.mounted) return;
        // ignore: unused_local_variable
        final datePicked = await showDatePicker(context: context, initialDate: getCurrentTimestamp, firstDate: DateTime(1900), lastDate: DateTime(2050));
        periodicTimers['periodicAction']?.cancel();
        periodicTimers['periodicAction'] = InstantTimer.periodic(duration: const Duration(milliseconds: 1000), callback: (timer) async { }, startImmediately: true,);
        periodicTimers['periodicAction']?.cancel();
        // ignore: unused_local_variable
        final scannedCode = await FlutterBarcodeScanner.scanBarcode('#C62828', 'Cancel', true, ScanMode.QR,);
        // ignore: unused_local_variable
        bool biometricVerified = false;
        final localAuth = LocalAuthentication();
        bool isBiometricSupported = await localAuth.isDeviceSupported();
        bool canCheckBiometrics = await localAuth.canCheckBiometrics;
        if (isBiometricSupported && canCheckBiometrics) {
          try { biometricVerified = await localAuth.authenticate(localizedReason: ''); } on PlatformException { biometricVerified = false; }
          safeSetState(() {});
        }
        await downloadFile(filename: 'file.pdf', url: 'https://',);
        soundPlayer ??= AudioPlayer();
        if (soundPlayer!.playing) { await soundPlayer!.stop(); }
        soundPlayer!.setUrl('').then((_) => soundPlayer!.play());
        soundPlayer?.stop();
        safeSetState(() { _signatures['']?.clear(); });
        appAudioRecorder ??= AudioRecorder();
        if (!context.mounted) return;
        await startAudioRecording(context, audioRecorder: appAudioRecorder!,);
        // ignore: unused_local_variable
        String? recordedAudio;
        await stopAudioRecording(audioRecorder: appAudioRecorder, audioName: 'recordedFileBytes', onRecordingComplete: (audioFilePath, audioBytes) { recordedAudio = audioFilePath; lastRecordedAudio = audioBytes; },);
        await Share.share('');
        // ignore: unused_local_variable
        final currentPageLink = (() {
          final uri = Uri.parse(ModalRoute.of(context)?.settings.name ?? '/');
          return 'allwidgets://allwidgets.com${uri.path}${uri.hasQuery ? '?${uri.query}' : ''}${uri.hasFragment ? '#${uri.fragment}' : ''}';
        })();
        if (!context.mounted) return;
        await actions.uppercaseMessage(context, 'All widgets');
        functions.greeting('Ada');
        if (!context.mounted) return;
        await action_blocks.myActionBlock(context,);
        // Execute Callback: onSubmit (a component's callback parameter)
        if ((appState.flag == true) || (appState.count > 1)) {
          if (!context.mounted) return;
          context.safePop();
        } else if (appState.count == 0) {
          await Future.delayed(const Duration(milliseconds: 10));
        } else {
          return;
        }
        while (appState.count < 3) {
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
        } catch (_) {
        }
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Button', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _ButtonButton2 extends StatelessWidget {
  const _ButtonButton2();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: ElevatedButton(
      onPressed: () async {
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      child: Text('Button', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _TabBar2 extends StatelessWidget {
  const _TabBar2();

  @override
  Widget build(BuildContext context) {
    return DefaultTabController(
      length: 3,
      initialIndex: 0,
      child: Column(
        children: [
          Align(
            alignment: const Alignment(0.0, 0),
            child: TabBar(
              labelColor: context.appColors.primaryText,
              unselectedLabelColor: context.appColors.secondaryText,
              labelStyle: context.appTextStyles.titleMedium,
              unselectedLabelStyle: context.appTextStyles.titleMedium,
              indicatorColor: context.appColors.primary,
              tabs: const [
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
          const Expanded(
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
    );
  }
}

class _RichText2 extends StatelessWidget {
  const _RichText2();

  @override
  Widget build(BuildContext context) {
    return RichText(
      textScaler: MediaQuery.of(context).textScaler,
      text: TextSpan(
        children: [
          TextSpan(
            text: 'RichText allows for various styles and features to be customized within one set of text, such as ',
            style: context.appTextStyles.bodyMedium,
          ),
          TextSpan(
            text: 'bold',
            style: context.appTextStyles.bodyMedium.override(fontWeight: FontWeight.w700),
          ),
          TextSpan(
            text: ', ',
            style: context.appTextStyles.bodyMedium,
          ),
          TextSpan(
            text: 'italics',
            style: context.appTextStyles.bodyMedium.override(fontStyle: FontStyle.italic),
          ),
          TextSpan(
            text: ', and ',
            style: context.appTextStyles.bodyMedium,
          ),
          TextSpan(
            text: 'underline',
            style: context.appTextStyles.bodyMedium.override(decoration: TextDecoration.underline),
          ),
          TextSpan(
            text: ', unlike plain text.',
            style: context.appTextStyles.bodyMedium,
          ),
        ],
        style: context.appTextStyles.bodyMedium,
      ),
    );
  }
}

class _IconButton2 extends StatelessWidget {
  const _IconButton2();

  @override
  Widget build(BuildContext context) {
    return Material(
      color: context.appColors.primary,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: () async {
        },
        child: SizedBox(width: 40.0, height: 40.0, child: Center(child: Icon(Icons.arrow_back, color: context.appColors.info, size: 24.0))),
      ),
    );
  }
}

class _ShaderFill extends StatelessWidget {
  const _ShaderFill();

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        return GrittyGradientShaderFill(
          width: 200.0,
          height: 200.0,
          params: const ShaderParams(values: {'gradientAngle': 110.41, 'gradientScale': 0.6, 'gradientOffset': -0.24, 'noiseDensity': 160.7, 'noiseIntensity': 0.65, 'stippleStrength': 0.0, 'ditherStrength': 3.66, 'ditherScale': 0.4, 'animSpeed': 0.0, 'colorCount': 2.0, 'softness': 0.0, 'exposure': 1.0, 'contrast': 1.0}, colors: {'color0': Color(0xFFEBC8D8), 'color1': Color(0xFF738CBF), 'color2': Color(0x00808080), 'color3': Color(0x00808080), 'color4': Color(0x00808080), 'color5': Color(0x00808080), 'color6': Color(0x00808080), 'color7': Color(0x00808080), 'color8': Color(0x00808080), 'color9': Color(0x00808080)}),
          animationMode: ShaderAnimationMode.continuous,
          cache: true,
        );
      },
    );
  }
}

class _Tooltip extends StatelessWidget {
  const _Tooltip();

  @override
  Widget build(BuildContext context) {
    return AlignedTooltip(
      content: Padding(padding: const EdgeInsets.all(4.0), child: Text('Message...', style: context.appTextStyles.bodyLarge)),
      triggerMode: TooltipTriggerMode.tap,
      preferredDirection: AxisDirection.down,
      backgroundColor: context.appColors.secondaryBackground,
      elevation: 4.0,
      borderRadius: BorderRadius.circular(8.0),
      offset: 4.0,
      tailBaseWidth: 24.0,
      tailLength: 12.0,
      waitDuration: const Duration(milliseconds: 100),
      showDuration: const Duration(milliseconds: 1500),
      child: const SizedBox(),
    );
  }
}

class _HeaderStickyHeader extends StatelessWidget {
  const _HeaderStickyHeader();

  @override
  Widget build(BuildContext context) {
    return StickyHeader(overlapHeaders: false,
      header:
        [
          Container(
            width: double.infinity,
            decoration: BoxDecoration(
              color: context.appColors.primaryBackground,
            ),
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
            alignment: const AlignmentDirectional(-1.0, 0.0),
            child:
              Text('Header',
                style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
              ),
          ),
        ][0],
      content: const Column(mainAxisSize: MainAxisSize.min, children:
        [
          _StickyheaderContent(),
        ],
      ),
    );
  }
}

class _StickyheaderContent extends StatelessWidget {
  const _StickyheaderContent();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        const _AContainer(),
        const _AContainer2(),
        const _AContainer3(),
        const _AContainer4(),
        Container(
          width: double.infinity,
          decoration: BoxDecoration(
            color: context.appColors.secondaryBackground,
          ),
          padding: const EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
          alignment: const AlignmentDirectional(0.0, 0.0),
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
                  alignment: const AlignmentDirectional(0.0, 0.0),
                  child:
                    Text('A',
                      style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                    ),
                ),
                Expanded(flex: 1, child:
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                    Text('List Item',
                      style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                    ),
                  ),
                ),
                Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
              ],
            ),
        ),
      ].divide(const SizedBox(height: 4.0)),
    );
  }
}

class _AContainer extends StatelessWidget {
  const _AContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
      alignment: const AlignmentDirectional(0.0, 0.0),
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
              alignment: const AlignmentDirectional(0.0, 0.0),
              child:
                Text('A',
                  style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                ),
            ),
            Expanded(flex: 1, child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                Text('List Item',
                  style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                ),
              ),
            ),
            Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
          ],
        ),
    );
  }
}

class _AContainer2 extends StatelessWidget {
  const _AContainer2();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
      alignment: const AlignmentDirectional(0.0, 0.0),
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
              alignment: const AlignmentDirectional(0.0, 0.0),
              child:
                Text('A',
                  style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                ),
            ),
            Expanded(flex: 1, child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                Text('List Item',
                  style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                ),
              ),
            ),
            Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
          ],
        ),
    );
  }
}

class _AContainer3 extends StatelessWidget {
  const _AContainer3();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
      alignment: const AlignmentDirectional(0.0, 0.0),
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
              alignment: const AlignmentDirectional(0.0, 0.0),
              child:
                Text('A',
                  style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                ),
            ),
            Expanded(flex: 1, child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                Text('List Item',
                  style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                ),
              ),
            ),
            Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
          ],
        ),
    );
  }
}

class _AContainer4 extends StatelessWidget {
  const _AContainer4();

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      decoration: BoxDecoration(
        color: context.appColors.secondaryBackground,
      ),
      padding: const EdgeInsetsDirectional.fromSTEB(16.0, 12.0, 16.0, 12.0),
      alignment: const AlignmentDirectional(0.0, 0.0),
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
              alignment: const AlignmentDirectional(0.0, 0.0),
              child:
                Text('A',
                  style: context.appTextStyles.titleLarge.override(color: context.appColors.info),
                ),
            ),
            Expanded(flex: 1, child:
              Padding(padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 0.0, 0.0), child:
                Text('List Item',
                  style: context.appTextStyles.bodyLarge.override(color: context.appColors.primaryText),
                ),
              ),
            ),
            Icon(Icons.chevron_right_rounded, color: context.appColors.secondaryText, size: 24.0),
          ],
        ),
    );
  }
}

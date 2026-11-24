import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_c.dart';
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
  final Map<String, FullLottieController> _lottieControllers = {};
  final Map<String, List<RiveAnimationController>> _riveControllers = {};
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
    final count = context.select<AppState, int>((s) => s.count);
    final flag = context.select<AppState, bool>((s) => s.flag);
    final value = context.select<AppState, double>((s) => s.value);
    final tint = context.select<AppState, Color>((s) => s.tint);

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
              MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: true, styleSheet: MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: 'It\'s *here*\n- one\n- two', selectable: false, styleSheet: MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: name, selectable: true, styleSheet: MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: (count).toString(), selectable: true, styleSheet: MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: flag, styleSheet: MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: '', selectable: true, styleSheet: MarkdownStyleSheet.fromTheme(ThemeData(useMaterial3: false, brightness: Theme.of(context).brightness))),
            ),
            HtmlWidget('<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>'),
            HtmlWidget('<p class=\'x\'>It\'s</p>'),
            HtmlWidget(name),
            HtmlWidget(''),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.dataMatrix(), data: '2D-42', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.pdf417(), data: '2D-42', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.aztec(), data: '2D-42', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '2D-42', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.code128(), data: '123456789012', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.code39(), data: '123456789012', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.code93(), data: '123456789012', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.ean13(), data: '123456789012', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.ean8(), data: '123456789012', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.upcA(), data: '123456789012', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.itf(), data: '123456789012', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: name, width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: name, width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: (count).toString(), width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: MediaQuery.sizeOf(context).width * 0.50, height: double.infinity, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', height: MediaQuery.sizeOf(context).height * 0.25, color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: (value).toDouble(), height: (value).toDouble(), color: context.appColors.primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'it\'s', width: 200.0, height: 200.0, color: Color(0xFF123456), backgroundColor: context.appColors.primary, drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: Colors.black, backgroundColor: Colors.transparent, drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: tint, backgroundColor: tint, drawText: flag),
            FullLottieAnimation(controller: _lottieControllers['9051'] ??= FullLottieController(), animate: true, repeat: true, builder: (animation, onLoaded) => Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true, controller: animation, onLoaded: onLoaded)),
            FullLottieAnimation(controller: _lottieControllers['9052'] ??= FullLottieController(), animate: true, repeat: true, builder: (animation, onLoaded) => Lottie.asset('assets/lottie/hello.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true, controller: animation, onLoaded: onLoaded)),
            FullLottieAnimation(controller: _lottieControllers['9053'] ??= FullLottieController(), animate: true, repeat: false, builder: (animation, onLoaded) => Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.cover, animate: true, repeat: false, frameRate: FrameRate(30.0), controller: animation, onLoaded: onLoaded)),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: false, frameRate: FrameRate(24.5)),
            Lottie.network(name, width: 200.0, height: 200.0, fit: BoxFit.contain, animate: flag),
            Lottie.network('https://example.com/old.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: MediaQuery.sizeOf(context).width * 0.40, height: double.infinity, fit: BoxFit.contain, animate: true),
            Lottie.network('', height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fill, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fitWidth, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fitHeight, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.none, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.scaleDown, animate: true),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _riveControllers['9071'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.asset('assets/rive/hero.riv', artboard: 'Second', fit: BoxFit.cover, controllers: _riveControllers['9072'] ??= [OneShotAnimation('Intro', autoplay: true), OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', fit: BoxFit.cover)),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'Board 2', fit: BoxFit.cover, controllers: _riveControllers['9074'] ??= [OneShotAnimation('It\'s on', autoplay: true), OneShotAnimation('Idle', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://example.com/old.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _riveControllers['9075'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: MediaQuery.sizeOf(context).width * 0.60, height: double.infinity, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _riveControllers['9076'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _riveControllers['9077'] ??= [SimpleAnimation('Main Loop', autoplay: false)])),
            Container(width: (value).toDouble(), height: (value).toDouble(), child: RiveAnimation.network(name, artboard: 'New Artboard', fit: BoxFit.cover, controllers: _riveControllers['9078'] ??= [OneShotAnimation('Main Loop', autoplay: flag)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fill, controllers: _riveControllers['9079'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.contain, controllers: _riveControllers['9080'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fitWidth, controllers: _riveControllers['9081'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fitHeight, controllers: _riveControllers['9082'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.none, controllers: _riveControllers['9083'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.scaleDown, controllers: _riveControllers['9084'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                _lottieControllers['9051']?.play();
                _lottieControllers['9052']?.pause();
                _lottieControllers['9053']?.stop();
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                for (final controller in _riveControllers['9071'] ?? <RiveAnimationController>[]) { controller.isActive = true; }
                for (final controller in _riveControllers['9072'] ?? <RiveAnimationController>[]) { controller.isActive = false; }
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}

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

  final Map<String, FocusNode> _ffFocus = {};
  final Map<String, dynamic> _ffSignatures = {};
  final Map<String, dynamic> _ffEventSubscriptions = {};
  final Map<String, PageController> _ffPageControllers = {};
  final Map<String, ScrollController> _ffScrollControllers = {};
  final Map<String, FullLottieController> _ffLottieControllers = {};
  final Map<String, List<RiveAnimationController>> _ffRiveControllers = {};
  void _ffVariableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_ffVariableChanged);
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
    variableServices.addListener(_ffVariableChanged);
    for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); }
    SchedulerBinding.instance.addPostFrameCallback((_) async {
    });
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
        backgroundColor: AppTheme.of(context).primaryBackground,
        appBar: AppBar(
          backgroundColor: AppTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
              MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: true),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: 'It\'s *here*\n- one\n- two', selectable: false),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: AppState().name, selectable: true),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: (AppState().count).toString(), selectable: true),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: AppState().flag),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: '', selectable: true),
            ),
            HtmlWidget('<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>'),
            HtmlWidget('<p class=\'x\'>It\'s</p>'),
            HtmlWidget(AppState().name),
            HtmlWidget(''),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.dataMatrix(), data: '2D-42', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.pdf417(), data: '2D-42', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.aztec(), data: '2D-42', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '2D-42', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.code128(), data: '123456789012', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.code39(), data: '123456789012', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.code93(), data: '123456789012', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.ean13(), data: '123456789012', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.ean8(), data: '123456789012', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.upcA(), data: '123456789012', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.itf(), data: '123456789012', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: AppState().name, width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: AppState().name, width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: (AppState().count).toString(), width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: MediaQuery.sizeOf(context).width * 0.50, height: double.infinity, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', height: MediaQuery.sizeOf(context).height * 0.25, color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), color: AppTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'it\'s', width: 200.0, height: 200.0, color: Color(0xFF123456), backgroundColor: AppTheme.of(context).primary, drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: Colors.black, backgroundColor: Colors.transparent, drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://fullapp.dev', width: 200.0, height: 200.0, color: AppState().tint, backgroundColor: AppState().tint, drawText: AppState().flag),
            FullLottieAnimation(controller: _ffLottieControllers['9051'] ??= FullLottieController(), animate: true, repeat: true, builder: (animation, onLoaded) => Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true, controller: animation, onLoaded: onLoaded)),
            FullLottieAnimation(controller: _ffLottieControllers['9052'] ??= FullLottieController(), animate: true, repeat: true, builder: (animation, onLoaded) => Lottie.asset('assets/lottie/hello.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true, controller: animation, onLoaded: onLoaded)),
            FullLottieAnimation(controller: _ffLottieControllers['9053'] ??= FullLottieController(), animate: true, repeat: false, builder: (animation, onLoaded) => Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.cover, animate: true, repeat: false, frameRate: FrameRate(30.0), controller: animation, onLoaded: onLoaded)),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: false, frameRate: FrameRate(24.5)),
            Lottie.network(AppState().name, width: 200.0, height: 200.0, fit: BoxFit.contain, animate: AppState().flag),
            Lottie.network('https://example.com/old.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: MediaQuery.sizeOf(context).width * 0.40, height: double.infinity, fit: BoxFit.contain, animate: true),
            Lottie.network('', height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fill, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fitWidth, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fitHeight, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.none, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.scaleDown, animate: true),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _ffRiveControllers['9071'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.asset('assets/rive/hero.riv', artboard: 'Second', fit: BoxFit.cover, controllers: _ffRiveControllers['9072'] ??= [OneShotAnimation('Intro', autoplay: true), OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', fit: BoxFit.cover)),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'Board 2', fit: BoxFit.cover, controllers: _ffRiveControllers['9074'] ??= [OneShotAnimation('It\'s on', autoplay: true), OneShotAnimation('Idle', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://example.com/old.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _ffRiveControllers['9075'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: MediaQuery.sizeOf(context).width * 0.60, height: double.infinity, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _ffRiveControllers['9076'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, controllers: _ffRiveControllers['9077'] ??= [SimpleAnimation('Main Loop', autoplay: false)])),
            Container(width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), child: RiveAnimation.network(AppState().name, artboard: 'New Artboard', fit: BoxFit.cover, controllers: _ffRiveControllers['9078'] ??= [OneShotAnimation('Main Loop', autoplay: AppState().flag)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fill, controllers: _ffRiveControllers['9079'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.contain, controllers: _ffRiveControllers['9080'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fitWidth, controllers: _ffRiveControllers['9081'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fitHeight, controllers: _ffRiveControllers['9082'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.none, controllers: _ffRiveControllers['9083'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.scaleDown, controllers: _ffRiveControllers['9084'] ??= [OneShotAnimation('Main Loop', autoplay: true)])),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                _ffLottieControllers['9051']?.play();
                _ffLottieControllers['9052']?.pause();
                _ffLottieControllers['9053']?.stop();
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
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                for (final controller in _ffRiveControllers['9071'] ?? <RiveAnimationController>[]) { controller.isActive = true; }
                for (final controller in _ffRiveControllers['9072'] ?? <RiveAnimationController>[]) { controller.isActive = false; }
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
          ],
        ),
        ),
      ),
    );
  }
}

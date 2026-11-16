import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/special_c_widget.dart';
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
            Expanded(flex: 1, child:
              MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: true),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: 'It\'s *here*\n- one\n- two', selectable: false),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: FFAppState().name, selectable: true),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: (FFAppState().count).toString(), selectable: true),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: '# Header 1\n## Header 2\n### Header 3\n\n*This text will be italic*\n\n**This text will be bold**', selectable: true),
            ),
            Expanded(flex: 1, child:
              MarkdownBody(data: '', selectable: true),
            ),
            HtmlWidget('<h2>Hello</h2><p>Some <b>HTML</b> content.</p><ul><li>One</li><li>Two</li></ul>'),
            HtmlWidget('<p class=\'x\'>It\'s</p>'),
            HtmlWidget(FFAppState().name),
            HtmlWidget(''),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.dataMatrix(), data: '2D-42', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.pdf417(), data: '2D-42', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.aztec(), data: '2D-42', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '2D-42', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.code128(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.code39(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.code93(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.ean13(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.ean8(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.upcA(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.itf(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: false),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: FFAppState().name, width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: (FFAppState().count).toString(), width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'https://flutterflow.io/', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: MediaQuery.sizeOf(context).width * 0.50, height: double.infinity, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: 0.0, height: MediaQuery.sizeOf(context).height * 0.25, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: 200.0, height: 200.0, color: FlutterFlowTheme.of(context).primaryText, backgroundColor: Color(0x00000000), drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: 'it\'s', width: 200.0, height: 200.0, color: Color(0xFF123456), backgroundColor: FlutterFlowTheme.of(context).primary, drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: 200.0, height: 200.0, color: Colors.black, backgroundColor: Colors.transparent, drawText: true),
            BarcodeWidget(barcode: Barcode.qrCode(), data: '123456789012', width: 200.0, height: 200.0, color: FFAppState().tint, backgroundColor: FFAppState().tint, drawText: FFAppState().flag),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.asset('assets/lottie/hello.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.cover, animate: true, repeat: false, frameRate: FrameRate(30.0)),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: false, frameRate: FrameRate(24.5)),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: FFAppState().flag),
            Lottie.network('https://example.com/old.json', width: 200.0, height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: MediaQuery.sizeOf(context).width * 0.40, height: double.infinity, fit: BoxFit.contain, animate: true),
            Lottie.network('', width: 0.0, height: 200.0, fit: BoxFit.contain, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fill, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fitWidth, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.fitHeight, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.none, animate: true),
            Lottie.network('https://lottie.host/2498d03a-d775-4d85-8b19-bba628542fe7/Tp1aSFKrW9.json', width: 200.0, height: 200.0, fit: BoxFit.scaleDown, animate: true),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.asset('assets/rive/hero.riv', artboard: 'Second', fit: BoxFit.cover, animations: ['Intro', 'Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', fit: BoxFit.cover)),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'Board 2', fit: BoxFit.cover, animations: ['It\'s on', 'Idle'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://example.com/old.riv', artboard: 'New Artboard', fit: BoxFit.cover, animations: ['Main Loop'])),
            Container(width: MediaQuery.sizeOf(context).width * 0.60, height: double.infinity, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.cover, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fill, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.contain, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fitWidth, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.fitHeight, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.none, animations: ['Main Loop'])),
            Container(width: 150.0, height: 130.0, child: RiveAnimation.network('https://public.rive.app/community/runtime-files/1199-2317-jack-olantern.riv', artboard: 'New Artboard', fit: BoxFit.scaleDown, animations: ['Main Loop'])),
            FFButtonWidget(
              onPressed: () async {
                // Lottie Animation(action: Play, widget: 9051)  — needs its online service set up in the exported project
                // Lottie Animation(action: Pause, widget: 9052)  — needs its online service set up in the exported project
                // Lottie Animation(action: Stop, widget: 9053)  — needs its online service set up in the exported project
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
            FFButtonWidget(
              onPressed: () async {
                // Rive Animation(action: Play, widget: 9071)  — needs its online service set up in the exported project
                // Rive Animation(action: Pause, widget: 9072)  — needs its online service set up in the exported project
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
        ),
      ),
    );
  }
}

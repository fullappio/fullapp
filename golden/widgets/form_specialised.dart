import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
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

  final Map<String, dynamic> _ffValues = {'9601': '', '9602': '', '9603': '', '9604': '', '9605': ''};
  final Map<String, FocusNode> _ffFocus = {'9601': FocusNode(), '9602': FocusNode(), '9603': FocusNode(), '9604': FocusNode(), '9605': FocusNode()};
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
            PinCodeTextField(onCompleted: (value) async {
safeSetState(() { _ffValues['9601'] = value; });
context.safePop();
},
              appContext: context,
              focusNode: _ffFocus['9601'],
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
safeSetState(() { _ffValues['9601'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Typed'), duration: Duration(milliseconds: 4000)),
);
},
            ),
            PinCodeTextField(
              appContext: context,
              focusNode: _ffFocus['9602'],
              length: 4,
              textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0x80112233), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
              keyboardType: TextInputType.phone,
              animationType: AnimationType.fade,
              animationCurve: Curves.easeIn,
              animationDuration: const Duration(milliseconds: 300),
              obscureText: true,
              obscuringCharacter: '•',
              blinkWhenObscuring: true,
              blinkDuration: const Duration(milliseconds: 700),
              hintCharacter: '*',
              autoFocus: false,
              enablePinAutofill: true,
              mainAxisAlignment: MainAxisAlignment.center,
              readOnly: true,
              useHapticFeedback: true,
              enableActiveFill: true,
              showCursor: true,
              cursorColor: FlutterFlowTheme.of(context).primary,
              errorTextSpace: 20.0,
              pinTheme: PinTheme(shape: PinCodeFieldShape.circle, fieldHeight: 56.0, fieldWidth: 48.5, borderRadius: BorderRadius.circular(8.0), borderWidth: 1.5, activeColor: Color(0xFFE53935), inactiveColor: FlutterFlowTheme.of(context).secondary, errorBorderColor: FlutterFlowTheme.of(context).error, activeFillColor: FlutterFlowTheme.of(context).accent1, inactiveFillColor: FlutterFlowTheme.of(context).accent1, selectedFillColor: FlutterFlowTheme.of(context).accent1, errorBorderWidth: 3.0),
              onChanged: (v) async {
safeSetState(() { _ffValues['9602'] = v; });
},
            ),
            PinCodeTextField(
              appContext: context,
              focusNode: _ffFocus['9603'],
              length: 6,
              textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              keyboardType: TextInputType.emailAddress,
              animationType: AnimationType.none,
              obscureText: false,
              obscuringCharacter: '*',
              blinkWhenObscuring: false,
              blinkDuration: const Duration(milliseconds: 500),
              autoFocus: true,
              enablePinAutofill: false,
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              readOnly: false,
              useHapticFeedback: false,
              enableActiveFill: false,
              showCursor: false,
              cursorColor: FlutterFlowTheme.of(context).primary,
              errorTextSpace: 16.0,
              pinTheme: PinTheme(shape: PinCodeFieldShape.underline, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: FlutterFlowTheme.of(context).primaryText, inactiveColor: FlutterFlowTheme.of(context).alternate, selectedColor: FlutterFlowTheme.of(context).primary),
              onChanged: (v) async {
safeSetState(() { _ffValues['9603'] = v; });
},
            ),
            PinCodeTextField(onCompleted: (value) async {
safeSetState(() { _ffValues['9604'] = value; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Done'), duration: Duration(milliseconds: 4000)),
);
},
              appContext: context,
              focusNode: _ffFocus['9604'],
              length: (FFAppState().count).toInt(),
              textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble()),
              keyboardType: TextInputType.number,
              animationType: AnimationType.slide,
              animationDuration: Duration(milliseconds: (FFAppState().value).toInt()),
              obscureText: FFAppState().flag,
              obscuringCharacter: '*',
              blinkWhenObscuring: FFAppState().flag,
              blinkDuration: Duration(milliseconds: (FFAppState().count).toInt()),
              hintCharacter: '●',
              autoFocus: FFAppState().flag,
              enablePinAutofill: false,
              mainAxisAlignment: MainAxisAlignment.spaceEvenly,
              readOnly: FFAppState().flag,
              useHapticFeedback: FFAppState().flag,
              enableActiveFill: FFAppState().flag,
              showCursor: true,
              cursorColor: FFAppState().tint,
              errorTextSpace: (FFAppState().value).toDouble(),
              pinTheme: PinTheme(shape: PinCodeFieldShape.box, fieldHeight: (FFAppState().value).toDouble(), fieldWidth: (FFAppState().value).toDouble(), borderRadius: BorderRadius.circular((FFAppState().value).toDouble()), borderWidth: (FFAppState().value).toDouble(), activeColor: FFAppState().tint, inactiveColor: FFAppState().tint, selectedColor: FFAppState().tint, errorBorderColor: FFAppState().tint, activeFillColor: FFAppState().tint, inactiveFillColor: FFAppState().tint, selectedFillColor: FFAppState().tint, errorBorderWidth: (FFAppState().value).toDouble()),
              onChanged: (v) async {
safeSetState(() { _ffValues['9604'] = v; });
},
            ),
            Padding(padding: EdgeInsetsDirectional.fromSTEB(8.0, 0.0, 8.0, 0.0), child:
Focus(onFocusChange: (focused) async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Focus'), duration: Duration(milliseconds: 4000)),
);
}, child:               PinCodeTextField(
                appContext: context,
                focusNode: _ffFocus['9605'],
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
safeSetState(() { _ffValues['9605'] = v; });
},
              
beforeTextPaste: (text) => true,
)),
            ),
            InkWell(
              onLongPress: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Signed'), duration: Duration(milliseconds: 4000)),
                );
              },
              child:
              ClipRect(child: Signature(controller: _ffSignatures['9611'] ??= SignatureController(penStrokeWidth: 2.0, penColor: FlutterFlowTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, height: 120.0,),),
            ),
            ClipRect(child: Signature(controller: _ffSignatures['9612'] ??= SignatureController(penStrokeWidth: 3.5, penColor: Color(0xFFFF5722), exportBackgroundColor: FlutterFlowTheme.of(context).primary,), backgroundColor: Colors.transparent, height: 200.0, width: 300.0,
dynamicPressureSupported: true,
),),
            ClipRect(child: Signature(controller: _ffSignatures['9613'] ??= SignatureController(penStrokeWidth: 2.0, penColor: Colors.transparent, exportBackgroundColor: Colors.transparent,), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, height: 120.0,),),
            ClipRect(child: Signature(controller: _ffSignatures['9614'] ??= SignatureController(penStrokeWidth: 2.0, penColor: FFAppState().tint, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: FFAppState().tint, height: (FFAppState().value).toDouble(), width: (FFAppState().value).toDouble(),),),
            FFButtonWidget(
              onPressed: () async {
                safeSetState(() { _ffSignatures['9611']?.clear(); });
                final uploadedSignatureUrlImage = await _ffSignatures['9612']?.toPngBytes(height: 200, width: 300);
                if (uploadedSignatureUrlImage == null) { showUploadMessage(context, 'Signature is empty.'); return; }
                showUploadMessage(context, 'Uploading signature...', showLoading: true);
                final uploadedSignatureUrl = await uploadData(getSignatureStoragePath(), uploadedSignatureUrlImage);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                if (uploadedSignatureUrl != null) { showUploadMessage(context, 'Success!'); } else { showUploadMessage(context, 'Failed to upload signature.'); return; }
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
            FFCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: FlutterFlowTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: FlutterFlowTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
            FFCreditCardForm(obscureNumber: false, obscureCvv: true, spacing: 16.0, textStyle: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0x80112233), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, borderType: 'Underline', filled: false, borderColor: Color(0xFFE53935), borderWidth: 2.0, borderRadius: 12.5, contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), dense: true),
            FFCreditCardForm(obscureNumber: FFAppState().flag, obscureCvv: FFAppState().flag, spacing: (FFAppState().value).toDouble(), textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()), borderType: FFAppState().name, filled: FFAppState().flag, borderColor: FFAppState().tint, fillColor: FFAppState().tint, borderWidth: (FFAppState().value).toDouble(), borderRadius: (FFAppState().value).toDouble(), contentPadding: EdgeInsets.all(12.0), dense: FFAppState().flag),
            InkWell(
              onTap: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Card'), duration: Duration(milliseconds: 4000)),
                );
              },
              child:
              FFCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: FlutterFlowTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: FlutterFlowTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

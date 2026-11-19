import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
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

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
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
            PinCodeTextField(onCompleted: (value) async {
safeSetState(() { _ffValues['9601'] = value; });
context.safePop();
},
              appContext: context,
              focusNode: _ffFocus['9601'],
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
              textStyle: AppTheme.of(context).titleMedium.override(color: Color(0x80112233), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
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
              cursorColor: AppTheme.of(context).primary,
              errorTextSpace: 20.0,
              pinTheme: PinTheme(shape: PinCodeFieldShape.circle, fieldHeight: 56.0, fieldWidth: 48.5, borderRadius: BorderRadius.circular(8.0), borderWidth: 1.5, activeColor: Color(0xFFE53935), inactiveColor: AppTheme.of(context).secondary, errorBorderColor: AppTheme.of(context).error, activeFillColor: AppTheme.of(context).accent1, inactiveFillColor: AppTheme.of(context).accent1, selectedFillColor: AppTheme.of(context).accent1, errorBorderWidth: 3.0),
              onChanged: (v) async {
safeSetState(() { _ffValues['9602'] = v; });
},
            ),
            PinCodeTextField(
              appContext: context,
              focusNode: _ffFocus['9603'],
              length: 6,
              textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
              cursorColor: AppTheme.of(context).primary,
              errorTextSpace: 16.0,
              pinTheme: PinTheme(shape: PinCodeFieldShape.underline, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: AppTheme.of(context).primaryText, inactiveColor: AppTheme.of(context).alternate, selectedColor: AppTheme.of(context).primary),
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
              length: (AppState().count).toInt(),
              textStyle: AppTheme.of(context).bodyMedium.override(color: AppState().tint, fontSize: (AppState().value).toDouble()),
              keyboardType: TextInputType.number,
              animationType: AnimationType.slide,
              animationDuration: Duration(milliseconds: (AppState().value).toInt()),
              obscureText: AppState().flag,
              obscuringCharacter: '*',
              blinkWhenObscuring: AppState().flag,
              blinkDuration: Duration(milliseconds: (AppState().count).toInt()),
              hintCharacter: '●',
              autoFocus: AppState().flag,
              enablePinAutofill: false,
              mainAxisAlignment: MainAxisAlignment.spaceEvenly,
              readOnly: AppState().flag,
              useHapticFeedback: AppState().flag,
              enableActiveFill: AppState().flag,
              showCursor: true,
              cursorColor: AppState().tint,
              errorTextSpace: (AppState().value).toDouble(),
              pinTheme: PinTheme(shape: PinCodeFieldShape.box, fieldHeight: (AppState().value).toDouble(), fieldWidth: (AppState().value).toDouble(), borderRadius: BorderRadius.circular((AppState().value).toDouble()), borderWidth: (AppState().value).toDouble(), activeColor: AppState().tint, inactiveColor: AppState().tint, selectedColor: AppState().tint, errorBorderColor: AppState().tint, activeFillColor: AppState().tint, inactiveFillColor: AppState().tint, selectedFillColor: AppState().tint, errorBorderWidth: (AppState().value).toDouble()),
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
              ClipRect(child: Signature(controller: _ffSignatures['9611'] ??= SignatureController(penStrokeWidth: 2.0, penColor: AppTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: AppTheme.of(context).secondaryBackground, height: 120.0,),),
            ),
            ClipRect(child: Signature(controller: _ffSignatures['9612'] ??= SignatureController(penStrokeWidth: 3.5, penColor: Color(0xFFFF5722), exportBackgroundColor: AppTheme.of(context).primary,), backgroundColor: Colors.transparent, height: 200.0, width: 300.0,
dynamicPressureSupported: true,
),),
            ClipRect(child: Signature(controller: _ffSignatures['9613'] ??= SignatureController(penStrokeWidth: 2.0, penColor: Colors.transparent, exportBackgroundColor: Colors.transparent,), backgroundColor: AppTheme.of(context).secondaryBackground, height: 120.0,),),
            ClipRect(child: Signature(controller: _ffSignatures['9614'] ??= SignatureController(penStrokeWidth: 2.0, penColor: AppState().tint, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: AppState().tint, height: (AppState().value).toDouble(), width: (AppState().value).toDouble(),),),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                safeSetState(() { _ffSignatures['9611']?.clear(); });
                final uploadedSignatureUrlImage = await _ffSignatures['9612']?.toPngBytes(height: 200, width: 300);
                if (uploadedSignatureUrlImage == null) { showUploadMessage(context, 'Signature is empty.'); return; }
                showUploadMessage(context, 'Uploading signature...', showLoading: true);
                final uploadedSignatureUrl = await uploadData(getSignatureStoragePath(), uploadedSignatureUrlImage);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                if (uploadedSignatureUrl != null) { showUploadMessage(context, 'Success!'); } else { showUploadMessage(context, 'Failed to upload signature.'); return; }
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
            FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: AppTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: AppTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
            FullCreditCardForm(obscureNumber: false, obscureCvv: true, spacing: 16.0, textStyle: AppTheme.of(context).titleMedium.override(color: Color(0x80112233), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, borderType: 'Underline', filled: false, borderColor: Color(0xFFE53935), borderWidth: 2.0, borderRadius: 12.5, contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), dense: true),
            FullCreditCardForm(obscureNumber: AppState().flag, obscureCvv: AppState().flag, spacing: (AppState().value).toDouble(), textStyle: AppTheme.of(context).bodyMedium.override(color: AppState().tint, fontSize: (AppState().value).toDouble(), letterSpacing: (AppState().value).toDouble(), lineHeight: (AppState().value).toDouble()), borderType: AppState().name, filled: AppState().flag, borderColor: AppState().tint, fillColor: AppState().tint, borderWidth: (AppState().value).toDouble(), borderRadius: (AppState().value).toDouble(), contentPadding: EdgeInsets.all(12.0), dense: AppState().flag),
            InkWell(
              onTap: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Card'), duration: Duration(milliseconds: 4000)),
                );
              },
              child:
              FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: AppTheme.of(context).bodyMedium, borderType: 'Outline', filled: true, fillColor: AppTheme.of(context).secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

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

  final Map<String, dynamic> _values = {'9601': '', '9602': '', '9603': '', '9604': '', '9605': ''};
  final Map<String, FocusNode> _focus = {'9601': FocusNode(), '9602': FocusNode(), '9603': FocusNode(), '9604': FocusNode(), '9605': FocusNode()};
  final Map<String, dynamic> _signatures = {};
  final Map<String, dynamic> _eventSubscriptions = {};
  final Map<String, PageController> _pageControllers = {};
  final Map<String, ScrollController> _scrollControllers = {};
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
            PinCodeTextField(onCompleted: (value) async {
safeSetState(() { _values['9601'] = value; });
context.safePop();
},
              appContext: context,
              focusNode: _focus['9601'],
              length: 6,
              textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
              pinTheme: PinTheme(shape: PinCodeFieldShape.box, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: context.appColors.primaryText, inactiveColor: context.appColors.alternate, selectedColor: context.appColors.primary),
              onChanged: (v) async {
safeSetState(() { _values['9601'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Typed'), duration: Duration(milliseconds: 4000)),
);
},
            ),
            PinCodeTextField(
              appContext: context,
              focusNode: _focus['9602'],
              length: 4,
              textStyle: context.appTextStyles.titleMedium.override(color: Color(0x80112233), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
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
              cursorColor: context.appColors.primary,
              errorTextSpace: 20.0,
              pinTheme: PinTheme(shape: PinCodeFieldShape.circle, fieldHeight: 56.0, fieldWidth: 48.5, borderRadius: BorderRadius.circular(8.0), borderWidth: 1.5, activeColor: Color(0xFFE53935), inactiveColor: context.appColors.secondary, errorBorderColor: context.appColors.error, activeFillColor: context.appColors.accent1, inactiveFillColor: context.appColors.accent1, selectedFillColor: context.appColors.accent1, errorBorderWidth: 3.0),
              onChanged: (v) async {
safeSetState(() { _values['9602'] = v; });
},
            ),
            PinCodeTextField(
              appContext: context,
              focusNode: _focus['9603'],
              length: 6,
              textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
              cursorColor: context.appColors.primary,
              errorTextSpace: 16.0,
              pinTheme: PinTheme(shape: PinCodeFieldShape.underline, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: context.appColors.primaryText, inactiveColor: context.appColors.alternate, selectedColor: context.appColors.primary),
              onChanged: (v) async {
safeSetState(() { _values['9603'] = v; });
},
            ),
            PinCodeTextField(onCompleted: (value) async {
safeSetState(() { _values['9604'] = value; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Done'), duration: Duration(milliseconds: 4000)),
);
},
              appContext: context,
              focusNode: _focus['9604'],
              length: (AppState().count).toInt(),
              textStyle: context.appTextStyles.bodyMedium.override(color: AppState().tint, fontSize: (AppState().value).toDouble()),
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
safeSetState(() { _values['9604'] = v; });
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
                focusNode: _focus['9605'],
                length: 6,
                textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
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
                pinTheme: PinTheme(shape: PinCodeFieldShape.box, fieldHeight: 44.0, fieldWidth: 44.0, borderRadius: BorderRadius.circular(12.0), borderWidth: 2.0, activeColor: context.appColors.primaryText, inactiveColor: context.appColors.alternate, selectedColor: context.appColors.primary),
                onChanged: (v) async {
safeSetState(() { _values['9605'] = v; });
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
              ClipRect(child: Signature(controller: _signatures['9611'] ??= SignatureController(penStrokeWidth: 2.0, penColor: context.appColors.primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: context.appColors.secondaryBackground, height: 120.0,),),
            ),
            ClipRect(child: Signature(controller: _signatures['9612'] ??= SignatureController(penStrokeWidth: 3.5, penColor: Color(0xFFFF5722), exportBackgroundColor: context.appColors.primary,), backgroundColor: Colors.transparent, height: 200.0, width: 300.0,
dynamicPressureSupported: true,
),),
            ClipRect(child: Signature(controller: _signatures['9613'] ??= SignatureController(penStrokeWidth: 2.0, penColor: Colors.transparent, exportBackgroundColor: Colors.transparent,), backgroundColor: context.appColors.secondaryBackground, height: 120.0,),),
            ClipRect(child: Signature(controller: _signatures['9614'] ??= SignatureController(penStrokeWidth: 2.0, penColor: AppState().tint, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: AppState().tint, height: (AppState().value).toDouble(), width: (AppState().value).toDouble(),),),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                safeSetState(() { _signatures['9611']?.clear(); });
                final uploadedSignatureUrlImage = await _signatures['9612']?.toPngBytes(height: 200, width: 300);
                if (uploadedSignatureUrlImage == null) { showUploadMessage(context, 'Signature is empty.'); return; }
                showUploadMessage(context, 'Uploading signature...', showLoading: true);
                final uploadedSignatureUrl = await uploadData(getSignatureStoragePath(), uploadedSignatureUrlImage);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                if (uploadedSignatureUrl != null) { showUploadMessage(context, 'Success!'); } else { showUploadMessage(context, 'Failed to upload signature.'); return; }
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Button', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: context.appTextStyles.bodyMedium, borderType: 'Outline', filled: true, fillColor: context.appColors.secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
            FullCreditCardForm(obscureNumber: false, obscureCvv: true, spacing: 16.0, textStyle: context.appTextStyles.titleMedium.override(color: Color(0x80112233), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, borderType: 'Underline', filled: false, borderColor: Color(0xFFE53935), borderWidth: 2.0, borderRadius: 12.5, contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 4.0), dense: true),
            FullCreditCardForm(obscureNumber: AppState().flag, obscureCvv: AppState().flag, spacing: (AppState().value).toDouble(), textStyle: context.appTextStyles.bodyMedium.override(color: AppState().tint, fontSize: (AppState().value).toDouble(), letterSpacing: (AppState().value).toDouble(), lineHeight: (AppState().value).toDouble()), borderType: AppState().name, filled: AppState().flag, borderColor: AppState().tint, fillColor: AppState().tint, borderWidth: (AppState().value).toDouble(), borderRadius: (AppState().value).toDouble(), contentPadding: EdgeInsets.all(12.0), dense: AppState().flag),
            InkWell(
              onTap: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Card'), duration: Duration(milliseconds: 4000)),
                );
              },
              child:
              FullCreditCardForm(obscureNumber: true, obscureCvv: false, spacing: 12.0, textStyle: context.appTextStyles.bodyMedium, borderType: 'Outline', filled: true, fillColor: context.appColors.secondaryBackground, borderWidth: 1.0, borderRadius: 8.0, contentPadding: EdgeInsets.all(12.0), dense: false),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/flutter_flow/flutter_flow_focusable_action_detector.dart';
import '/flutter_flow/flutter_flow_styled_border.dart';
import 'package:flutter/material.dart';
import 'package:mask_text_input_formatter/mask_text_input_formatter.dart';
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

  final Map<String, dynamic> _ffValues = {'9401': '', '9402': '', '9403': '', '9404': '', '9405': '', '9406': '', '9407': '', '9408': '', '9409': '', '9410': '', '9411': '', '9412': '', '9413': '', '9414': ''};
  final Map<String, FocusNode> _ffFocus = {'9401': FocusNode(), '9402': FocusNode(), '9403': FocusNode(), '9404': FocusNode(), '9405': FocusNode(), '9406': FocusNode(), '9407': FocusNode(), '9408': FocusNode(), '9409': FocusNode(), '9410': FocusNode(), '9411': FocusNode(), '9412': FocusNode(), '9413': FocusNode(), '9414': FocusNode()};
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
            TextFormField(
              initialValue: (_ffValues['9401'] ?? '').toString(),
              focusNode: _ffFocus['9401'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9401'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Typed'), duration: Duration(milliseconds: 4000)),
);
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
            TextFormField(onFieldSubmitted: (value) async {
safeSetState(() { _ffValues['9402'] = value; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Sent'), duration: Duration(milliseconds: 2000)),
);
context.safePop();
},
              initialValue: (_ffValues['9402'] ?? 'It\'s me').toString(),
              focusNode: _ffFocus['9402'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9402'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Changed'), duration: Duration(milliseconds: 4000)),
);
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Email',
                labelStyle: FlutterFlowTheme.of(context).labelMedium,
                hintText: 'you@example.com',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: FlutterFlowTheme.of(context).secondaryBackground,
              ),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              textAlign: TextAlign.center,
            
autofillHints: [AutofillHints.email],
keyboardType: TextInputType.emailAddress,
textInputAction: TextInputAction.next,
),
            TextFormField(
              initialValue: (_ffValues['9403'] ?? '').toString(),
              focusNode: _ffFocus['9403'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9403'] = v; });
},
              obscureText: !(_ffValues['9403_visibility'] as bool? ?? false),
              decoration: InputDecoration(
                suffixIcon: FFFocusIndicator(
                  onTap: () async { safeSetState(() => _ffValues['9403_visibility'] = !(_ffValues['9403_visibility'] as bool? ?? false)); },
                  border: Border.all(color: FlutterFlowTheme.of(context).primary, width: 2.0),
                  borderRadius: BorderRadius.circular(8.0),
                  padding: EdgeInsets.all(2.0),
                  child: Icon((_ffValues['9403_visibility'] as bool? ?? false) ? Icons.visibility_outlined : Icons.visibility_off_outlined,),
                ),
                labelText: 'Password',
                labelStyle: FlutterFlowTheme.of(context).labelMedium,
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: FlutterFlowTheme.of(context).secondaryBackground,
              ),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            
autofillHints: [AutofillHints.password],
),
            TextFormField(
              initialValue: (_ffValues['9404'] ?? '').toString(),
              focusNode: _ffFocus['9404'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9404'] = v; });
},
              obscureText: !(_ffValues['9404_visibility'] as bool? ?? false),
              decoration: InputDecoration(
                suffixIcon: InkWell(
                  onTap: () async { safeSetState(() => _ffValues['9404_visibility'] = !(_ffValues['9404_visibility'] as bool? ?? false)); },
                  focusNode: FocusNode(skipTraversal: !(false)),
                  child: Icon((_ffValues['9404_visibility'] as bool? ?? false) ? Icons.visibility_outlined : Icons.visibility_off_outlined,),
                ),
                labelText: 'Label here...',
                labelStyle: FlutterFlowTheme.of(context).labelMedium,
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: FlutterFlowTheme.of(context).secondaryBackground,
              ),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            TextFormField(
              initialValue: (_ffValues['9405'] ?? '').toString(),
              focusNode: _ffFocus['9405'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9405'] = v; });
},
              obscureText: true,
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
            TextFormField(
              initialValue: (_ffValues['9406'] ?? '').toString(),
              focusNode: _ffFocus['9406'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9406'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(suffixIcon: IconButton(icon: const Icon(Icons.clear, size: 18), onPressed: () => safeSetState(() {}),), 
                labelText: 'Label here...',
                labelStyle: FlutterFlowTheme.of(context).labelMedium,
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: FlutterFlowTheme.of(context).secondaryBackground,
              ),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            
enabled: false,
autofocus: true,
enableInteractiveSelection: false,
readOnly: true,
cursorColor: Color(0xFFFF5722),
inputFormatters: [FilteringTextInputFormatter.allow(RegExp('[0-9]')), MaskTextInputFormatter(mask: '(###) ###-####')],
textCapitalization: TextCapitalization.words,
),
            TextFormField(
              initialValue: (_ffValues['9407'] ?? '').toString(),
              focusNode: _ffFocus['9407'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9407'] = v; });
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
            
keyboardType: TextInputType.numberWithOptions(decimal: true),
),
            TextFormField(
              initialValue: (_ffValues['9408'] ?? '').toString(),
              focusNode: _ffFocus['9408'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9408'] = v; });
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
            
keyboardType: TextInputType.multiline,
maxLength: 200,
maxLengthEnforcement: MaxLengthEnforcement.enforced,
buildCounter: (context, {required currentLength, required isFocused, maxLength}) => null,
minLines: 2,
maxLines: 5,
),
            TextFormField(
              initialValue: (_ffValues['9409'] ?? '').toString(),
              focusNode: _ffFocus['9409'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9409'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                labelStyle: FlutterFlowTheme.of(context).titleSmall.override(fontSize: 12.0, color: FlutterFlowTheme.of(context).primary),
                hintStyle: FlutterFlowTheme.of(context).bodySmall.override(fontSize: 11.5, color: Color(0xFFE53935)),
                errorStyle: FlutterFlowTheme.of(context).bodySmall,
                enabledBorder: UnderlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).secondary, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                focusedBorder: UnderlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).secondary, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                errorBorder: UnderlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).error, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                focusedErrorBorder: UnderlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).error, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                hoverColor: Color(0x80112233),
                contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 0.0),
                isDense: true,
                alignLabelWithHint: true,
                filled: false,
                fillColor: Colors.transparent,
                prefixIcon: Icon(Icons.email),
              ),
              style: FlutterFlowTheme.of(context).titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
              textAlign: TextAlign.end,
            ),
            TextFormField(
              initialValue: (_ffValues['9410'] ?? '').toString(),
              focusNode: _ffFocus['9410'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9410'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                labelStyle: FlutterFlowTheme.of(context).labelMedium,
                enabledBorder: InputBorder.none,
                focusedBorder: InputBorder.none,
                errorBorder: InputBorder.none,
                focusedErrorBorder: InputBorder.none,
                filled: true,
                fillColor: FlutterFlowTheme.of(context).secondaryBackground,
              ),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            SizedBox(width: (FFAppState().value).toDouble(), height: null, child:
              TextFormField(
                initialValue: (_ffValues['9411'] ?? FFAppState().value).toString(),
                focusNode: _ffFocus['9411'],
                onChanged: (v) async {
safeSetState(() { _ffValues['9411'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: FFAppState().name,
                  labelStyle: FlutterFlowTheme.of(context).labelMedium.override(fontSize: (FFAppState().value).toDouble(), color: FFAppState().tint),
                  hintText: (FFAppState().value).toString(),
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FFAppState().tint, width: (FFAppState().value).toDouble()), borderRadius: BorderRadius.circular((FFAppState().value).toDouble())),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FFAppState().tint, width: (FFAppState().value).toDouble()), borderRadius: BorderRadius.circular((FFAppState().value).toDouble())),
                  errorBorder: OutlineInputBorder(borderSide: BorderSide(color: FFAppState().tint, width: (FFAppState().value).toDouble()), borderRadius: BorderRadius.circular((FFAppState().value).toDouble())),
                  focusedErrorBorder: OutlineInputBorder(borderSide: BorderSide(color: FFAppState().tint, width: (FFAppState().value).toDouble()), borderRadius: BorderRadius.circular((FFAppState().value).toDouble())),
                  hoverColor: FFAppState().tint,
                  filled: true,
                  fillColor: FFAppState().tint,
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FFAppState().tint, fontSize: (FFAppState().value).toDouble(), letterSpacing: (FFAppState().value).toDouble(), lineHeight: (FFAppState().value).toDouble()),
              ),
            ),
Focus(onFocusChange: (focused) async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Focus'), duration: Duration(milliseconds: 4000)),
);
}, child:             TextFormField(onFieldSubmitted: (value) async {
safeSetState(() { _ffValues['9412'] = value; });
context.safePop();
},
              initialValue: (_ffValues['9412'] ?? '').toString(),
              focusNode: _ffFocus['9412'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9412'] = v; });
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
            
maxLength: 10,
)),
            TextFormField(
              initialValue: (_ffValues['9413'] ?? '').toString(),
              focusNode: _ffFocus['9413'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9413'] = v; });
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
            
autofocus: true,

enableSuggestions: false,
),
            SizedBox(width: 240.0, child:
              TextFormField(
                initialValue: (_ffValues['9414'] ?? '').toString(),
                focusNode: _ffFocus['9414'],
                onChanged: (v) async {
safeSetState(() { _ffValues['9414'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelStyle: FlutterFlowTheme.of(context).labelMedium,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: FlutterFlowTheme.of(context).secondaryBackground,
                ),
                style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

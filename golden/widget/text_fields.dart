import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/core/widgets/full_focus_indicator.dart';
import '/core/widgets/full_styled_border.dart';
import 'package:flutter/material.dart';
import 'package:mask_text_input_formatter/mask_text_input_formatter.dart';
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

  final Map<String, dynamic> _values = {'9401': '', '9402': '', '9403': '', '9404': '', '9405': '', '9406': '', '9407': '', '9408': '', '9409': '', '9410': '', '9411': '', '9412': '', '9413': '', '9414': ''};
  final Map<String, FocusNode> _focus = {'9401': FocusNode(), '9402': FocusNode(), '9403': FocusNode(), '9404': FocusNode(), '9405': FocusNode(), '9406': FocusNode(), '9407': FocusNode(), '9408': FocusNode(), '9409': FocusNode(), '9410': FocusNode(), '9411': FocusNode(), '9412': FocusNode(), '9413': FocusNode(), '9414': FocusNode()};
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
    final appValue = context.select<AppState, double>((s) => s.value);
    final name = context.select<AppState, String>((s) => s.name);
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
            TextFormField(
              initialValue: (_values['9401'] ?? '').toString(),
              focusNode: _focus['9401'],
              onChanged: (v) async {
safeSetState(() { _values['9401'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Typed'), duration: Duration(milliseconds: 4000)),
);
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            RawAutocomplete<String>(textEditingController: (_values['9402_controller${_values['9402#'] ?? 0}'] ??= TextEditingController(text: (_values['9402'] ?? 'It\'s me').toString())) as TextEditingController, focusNode: _focus["9402"], optionsBuilder: (textEditingValue) { if (textEditingValue.text == '') { return const Iterable<String>.empty(); } return <String>['Option 1'].where((option) => option.toLowerCase().contains(textEditingValue.text.toLowerCase())); }, optionsViewBuilder: (context, onSelected, options) { final controller = (_values['9402_controller${_values['9402#'] ?? 0}'] ??= TextEditingController(text: (_values['9402'] ?? 'It\'s me').toString())) as TextEditingController; return Align(alignment: AlignmentDirectional.topStart, child: Material(elevation: 4.0, color: context.appColors.primaryBackground, child: ConstrainedBox(constraints: BoxConstraints(maxHeight: 200.0), child: ListView.builder(padding: EdgeInsets.zero, shrinkWrap: true, itemCount: options.length, itemBuilder: (context, index) { final option = options.elementAt(index); final typed = controller.text.toLowerCase(); final at = typed.isEmpty ? -1 : option.toLowerCase().indexOf(typed); final spans = at < 0 ? [TextSpan(text: option, style: context.appTextStyles.bodyMedium)] : [TextSpan(text: option.substring(0, at), style: context.appTextStyles.bodyMedium), TextSpan(text: option.substring(at, at + typed.length), style: context.appTextStyles.bodyMedium), TextSpan(text: option.substring(at + typed.length), style: context.appTextStyles.bodyMedium)]; return InkWell(onTap: () => onSelected(option), child: Builder(builder: (context) { final highlighted = AutocompleteHighlightedOption.of(context) == index; return Container(color: highlighted ? context.appColors.secondaryBackground : null, padding: const EdgeInsets.all(16.0), child: Text.rich(TextSpan(children: spans))); })); })))); }, onSelected: (selection) { safeSetState(() => _values['9402'] = selection); FocusScope.of(context).unfocus(); }, fieldViewBuilder: (context, controller, focusNode, onFieldSubmitted) {
              return TextFormField(onFieldSubmitted: (value) async {
safeSetState(() { _values['9402'] = value; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Sent'), duration: Duration(milliseconds: 2000)),
);
context.safePop();
},
                controller: controller,
                focusNode: _focus['9402'],
                onChanged: (v) async {
safeSetState(() { _values['9402'] = v; });
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Changed'), duration: Duration(milliseconds: 4000)),
);
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: 'Email',
                  hintText: 'you@example.com',
                  floatingLabelBehavior: FloatingLabelBehavior.always,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: context.appColors.secondaryBackground,
                ),
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                textAlign: TextAlign.center,
              
autofillHints: [AutofillHints.email],
keyboardType: TextInputType.emailAddress,
textInputAction: TextInputAction.next,
);
            }),
            RawAutocomplete<String>(textEditingController: (_values['9403_controller${_values['9403#'] ?? 0}'] ??= TextEditingController(text: (_values['9403'] ?? '').toString())) as TextEditingController, focusNode: _focus["9403"], optionsBuilder: (textEditingValue) { if (textEditingValue.text == '') { return const Iterable<String>.empty(); } return <String>['Option 1'].where((option) => option.toLowerCase().contains(textEditingValue.text.toLowerCase())); }, optionsViewBuilder: (context, onSelected, options) { final controller = (_values['9403_controller${_values['9403#'] ?? 0}'] ??= TextEditingController(text: (_values['9403'] ?? '').toString())) as TextEditingController; return Align(alignment: AlignmentDirectional.topStart, child: Material(elevation: 4.0, color: context.appColors.primaryBackground, child: ConstrainedBox(constraints: BoxConstraints(maxHeight: 200.0), child: ListView.builder(padding: EdgeInsets.zero, shrinkWrap: true, itemCount: options.length, itemBuilder: (context, index) { final option = options.elementAt(index); final typed = controller.text.toLowerCase(); final at = typed.isEmpty ? -1 : option.toLowerCase().indexOf(typed); final spans = at < 0 ? [TextSpan(text: option, style: context.appTextStyles.bodyMedium)] : [TextSpan(text: option.substring(0, at), style: context.appTextStyles.bodyMedium), TextSpan(text: option.substring(at, at + typed.length), style: context.appTextStyles.bodyMedium), TextSpan(text: option.substring(at + typed.length), style: context.appTextStyles.bodyMedium)]; return InkWell(onTap: () => onSelected(option), child: Builder(builder: (context) { final highlighted = AutocompleteHighlightedOption.of(context) == index; return Container(color: highlighted ? context.appColors.secondaryBackground : null, padding: const EdgeInsets.all(16.0), child: Text.rich(TextSpan(children: spans))); })); })))); }, onSelected: (selection) { safeSetState(() => _values['9403'] = selection); FocusScope.of(context).unfocus(); }, fieldViewBuilder: (context, controller, focusNode, onFieldSubmitted) {
              return TextFormField(
                controller: controller,
                focusNode: _focus['9403'],
                onChanged: (v) async {
safeSetState(() { _values['9403'] = v; });
},
                obscureText: !(_values['9403_visibility'] as bool? ?? false),
                decoration: InputDecoration(
                  suffixIcon: FullFocusIndicator(
                    onTap: () async { safeSetState(() => _values['9403_visibility'] = !(_values['9403_visibility'] as bool? ?? false)); },
                    border: Border.all(color: context.appColors.primary, width: 2.0),
                    borderRadius: BorderRadius.circular(8.0),
                    padding: EdgeInsets.all(2.0),
                    child: Icon((_values['9403_visibility'] as bool? ?? false) ? Icons.visibility_outlined : Icons.visibility_off_outlined,),
                  ),
                  labelText: 'Password',
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: context.appColors.secondaryBackground,
                ),
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              
autofillHints: [AutofillHints.password],
);
            }),
            TextFormField(
              initialValue: (_values['9404'] ?? '').toString(),
              focusNode: _focus['9404'],
              onChanged: (v) async {
safeSetState(() { _values['9404'] = v; });
},
              obscureText: !(_values['9404_visibility'] as bool? ?? false),
              decoration: InputDecoration(
                suffixIcon: InkWell(
                  onTap: () async { safeSetState(() => _values['9404_visibility'] = !(_values['9404_visibility'] as bool? ?? false)); },
                  focusNode: FocusNode(skipTraversal: !(false)),
                  child: Icon((_values['9404_visibility'] as bool? ?? false) ? Icons.visibility_outlined : Icons.visibility_off_outlined,),
                ),
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            TextFormField(
              initialValue: (_values['9405'] ?? '').toString(),
              focusNode: _focus['9405'],
              onChanged: (v) async {
safeSetState(() { _values['9405'] = v; });
},
              obscureText: true,
              decoration: InputDecoration(
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            TextFormField(
              initialValue: (_values['9406'] ?? '').toString(),
              focusNode: _focus['9406'],
              onChanged: (v) async {
safeSetState(() { _values['9406'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                suffixIcon: IconButton(icon: Icon(Icons.clear,), onPressed: () => safeSetState(() => _values['9406'] = ''),),
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            
enabled: false,
autofocus: true,
enableInteractiveSelection: false,
readOnly: true,
cursorColor: Color(0xFFFF5722),
inputFormatters: [FilteringTextInputFormatter.allow(RegExp('[0-9]')), MaskTextInputFormatter(mask: '(###) ###-####')],
textCapitalization: TextCapitalization.words,
),
            TextFormField(
              initialValue: (_values['9407'] ?? '').toString(),
              focusNode: _focus['9407'],
              onChanged: (v) async {
safeSetState(() { _values['9407'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            
keyboardType: TextInputType.numberWithOptions(decimal: true),
),
            TextFormField(
              initialValue: (_values['9408'] ?? '').toString(),
              focusNode: _focus['9408'],
              onChanged: (v) async {
safeSetState(() { _values['9408'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            
keyboardType: TextInputType.multiline,
maxLength: 200,
maxLengthEnforcement: MaxLengthEnforcement.enforced,
buildCounter: (context, {required currentLength, required isFocused, maxLength}) => null,
minLines: 2,
maxLines: 5,
),
            TextFormField(
              initialValue: (_values['9409'] ?? '').toString(),
              focusNode: _focus['9409'],
              onChanged: (v) async {
safeSetState(() { _values['9409'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                labelStyle: context.appTextStyles.titleSmall.override(color: context.appColors.primary, fontSize: 12.0),
                hintStyle: context.appTextStyles.bodySmall.override(color: Color(0xFFE53935), fontSize: 11.5),
                errorStyle: context.appTextStyles.bodySmall,
                enabledBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.secondary, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                focusedBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.secondary, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                errorBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                focusedErrorBorder: UnderlineInputBorder(borderSide: BorderSide(color: context.appColors.error, width: 1.0), borderRadius: BorderRadius.circular(0.0)),
                hoverColor: Color(0x80112233),
                contentPadding: EdgeInsetsDirectional.fromSTEB(8.0, 4.0, 8.0, 0.0),
                isDense: true,
                alignLabelWithHint: true,
                filled: false,
                fillColor: Colors.transparent,
                prefixIcon: Icon(Icons.email),
              ),
              style: context.appTextStyles.titleMedium.override(color: Color(0xFFFF5722), fontSize: 18.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]),
              textAlign: TextAlign.end,
            ),
            TextFormField(
              initialValue: (_values['9410'] ?? '').toString(),
              focusNode: _focus['9410'],
              onChanged: (v) async {
safeSetState(() { _values['9410'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                enabledBorder: InputBorder.none,
                focusedBorder: InputBorder.none,
                errorBorder: InputBorder.none,
                focusedErrorBorder: InputBorder.none,
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            SizedBox(width: (appValue).toDouble(), height: null, child:
              TextFormField(
                initialValue: (_values['9411'] ?? appValue).toString(),
                focusNode: _focus['9411'],
                onChanged: (v) async {
safeSetState(() { _values['9411'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  labelText: name,
                  labelStyle: context.appTextStyles.labelMedium.override(color: tint, fontSize: (appValue).toDouble()),
                  hintText: (appValue).toString(),
                  floatingLabelBehavior: FloatingLabelBehavior.always,
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: tint, width: (appValue).toDouble()), borderRadius: BorderRadius.circular((appValue).toDouble())),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: tint, width: (appValue).toDouble()), borderRadius: BorderRadius.circular((appValue).toDouble())),
                  errorBorder: OutlineInputBorder(borderSide: BorderSide(color: tint, width: (appValue).toDouble()), borderRadius: BorderRadius.circular((appValue).toDouble())),
                  focusedErrorBorder: OutlineInputBorder(borderSide: BorderSide(color: tint, width: (appValue).toDouble()), borderRadius: BorderRadius.circular((appValue).toDouble())),
                  hoverColor: tint,
                  filled: true,
                  fillColor: tint,
                ),
                style: context.appTextStyles.bodyMedium.override(color: tint, fontSize: (appValue).toDouble(), letterSpacing: (appValue).toDouble(), lineHeight: (appValue).toDouble()),
              ),
            ),
Focus(onFocusChange: (focused) async {
ScaffoldMessenger.of(context).hideCurrentSnackBar();
ScaffoldMessenger.of(context).showSnackBar(
  SnackBar(content: Text('Focus'), duration: Duration(milliseconds: 4000)),
);
}, child:             TextFormField(onFieldSubmitted: (value) async {
safeSetState(() { _values['9412'] = value; });
context.safePop();
},
              initialValue: (_values['9412'] ?? '').toString(),
              focusNode: _focus['9412'],
              onChanged: (v) async {
safeSetState(() { _values['9412'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            
maxLength: 10,
)),
            TextFormField(
              initialValue: (_values['9413'] ?? '').toString(),
              focusNode: _focus['9413'],
              onChanged: (v) async {
safeSetState(() { _values['9413'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: context.appColors.secondaryBackground,
              ),
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            
autofocus: true,

enableSuggestions: false,
),
            SizedBox(width: 240.0, child:
              TextFormField(
                initialValue: (_values['9414'] ?? '').toString(),
                focusNode: _focus['9414'],
                onChanged: (v) async {
safeSetState(() { _values['9414'] = v; });
},
                obscureText: false,
                decoration: InputDecoration(
                  enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                  filled: true,
                  fillColor: context.appColors.secondaryBackground,
                ),
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

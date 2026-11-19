import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class Yes extends StatefulWidget {
  const Yes({super.key});


  static String routeName = 'Yes';
  static String routePath = '/yes';

  @override
  State<Yes> createState() => _YesState();
}

class _YesState extends State<Yes> {
  final Map<String, dynamic> _values = {'56005': '', '56006': ''};
  final Map<String, FocusNode> _focus = {'56005': FocusNode(), '56006': FocusNode()};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    super.dispose();
  }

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
        backgroundColor: context.appColors.primaryBackground,
        body: SafeArea(
          top: true,
          child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(24.0, 80.0, 24.0, 24.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('Welcome back',
                style: context.appTextStyles.headlineMedium.override(color: context.appColors.primaryText),
              ),
              Text('Sign in to continue.',
                style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
              ),
              _buildTextField(context),
              _buildTextField2(context),
              SizedBox(width: double.infinity, height: 48.0, child: ElevatedButton(
                onPressed: () async {
                  ScaffoldMessenger.of(context).hideCurrentSnackBar();
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(content: Text('Signed in'), duration: Duration(milliseconds: 3000)),
                  );
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.primary,
                  foregroundColor: const Color(0xFFFFFFFF),
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                ),
                child: Text('Sign In', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
              )),
              Text('Forgot password?',
                textAlign: TextAlign.center,
                style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
              ),
            ].divide(const SizedBox(height: 16.0)),
          ),
        ),
        ),
      ),
    );
  }

  Widget _buildTextField(BuildContext context) {
    return TextFormField(
                    initialValue: (_values['56005'] ?? '').toString(),
                    focusNode: _focus['56005'],
                    onChanged: (v) async {
    safeSetState(() { _values['56005'] = v; });
    },
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Email',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  );
  }

  Widget _buildTextField2(BuildContext context) {
    return TextFormField(
                    initialValue: (_values['56006'] ?? '').toString(),
                    focusNode: _focus['56006'],
                    onChanged: (v) async {
    safeSetState(() { _values['56006'] = v; });
    },
                    obscureText: true,
                    decoration: InputDecoration(
                      labelText: 'Password',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  );
  }
}

import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/pages/home_page/home_page.dart';
import '/pages/login_page/login_page.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_button.dart';

class SignUpPage extends StatefulWidget {
  const SignUpPage({super.key});


  static String routeName = 'SignUpPage';
  static String routePath = '/signUpPage';

  @override
  State<SignUpPage> createState() => _SignUpPageState();
}

class _SignUpPageState extends State<SignUpPage> {
  final Map<String, dynamic> _values = {'9611': '', '9612': '', '9613': ''};
  final Map<String, FocusNode> _focus = {'9611': FocusNode(), '9612': FocusNode(), '9613': FocusNode()};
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
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text('Create your account',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            _buildTextField(context),
            _buildTextField2(context),
            _buildTextField3(context),
            _buildCreateAccountButton(context),
            SizedBox(height: 40.0, child: ElevatedButton(
              onPressed: () async {
                context.pushNamed(LoginPage.routeName);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              child: Text('Back to sign in', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildTextField(BuildContext context) {
    return TextFormField(
                  initialValue: (_values['9611'] ?? '').toString(),
                  focusNode: _focus['9611'],
                  onChanged: (v) async {
    safeSetState(() { _values['9611'] = v; });
    },
                  obscureText: false,
                  decoration: InputDecoration(
                    labelText: 'Email',
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: const BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    filled: true,
                    fillColor: context.appColors.secondaryBackground,
                  ),
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
  }

  Widget _buildTextField2(BuildContext context) {
    return TextFormField(
                  initialValue: (_values['9612'] ?? '').toString(),
                  focusNode: _focus['9612'],
                  onChanged: (v) async {
    safeSetState(() { _values['9612'] = v; });
    },
                  obscureText: true,
                  decoration: InputDecoration(
                    labelText: 'Password',
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: const BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    filled: true,
                    fillColor: context.appColors.secondaryBackground,
                  ),
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
  }

  Widget _buildTextField3(BuildContext context) {
    return TextFormField(
                  initialValue: (_values['9613'] ?? '').toString(),
                  focusNode: _focus['9613'],
                  onChanged: (v) async {
    safeSetState(() { _values['9613'] = v; });
    },
                  obscureText: true,
                  decoration: InputDecoration(
                    labelText: 'Confirm password',
                    enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    focusedBorder: OutlineInputBorder(borderSide: const BorderSide(color: Color(0x00000000), width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                    filled: true,
                    fillColor: context.appColors.secondaryBackground,
                  ),
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                );
  }

  Widget _buildCreateAccountButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        {
        if (((((_values['9612'] ?? ''))?.toString() ?? '')) != ((((_values['9613'] ?? ''))?.toString() ?? ''))) { showSnackbar(context, 'Passwords don\'t match!',); return; }
        final user = await authManager.createAccountWithEmail(context, (((_values['9611'] ?? ''))?.toString() ?? ''), (((_values['9612'] ?? ''))?.toString() ?? ''),);
        if (user == null) { return; }
        if (!context.mounted) return;
        context.goNamed(HomePage.routeName);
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
      child: Text('Create Account', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

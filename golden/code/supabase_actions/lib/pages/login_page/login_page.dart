import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/pages/home_page/home_page.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_button.dart';

class LoginPage extends StatefulWidget {
  const LoginPage({super.key});


  static String routeName = 'LoginPage';
  static String routePath = '/loginPage';

  @override
  State<LoginPage> createState() => _LoginPageState();
}

class _LoginPageState extends State<LoginPage> {
  final Map<String, dynamic> _values = {'9701': '', '9702': ''};
  final Map<String, FocusNode> _focus = {'9701': FocusNode(), '9702': FocusNode()};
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
            Text('Sign in',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            _buildTextField(context),
            _buildTextField2(context),
            _buildLogInButton(context),
            _buildCreateAccountButton(context),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                if (((((_values['9701'] ?? ''))?.toString() ?? '')).isEmpty) { showSnackbar(context, 'Email required!',); return; }
                await authManager.resetPassword(email: (((_values['9701'] ?? ''))?.toString() ?? ''), context: context,);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: const Color(0xFFFFFFFF),
              child: Text('Forgot password?', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
            const _ContinueWithGoogleButton(),
            const _ContinueWithAppleButton(),
            const _ContinueWithGithubButton(),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildTextField(BuildContext context) {
    return TextFormField(
                  initialValue: (_values['9701'] ?? '').toString(),
                  focusNode: _focus['9701'],
                  onChanged: (v) async {
    safeSetState(() { _values['9701'] = v; });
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
                  initialValue: (_values['9702'] ?? '').toString(),
                  focusNode: _focus['9702'],
                  onChanged: (v) async {
    safeSetState(() { _values['9702'] = v; });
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

  Widget _buildLogInButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        {
        final user = await authManager.signInWithEmail(context, (((_values['9701'] ?? ''))?.toString() ?? ''), (((_values['9702'] ?? ''))?.toString() ?? ''),);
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
      child: Text('Log In', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }

  Widget _buildCreateAccountButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        {
        if (((((_values['9702'] ?? ''))?.toString() ?? '')) != ((((_values['9702'] ?? ''))?.toString() ?? ''))) { showSnackbar(context, 'Passwords don\'t match!',); return; }
        final user = await authManager.createAccountWithEmail(context, (((_values['9701'] ?? ''))?.toString() ?? ''), (((_values['9702'] ?? ''))?.toString() ?? ''),);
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

class _ContinueWithGoogleButton extends StatelessWidget {
  const _ContinueWithGoogleButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        {
        final user = await authManager.signInWithGoogle(context);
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
      child: Text('Continue with Google', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _ContinueWithAppleButton extends StatelessWidget {
  const _ContinueWithAppleButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        {
        final user = await authManager.signInWithApple(context);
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
      child: Text('Continue with Apple', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _ContinueWithGithubButton extends StatelessWidget {
  const _ContinueWithGithubButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        {
        final user = await authManager.signInWithGithub(context);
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
      child: Text('Continue with GitHub', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

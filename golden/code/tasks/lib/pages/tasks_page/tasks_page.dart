import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';

class TasksPage extends StatefulWidget {
  const TasksPage({super.key});


  static String routeName = 'TasksPage';
  static String routePath = '/tasksPage';

  @override
  State<TasksPage> createState() => _TasksPageState();
}

class _TasksPageState extends State<TasksPage> {
  final Map<String, dynamic> _values = {'119': false, '120': false, '121': false, '1641': '', '1639': ''};
  final Map<String, FocusNode> _focus = {'1639': FocusNode()};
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
    SchedulerBinding.instance.addPostFrameCallback((_) async {
      await actions.customAction1(context);
      if (!mounted) return;
      await actions.customAction1(context);
    });
  }

  @override
  Widget build(BuildContext context) {
    final doneCount = context.select<AppState, int>((s) => s.doneCount);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text('My Tasks', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: const EdgeInsets.all(16.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text('$doneCount done today',
                style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
              ),
              _buildCheckboxListTile2(context),
              if (responsiveVisibility(context: context, phone: false, tablet: true, tabletLandscape: true, desktop: false))
              _buildCheckboxListTile3(context),
              _buildCheckboxListTile4(context),
              const _MarkOneDoneButton(),
              _buildDropDown(context),
              Text('Hello World',
                style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
              ),
              const Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                ],
              ),
              _buildTextField(context),
              Container(
                width: 100.0,
                height: 100.0,
                decoration: BoxDecoration(
                  color: context.appColors.secondaryBackground,
                ),
              ),
            ].divide(const SizedBox(height: 8.0)),
          ),
        ),
        ),
      ),
    );
  }

  Widget _buildCheckboxListTile2(BuildContext context) {
    return Material(color: Colors.transparent, child:
                  CheckboxListTile(
                    value: (_values['119'] as bool? ?? false),
                    onChanged: (v) async {
    safeSetState(() { _values['119'] = v; });
    },
                    title: Text('Buy groceries', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                    subtitle: Text('Today', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                    activeColor: context.appColors.primary,
                    checkColor: context.appColors.info,
                    side: BorderSide(width: 2, color: context.appColors.alternate),
                    visualDensity: VisualDensity.compact,
                    dense: false,
                    controlAffinity: ListTileControlAffinity.trailing,
                  ));
  }

  Widget _buildCheckboxListTile3(BuildContext context) {
    return Material(color: Colors.transparent, child:
                  CheckboxListTile(
                    value: (_values['120'] as bool? ?? false),
                    onChanged: (v) async {
    safeSetState(() { _values['120'] = v; });
    },
                    title: Text('Call the plumber', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                    subtitle: Text('Tomorrow', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                    activeColor: context.appColors.primary,
                    checkColor: context.appColors.info,
                    side: BorderSide(width: 2, color: context.appColors.alternate),
                    visualDensity: VisualDensity.compact,
                    dense: false,
                    controlAffinity: ListTileControlAffinity.trailing,
                  ));
  }

  Widget _buildCheckboxListTile4(BuildContext context) {
    return Material(color: Colors.transparent, child:
                  CheckboxListTile(
                    value: (_values['121'] as bool? ?? false),
                    onChanged: (v) async {
    safeSetState(() { _values['121'] = v; });
    },
                    title: Text('Plan weekend', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                    subtitle: Text('Friday', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                    activeColor: context.appColors.primary,
                    checkColor: context.appColors.info,
                    side: BorderSide(width: 2, color: context.appColors.alternate),
                    visualDensity: VisualDensity.compact,
                    dense: false,
                    controlAffinity: ListTileControlAffinity.trailing,
                  ));
  }

  Widget _buildDropDown(BuildContext context) {
    return SizedBox(width: 200.0, child: DropdownButtonFormField<String>(
                    hint: Text('Please select...', style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText)),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    elevation: 2,
                    icon: Icon(Icons.keyboard_arrow_down_rounded, color: context.appColors.secondaryText, size: 24.0),
                    items: const [
                      DropdownMenuItem(value: 'Option 1', child: Text('Option 1')),
                      DropdownMenuItem(value: 'Option 2', child: Text('Option 2')),
                      DropdownMenuItem(value: 'Option 3', child: Text('Option 3')),
                    ],
                    onChanged: (val) async {
    safeSetState(() { _values['1641'] = val; });
    },
                    decoration: InputDecoration(
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                      contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 0.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 1.0), borderRadius: BorderRadius.circular(8.0)),
                    ),
                  ));
  }

  Widget _buildTextField(BuildContext context) {
    return TextFormField(
                    initialValue: (_values['1639'] ?? '').toString(),
                    focusNode: _focus['1639'],
                    onChanged: (v) async {
    safeSetState(() { _values['1639'] = v; });
    },
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Label here...',
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  );
  }
}

class _MarkOneDoneButton extends StatelessWidget {
  const _MarkOneDoneButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(width: double.infinity, height: 48.0, child: ElevatedButton(
      onPressed: () async {
        final appState = context.read<AppState>();
        context.pushNamed(TasksPage.routeName);
        appState.doneCount = 0;
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      ),
      child: Text('Mark one done', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

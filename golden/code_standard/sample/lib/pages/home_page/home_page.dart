import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/pages/destination_details/destination_details.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '/core/widgets/full_choice_chips.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final Map<String, dynamic> _values = {'8': '', '9': ''};
  final Map<String, FocusNode> _focus = {'8': FocusNode()};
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
    final userName = context.select<AppState, String>((s) => s.userName);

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
          title: Text('Explore', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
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
              Text('Hi $userName, where to next?',
                style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText),
              ),
              _buildTextField(context),
              FullChoiceChips(options: const [FullChipData('Beaches'), FullChipData('Cities'), FullChipData('Mountains')], onChanged: (val) async {
safeSetState(() { _values['9'] = val; });
}, chipSpacing: 8.0, rowSpacing: 8.0, multiselect: false, requireSelection: false, initiallySelected: const ['Option 1'], alignment: WrapAlignment.start, selectedChipStyle: FullChipStyle(backgroundColor: context.appColors.primary, elevation: 0.0, borderRadius: BorderRadius.circular(8.0), labelPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.info)), unselectedChipStyle: FullChipStyle(backgroundColor: context.appColors.secondaryBackground, elevation: 0.0, borderColor: context.appColors.alternate, borderWidth: 1.0, borderRadius: BorderRadius.circular(8.0), labelPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 8.0, 12.0, 8.0), textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.secondaryText))),
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  const _HarborTownCard(),
                  const _AlpineLodgeCard(),
                  const _OldQuarterCard(),
                ].divide(const SizedBox(height: 12.0)),
              ),
            ].divide(const SizedBox(height: 14.0)),
          ),
        ),
        ),
      ),
    );
  }

  Widget _buildTextField(BuildContext context) {
    return TextFormField(
                    initialValue: (_values['8'] ?? '').toString(),
                    focusNode: _focus['8'],
                    onChanged: (v) async {
    safeSetState(() { _values['8'] = v; });
    },
                    obscureText: false,
                    decoration: InputDecoration(
                      labelText: 'Search destinations',
                      labelStyle: context.appTextStyles.labelMedium,
                      enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: context.appColors.primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                      filled: true,
                      fillColor: context.appColors.secondaryBackground,
                      prefixIcon: const Icon(Icons.search),
                    ),
                    style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                  );
  }
}

class _HarborTownCard extends StatelessWidget {
  const _HarborTownCard();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(DestinationDetails.routeName);
      },
      child:
      Card(
        clipBehavior: Clip.antiAliasWithSaveLayer,
        color: context.appColors.secondaryBackground,
        elevation: 0.0,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
        child:
          Padding(padding: const EdgeInsets.all(10.0), child:
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/12/600',
                  width: 72.0,
                  height: 72.0,
                  fit: BoxFit.cover,
                )),
                Expanded(flex: 1, child:
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Text('Harbor town',
                          style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                        ),
                        Text('3 nights',
                          style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                        ),
                      ].divide(const SizedBox(height: 4.0)),
                    ),
                  ),
                ),
                Icon(Icons.chevron_right, color: context.appColors.primaryText, size: 24.0),
              ],
            ),
          ),
      ),
    );
  }
}

class _AlpineLodgeCard extends StatelessWidget {
  const _AlpineLodgeCard();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(DestinationDetails.routeName);
      },
      child:
      Card(
        clipBehavior: Clip.antiAliasWithSaveLayer,
        color: context.appColors.secondaryBackground,
        elevation: 0.0,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
        child:
          Padding(padding: const EdgeInsets.all(10.0), child:
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/20/600',
                  width: 72.0,
                  height: 72.0,
                  fit: BoxFit.cover,
                )),
                Expanded(flex: 1, child:
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Text('Alpine lodge',
                          style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                        ),
                        Text('5 nights',
                          style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                        ),
                      ].divide(const SizedBox(height: 4.0)),
                    ),
                  ),
                ),
                Icon(Icons.chevron_right, color: context.appColors.primaryText, size: 24.0),
              ],
            ),
          ),
      ),
    );
  }
}

class _OldQuarterCard extends StatelessWidget {
  const _OldQuarterCard();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(DestinationDetails.routeName);
      },
      child:
      Card(
        clipBehavior: Clip.antiAliasWithSaveLayer,
        color: context.appColors.secondaryBackground,
        elevation: 0.0,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16.0)),
        child:
          Padding(padding: const EdgeInsets.all(10.0), child:
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                ClipRRect(borderRadius: BorderRadius.circular(12.0), child: Image.network('https://picsum.photos/seed/28/600',
                  width: 72.0,
                  height: 72.0,
                  fit: BoxFit.cover,
                )),
                Expanded(flex: 1, child:
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                    Column(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: <Widget>[
                        Text('Old quarter',
                          style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                        ),
                        Text('2 nights',
                          style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                        ),
                      ].divide(const SizedBox(height: 4.0)),
                    ),
                  ),
                ),
                Icon(Icons.chevron_right, color: context.appColors.primaryText, size: 24.0),
              ],
            ),
          ),
      ),
    );
  }
}

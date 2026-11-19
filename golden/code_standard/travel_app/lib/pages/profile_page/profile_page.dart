import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

class ProfilePage extends StatefulWidget {
  const ProfilePage({super.key});


  static String routeName = 'ProfilePage';
  static String routePath = '/profilePage';

  @override
  State<ProfilePage> createState() => _ProfilePageState();
}

class _ProfilePageState extends State<ProfilePage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, FocusNode> _focus = {};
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
          title: Text('ProfilePage', style: context.appTextStyles.headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 24.0, 16.0, 16.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Container(width: 96.0, height: 96.0, clipBehavior: Clip.antiAlias, decoration: BoxDecoration(shape: BoxShape.circle),
                child: Image.network('https://picsum.photos/seed/5/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
              ),
              Text('Alex Doe',
                style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText),
              ),
              Text('alex@example.com',
                style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
              ),
              Divider(height: 2.0, thickness: 1.0, color: context.appColors.alternate),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Edit profile', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                subtitle: Text('Name, photo and bio', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                trailing: Icon(Icons.person, color: context.appColors.primaryText, size: 24.0),
                tileColor: context.appColors.secondaryBackground,
                dense: false,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Notifications', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                subtitle: Text('Choose what you hear about', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                trailing: Icon(Icons.notifications, color: context.appColors.primaryText, size: 24.0),
                tileColor: context.appColors.secondaryBackground,
                dense: false,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Log out', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                trailing: Icon(Icons.logout, color: context.appColors.primaryText, size: 24.0),
                tileColor: context.appColors.secondaryBackground,
                dense: false,
                contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
            ].divide(SizedBox(height: 12.0)),
          ),
        ),
        ),
      ),
    );
  }
}

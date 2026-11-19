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
    final value = context.select<AppState, double>((s) => s.value);
    final name = context.select<AppState, String>((s) => s.name);
    final count = context.select<AppState, int>((s) => s.count);
    final tint = context.select<AppState, Color>((s) => s.tint);
    final flag = context.select<AppState, bool>((s) => s.flag);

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
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
              subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: context.appColors.secondaryText, size: 24.0),
              tileColor: context.appColors.secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: context.appTextStyles.headlineSmall.override(color: Color(0xFFFF5722), fontSize: 22.0, fontWeight: FontWeight.w700, fontFamily: 'Inter', fontStyle: FontStyle.italic, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)]), textAlign: TextAlign.center, overflow: TextOverflow.ellipsis),
              subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText, decoration: TextDecoration.underline, letterSpacing: 0.5)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: context.appColors.secondaryText, size: 24.0),
              tileColor: Color(0xFF123456),
              dense: true,
              contentPadding: EdgeInsetsDirectional.fromSTEB(16.0, 4.0, 8.0, 2.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0))),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
              subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: context.appColors.secondaryText, size: 24.0),
              tileColor: context.appColors.secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((value).toDouble())),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
              subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: context.appColors.secondaryText, size: 24.0),
              tileColor: context.appColors.secondaryBackground,
              dense: false,
              contentPadding: EdgeInsets.all(10.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular((value).toDouble()), topRight: Radius.circular(6.0), bottomLeft: Radius.circular(6.0), bottomRight: Radius.circular(6.0))),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
              subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
              leading: Icon(Icons.home),
              trailing: Icon(Icons.star, color: Color(0x80112233), size: 30.0),
              tileColor: context.appColors.secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
              tileColor: Colors.transparent,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text(name, style: context.appTextStyles.titleLarge.override(fontSize: value, color: context.appColors.primaryText)),
              subtitle: Text((count).toString(), style: context.appTextStyles.labelMedium.override(color: tint)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: tint, size: 24.0),
              tileColor: tint,
              dense: flag,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Material(color: Colors.transparent, child: ListTile(
              title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
              subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
              trailing: Icon(Icons.arrow_forward_ios_rounded, color: tint, size: 24.0),
              tileColor: context.appColors.secondaryBackground,
              dense: false,
              contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
            )),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                  SlidableAction(
                    label: 'Delete',
                    backgroundColor: context.appColors.error,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                  subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                  tileColor: context.appColors.secondaryBackground,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.5,
                children: [
                  SlidableAction(
                    label: 'Delete',
                    backgroundColor: context.appColors.error,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) async {
                      ScaffoldMessenger.of(context).hideCurrentSnackBar();
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(content: Text('Deleted'), duration: Duration(milliseconds: 4000)),
                      );
                      context.safePop();
                    },
                  ),
                  SlidableAction(
                    label: 'Archive',
                    backgroundColor: Color(0xFF123456),
                    onPressed: (_) { debugPrint('Archive action pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                  subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                  tileColor: context.appColors.secondaryBackground,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                  SlidableAction(
                    label: name,
                    backgroundColor: tint,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text(name, style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                  subtitle: Text((count).toString(), style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                  tileColor: tint,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((value).toDouble())),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                  subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                  tileColor: context.appColors.secondaryBackground,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
                ),
              ),
            ),
            Slidable(
              endActionPane: ActionPane(
                motion: const ScrollMotion(),
                extentRatio: 0.25,
                children: [
                  SlidableAction(
                    label: 'Delete',
                    backgroundColor: context.appColors.error,
                    icon: Icons.delete_outline_rounded,
                    onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },
                  ),
                ],
              ),
              child: Material(
                color: Colors.transparent,
                child: ListTile(
                  title: Text('Title', style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText)),
                  trailing: Icon(Icons.arrow_forward_ios, color: context.appColors.secondaryText, size: 24.0),
                  tileColor: Colors.transparent,
                  dense: false,
                  contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                ),
              ),
            ),
            InkWell(
              onTap: () async {
                context.safePop();
              },
              child:
              Slidable(
                endActionPane: ActionPane(
                  motion: const ScrollMotion(),
                  extentRatio: 0.75,
                  children: [
                    SlidableAction(
                      label: 'Delete',
                      backgroundColor: context.appColors.error,
                      icon: Icons.delete_outline_rounded,
                      onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },
                    ),
                    SlidableAction(
                      label: 'Don\'t',
                      backgroundColor: context.appColors.error,
                      icon: Icons.delete_outline_rounded,
                      onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },
                    ),
                    SlidableAction(
                      label: 'Delete',
                      backgroundColor: context.appColors.error,
                      icon: Icons.delete_outline_rounded,
                      onPressed: (_) { debugPrint('SlidableActionWidget pressed ...'); },
                    ),
                  ],
                ),
                child: Material(
                  color: Colors.transparent,
                  child: ListTile(
                    title: Text('Title', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                    subtitle: Text('Subtitle', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                    trailing: Icon(Icons.arrow_forward_ios_rounded, color: context.appColors.secondaryText, size: 24.0),
                    tileColor: context.appColors.secondaryBackground,
                    dense: false,
                    contentPadding: EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                  ),
                ),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

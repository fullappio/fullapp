import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/components/price_tag_widget.dart';
import '/pages/home_page/home_page_widget.dart';
import '/pages/saved_page/saved_page_widget.dart';
import '/pages/profile_page/profile_page_widget.dart';
import 'package:badges/badges.dart' as badges;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class DestinationDetailsWidget extends StatefulWidget {
  const DestinationDetailsWidget({super.key});


  static String routeName = 'DestinationDetails';
  static String routePath = '/destinationDetails';

  @override
  State<DestinationDetailsWidget> createState() => _DestinationDetailsWidgetState();
}

class _DestinationDetailsWidgetState extends State<DestinationDetailsWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'46': 4};
  final Map<String, FocusNode> _ffFocus = {};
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
  String field1 = '';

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
        body: SafeArea(
          left: true,
          top: true,
          right: true,
          bottom: true,
          child:
        FFBackendQuery(requestKey: ffQueryRequestKey('35:Collection:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
          stream: (limit) => ffBackendStream('35', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
          cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
          loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
          builder: (context, query35) =>
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Container(
                width: double.infinity,
                child:
                  Stack(
                    alignment: AlignmentDirectional(-1.0, -1.0),
                    children: <Widget>[
                      ClipRRect(borderRadius: BorderRadius.circular(0.0), child: Image.network('https://picsum.photos/seed/4/600',
                        width: double.infinity,
                        height: 340.0,
                        fit: BoxFit.cover,
                      )),
                      Padding(padding: EdgeInsetsDirectional.fromSTEB(16.0, 48.0, 16.0, 0.0), child:
                        Row(
                          mainAxisSize: MainAxisSize.max,
                          mainAxisAlignment: MainAxisAlignment.start,
                          crossAxisAlignment: CrossAxisAlignment.center,
                          children: <Widget>[
                            FlutterFlowIconButton(
                              borderRadius: 20.0,
                              buttonSize: 40.0,
                              fillColor: Color(0x50000000),
                              icon: Icon(Icons.arrow_back, color: Color(0xFFFFFFFF), size: 24.0),
                              onPressed: () async {
                                context.safePop();
                              },
                            ),
                            Spacer(flex: 1),
                            FlutterFlowIconButton(
                              borderRadius: 20.0,
                              buttonSize: 40.0,
                              fillColor: Color(0x50000000),
                              icon: Icon(Icons.favorite_border, color: Color(0xFFFFFFFF), size: 24.0),
                              onPressed: () async {
                                FFAppState().favoriteCount = FFAppState().favoriteCount + 1;
                                safeSetState(() {});
                              },
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
              ),
              Padding(padding: EdgeInsets.all(20.0), child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    Row(
                      mainAxisSize: MainAxisSize.max,
                      mainAxisAlignment: MainAxisAlignment.start,
                      crossAxisAlignment: CrossAxisAlignment.center,
                      children: <Widget>[
                        Expanded(flex: 1, child:
                          Text('Alpine lodge',
                            style: FlutterFlowTheme.of(context).headlineMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                          ),
                        ),
                        badges.Badge(badgeContent: Text('\$220', style: FlutterFlowTheme.of(context).bodyMedium.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: FlutterFlowTheme.of(context).primary, elevation: 0.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),
                      ],
                    ),
                    Text('5 night stay',
                      style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                    RatingBar.builder(onRatingUpdate: (v) async {
safeSetState(() { _ffValues['46'] = v; });
}, itemBuilder: (context, index) => Icon(Icons.star, color: FlutterFlowTheme.of(context).warning), direction: Axis.horizontal, initialRating: ((_ffValues['46'] as num?)?.toDouble() ?? 4), unratedColor: FlutterFlowTheme.of(context).accent1, itemCount: 5, itemSize: 24.0, glowColor: FlutterFlowTheme.of(context).warning,),
                    Text('Description',
                      style: FlutterFlowTheme.of(context).labelMedium.override(color: FlutterFlowTheme.of(context).secondaryText),
                    ),
                    Text('Wake up to quiet hills, walk the trails and come back to a warm fire. Saved ${FFAppState().favoriteCount} times.',
                      style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                    ),
                    FFButtonWidget(
                      onPressed: () async {
                        FFAppState().isBooked = true;
                        safeSetState(() {});
                        ScaffoldMessenger.of(context).hideCurrentSnackBar();
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(content: Text('Booked!'), duration: Duration(milliseconds: 3000)),
                        );
                      },
                      text: 'Reserve',
                      options: FFButtonOptions(
                        iconPadding: EdgeInsets.all(0.0),
                        width: double.infinity,
                        height: 48.0,
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                        color: FlutterFlowTheme.of(context).primary,
                        textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                        elevation: 0.0,
                        borderRadius: BorderRadius.circular(12.0),
                      ),
                    ),
                  ].divide(SizedBox(height: 10.0)),
                ),
              ),
            ],
          ),
        ),
        ),
      ),
    );
  }
}

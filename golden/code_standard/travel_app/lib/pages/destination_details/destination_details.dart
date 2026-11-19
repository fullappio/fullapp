import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import 'package:badges/badges.dart' as badges;
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/queries.dart';

class DestinationDetails extends StatefulWidget {
  const DestinationDetails({super.key});


  static String routeName = 'DestinationDetails';
  static String routePath = '/destinationDetails';

  @override
  State<DestinationDetails> createState() => _DestinationDetailsState();
}

class _DestinationDetailsState extends State<DestinationDetails> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'46': 4};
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
  String field1 = '';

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
    final favoriteCount = context.select<AppState, int>((s) => s.favoriteCount);

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: context.appColors.primaryBackground,
        body: SafeArea(
          left: true,
          top: true,
          right: true,
          bottom: true,
          child:
        BackendQuery(requestKey: queryRequestKey('35:Collection:', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
          stream: (limit) => backendStream('35', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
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
                            Material(
                              color: Color(0x50000000),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20.0)),
                              clipBehavior: Clip.antiAlias,
                              child: InkWell(
                                onTap: () async {
                                  context.safePop();
                                },
                                child: SizedBox(width: 40.0, height: 40.0, child: Center(child: Icon(Icons.arrow_back, color: Color(0xFFFFFFFF), size: 24.0))),
                              ),
                            ),
                            Spacer(flex: 1),
                            Material(
                              color: Color(0x50000000),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20.0)),
                              clipBehavior: Clip.antiAlias,
                              child: InkWell(
                                onTap: () async {
                                  final appState = context.read<AppState>();
                                  appState.favoriteCount = appState.favoriteCount + 1;
                                  safeSetState(() {});
                                },
                                child: SizedBox(width: 40.0, height: 40.0, child: Center(child: Icon(Icons.favorite_border, color: Color(0xFFFFFFFF), size: 24.0))),
                              ),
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
                            style: context.appTextStyles.headlineMedium.override(color: context.appColors.primaryText),
                          ),
                        ),
                        badges.Badge(badgeContent: Text('\$220', style: context.appTextStyles.bodyMedium.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: context.appColors.primary, elevation: 0.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),
                      ],
                    ),
                    Text('5 night stay',
                      style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                    ),
                    RatingBar.builder(onRatingUpdate: (v) async {
safeSetState(() { _values['46'] = v; });
}, itemBuilder: (context, index) => Icon(Icons.star, color: context.appColors.warning), direction: Axis.horizontal, initialRating: ((_values['46'] as num?)?.toDouble() ?? 4), unratedColor: context.appColors.accent1, itemCount: 5, itemSize: 24.0, glowColor: context.appColors.warning,),
                    Text('Description',
                      style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                    ),
                    Text('Wake up to quiet hills, walk the trails and come back to a warm fire. Saved $favoriteCount times.',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                    SizedBox(width: double.infinity, height: 48.0, child: ElevatedButton(
                      onPressed: () async {
                        final appState = context.read<AppState>();
                        appState.isBooked = true;
                        safeSetState(() {});
                        ScaffoldMessenger.of(context).hideCurrentSnackBar();
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(content: Text('Booked!'), duration: Duration(milliseconds: 3000)),
                        );
                      },
                      style: ElevatedButton.styleFrom(
                        backgroundColor: context.appColors.primary,
                        foregroundColor: Color(0xFFFFFFFF),
                        elevation: 0.0,
                        padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
                      ),
                      child: Text('Reserve', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))),
                    )),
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

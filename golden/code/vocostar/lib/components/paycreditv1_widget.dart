import '/components/card_token_widget.dart';
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class Paycreditv1Widget extends StatefulWidget {
  const Paycreditv1Widget({super.key});


  @override
  State<Paycreditv1Widget> createState() => _Paycreditv1WidgetState();
}

class _Paycreditv1WidgetState extends State<Paycreditv1Widget> {
  final Map<String, dynamic> _ffValues = {};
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
  @override
  void initState() { super.initState(); ffVariableServices.addListener(_ffVariableChanged); for (final node in _ffFocus.values) { node.addListener(_ffVariableChanged); } }
  @override
  Widget build(BuildContext context) {
    return
    Container(
      decoration: BoxDecoration(
        color: Color(0x00000000),
      ),
      alignment: AlignmentDirectional(0.0, 0.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Expanded(flex: 1, child:
              Container(
                width: MediaQuery.sizeOf(context).width * 1.00,
                decoration: BoxDecoration(
                  color: FlutterFlowTheme.of(context).primaryBackground,
                ),
                alignment: AlignmentDirectional(0.0, 0.0),
                child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Stack(
                        alignment: AlignmentDirectional(-1.0, -1.0),
                        children: <Widget>[
                          Container(
                            height: 150.0,
                            decoration: BoxDecoration(
                              color: FlutterFlowTheme.of(context).tertiary,
                            ),
                            alignment: AlignmentDirectional(0.0, 0.0),
                            child:
                              Stack(
                                alignment: AlignmentDirectional(-1.0, -1.0),
                                children: <Widget>[
                                  Icon(Icons.diamond_rounded, color: Color(0xFF000000), size: 240.0),
                                  Container(
                                    decoration: BoxDecoration(
                                      color: Colors.transparent,
                                    ),
                                    alignment: AlignmentDirectional(0.0, 0.0),
                                    child:
                                      Padding(padding: EdgeInsets.all(24.0), child:
                                        Column(
                                          mainAxisSize: MainAxisSize.max,
                                          mainAxisAlignment: MainAxisAlignment.center,
                                          crossAxisAlignment: CrossAxisAlignment.center,
                                          children: <Widget>[
                                            Container(
                                              decoration: BoxDecoration(
                                                color: Color(0x33000000),
                                                borderRadius: BorderRadius.circular(20.0),
                                              ),
                                              alignment: AlignmentDirectional(0.0, 0.0),
                                              child:
                                                Padding(padding: EdgeInsetsDirectional.fromSTEB(24.0, 8.0, 24.0, 8.0), child:
                                                  Row(
                                                    mainAxisSize: MainAxisSize.max,
                                                    mainAxisAlignment: MainAxisAlignment.start,
                                                    crossAxisAlignment: CrossAxisAlignment.center,
                                                    children: <Widget>[
                                                      Icon(Icons.diamond_rounded, color: FlutterFlowTheme.of(context).primary, size: 16.0),
                                                      Text('YOUR BALANCE: 1,250',
                                                        style: FlutterFlowTheme.of(context).labelLarge.override(color: FlutterFlowTheme.of(context).primary),
                                                      ),
                                                    ].divide(SizedBox(width: 4.0)),
                                                  ),
                                                ),
                                            ),
                                            Text('Get More Credits',
                                              style: FlutterFlowTheme.of(context).headlineMedium.override(color: FlutterFlowTheme.of(context).primary, fontWeight: FontWeight.w600),
                                            ),
                                            Text('Unlock premium features and exclusive content',
                                              textAlign: TextAlign.center,
                                              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary),
                                            ),
                                          ].divide(SizedBox(height: 5.0)),
                                        ),
                                      ),
                                  ),
                                ],
                              ),
                          ),
                        ],
                      ),
                      Container(
                        decoration: BoxDecoration(
                          color: Colors.transparent,
                        ),
                        alignment: AlignmentDirectional(0.0, 0.0),
                        child:
                          Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 15.0, 15.0, 0.0), child:
                            Column(
                              mainAxisSize: MainAxisSize.max,
                              mainAxisAlignment: MainAxisAlignment.start,
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Padding(padding: EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 15.0), child:
                                  Text('Select a Package',
                                    style: FlutterFlowTheme.of(context).titleMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                                  ),
                                ),
                                CardTokenWidget(amount: '500000', bonus: '1', hasBonus: 'true', isPopular: 'false', price: '\$49.99'),
                                CardTokenWidget(amount: '100000', bonus: '750', hasBonus: 'true', isPopular: 'false', price: '\$24.99'),
                                CardTokenWidget(amount: '50000', bonus: '200', hasBonus: 'true', isPopular: 'true', price: '\$9.99'),
                                CardTokenWidget(amount: '10000', bonus: '0', hasBonus: 'false', isPopular: 'false', price: '\$4.99'),
                              ],
                            ),
                          ),
                      ),
                    ],
                  ),
              ),
            ),
            Container(
              width: MediaQuery.sizeOf(context).width * 1.00,
              height: MediaQuery.sizeOf(context).height * 0.15,
              decoration: BoxDecoration(
                color: FlutterFlowTheme.of(context).primaryBackground,
              ),
              alignment: AlignmentDirectional(0.0, 0.0),
              child:
                Padding(padding: EdgeInsetsDirectional.fromSTEB(15.0, 0.0, 15.0, 0.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      FFButtonWidget(
                        onPressed: () async {
                        },
                        text: 'Continue\n',
                        options: FFButtonOptions(
                          iconPadding: EdgeInsets.all(0.0),
                          width: MediaQuery.sizeOf(context).width * 1.00,
                          height: 60.0,
                          padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                          color: FlutterFlowTheme.of(context).tertiary,
                          textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: FlutterFlowTheme.of(context).primary),
                          elevation: 0.0,
                          borderRadius: BorderRadius.circular(8.0),
                        ),
                      ),
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.center,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Text('Terms of Service',
                            style: FlutterFlowTheme.of(context).labelSmall.override(color: FlutterFlowTheme.of(context).secondaryText),
                          ),
                          Text('Privacy Policy',
                            style: FlutterFlowTheme.of(context).labelSmall.override(color: FlutterFlowTheme.of(context).secondaryText),
                          ),
                        ].divide(SizedBox(width: 24.0)),
                      ),
                    ],
                  ),
                ),
            ),
          ],
        ),
    );
  }
}

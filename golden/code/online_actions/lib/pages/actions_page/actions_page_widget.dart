import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/flutter_flow/flutter_flow_widgets.dart';
import '/app_state.dart';
import '/custom_code/actions/index.dart' as actions;
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/actions/action_blocks.dart' as action_blocks;
import '/flutter_flow/revenue_cat_util.dart' as revenue_cat;
import '/flutter_flow/admob_util.dart' as admob;
import '/pages/home_page/home_page_widget.dart';
import '/pages/chat_room/chat_room_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class ActionsPageWidget extends StatefulWidget {
  const ActionsPageWidget({super.key});


  static String routeName = 'ActionsPage';
  static String routePath = '/actionsPage';

  @override
  State<ActionsPageWidget> createState() => _ActionsPageWidgetState();
}

class _ActionsPageWidgetState extends State<ActionsPageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _ffValues = {'9401': ''};
  final Map<String, FocusNode> _ffFocus = {'9401': FocusNode()};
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
  dynamic currentOwner = null;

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
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            TextFormField(
              key: ValueKey('9401-${_ffValues['9401#'] ?? 0}'),
              initialValue: (_ffValues['9401'] ?? '').toString(),
              focusNode: _ffFocus['9401'],
              onChanged: (v) async {
safeSetState(() { _ffValues['9401'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                labelStyle: FlutterFlowTheme.of(context).labelMedium,
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: FlutterFlowTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: FlutterFlowTheme.of(context).secondaryBackground,
              ),
              style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
            ),
            FFCheckboxGroup(options: ['One', 'Two'], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primary), uncheckedTextStyle: FlutterFlowTheme.of(context).bodyMedium, activeColor: FlutterFlowTheme.of(context).primary, checkboxBorderColor: FlutterFlowTheme.of(context).secondaryText, checkColor: FlutterFlowTheme.of(context).info, onChanged: (vals) => safeSetState(() { _ffValues['9402'] = vals; })),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 0,
                child: Column(
                  key: ffTabKey('9403'),
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: TabBar(
                        labelColor: FlutterFlowTheme.of(context).primaryText,
                        unselectedLabelColor: FlutterFlowTheme.of(context).secondaryText,
                        labelStyle: FlutterFlowTheme.of(context).titleMedium,
                        unselectedLabelStyle: FlutterFlowTheme.of(context).titleMedium,
                        indicatorColor: FlutterFlowTheme.of(context).primary,
                        tabs: [
                          Tab(
                            text: 'Tab 1',
                          ),
                          Tab(
                            text: 'Tab 2',
                          ),
                          Tab(
                            text: 'Tab 3',
                          ),
                        ],
                        onTap: (i) async {
                          [
                            () async {
                            },
                            () async {
                            },
                            () async {
                            },
                          ][i]();
                        },
                      ),
                    ),
                    Expanded(
                      child: TabBarView(
                        children: [
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                          Column(
                            mainAxisSize: MainAxisSize.max,
                            mainAxisAlignment: MainAxisAlignment.start,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                            ],
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            Expanded(flex: 1, child:
              FFGoogleMap(mapId: '9404', lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            FFBackendQuery(requestKey: '${ffQueryRequestKey('9405:Api:GetNotes', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false)}:${ffBackendRefreshes['9405'] ?? 0}',
              stream: (limit) => ffBackendStream('9405', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
              cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
              loading: Center(child: Padding(padding: EdgeInsets.all(0), child: const Center(child: CircularProgressIndicator()))),
              builder: (context, query9405) =>
              ListView(
                padding: EdgeInsets.zero,
                primary: false,
                shrinkWrap: true,
                scrollDirection: Axis.vertical,
                children: <Widget>[
                  Text('Hello World',
                    style: FlutterFlowTheme.of(context).bodyMedium.override(color: FlutterFlowTheme.of(context).primaryText),
                  ),
                ].divide(SizedBox(height: 8.0)),
              ),
            ),
            KeyedSubtree(key: ffWalkthroughKey('9501'), child:
              FFButtonWidget(
                onPressed: () async {
                  var createdItemReference = ItemsRecord.collection.doc();
                  await createdItemReference.set(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,));
                  final createdItem = ItemsRecord.getDocumentFromData(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,), createdItemReference);
                  await createdItem.reference.update(createItemsRecordData(count: 4,));
                  await FirebaseFirestore.instance.doc('items/old').delete();
                },
                text: 'Firestore',
                options: FFButtonOptions(
                  iconPadding: EdgeInsets.all(0.0),
                  height: 40.0,
                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  color: FlutterFlowTheme.of(context).primary,
                  textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                  elevation: 0.0,
                  borderRadius: BorderRadius.circular(8.0),
                ),
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
                // ignore: unused_local_variable
                final insertedRow = await NotesTable().insert({'title': 'Hello'});
                await NotesTable().update(data: {'title': 'Hi'}, matchingRows: (rows) => rows.eqOrNull('id', 1),);
                await NotesTable().delete(matchingRows: (rows) => rows.eqOrNull('id', 2),);
                // ignore: unused_local_variable
                final rows = await NotesTable().queryRows(queryFn: (q) => q.gtOrNull('id', 0), limit: 5,);
              },
              text: 'Supabase',
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: FlutterFlowTheme.of(context).primary,
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
                // ignore: unused_local_variable
                final sqliteResult = await ffSqliteRead('SELECT * FROM items', []);
                safeSetState(() { ffRefreshBackendRequest('9405'); });
                // ignore: unused_local_variable
                final algoliaResults = await ffAlgoliaSearch(index: 'items', term: 'apple', maxResults: 20,).onError((_, __) => []);
                // ignore: unused_local_variable
                final searchResults = TextSearch(FFAppState().tags.map((str) => TextSearchItem.fromTerms(str, [str])).toList(),).search('re').map((r) => r.object).toList();
              },
              text: 'Search',
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: FlutterFlowTheme.of(context).primary,
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
                {
                final user = await authManager.signInWithEmail(context, 'ada@example.com', 'secret',);
                if (user == null) { return; }
                context.goNamed(HomePageWidget.routeName);
                }
                {
                if ('secret' != 'secret') { showSnackbar(context, 'Passwords don\'t match!',); return; }
                final user = await authManager.createAccountWithEmail(context, 'ada@example.com', 'secret',);
                if (user == null) { return; }
                }
                if ('ada@example.com'.isEmpty) { showSnackbar(context, 'Email required!',); return; }
                await authManager.resetPassword(email: 'ada@example.com', context: context,);
                {
                final phoneNumberVal = '+33600000000';
                if (phoneNumberVal.isEmpty || !phoneNumberVal.startsWith('+')) { showSnackbar(context, 'Phone Number is required and has to start with +.',); return; }
                await authManager.beginPhoneAuth(context: context, phoneNumber: phoneNumberVal, onCodeSent: (context) async { context.goNamed(ActionsPageWidget.routeName); },);
                }
                {
                final smsCodeVal = '123456';
                if (smsCodeVal.isEmpty) { showSnackbar(context, 'Enter SMS verification code.',); return; }
                final phoneVerifiedUser = await authManager.verifySmsCode(context: context, smsCode: smsCodeVal,);
                if (phoneVerifiedUser == null) { return; }
                context.goNamed(HomePageWidget.routeName);
                }
                await authManager.updateEmail(email: 'new@example.com', context: context,);
                safeSetState(() {});
                await authManager.updatePassword(newPassword: 'newsecret', context: context,);
                await authManager.deleteUser(context);
                await authManager.signOut();
                context.goNamed(HomePageWidget.routeName);
              },
              text: 'Sign in',
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: FlutterFlowTheme.of(context).primary,
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
                await Navigator.push(context, PageRouteBuilder(pageBuilder: (_, __, ___) => FlutterFlowExpandedImageView(image: Image.network('https://picsum.photos/400', fit: BoxFit.contain,), allowRotation: false, tag: 'https://picsum.photos/400', useHeroAnimation: true,), transitionsBuilder: (_, animation, __, child) => FadeTransition(opacity: animation, child: child),),);
                await launchMap(location: LatLng(48.8566, 2.3522), title: 'Paris',);
                ffAnimateTab('9403', 1);
                safeSetState(() { _ffValues['9401'] = ''; _ffValues['9401#'] = ((_ffValues['9401#'] as int?) ?? 0) + 1; });
                safeSetState(() { _ffValues['9401'] = 'Typed'; _ffValues['9401#'] = ((_ffValues['9401#'] as int?) ?? 0) + 1; });
                safeSetState(() { _ffValues.remove('9401'); _ffValues['9401#'] = ((_ffValues['9401#'] as int?) ?? 0) + 1; _ffValues.remove('9402'); });
                safeSetState(() { _ffValues['9402'] = <String>['One', 'Two']; });
                // ignore: unused_local_variable
                final colorPicked = await showFFColorPicker(context, currentColor: Color(0xFF4B39EF), showRecentColors: true, allowOpacity: true, textColor: FlutterFlowTheme.of(context).primaryText, secondaryTextColor: FlutterFlowTheme.of(context).secondaryText, backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, primaryButtonBackgroundColor: FlutterFlowTheme.of(context).primary, primaryButtonTextColor: Colors.white, primaryButtonBorderColor: Colors.transparent, displayAsBottomSheet: isMobileWidth(context),);
                ffWalkthroughControllers['intro'] = createIntroWalkthrough(context);
                ffWalkthroughControllers['intro']?.show(context: context);
                await ffMoveGoogleMap('9404', LatLng(48.8566, 2.3522), zoom: 12.0,);
                setTextScaleFactorSetting(context, 1.2);
                if (isiOS) { FlutterAppBadger.updateBadgeCount(3); }
              },
              text: 'Widgets',
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: FlutterFlowTheme.of(context).primary,
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
                await downloadFile(filename: 'file.pdf', url: 'https://example.com/file.pdf',);
                logFirebaseEvent('button_clicked');
                String uploadedFileUrl = '';
                {
                final selectedMedia = await selectMediaWithSourceBottomSheet(context: context, allowPhoto: true, allowVideo: false,);
                if (selectedMedia != null && selectedMedia.every((m) => validateFileFormat(m.storagePath, context))) {
                  showUploadMessage(context, 'Uploading file...', showLoading: true,);
                  var downloadUrls = <String>[];
                  try { downloadUrls = (await Future.wait(selectedMedia.map((m) async => await uploadData(m.storagePath, m.bytes),),)).where((u) => u != null).map((u) => u!).toList(); } finally { ScaffoldMessenger.of(context).hideCurrentSnackBar(); }
                  if (downloadUrls.length == selectedMedia.length) { uploadedFileUrl = downloadUrls.first; safeSetState(() => ffUploadedFileUrls['uploadedFileUrl'] = uploadedFileUrl); showUploadMessage(context, 'Success!',); } else { showUploadMessage(context, 'Failed to upload data',); return; }
                }
                }
                safeSetState(() { ffUploadedFileUrls.clear(); });
                ffAudioRecorder ??= AudioRecorder();
                await startAudioRecording(context, audioRecorder: ffAudioRecorder!,);
                // ignore: unused_local_variable
                String? recordedAudio;
                await stopAudioRecording(audioRecorder: ffAudioRecorder, audioName: 'recordedFileBytes', onRecordingComplete: (audioFilePath, audioBytes) { recordedAudio = audioFilePath; ffRecordedAudio = audioBytes; },);
                triggerPushNotification(notificationTitle: 'Hello', notificationText: 'World', notificationSound: 'default', userRefs: const [], initialPageName: 'HomePage', parameterData: {},);
                await makeCloudCall('addUser', {'user_id': currentUserUid, 'tags': <String, String>{}, 'subscriptions': [{'type': 'Email', 'token': 'ada@example.com'}],},);
              },
              text: 'Media',
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: FlutterFlowTheme.of(context).primary,
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
            FFButtonWidget(
              onPressed: () async {
                // ignore: unused_local_variable
                String paymentId = '';
                {
                final paymentResponse = await processStripePayment(context, amount: 1000.0, currency: 'usd', customerEmail: 'ada@example.com', description: '', allowGooglePay: false, allowApplePay: false, themeStyle: ThemeMode.system,);
                if (paymentResponse.paymentId == null && paymentResponse.errorMessage != null) { showSnackbar(context, 'Error: ${paymentResponse.errorMessage}',); }
                paymentId = paymentResponse.paymentId ?? '';
                }
                // ignore: unused_local_variable
                String transactionId = '';
                {
                if (kIsWeb) { showSnackbar(context, 'Payments not yet supported on web.'); return; }
                final transacAmount = 10.0;
                final dropInRequest = BraintreeDropInRequest(cardEnabled: true, clientToken: braintreeClientToken(), collectDeviceData: true, paypalRequest: BraintreePayPalRequest(amount: transacAmount.toString(), currencyCode: 'USD', displayName: 'Payment',),);
                final dropInResult = await BraintreeDropIn.start(dropInRequest);
                if (dropInResult == null) { return; }
                showSnackbar(context, 'Processing payment...', duration: 10,);
                final paymentResponse = await processBraintreePayment(transacAmount, dropInResult.paymentMethodNonce.nonce, dropInResult.deviceData,);
                if (paymentResponse.errorMessage != null) { showSnackbar(context, 'Error: ${paymentResponse.errorMessage}'); return; }
                showSnackbar(context, 'Success!');
                transactionId = paymentResponse.transactionId!;
                }
                // ignore: unused_local_variable
                String razorpayPaymentId = '';
                await processRazorpayPayment(context, amount: 1000.0, currency: 'INR', onReceivedResponse: (paymentId) => razorpayPaymentId = paymentId,);
                // ignore: unused_local_variable
                final didPurchase = await revenue_cat.purchasePackage('monthly');
                admob.loadInterstitialAd('ca-app-pub-1/2', 'ca-app-pub-1/2', true,);
                final interstitialAdSuccess = await admob.showInterstitialAd();
                if (!interstitialAdSuccess) { debugPrint('The interstitial ad could not be shown.'); }
                // ignore: unused_local_variable
                final geminiResponse = await geminiGenerateText(context, 'Hello',);
                // ignore: unused_local_variable
                final agentResponse = await callAiAgent(context: context, prompt: 'Hello', threadId: 'default', agentCloudFunctionName: 'aiAgentHelper', provider: 'OPENAI', responseType: 'TEXT',);
                // ignore: unused_local_variable
                final generatedImage = await callImageGenAgent(context: context, prompt: 'A cat',) ?? '';
                // ignore: unused_local_variable
                final generatedVideo = await callVideoGenAgent(context: context, prompt: 'A cat',) ?? '';
                final result = await callTtsAgent(context: context, text: 'Hello',) ?? '';
                if (result.isNotEmpty) { final ttsPlayer = AudioPlayer(); await ttsPlayer.setUrl(result); await ttsPlayer.play(); }
                // ignore: unused_local_variable
                final transcript = await callSttAgent(context: context, audioUrl: 'https://example.com/audio.m4a',) ?? '';
              },
              text: 'Integrations',
              options: FFButtonOptions(
                iconPadding: EdgeInsets.all(0.0),
                height: 40.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                color: FlutterFlowTheme.of(context).primary,
                textStyle: FlutterFlowTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF)),
                elevation: 0.0,
                borderRadius: BorderRadius.circular(8.0),
              ),
            ),
          ],
        ),
        ),
      ),
    );
  }
}

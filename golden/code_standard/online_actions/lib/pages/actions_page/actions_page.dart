import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/core/revenue_cat_util.dart' as revenue_cat;
import '/core/admob_util.dart' as admob;
import '/pages/home_page/home_page.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/queries.dart';
import '/core/widgets/full_button.dart';
import '/core/widgets/full_checkbox_group.dart';
import '/core/widgets/full_google_map.dart';

class ActionsPage extends StatefulWidget {
  const ActionsPage({super.key});


  static String routeName = 'ActionsPage';
  static String routePath = '/actionsPage';

  @override
  State<ActionsPage> createState() => _ActionsPageState();
}

class _ActionsPageState extends State<ActionsPage> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

  final Map<String, dynamic> _values = {'9401': ''};
  final Map<String, FocusNode> _focus = {'9401': FocusNode()};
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
  dynamic currentOwner = null;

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
    context.watch<AppState>();

    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: scaffoldKey,
        backgroundColor: AppTheme.of(context).primaryBackground,
        body: SafeArea(
          top: true,
          child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            TextFormField(
              key: ValueKey('9401-${_values['9401#'] ?? 0}'),
              initialValue: (_values['9401'] ?? '').toString(),
              focusNode: _focus['9401'],
              onChanged: (v) async {
safeSetState(() { _values['9401'] = v; });
},
              obscureText: false,
              decoration: InputDecoration(
                labelText: 'Label here...',
                labelStyle: AppTheme.of(context).labelMedium,
                enabledBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).alternate, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                focusedBorder: OutlineInputBorder(borderSide: BorderSide(color: AppTheme.of(context).primary, width: 2.0), borderRadius: BorderRadius.circular(8.0)),
                filled: true,
                fillColor: AppTheme.of(context).secondaryBackground,
              ),
              style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
            ),
            FullCheckboxGroup(options: ['One', 'Two'], initiallySelected: [], disabled: false, itemPadding: EdgeInsets.all(0.0), labelPadding: EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primary), uncheckedTextStyle: AppTheme.of(context).bodyMedium, activeColor: AppTheme.of(context).primary, checkboxBorderColor: AppTheme.of(context).secondaryText, checkColor: AppTheme.of(context).info, onChanged: (vals) => safeSetState(() { _values['9402'] = vals; })),
            Expanded(flex: 1, child:
              DefaultTabController(
                length: 3,
                initialIndex: 0,
                child: Column(
                  key: tabKey('9403'),
                  children: [
                    Align(
                      alignment: Alignment(0.0, 0),
                      child: TabBar(
                        labelColor: AppTheme.of(context).primaryText,
                        unselectedLabelColor: AppTheme.of(context).secondaryText,
                        labelStyle: AppTheme.of(context).titleMedium,
                        unselectedLabelStyle: AppTheme.of(context).titleMedium,
                        indicatorColor: AppTheme.of(context).primary,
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
              FullGoogleMap(mapId: '9404', lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            BackendQuery(requestKey: '${queryRequestKey('9405:Api:GetNotes', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false)}:${backendRefreshes['9405'] ?? 0}',
              stream: (limit) => backendStream('9405', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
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
                    style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                  ),
                ].divide(SizedBox(height: 8.0)),
              ),
            ),
            KeyedSubtree(key: walkthroughKey('9501'), child:
              SizedBox(height: 40.0, child: FullButton(
                onPressed: () async {
                  var createdItemReference = ItemsRecord.collection.doc();
                  await createdItemReference.set(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,));
                  final createdItem = ItemsRecord.getDocumentFromData(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,), createdItemReference);
                  await createdItem.reference.update(createItemsRecordData(count: 4,));
                  await FirebaseFirestore.instance.doc('items/old').delete();
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.of(context).primary,
                  foregroundColor: Color(0xFFFFFFFF),
                  elevation: 0.0,
                  padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                ),
                loadingColor: Color(0xFFFFFFFF),
                child: Text('Firestore', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
              )),
            ),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                // ignore: unused_local_variable
                final insertedRow = await NotesTable().insert({'title': 'Hello'});
                await NotesTable().update(data: {'title': 'Hi'}, matchingRows: (rows) => rows.eqOrNull('id', 1),);
                await NotesTable().delete(matchingRows: (rows) => rows.eqOrNull('id', 2),);
                // ignore: unused_local_variable
                final rows = await NotesTable().queryRows(queryFn: (q) => q.gtOrNull('id', 0), limit: 5,);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Supabase', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                // ignore: unused_local_variable
                final sqliteResult = await sqliteRead('SELECT * FROM items', []);
                safeSetState(() { refreshBackendRequest('9405'); });
                // ignore: unused_local_variable
                final algoliaResults = await algoliaSearch(index: 'items', term: 'apple', maxResults: 20,).onError((_, __) => []);
                // ignore: unused_local_variable
                final searchResults = TextSearch(AppState().tags.map((str) => TextSearchItem.fromTerms(str, [str])).toList(),).search('re').map((r) => r.object).toList();
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Search', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                {
                final user = await authManager.signInWithEmail(context, 'ada@example.com', 'secret',);
                if (user == null) { return; }
                context.goNamed(HomePage.routeName);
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
                await authManager.beginPhoneAuth(context: context, phoneNumber: phoneNumberVal, onCodeSent: (context) async { context.goNamed(ActionsPage.routeName); },);
                }
                {
                final smsCodeVal = '123456';
                if (smsCodeVal.isEmpty) { showSnackbar(context, 'Enter SMS verification code.',); return; }
                final phoneVerifiedUser = await authManager.verifySmsCode(context: context, smsCode: smsCodeVal,);
                if (phoneVerifiedUser == null) { return; }
                context.goNamed(HomePage.routeName);
                }
                await authManager.updateEmail(email: 'new@example.com', context: context,);
                safeSetState(() {});
                await authManager.updatePassword(newPassword: 'newsecret', context: context,);
                await authManager.deleteUser(context);
                await authManager.signOut();
                context.goNamed(HomePage.routeName);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Sign in', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await Navigator.push(context, PageRouteBuilder(pageBuilder: (_, __, ___) => FullExpandedImageView(image: Image.network('https://picsum.photos/400', fit: BoxFit.contain,), allowRotation: false, tag: 'https://picsum.photos/400', useHeroAnimation: true,), transitionsBuilder: (_, animation, __, child) => FadeTransition(opacity: animation, child: child),),);
                await launchMap(location: LatLng(48.8566, 2.3522), title: 'Paris',);
                animateTab('9403', 1);
                safeSetState(() { _values['9401'] = ''; _values['9401#'] = ((_values['9401#'] as int?) ?? 0) + 1; });
                safeSetState(() { _values['9401'] = 'Typed'; _values['9401#'] = ((_values['9401#'] as int?) ?? 0) + 1; });
                safeSetState(() { _values.remove('9401'); _values['9401#'] = ((_values['9401#'] as int?) ?? 0) + 1; _values.remove('9402'); });
                safeSetState(() { _values['9402'] = <String>['One', 'Two']; });
                // ignore: unused_local_variable
                final colorPicked = await showFFColorPicker(context, currentColor: Color(0xFF4B39EF), showRecentColors: true, allowOpacity: true, textColor: AppTheme.of(context).primaryText, secondaryTextColor: AppTheme.of(context).secondaryText, backgroundColor: AppTheme.of(context).secondaryBackground, primaryButtonBackgroundColor: AppTheme.of(context).primary, primaryButtonTextColor: Colors.white, primaryButtonBorderColor: Colors.transparent, displayAsBottomSheet: isMobileWidth(context),);
                walkthroughControllers['intro'] = createIntroWalkthrough(context);
                walkthroughControllers['intro']?.show(context: context);
                await moveGoogleMap('9404', LatLng(48.8566, 2.3522), zoom: 12.0,);
                setTextScaleFactorSetting(context, 1.2);
                if (isiOS) { FlutterAppBadger.updateBadgeCount(3); }
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Widgets', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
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
                  if (downloadUrls.length == selectedMedia.length) { uploadedFileUrl = downloadUrls.first; safeSetState(() => uploadedFileUrls['uploadedFileUrl'] = uploadedFileUrl); showUploadMessage(context, 'Success!',); } else { showUploadMessage(context, 'Failed to upload data',); return; }
                }
                }
                safeSetState(() { uploadedFileUrls.clear(); });
                appAudioRecorder ??= AudioRecorder();
                await startAudioRecording(context, audioRecorder: appAudioRecorder!,);
                // ignore: unused_local_variable
                String? recordedAudio;
                await stopAudioRecording(audioRecorder: appAudioRecorder, audioName: 'recordedFileBytes', onRecordingComplete: (audioFilePath, audioBytes) { recordedAudio = audioFilePath; lastRecordedAudio = audioBytes; },);
                triggerPushNotification(notificationTitle: 'Hello', notificationText: 'World', notificationSound: 'default', userRefs: const [], initialPageName: 'HomePage', parameterData: {},);
                await makeCloudCall('addUser', {'user_id': currentUserUid, 'tags': <String, String>{}, 'subscriptions': [{'type': 'Email', 'token': 'ada@example.com'}],},);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Media', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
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
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Integrations', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}

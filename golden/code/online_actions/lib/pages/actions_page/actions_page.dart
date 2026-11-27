import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/core/revenue_cat_util.dart' as revenue_cat;
import '/core/admob_util.dart' as admob;
import '/pages/home_page/home_page.dart';
import 'package:flutter/material.dart';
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
  List<dynamic> algoliaResults = [];
  List<dynamic> searchResults = [];

  final Map<String, dynamic> _values = {'9401': ''};
  final Map<String, FocusNode> _focus = {'9401': FocusNode()};
  void _variableChanged() { if (mounted) setState(() {}); }
  @override
  void dispose() {
    variableServices.removeListener(_variableChanged);
    for (final node in _focus.values) { node.dispose(); }
    super.dispose();
  }
  dynamic currentOwner;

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
            _buildTextField(context),
            FullCheckboxGroup(options: const ['One', 'Two'], initiallySelected: const [], disabled: false, itemPadding: const EdgeInsets.all(0.0), labelPadding: const EdgeInsets.all(0.0), borderRadius: 4.0, textStyle: context.appTextStyles.bodyMedium.override(color: context.appColors.primary), uncheckedTextStyle: context.appTextStyles.bodyMedium, activeColor: context.appColors.primary, checkboxBorderColor: context.appColors.secondaryText, checkColor: context.appColors.info, onChanged: (vals) => safeSetState(() { _values['9402'] = vals; })),
            const Expanded(flex: 1, child:
              _TabBar2(),
            ),
            const Expanded(flex: 1, child:
              FullGoogleMap(mapId: '9404', lat: 13.106061, lng: -59.613158, zoom: 14.0, mapType: MapType.normal, style: null, width: double.infinity, height: 250.0, interactive: true, zooming: true, zoomButtons: true, gesturePreference: false, myLocation: false, compass: false, toolbar: false, traffic: false, markers: <LatLng>[], markerHue: BitmapDescriptor.hueViolet, centerOnMarkerTap: true),
            ),
            _buildHelloWorldListView(context),
            _buildFirestoreButton(context),
            const _SupabaseButton(),
            _buildSearchButton(context),
            _buildSignInButton(context),
            _buildWidgetsButton(context),
            _buildMediaButton(context),
            const _IntegrationsButton(),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildTextField(BuildContext context) {
    return TextFormField(
                  key: ValueKey('9401-${_values['9401#'] ?? 0}'),
                  initialValue: (_values['9401'] ?? '').toString(),
                  focusNode: _focus['9401'],
                  onChanged: (v) async {
    safeSetState(() { _values['9401'] = v; });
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

  Widget _buildHelloWorldListView(BuildContext context) {
    return BackendQuery(requestKey: '${queryRequestKey('9405:Api:GetNotes', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false)}:${backendRefreshes['9405'] ?? 0}',
      stream: (limit) => backendStream('9405', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
      cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 0,
      loading: const Center(child: Padding(padding: EdgeInsets.all(0), child: Center(child: CircularProgressIndicator()))),
      builder: (context, query9405) =>
      ListView(
        padding: EdgeInsets.zero,
        primary: false,
        shrinkWrap: true,
        scrollDirection: Axis.vertical,
        children: <Widget>[
          Text('Hello World',
            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
          ),
        ].divide(const SizedBox(height: 8.0)),
      ),
    );
  }

  Widget _buildFirestoreButton(BuildContext context) {
    return KeyedSubtree(key: walkthroughKey('9501'), child:
      SizedBox(height: 40.0, child: FullButton(
        onPressed: () async {
          var createdItemReference = ItemsRecord.collection.doc();
          await createdItemReference.set(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,));
          final createdItem = ItemsRecord.getDocumentFromData(createItemsRecordData(name: 'Apple', count: 3, owner: currentOwner,), createdItemReference);
          await createdItem.reference.update(createItemsRecordData(count: 4,));
          await FirebaseFirestore.instance.doc('items/old').delete();
        },
        style: ElevatedButton.styleFrom(
          backgroundColor: context.appColors.primary,
          foregroundColor: const Color(0xFFFFFFFF),
          elevation: 0.0,
          padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
        ),
        loadingColor: const Color(0xFFFFFFFF),
        child: Text('Firestore', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
      )),
    );
  }

  Widget _buildSearchButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        final appState = context.read<AppState>();
        // ignore: unused_local_variable
        final sqliteResult = await sqliteRead('SELECT * FROM items', []);
        safeSetState(() { refreshBackendRequest('9405'); });
        // ignore: unused_local_variable
        algoliaResults = await algoliaSearch(index: 'items', term: 'apple', maxResults: 20,).onError((_, __) => []);
        // ignore: unused_local_variable
        searchResults = TextSearch(appState.tags.map((str) => TextSearchItem.fromTerms(str, [str])).toList(),).search('re').map((r) => r.object).toList();
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Search', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }

  Widget _buildSignInButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        dynamic user;
        {
        user = await authManager.signInWithEmail(context, 'ada@example.com', 'secret',);
        if (user == null) { return; }
        if (!context.mounted) return;
        context.goNamed(HomePage.routeName);
        }
        {
        if ('secret' != 'secret') { showSnackbar(context, 'Passwords don\'t match!',); return; }
        user = await authManager.createAccountWithEmail(context, 'ada@example.com', 'secret',);
        if (user == null) { return; }
        }
        if ('ada@example.com'.isEmpty) { if (!context.mounted) return; showSnackbar(context, 'Email required!',); return; }
        if (!context.mounted) return;
        await authManager.resetPassword(email: 'ada@example.com', context: context,);
        {
        const phoneNumberVal = '+33600000000';
        if (phoneNumberVal.isEmpty || !phoneNumberVal.startsWith('+')) { if (!context.mounted) return; showSnackbar(context, 'Phone Number is required and has to start with +.',); return; }
        if (!context.mounted) return;
        await authManager.beginPhoneAuth(context: context, phoneNumber: phoneNumberVal, onCodeSent: (context) async { if (!context.mounted) return; context.goNamed(ActionsPage.routeName); },);
        }
        {
        const smsCodeVal = '123456';
        if (smsCodeVal.isEmpty) { if (!context.mounted) return; showSnackbar(context, 'Enter SMS verification code.',); return; }
        if (!context.mounted) return;
        final phoneVerifiedUser = await authManager.verifySmsCode(context: context, smsCode: smsCodeVal,);
        if (phoneVerifiedUser == null) { return; }
        if (!context.mounted) return;
        context.goNamed(HomePage.routeName);
        }
        await authManager.updateEmail(email: 'new@example.com', context: context,);
        safeSetState(() {});
        if (!context.mounted) return;
        await authManager.updatePassword(newPassword: 'newsecret', context: context,);
        if (!context.mounted) return;
        await authManager.deleteUser(context);
        await authManager.signOut();
        if (!context.mounted) return;
        context.goNamed(HomePage.routeName);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Sign in', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }

  Widget _buildWidgetsButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        await Navigator.push(context, PageRouteBuilder(pageBuilder: (_, __, ___) => FullExpandedImageView(image: Image.network('https://picsum.photos/400', fit: BoxFit.contain,), allowRotation: false, tag: 'https://picsum.photos/400', useHeroAnimation: true,), transitionsBuilder: (_, animation, __, child) => FadeTransition(opacity: animation, child: child),),);
        await launchMap(location: const LatLng(48.8566, 2.3522), title: 'Paris',);
        animateTab('9403', 1);
        safeSetState(() { _values['9401'] = ''; _values['9401#'] = ((_values['9401#'] as int?) ?? 0) + 1; });
        safeSetState(() { _values['9401'] = 'Typed'; _values['9401#'] = ((_values['9401#'] as int?) ?? 0) + 1; });
        safeSetState(() { _values.remove('9401'); _values['9401#'] = ((_values['9401#'] as int?) ?? 0) + 1; _values.remove('9402'); });
        safeSetState(() { _values['9402'] = <String>['One', 'Two']; });
        if (!context.mounted) return;
        // ignore: unused_local_variable
        final colorPicked = await showFFColorPicker(context, currentColor: const Color(0xFF4B39EF), showRecentColors: true, allowOpacity: true, textColor: context.appColors.primaryText, secondaryTextColor: context.appColors.secondaryText, backgroundColor: context.appColors.secondaryBackground, primaryButtonBackgroundColor: context.appColors.primary, primaryButtonTextColor: Colors.white, primaryButtonBorderColor: Colors.transparent, displayAsBottomSheet: isMobileWidth(context),);
        if (!context.mounted) return;
        walkthroughControllers['intro'] = createIntroWalkthrough(context);
        walkthroughControllers['intro']?.show(context: context);
        await moveGoogleMap('9404', const LatLng(48.8566, 2.3522), zoom: 12.0,);
        if (!context.mounted) return;
        setTextScaleFactorSetting(context, 1.2);
        if (isiOS) { FlutterAppBadger.updateBadgeCount(3); }
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Widgets', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }

  Widget _buildMediaButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        await downloadFile(filename: 'file.pdf', url: 'https://example.com/file.pdf',);
        logFirebaseEvent('button_clicked');
        String uploadedFileUrl = '';
        {
        if (!context.mounted) return;
        final selectedMedia = await selectMediaWithSourceBottomSheet(context: context, allowPhoto: true, allowVideo: false,);
        if (selectedMedia != null && selectedMedia.every((m) => validateFileFormat(m.storagePath, context))) {
          if (!context.mounted) return;
          showUploadMessage(context, 'Uploading file...', showLoading: true,);
          var downloadUrls = <String>[];
          try { downloadUrls = (await Future.wait(selectedMedia.map((m) async => await uploadData(m.storagePath, m.bytes),),)).where((u) => u != null).map((u) => u!).toList(); } finally { if (context.mounted) ScaffoldMessenger.of(context).hideCurrentSnackBar(); }
          if (downloadUrls.length == selectedMedia.length) { uploadedFileUrl = downloadUrls.first; safeSetState(() => uploadedFileUrls['uploadedFileUrl'] = uploadedFileUrl); if (!context.mounted) return; showUploadMessage(context, 'Success!',); } else { if (!context.mounted) return; showUploadMessage(context, 'Failed to upload data',); return; }
        }
        }
        safeSetState(() { uploadedFileUrls.clear(); });
        appAudioRecorder ??= AudioRecorder();
        if (!context.mounted) return;
        await startAudioRecording(context, audioRecorder: appAudioRecorder!,);
        // ignore: unused_local_variable
        String? recordedAudio;
        await stopAudioRecording(audioRecorder: appAudioRecorder, audioName: 'recordedFileBytes', onRecordingComplete: (audioFilePath, audioBytes) { recordedAudio = audioFilePath; lastRecordedAudio = audioBytes; },);
        triggerPushNotification(notificationTitle: 'Hello', notificationText: 'World', notificationSound: 'default', userRefs: const [], initialPageName: 'HomePage', parameterData: {},);
        await makeCloudCall('addUser', {'user_id': currentUserUid, 'tags': <String, String>{}, 'subscriptions': [{'type': 'Email', 'token': 'ada@example.com'}],},);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Media', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _TabBar2 extends StatelessWidget {
  const _TabBar2();

  @override
  Widget build(BuildContext context) {
    return DefaultTabController(
      length: 3,
      initialIndex: 0,
      child: Column(
        key: tabKey('9403'),
        children: [
          Align(
            alignment: const Alignment(0.0, 0),
            child: TabBar(
              labelColor: context.appColors.primaryText,
              unselectedLabelColor: context.appColors.secondaryText,
              labelStyle: context.appTextStyles.titleMedium,
              unselectedLabelStyle: context.appTextStyles.titleMedium,
              indicatorColor: context.appColors.primary,
              tabs: const [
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
          const Expanded(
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
    );
  }
}

class _SupabaseButton extends StatelessWidget {
  const _SupabaseButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        // ignore: unused_local_variable
        final insertedRow = await NotesTable().insert({'title': 'Hello'});
        await NotesTable().update(data: {'title': 'Hi'}, matchingRows: (rows) => rows.eqOrNull('id', 1),);
        await NotesTable().delete(matchingRows: (rows) => rows.eqOrNull('id', 2),);
        // ignore: unused_local_variable
        final rows = await NotesTable().queryRows(queryFn: (q) => q.gtOrNull('id', 0), limit: 5,);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Supabase', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _IntegrationsButton extends StatelessWidget {
  const _IntegrationsButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        dynamic paymentResponse;
        // ignore: unused_local_variable
        String paymentId = '';
        {
        paymentResponse = await processStripePayment(context, amount: 1000.0, currency: 'usd', customerEmail: 'ada@example.com', description: '', allowGooglePay: false, allowApplePay: false, themeStyle: ThemeMode.system,);
        if (paymentResponse.paymentId == null && paymentResponse.errorMessage != null) { if (!context.mounted) return; showSnackbar(context, 'Error: ${paymentResponse.errorMessage}',); }
        paymentId = paymentResponse.paymentId ?? '';
        }
        // ignore: unused_local_variable
        String transactionId = '';
        {
        if (kIsWeb) { if (!context.mounted) return; showSnackbar(context, 'Payments not yet supported on web.'); return; }
        const transacAmount = 10.0;
        final dropInRequest = BraintreeDropInRequest(cardEnabled: true, clientToken: braintreeClientToken(), collectDeviceData: true, paypalRequest: BraintreePayPalRequest(amount: transacAmount.toString(), currencyCode: 'USD', displayName: 'Payment',),);
        final dropInResult = await BraintreeDropIn.start(dropInRequest);
        if (dropInResult == null) { return; }
        if (!context.mounted) return;
        showSnackbar(context, 'Processing payment...', duration: 10,);
        paymentResponse = await processBraintreePayment(transacAmount, dropInResult.paymentMethodNonce.nonce, dropInResult.deviceData,);
        if (paymentResponse.errorMessage != null) { if (!context.mounted) return; showSnackbar(context, 'Error: ${paymentResponse.errorMessage}'); return; }
        if (!context.mounted) return;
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
        if (!context.mounted) return;
        // ignore: unused_local_variable
        final geminiResponse = await geminiGenerateText(context, 'Hello',);
        if (!context.mounted) return;
        // ignore: unused_local_variable
        final agentResponse = await callAiAgent(context: context, prompt: 'Hello', threadId: 'default', agentCloudFunctionName: 'aiAgentHelper', provider: 'OPENAI', responseType: 'TEXT',);
        if (!context.mounted) return;
        // ignore: unused_local_variable
        final generatedImage = await callImageGenAgent(context: context, prompt: 'A cat',) ?? '';
        if (!context.mounted) return;
        // ignore: unused_local_variable
        final generatedVideo = await callVideoGenAgent(context: context, prompt: 'A cat',) ?? '';
        if (!context.mounted) return;
        final result = await callTtsAgent(context: context, text: 'Hello',) ?? '';
        if (result.isNotEmpty) { final ttsPlayer = AudioPlayer(); await ttsPlayer.setUrl(result); await ttsPlayer.play(); }
        if (!context.mounted) return;
        // ignore: unused_local_variable
        final transcript = await callSttAgent(context: context, audioUrl: 'https://example.com/audio.m4a',) ?? '';
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Integrations', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

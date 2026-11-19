import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/app_state.dart';
import '/actions/action_blocks.dart' as action_blocks;
import '/pages/chat_room/chat_room.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:provider/provider.dart';
import '/core/widgets/full_button.dart';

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
  String fileUrl = '';
  List<dynamic> selectedUsers = <dynamic>[];
  dynamic chat = null;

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
        appBar: AppBar(
          backgroundColor: AppTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: AppTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            ClipRect(child: Signature(controller: _signatures['9201'] ??= SignatureController(penStrokeWidth: 2.0, penColor: AppTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: AppTheme.of(context).secondaryBackground, height: 120.0,),),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                AddNumbersCloudFunctionCallResponse sum;
                try {
                  final result = await FirebaseFunctions.instance.httpsCallable('addNumbers').call({
    'a': 1,
    'b': 2,
  });
                  sum = AddNumbersCloudFunctionCallResponse(
                    data: result.data,
                    succeeded: true,
                    resultAsString: result.data.toString(),
                    jsonBody: result.data,
                  );
                } on FirebaseFunctionsException catch (error) {
                  sum = AddNumbersCloudFunctionCallResponse(
                    errorCode: error.code,
                    succeeded: false,
                  );
                }
                debugPrint('Sum: ${sum.data}');
                final _greeting = await Supabase.instance.client.functions.invoke(
                  'greet',
                  body: {
                    'name': 'Ada',
                  },
                );
                // ignore: unused_local_variable
                final greeting = _greeting.data as String?;
                // ignore: unused_local_variable
                final rpcResult = await SupaFlow.client.rpc(
                  'add_numbers',
                  params: {
                    'a': 3,
                  },
                );
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Functions', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                final uploadedSignatureUrlImage = await _signatures['9201']?.toPngBytes(height: 120, width: MediaQuery.sizeOf(context).width.round());
                if (uploadedSignatureUrlImage == null) { showUploadMessage(context, 'Signature is empty.'); return; }
                showUploadMessage(context, 'Uploading signature...', showLoading: true);
                final uploadedSignatureUrl = await uploadData(getSignatureStoragePath(), uploadedSignatureUrlImage);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                if (uploadedSignatureUrl != null) { showUploadMessage(context, 'Success!'); } else { showUploadMessage(context, 'Failed to upload signature.'); return; }
                await FirebaseStorage.instance.refFromURL(fileUrl).delete();
                await deleteSupabaseFileFromPublicUrl(fileUrl);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Files', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                final streamingApiResult = await ChatStreamCall.call(prompt: 'Hello');
                if (streamingApiResult.succeeded) {
                  final streamSubscription = streamingApiResult.streamedResponse?.stream
                      .transform(utf8.decoder)
                      .transform(const LineSplitter())
                      .transform(ServerSentEventLineTransformer())
                      .map((m) => ResponseStreamMessage(message: m))
                      .listen(
                    (onMessageInput) async { await action_blocks.onChunk(context, data: onMessageInput); },
                    onError: (onErrorInput) async { await action_blocks.onStreamError(context, data: onErrorInput); },
                    onDone: () async { await action_blocks.onStreamClosed(context); },
                  );
                  // Add the subscription to the active streaming response subscriptions
                  // in API Manager so that it can be cancelled at a later time.
                  ApiManager.instance.addActiveStreamingResponseSubscription(
                    'chat',
                    streamSubscription,
                  );
                }
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Stream', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await ApiManager.instance.cancelActiveStreamingResponseSubscription('chat');
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Stop', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                final currentPageLink = (() {
                  final uri = Uri.parse(ModalRoute.of(context)?.settings.name ?? '/');
                  return 'onlineactions://onlineactions.app' + uri.path +
                      (uri.hasQuery ? '?${uri.query}' : '') +
                      (uri.hasFragment ? '#${uri.fragment}' : '');
                })();
                await Share.share('${currentPageLink}');
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Share', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                final groupChat = await ChatManager.instance.createChat(documentReferences(selectedUsers));
                ChatManager.instance.currentChat = groupChat;
                if (ChatManager.instance.currentChat != null) { context.pushNamed(ChatRoom.routeName); }
                await ChatManager.instance.addGroupMembers(groupChat, documentReferences(selectedUsers));
                await ChatManager.instance.removeGroupMembers(groupChat!, documentReferences(selectedUsers.first));
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: Color(0xFFFFFFFF),
              child: Text('Chat', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))),
            )),
          ],
        ),
        ),
      ),
    );
  }
}

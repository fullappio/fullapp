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
import '/pages/chat_room/chat_room_widget.dart';
import '/pages/actions_page/actions_page_widget.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:provider/provider.dart';

class HomePageWidget extends StatefulWidget {
  const HomePageWidget({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePageWidget> createState() => _HomePageWidgetState();
}

class _HomePageWidgetState extends State<HomePageWidget> {
  final scaffoldKey = GlobalKey<ScaffoldState>();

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
  String fileUrl = '';
  List<dynamic> selectedUsers = <dynamic>[];
  dynamic chat = null;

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
        appBar: AppBar(
          backgroundColor: FlutterFlowTheme.of(context).primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: FlutterFlowTheme.of(context).headlineMedium.override(color: Color(0xFFFFFFFF), fontSize: 22.0)),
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
            ClipRect(child: Signature(controller: _ffSignatures['9201'] ??= SignatureController(penStrokeWidth: 2.0, penColor: FlutterFlowTheme.of(context).primaryText, exportBackgroundColor: Color(0xFFFFFFFF),), backgroundColor: FlutterFlowTheme.of(context).secondaryBackground, height: 120.0,),),
            FFButtonWidget(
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
              text: 'Functions',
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
                final uploadedSignatureUrlImage = await _ffSignatures['9201']?.toPngBytes(height: 120, width: MediaQuery.sizeOf(context).width.round());
                if (uploadedSignatureUrlImage == null) { showUploadMessage(context, 'Signature is empty.'); return; }
                showUploadMessage(context, 'Uploading signature...', showLoading: true);
                final uploadedSignatureUrl = await uploadData(getSignatureStoragePath(), uploadedSignatureUrlImage);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                if (uploadedSignatureUrl != null) { showUploadMessage(context, 'Success!'); } else { showUploadMessage(context, 'Failed to upload signature.'); return; }
                await FirebaseStorage.instance.refFromURL(fileUrl).delete();
                await deleteSupabaseFileFromPublicUrl(fileUrl);
              },
              text: 'Files',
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
              text: 'Stream',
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
                await ApiManager.instance.cancelActiveStreamingResponseSubscription('chat');
              },
              text: 'Stop',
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
                final currentPageLink = (() {
                  final uri = Uri.parse(ModalRoute.of(context)?.settings.name ?? '/');
                  return 'onlineactions://onlineactions.app' + uri.path +
                      (uri.hasQuery ? '?${uri.query}' : '') +
                      (uri.hasFragment ? '#${uri.fragment}' : '');
                })();
                await Share.share('${currentPageLink}');
              },
              text: 'Share',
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
                final groupChat = await FFChatManager.instance.createChat(ffDocumentReferences(selectedUsers));
                FFChatManager.instance.currentChat = groupChat;
                if (FFChatManager.instance.currentChat != null) { context.pushNamed(ChatRoomWidget.routeName); }
                await FFChatManager.instance.addGroupMembers(groupChat, ffDocumentReferences(selectedUsers));
                await FFChatManager.instance.removeGroupMembers(groupChat!, ffDocumentReferences(selectedUsers.first));
              },
              text: 'Chat',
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

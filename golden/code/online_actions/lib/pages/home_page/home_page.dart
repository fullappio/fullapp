import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/actions/action_blocks.dart' as action_blocks;
import '/pages/chat_room/chat_room.dart';
import 'package:flutter/material.dart';
import '/core/widgets/full_button.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final Map<String, dynamic> _signatures = {};

  @override
  void dispose() {
    for (final signature in _signatures.values) { signature.dispose(); }
    super.dispose();
  }
  String fileUrl = '';
  List<dynamic> selectedUsers = <dynamic>[];
  dynamic chat;

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: context.appColors.primaryBackground,
        appBar: AppBar(
          backgroundColor: context.appColors.primary,
          automaticallyImplyLeading: false,
          title: Text('Page Title', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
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
            ClipRect(child: Signature(controller: _signatures['9201'] ??= SignatureController(penStrokeWidth: 2.0, penColor: context.appColors.primaryText, exportBackgroundColor: const Color(0xFFFFFFFF),), backgroundColor: context.appColors.secondaryBackground, height: 120.0,),),
            const _FunctionsButton(),
            _buildFilesButton(context),
            const _StreamButton(),
            SizedBox(height: 40.0, child: FullButton(
              onPressed: () async {
                await ApiManager.instance.cancelActiveStreamingResponseSubscription('chat');
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              ),
              loadingColor: const Color(0xFFFFFFFF),
              child: Text('Stop', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
            const _ShareButton(),
            _buildChatButton(context),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildFilesButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        final uploadedSignatureUrlImage = await _signatures['9201']?.toPngBytes(height: 120, width: MediaQuery.sizeOf(context).width.round());
        if (uploadedSignatureUrlImage == null) { if (!context.mounted) return; showUploadMessage(context, 'Signature is empty.'); return; }
        if (!context.mounted) return;
        showUploadMessage(context, 'Uploading signature...', showLoading: true);
        final uploadedSignatureUrl = await uploadData(getSignatureStoragePath(), uploadedSignatureUrlImage);
        if (!context.mounted) return;
        ScaffoldMessenger.of(context).hideCurrentSnackBar();
        if (uploadedSignatureUrl != null) { showUploadMessage(context, 'Success!'); } else { showUploadMessage(context, 'Failed to upload signature.'); return; }
        await FirebaseStorage.instance.refFromURL(fileUrl).delete();
        await deleteSupabaseFileFromPublicUrl(fileUrl);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Files', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }

  Widget _buildChatButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        final groupChat = await ChatManager.instance.createChat(documentReferences(selectedUsers));
        ChatManager.instance.currentChat = groupChat;
        if (ChatManager.instance.currentChat != null) { if (!context.mounted) return; context.pushNamed(ChatRoom.routeName); }
        await ChatManager.instance.addGroupMembers(groupChat, documentReferences(selectedUsers));
        await ChatManager.instance.removeGroupMembers(groupChat!, documentReferences(selectedUsers.first));
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Chat', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _FunctionsButton extends StatelessWidget {
  const _FunctionsButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
                onPressed: () async {
                  dynamic result;
                  AddNumbersCloudFunctionCallResponse sum;
                  try {
                    result = await FirebaseFunctions.instance.httpsCallable('addNumbers').call({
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
                  final greetingResponse = await Supabase.instance.client.functions.invoke(
                    'greet',
                    body: {
                      'name': 'Ada',
                    },
                  );
                  // ignore: unused_local_variable
                  final greeting = greetingResponse.data as String?;
                  // ignore: unused_local_variable
                  final rpcResult = await SupaFlow.client.rpc(
                    'add_numbers',
                    params: {
                      'a': 3,
                    },
                  );
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: context.appColors.primary,
                  foregroundColor: const Color(0xFFFFFFFF),
                  elevation: 0.0,
                  padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
                ),
                loadingColor: const Color(0xFFFFFFFF),
                child: Text('Functions', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
              ));
  }
}

class _StreamButton extends StatelessWidget {
  const _StreamButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        final streamingApiResult = await ChatStreamCall.call(prompt: 'Hello');
        if (streamingApiResult.succeeded) {
          final streamSubscription = streamingApiResult.streamedResponse?.stream
              .transform(utf8.decoder)
              .transform(const LineSplitter())
              .transform(ServerSentEventLineTransformer())
              .map((m) => ResponseStreamMessage(message: m))
              .listen(
            (onMessageInput) async { if (!context.mounted) return; await action_blocks.onChunk(context, data: onMessageInput); },
            onError: (onErrorInput) async { if (!context.mounted) return; await action_blocks.onStreamError(context, data: onErrorInput); },
            onDone: () async { if (!context.mounted) return; await action_blocks.onStreamClosed(context); },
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
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Stream', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _ShareButton extends StatelessWidget {
  const _ShareButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        final currentPageLink = (() {
          final uri = Uri.parse(ModalRoute.of(context)?.settings.name ?? '/');
          return 'onlineactions://onlineactions.app${uri.path}${uri.hasQuery ? '?${uri.query}' : ''}${uri.hasFragment ? '#${uri.fragment}' : ''}';
        })();
        await Share.share(currentPageLink.toString());
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Share', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

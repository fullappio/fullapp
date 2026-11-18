// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/widgets/index.dart'; // Imports other custom widgets
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom widget code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/app_state.dart';
import '/custom_code/actions/index.dart';

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:http/http.dart' as http;
import 'package:image_picker/image_picker.dart';
// WebSocket via dart:io (pas besoin de web_socket_channel)

class SupportChatWidget extends StatefulWidget {
  const SupportChatWidget({
    super.key,
    this.width,
    this.height,
    this.welcomeMessage = '',
    this.inputHintText = '',
    this.agentTypingText = '',
    this.onlineText = '',
    this.resolveText = '',
    this.todayText = '',
    this.yesterdayText = '',
    this.galleryText = '',
    this.cameraText = '',
  });

  final double? width;
  final double? height;
  final String welcomeMessage;
  final String inputHintText;
  final String agentTypingText;
  final String onlineText;
  final String resolveText;
  final String todayText;
  final String yesterdayText;
  final String galleryText;
  final String cameraText;

  @override
  State<SupportChatWidget> createState() => _SupportChatWidgetState();
}

class _SupportChatWidgetState extends State<SupportChatWidget> {
  static const String chatwootBaseUrl = 'https://sup.vocostar.com';
  static const String chatwootInboxId = 'KkvaifpxxNKUi12kt3tYz3gX';
  static const String chatwootWsUrl = 'wss://sup.vocostar.com/cable';

  final List<Map<String, dynamic>> _msgs = [];
  final TextEditingController _textCtrl = TextEditingController();
  final ScrollController _scrollCtrl = ScrollController();
  final ImagePicker _picker = ImagePicker();

  WebSocket? _wsChannel;
  StreamSubscription? _wsSub;
  Timer? _reconnectTimer;
  Timer? _pollTimer;
  Timer? _typingTimer;

  bool _loading = true;
  bool _sending = false;
  bool _loadingMore = false;
  bool _hasMore = true;
  bool _wsConnected = false;
  bool _agentTyping = false;
  bool _userTyping = false;
  bool _reinitializing = false; // Guards against reinit loops

  // ── AppState getters ───────────────────────────────────────────────────────
  String get _contactId => FFAppState().supportContactId;
  int get _convId => FFAppState().supportConversationId;
  String get _token => FFAppState().supportPubsubToken;

  int? get _oldestId {
    final ids = <int>[];
    for (final m in _msgs) {
      final id = (m['id'] as num?)?.toInt() ?? 0;
      if (id > 0) ids.add(id);
    }
    if (ids.isEmpty) return null;
    ids.sort();
    return ids.first;
  }

  // ── Lifecycle ──────────────────────────────────────────────────────────────
  @override
  void initState() {
    super.initState();
    _textCtrl.addListener(_onTextChanged);
    _scrollCtrl.addListener(_onScroll);
    _init();
  }

  @override
  void dispose() {
    if (_userTyping) _sendTypingOff();
    _reconnectTimer?.cancel();
    _pollTimer?.cancel();
    _typingTimer?.cancel();
    _wsSub?.cancel();
    _wsChannel?.close();
    _textCtrl.removeListener(_onTextChanged);
    _textCtrl.dispose();
    _scrollCtrl.removeListener(_onScroll);
    _scrollCtrl.dispose();
    super.dispose();
  }

  // ── Init ───────────────────────────────────────────────────────────────────
  Future<void> _init() async {
    await supportInit();
    await _loadMessages();
    await _updateLastSeen();
    if (_token.isNotEmpty) _connectWs();
    _pollTimer = Timer.periodic(const Duration(seconds: 15), (_) {
      if (mounted) _poll();
    });
    if (mounted) setState(() => _loading = false);
    _scrollToBottom();
  }

  // ── Reset stale state and re-init (called when conversation is missing) ────
  Future<void> _resetAndReinit() async {
    if (_reinitializing) return;
    _reinitializing = true;
    debugPrint('[Chat] 🔄 Conversation introuvable — réinitialisation...');

    // Clear all cached IDs → supportInit will validate and recreate
    FFAppState().supportContactId = '';
    FFAppState().supportConversationId = 0;
    FFAppState().supportPubsubToken = '';

    await supportInit();

    if (mounted) {
      setState(() {
        _msgs.clear();
        _hasMore = true;
      });
    }
    _reinitializing = false;
    debugPrint('[Chat] ✅ Réinitialisation terminée (conv=${_convId})');
  }

  // ── Load messages ──────────────────────────────────────────────────────────
  Future<void> _loadMessages() async {
    if (_contactId.isEmpty || _convId == 0) return;
    try {
      final res = await _get('/messages').timeout(const Duration(seconds: 15));
      if (res.statusCode == 200) {
        final list = _sorted(_extract(jsonDecode(res.body)));
        if (mounted) {
          setState(() {
            _msgs.clear();
            _msgs.addAll(list);
            _hasMore = list.length >= 20;
          });
        }
      } else if ((res.statusCode == 404 || res.statusCode == 400) &&
          !_reinitializing) {
        // Conversation deleted or invalid → create a new one
        await _resetAndReinit();
      }
    } catch (e) {
      debugPrint('[Chat] ❌ load: $e');
    }
  }

  // ── Pagination ─────────────────────────────────────────────────────────────
  Future<void> _loadMore() async {
    if (_loadingMore || !_hasMore || _contactId.isEmpty || _convId == 0) return;
    final before = _oldestId;
    if (before == null) return;
    if (mounted) setState(() => _loadingMore = true);
    try {
      final res = await _get(
        '/messages?before=$before',
      ).timeout(const Duration(seconds: 15));
      if (res.statusCode == 200) {
        final older = _sorted(_extract(jsonDecode(res.body)));
        if (older.isEmpty) {
          if (mounted) setState(() => _hasMore = false);
        } else {
          final px = _scrollCtrl.hasClients ? _scrollCtrl.position.pixels : 0.0;
          final max = _scrollCtrl.hasClients
              ? _scrollCtrl.position.maxScrollExtent
              : 0.0;
          if (mounted) {
            setState(() {
              _msgs.insertAll(0, older);
              _hasMore = older.length >= 20;
            });
          }
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (_scrollCtrl.hasClients) {
              _scrollCtrl.jumpTo(
                px + (_scrollCtrl.position.maxScrollExtent - max),
              );
            }
          });
        }
      }
    } catch (e) {
      debugPrint('[Chat] ❌ loadMore: $e');
    }
    if (mounted) setState(() => _loadingMore = false);
  }

  // ── Poll (15s fallback) ────────────────────────────────────────────────────
  Future<void> _poll() async {
    if (_contactId.isEmpty || _convId == 0 || _reinitializing) return;
    try {
      final res = await _get('/messages').timeout(const Duration(seconds: 10));
      if (res.statusCode != 200) return;
      final existing = <int>{};
      for (final m in _msgs) existing.add((m['id'] as num?)?.toInt() ?? 0);
      bool hasNew = false;
      for (final item in _extract(jsonDecode(res.body))) {
        final map = item as Map<String, dynamic>;
        final id = (map['id'] as num?)?.toInt() ?? 0;
        if (_valid(map) && !existing.contains(id)) {
          _msgs.add(map);
          hasNew = true;
        }
      }
      if (hasNew && mounted) {
        _msgs.sort(
          (a, b) => ((a['created_at'] as num?) ?? 0).compareTo(
            (b['created_at'] as num?) ?? 0,
          ),
        );
        setState(() {});
        _scrollToBottom();
      }
    } catch (_) {}
  }

  // ── Last seen ──────────────────────────────────────────────────────────────
  Future<void> _updateLastSeen() async {
    if (_contactId.isEmpty || _convId == 0) return;
    try {
      await http
          .post(_uri('/update_last_seen'))
          .timeout(const Duration(seconds: 5));
    } catch (_) {}
  }

  // ── Typing ─────────────────────────────────────────────────────────────────
  void _onTextChanged() {
    if (_contactId.isEmpty || _convId == 0) return;
    if (_textCtrl.text.isNotEmpty && !_userTyping) _sendTypingOn();
    _typingTimer?.cancel();
    if (_textCtrl.text.isNotEmpty) {
      _typingTimer = Timer(const Duration(seconds: 2), _sendTypingOff);
    } else {
      _sendTypingOff();
    }
    setState(() {});
  }

  Future<void> _sendTypingOn() async {
    if (_userTyping) return;
    _userTyping = true;
    try {
      await http
          .post(_uri('/toggle_typing?typing_status=on'))
          .timeout(const Duration(seconds: 5));
    } catch (_) {}
  }

  Future<void> _sendTypingOff() async {
    if (!_userTyping) return;
    _userTyping = false;
    try {
      await http
          .post(_uri('/toggle_typing?typing_status=off'))
          .timeout(const Duration(seconds: 5));
    } catch (_) {}
  }

  // ── Scroll ─────────────────────────────────────────────────────────────────
  void _onScroll() {
    if (_scrollCtrl.position.pixels <= 60) _loadMore();
    if (_scrollCtrl.position.pixels >=
        _scrollCtrl.position.maxScrollExtent - 60) {
      _updateLastSeen();
    }
  }

  // ── WebSocket ──────────────────────────────────────────────────────────────
  void _connectWs() {
    WebSocket.connect(chatwootWsUrl).then((ws) {
      _wsChannel = ws;
      _wsSub = ws.listen(
        _onWsData,
        onError: (_) => _scheduleReconnect(),
        onDone: () {
          if (mounted) setState(() => _wsConnected = false);
          _scheduleReconnect();
        },
      );
    }).catchError((_) {
      _scheduleReconnect();
    });
  }

  void _scheduleReconnect() {
    _reconnectTimer?.cancel();
    _reconnectTimer = Timer(const Duration(seconds: 5), () {
      if (mounted && _token.isNotEmpty) _connectWs();
    });
  }

  void _subscribe() {
    final identifier = jsonEncode({
      'channel': 'RoomChannel',
      'pubsub_token': _token,
    });
    _wsChannel?.add(
      jsonEncode({'command': 'subscribe', 'identifier': identifier}),
    );
  }

  void _onWsData(dynamic raw) {
    try {
      final msg = jsonDecode(raw as String) as Map<String, dynamic>;
      final type = msg['type'] as String?;
      if (type == 'welcome') {
        _subscribe();
        return;
      }
      if (type == 'confirm_subscription') {
        if (mounted) setState(() => _wsConnected = true);
        return;
      }
      if (type == 'ping') return;

      final msgMap = msg['message'] as Map<String, dynamic>?;
      if (msgMap == null) return;
      final evt = msgMap['event'] as String?;
      final data = msgMap['data'] as Map<String, dynamic>?;

      if (evt == 'message.created' && data != null) {
        _onNewMsg(data);
      } else if (evt == 'conversation.typing_on') {
        if (mounted) setState(() => _agentTyping = true);
        Timer(const Duration(seconds: 5), () {
          if (mounted) setState(() => _agentTyping = false);
        });
      } else if (evt == 'conversation.typing_off') {
        if (mounted) setState(() => _agentTyping = false);
      }
    } catch (_) {}
  }

  void _onNewMsg(Map<String, dynamic> data) {
    final id = (data['id'] as num?)?.toInt() ?? 0;
    final content = (data['content'] as String?) ?? '';
    final mType = (data['message_type'] as int?) ?? 0;

    // Already in the list (dedup)
    if (_msgs.any((m) => (m['id'] as num?)?.toInt() == id)) return;
    if (!_valid(data) || !mounted) return;

    setState(() {
      // Remove any optimistic placeholder with the same text
      // (WS fires before HTTP response → prevents duplicate when HTTP arrives)
      if (mType == 0 && content.isNotEmpty) {
        _msgs.removeWhere((m) {
          final mId = (m['id'] as num?)?.toInt() ?? 0;
          return mId < 0 && (m['content'] as String?) == content;
        });
      }
      _msgs.add(data);
      if (mType == 1) _agentTyping = false;
    });
    _scrollToBottom();
    _updateLastSeen();
  }

  // ── Send text ──────────────────────────────────────────────────────────────
  Future<void> _sendText() async {
    final text = _textCtrl.text.trim();
    if (text.isEmpty || _sending) return;

    // If not initialized yet, wait for init first
    if (_contactId.isEmpty || _convId == 0) {
      await _resetAndReinit();
      if (_contactId.isEmpty || _convId == 0) return; // Still not ready
    }

    _sendTypingOff();
    _typingTimer?.cancel();
    setState(() => _sending = true);
    _textCtrl.clear();

    final optimistic = <String, dynamic>{
      'id': -DateTime.now().millisecondsSinceEpoch,
      'content': text,
      'message_type': 0,
      'created_at': DateTime.now().millisecondsSinceEpoch ~/ 1000,
    };
    setState(() => _msgs.add(optimistic));
    _scrollToBottom();

    try {
      final res = await http
          .post(
            _uri('/messages'),
            headers: {'Content-Type': 'application/json'},
            body: jsonEncode({'content': text}),
          )
          .timeout(const Duration(seconds: 15));

      if (res.statusCode == 200 || res.statusCode == 201) {
        final realMsg = jsonDecode(res.body) as Map<String, dynamic>;
        final realId = (realMsg['id'] as num?)?.toInt() ?? 0;
        if (mounted) {
          setState(() {
            _msgs.remove(optimistic);
            // Guard: WebSocket may have already added this message
            final alreadyAdded = realId > 0 &&
                _msgs.any((m) => (m['id'] as num?)?.toInt() == realId);
            if (!alreadyAdded) _msgs.add(realMsg);
          });
        }
      } else if ((res.statusCode == 404 || res.statusCode == 400) &&
          !_reinitializing) {
        // Conversation deleted → create new and retry send
        if (mounted) setState(() => _msgs.remove(optimistic));
        await _resetAndReinit();
        if (_convId > 0) {
          final retry = await http
              .post(
                _uri('/messages'),
                headers: {'Content-Type': 'application/json'},
                body: jsonEncode({'content': text}),
              )
              .timeout(const Duration(seconds: 15));
          if ((retry.statusCode == 200 || retry.statusCode == 201) && mounted) {
            setState(
              () => _msgs.add(jsonDecode(retry.body) as Map<String, dynamic>),
            );
          }
        }
      } else {
        if (mounted) setState(() => _msgs.remove(optimistic));
        debugPrint('[Chat] ❌ sendText ${res.statusCode}: ${res.body}');
      }
    } catch (e) {
      if (mounted) setState(() => _msgs.remove(optimistic));
      debugPrint('[Chat] ❌ send exception: $e');
    } finally {
      if (mounted) setState(() => _sending = false);
      _scrollToBottom();
    }
  }

  // ── Send image ─────────────────────────────────────────────────────────────
  Future<void> _sendImage(ImageSource src) async {
    try {
      final file = await _picker.pickImage(
        source: src,
        imageQuality: 80,
        maxWidth: 1920,
      );
      if (file == null || !mounted) return;

      if (_contactId.isEmpty || _convId == 0) {
        await _resetAndReinit();
        if (_contactId.isEmpty || _convId == 0) return;
      }

      final optimistic = <String, dynamic>{
        'id': -DateTime.now().millisecondsSinceEpoch,
        'content': null,
        'message_type': 0,
        'created_at': DateTime.now().millisecondsSinceEpoch ~/ 1000,
        '_local': file.path,
      };
      setState(() => _msgs.add(optimistic));
      _scrollToBottom();

      final request = http.MultipartRequest('POST', _uri('/messages'));
      request.files.add(
        await http.MultipartFile.fromPath('attachments[]', file.path),
      );
      final stream = await request.send().timeout(const Duration(seconds: 30));
      final body = await stream.stream.bytesToString();

      if (mounted) {
        setState(() {
          _msgs.remove(optimistic);
          if (stream.statusCode == 200 || stream.statusCode == 201) {
            _msgs.add(jsonDecode(body) as Map<String, dynamic>);
            _scrollToBottom();
          }
        });
      }
    } catch (e) {
      debugPrint('[Chat] ❌ sendImage: $e');
    }
  }

  // ── Resolve ────────────────────────────────────────────────────────────────
  Future<void> _resolve() async {
    if (_contactId.isEmpty || _convId == 0) return;
    try {
      await http
          .post(_uri('/toggle_status'))
          .timeout(const Duration(seconds: 10));
    } catch (_) {}
  }

  // ── URL helpers ────────────────────────────────────────────────────────────
  Uri _uri(String path) => Uri.parse(
        '$chatwootBaseUrl/public/api/v1/inboxes/$chatwootInboxId'
        '/contacts/$_contactId/conversations/$_convId$path',
      );

  Future<http.Response> _get(String path) => http.get(_uri(path));

  // ── Data helpers ───────────────────────────────────────────────────────────
  List<dynamic> _extract(dynamic decoded) {
    if (decoded is List) return decoded;
    if (decoded is Map) return (decoded['payload'] as List<dynamic>?) ?? [];
    return [];
  }

  List<Map<String, dynamic>> _sorted(List<dynamic> raw) {
    final result = <Map<String, dynamic>>[];
    for (final item in raw) {
      final m = item as Map<String, dynamic>;
      if (_valid(m)) result.add(m);
    }
    result.sort(
      (a, b) => ((a['created_at'] as num?) ?? 0).compareTo(
        (b['created_at'] as num?) ?? 0,
      ),
    );
    return result;
  }

  bool _valid(Map<String, dynamic> m) {
    final mType = (m['message_type'] as int?) ?? 0;
    final text = m['content'] as String?;
    final atts = m['attachments'] as List<dynamic>?;
    // Filter out: activity messages (2) and private agent notes
    if (mType == 2) return false;
    if (m['private'] == true) return false;
    // Accept: user (0), agent (1), bot/automation (3)
    return (mType == 0 || mType == 1 || mType == 3) &&
        ((text != null && text.isNotEmpty) ||
            (atts != null && atts.isNotEmpty) ||
            m['_local'] != null);
  }

  // ── Scroll ─────────────────────────────────────────────────────────────────
  void _scrollToBottom() {
    Future.delayed(const Duration(milliseconds: 150), () {
      if (!mounted) return;
      if (_scrollCtrl.hasClients && _scrollCtrl.position.hasContentDimensions) {
        _scrollCtrl.animateTo(
          _scrollCtrl.position.maxScrollExtent,
          duration: const Duration(milliseconds: 300),
          curve: Curves.easeOut,
        );
      }
    });
  }

  // ── Date / time ────────────────────────────────────────────────────────────
  String _formatTime(int ts) {
    final d = DateTime.fromMillisecondsSinceEpoch(ts * 1000);
    final hh = d.hour.toString().padLeft(2, '0');
    final mm = d.minute.toString().padLeft(2, '0');
    return '$hh:$mm';
  }

  String _formatDate(int ts) {
    final d = DateTime.fromMillisecondsSinceEpoch(ts * 1000);
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    final day = DateTime(d.year, d.month, d.day);
    if (day == today) return widget.todayText;
    if (day == today.subtract(const Duration(days: 1)))
      return widget.yesterdayText;
    final months = const [
      'Jan',
      'Feb',
      'Mar',
      'Apr',
      'May',
      'Jun',
      'Jul',
      'Aug',
      'Sep',
      'Oct',
      'Nov',
      'Dec',
    ];
    return '${months[d.month - 1]} ${d.day}';
  }

  bool _needsSeparator(int index) {
    if (index == 0) return true;
    final ts0 = (_msgs[index - 1]['created_at'] as num?)?.toInt() ?? 0;
    final ts1 = (_msgs[index]['created_at'] as num?)?.toInt() ?? 0;
    if (ts0 == 0 || ts1 == 0) return false;
    final d0 = DateTime.fromMillisecondsSinceEpoch(ts0 * 1000);
    final d1 = DateTime.fromMillisecondsSinceEpoch(ts1 * 1000);
    return d0.day != d1.day || d0.month != d1.month || d0.year != d1.year;
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // BUILD
  // ═══════════════════════════════════════════════════════════════════════════
  @override
  Widget build(BuildContext context) {
    final theme = FlutterFlowTheme.of(context);
    return SizedBox(
      width: widget.width ?? double.infinity,
      height: widget.height ?? double.infinity,
      child: Column(
        children: [
          _buildStatusBar(context),
          Expanded(
            child: _loading || _reinitializing
                ? Center(child: CircularProgressIndicator(color: theme.primary))
                : _buildList(context),
          ),
          if (_agentTyping)
            Padding(
              padding: const EdgeInsets.only(left: 16, bottom: 2),
              child: Align(
                alignment: Alignment.centerLeft,
                child: Text(
                  widget.agentTypingText,
                  style: TextStyle(
                    color: theme.secondaryText,
                    fontSize: 11,
                    fontStyle: FontStyle.italic,
                  ),
                ),
              ),
            ),
          _buildInputBar(context),
        ],
      ),
    );
  }

  // ── List ───────────────────────────────────────────────────────────────────
  Widget _buildList(BuildContext context) {
    int count = _msgs.length;
    if (_loadingMore) count++;
    if (_msgs.isEmpty) count++; // welcome bubble
    if (_agentTyping) count++;

    return ListView.builder(
      controller: _scrollCtrl,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
      itemCount: count,
      itemBuilder: (ctx, rawIdx) {
        if (_loadingMore && rawIdx == 0) {
          return const Center(
            child: Padding(
              padding: EdgeInsets.all(8),
              child: CircularProgressIndicator(strokeWidth: 2),
            ),
          );
        }
        final i = _loadingMore ? rawIdx - 1 : rawIdx;
        if (_msgs.isEmpty && i == 0) return _buildWelcomeBubble(context);
        if (_agentTyping && i == _msgs.length)
          return _buildTypingBubble(context);
        if (i < 0 || i >= _msgs.length) return const SizedBox.shrink();

        final msg = _msgs[i];
        final mType = (msg['message_type'] as int?) ?? 0;
        final isUser = mType == 0;
        final ts = (msg['created_at'] as num?)?.toInt() ?? 0;

        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (_needsSeparator(i)) _buildDateSeparator(context, ts),
            _buildBubble(context, msg, isUser, ts),
          ],
        );
      },
    );
  }

  // ── Status bar ─────────────────────────────────────────────────────────────
  Widget _buildStatusBar(BuildContext context) {
    if (!_wsConnected) return const SizedBox.shrink();
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
      color: Colors.green.withOpacity(0.08),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Row(
            children: [
              Container(
                width: 6,
                height: 6,
                decoration: const BoxDecoration(
                  color: Colors.green,
                  shape: BoxShape.circle,
                ),
              ),
              const SizedBox(width: 6),
              Text(
                widget.onlineText,
                style: const TextStyle(color: Colors.green, fontSize: 11),
              ),
            ],
          ),
          TextButton(
            onPressed: _resolve,
            style: TextButton.styleFrom(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
              minimumSize: Size.zero,
              tapTargetSize: MaterialTapTargetSize.shrinkWrap,
            ),
            child: Text(
              widget.resolveText,
              style: const TextStyle(color: Colors.green, fontSize: 11),
            ),
          ),
        ],
      ),
    );
  }

  // ── Date separator ─────────────────────────────────────────────────────────
  Widget _buildDateSeparator(BuildContext context, int ts) {
    if (ts == 0) return const SizedBox.shrink();
    final theme = FlutterFlowTheme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 14),
      child: Row(
        children: [
          Expanded(child: Divider(color: theme.alternate)),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12),
            child: Text(
              _formatDate(ts),
              style: TextStyle(
                color: theme.secondaryText,
                fontSize: 11,
                fontWeight: FontWeight.w500,
              ),
            ),
          ),
          Expanded(child: Divider(color: theme.alternate)),
        ],
      ),
    );
  }

  // ── Welcome bubble ─────────────────────────────────────────────────────────
  Widget _buildWelcomeBubble(BuildContext context) {
    final theme = FlutterFlowTheme.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          _buildAgentAvatar(context),
          const SizedBox(width: 8),
          Flexible(
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
              decoration: BoxDecoration(
                color: theme.primaryBackground,
                borderRadius: const BorderRadius.only(
                  topLeft: Radius.circular(18),
                  topRight: Radius.circular(18),
                  bottomRight: Radius.circular(18),
                  bottomLeft: Radius.circular(4),
                ),
                boxShadow: [
                  BoxShadow(
                    color: Colors.black.withOpacity(0.05),
                    blurRadius: 4,
                    offset: const Offset(0, 2),
                  ),
                ],
              ),
              child: Text(
                widget.welcomeMessage,
                style: TextStyle(
                  color: theme.primaryText,
                  fontSize: 15,
                  height: 1.4,
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  // ── Message bubble ─────────────────────────────────────────────────────────
  Widget _buildBubble(
    BuildContext context,
    Map<String, dynamic> msg,
    bool isUser,
    int ts,
  ) {
    final theme = FlutterFlowTheme.of(context);
    final content = _buildContent(context, msg, isUser);
    if (content.isEmpty) return const SizedBox.shrink();

    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: Column(
        crossAxisAlignment:
            isUser ? CrossAxisAlignment.end : CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            mainAxisAlignment:
                isUser ? MainAxisAlignment.end : MainAxisAlignment.start,
            children: [
              if (!isUser) ...[
                _buildAgentAvatar(context),
                const SizedBox(width: 8),
              ],
              Flexible(
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 14,
                    vertical: 10,
                  ),
                  decoration: BoxDecoration(
                    color: isUser ? theme.primary : theme.primaryBackground,
                    borderRadius: BorderRadius.only(
                      topLeft: const Radius.circular(18),
                      topRight: const Radius.circular(18),
                      bottomLeft: Radius.circular(isUser ? 18 : 4),
                      bottomRight: Radius.circular(isUser ? 4 : 18),
                    ),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withOpacity(0.05),
                        blurRadius: 4,
                        offset: const Offset(0, 2),
                      ),
                    ],
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: content,
                  ),
                ),
              ),
              if (isUser) ...[
                const SizedBox(width: 8),
                _buildUserAvatar(context),
              ],
            ],
          ),
          if (ts > 0)
            Padding(
              padding: EdgeInsets.only(
                top: 2,
                left: isUser ? 0 : 44,
                right: isUser ? 44 : 0,
              ),
              child: Text(
                _formatTime(ts),
                style: TextStyle(
                  color: theme.secondaryText.withOpacity(0.6),
                  fontSize: 10,
                ),
              ),
            ),
        ],
      ),
    );
  }

  // ── Message content ────────────────────────────────────────────────────────
  List<Widget> _buildContent(
    BuildContext context,
    Map<String, dynamic> msg,
    bool isUser,
  ) {
    final theme = FlutterFlowTheme.of(context);
    final textColor = isUser ? Colors.white : theme.primaryText;
    final iconColor = isUser ? Colors.white70 : Colors.blueGrey;
    final result = <Widget>[];

    // Local preview (optimistic upload)
    final localPath = msg['_local'] as String?;
    if (localPath != null) {
      result.add(
        ClipRRect(
          borderRadius: BorderRadius.circular(8),
          child: Image.file(
            File(localPath),
            width: 200,
            height: 150,
            fit: BoxFit.cover,
          ),
        ),
      );
    }

    // Text
    final text = (msg['content'] as String?) ?? '';
    if (text.isNotEmpty) {
      result.add(
        Text(
          text,
          style: TextStyle(color: textColor, fontSize: 15, height: 1.4),
        ),
      );
    }

    // Remote attachments
    final attachments = msg['attachments'] as List<dynamic>?;
    if (attachments != null) {
      for (final att in attachments) {
        final attMap = att as Map<String, dynamic>;
        final fileType = (attMap['file_type'] as String?) ?? '';
        final thumbUrl = attMap['thumb_url'] as String?;
        final dataUrl = attMap['data_url'] as String?;

        if (fileType == 'image' && (thumbUrl != null || dataUrl != null)) {
          if (result.isNotEmpty) result.add(const SizedBox(height: 6));
          result.add(
            ClipRRect(
              borderRadius: BorderRadius.circular(8),
              child: Image.network(
                thumbUrl ?? dataUrl!,
                width: 200,
                height: 150,
                fit: BoxFit.cover,
                loadingBuilder: (ctx, child, progress) {
                  if (progress == null) return child;
                  return Container(
                    width: 200,
                    height: 150,
                    color: Colors.grey[200],
                    child: const Center(
                      child: CircularProgressIndicator(strokeWidth: 2),
                    ),
                  );
                },
                errorBuilder: (ctx, error, stack) => Container(
                  width: 200,
                  height: 60,
                  color: Colors.grey[200],
                  child: const Icon(Icons.broken_image, color: Colors.grey),
                ),
              ),
            ),
          );
        } else if (fileType == 'audio') {
          result.add(
            Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.audiotrack_rounded, color: iconColor, size: 18),
                const SizedBox(width: 6),
                Text('Audio', style: TextStyle(color: iconColor, fontSize: 13)),
              ],
            ),
          );
        } else if (fileType.isNotEmpty) {
          result.add(
            Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(Icons.attach_file_rounded, color: iconColor, size: 18),
                const SizedBox(width: 6),
                Text(
                  fileType.toUpperCase(),
                  style: TextStyle(color: iconColor, fontSize: 13),
                ),
              ],
            ),
          );
        }
      }
    }
    return result;
  }

  // ── Typing bubble ──────────────────────────────────────────────────────────
  Widget _buildTypingBubble(BuildContext context) {
    final theme = FlutterFlowTheme.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          _buildAgentAvatar(context),
          const SizedBox(width: 8),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            decoration: BoxDecoration(
              color: theme.primaryBackground,
              borderRadius: const BorderRadius.only(
                topLeft: Radius.circular(18),
                topRight: Radius.circular(18),
                bottomRight: Radius.circular(18),
                bottomLeft: Radius.circular(4),
              ),
            ),
            child: _TypingDots(color: theme.secondaryText),
          ),
        ],
      ),
    );
  }

  // ── Avatars ────────────────────────────────────────────────────────────────
  Widget _buildAgentAvatar(BuildContext context) {
    final theme = FlutterFlowTheme.of(context);
    return CircleAvatar(
      radius: 14,
      backgroundColor: theme.primary.withOpacity(0.15),
      child: Icon(Icons.support_agent_rounded, size: 14, color: theme.primary),
    );
  }

  Widget _buildUserAvatar(BuildContext context) {
    final theme = FlutterFlowTheme.of(context);
    return CircleAvatar(
      radius: 14,
      backgroundColor: theme.primary,
      child: const Icon(Icons.person_rounded, size: 14, color: Colors.white),
    );
  }

  // ── Input bar ──────────────────────────────────────────────────────────────
  Widget _buildInputBar(BuildContext context) {
    final theme = FlutterFlowTheme.of(context);
    return Container(
      decoration: BoxDecoration(
        color: theme.secondaryBackground,
        border: Border(top: BorderSide(color: theme.alternate)),
      ),
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
      child: SafeArea(
        top: false,
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.end,
          children: [
            IconButton(
              icon: Icon(Icons.attach_file_rounded, color: theme.secondaryText),
              onPressed: () => _showAttachmentPicker(context),
            ),
            Expanded(
              child: Container(
                constraints: const BoxConstraints(maxHeight: 120),
                decoration: BoxDecoration(
                  color: theme.primaryBackground,
                  borderRadius: BorderRadius.circular(24),
                  border: Border.all(color: theme.alternate),
                ),
                child: TextField(
                  controller: _textCtrl,
                  decoration: InputDecoration(
                    hintText: widget.inputHintText,
                    hintStyle: TextStyle(
                      color: theme.secondaryText,
                      fontSize: 14,
                    ),
                    border: InputBorder.none,
                    contentPadding: const EdgeInsets.symmetric(
                      horizontal: 16,
                      vertical: 10,
                    ),
                  ),
                  style: TextStyle(color: theme.primaryText, fontSize: 15),
                  maxLines: null,
                  textInputAction: TextInputAction.newline,
                ),
              ),
            ),
            const SizedBox(width: 8),
            Material(
              color: theme.primary,
              shape: const CircleBorder(),
              child: InkWell(
                customBorder: const CircleBorder(),
                onTap: _sending ? null : _sendText,
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: _sending
                      ? const SizedBox(
                          width: 20,
                          height: 20,
                          child: CircularProgressIndicator(
                            strokeWidth: 2,
                            color: Colors.white,
                          ),
                        )
                      : const Icon(
                          Icons.send_rounded,
                          color: Colors.white,
                          size: 20,
                        ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  // ── Attachment picker ──────────────────────────────────────────────────────
  void _showAttachmentPicker(BuildContext context) {
    final theme = FlutterFlowTheme.of(context);
    showModalBottomSheet(
      context: context,
      backgroundColor: theme.secondaryBackground,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(20)),
      ),
      builder: (bctx) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 40,
              height: 4,
              margin: const EdgeInsets.symmetric(vertical: 8),
              decoration: BoxDecoration(
                color: theme.alternate,
                borderRadius: BorderRadius.circular(2),
              ),
            ),
            ListTile(
              leading: Icon(Icons.photo_library_rounded, color: theme.primary),
              title: Text(
                widget.galleryText,
                style: TextStyle(color: theme.primaryText),
              ),
              onTap: () {
                Navigator.pop(bctx);
                _sendImage(ImageSource.gallery);
              },
            ),
            ListTile(
              leading: Icon(Icons.camera_alt_rounded, color: theme.primary),
              title: Text(
                widget.cameraText,
                style: TextStyle(color: theme.primaryText),
              ),
              onTap: () {
                Navigator.pop(bctx);
                _sendImage(ImageSource.camera);
              },
            ),
            const SizedBox(height: 8),
          ],
        ),
      ),
    );
  }
}

// ── Typing dots animation ───────────────────────────────────────────────────
class _TypingDots extends StatefulWidget {
  final Color color;
  const _TypingDots({required this.color});

  @override
  State<_TypingDots> createState() => _TypingDotsState();
}

class _TypingDotsState extends State<_TypingDots>
    with SingleTickerProviderStateMixin {
  late final AnimationController _ctrl;

  @override
  void initState() {
    super.initState();
    _ctrl = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 1200),
    )..repeat();
  }

  @override
  void dispose() {
    _ctrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: _ctrl,
      builder: (_, __) {
        return Row(
          mainAxisSize: MainAxisSize.min,
          children: List.generate(3, (i) {
            final t = ((_ctrl.value - i * 0.25) % 1.0).clamp(0.0, 1.0);
            final opacity = 0.3 + 0.7 * (t < 0.5 ? t * 2 : (1 - t) * 2);
            return Padding(
              padding: const EdgeInsets.symmetric(horizontal: 2),
              child: Opacity(
                opacity: opacity,
                child: Container(
                  width: 6,
                  height: 6,
                  decoration: BoxDecoration(
                    color: widget.color,
                    shape: BoxShape.circle,
                  ),
                ),
              ),
            );
          }),
        );
      },
    );
  }
}
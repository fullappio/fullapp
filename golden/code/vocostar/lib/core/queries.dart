import 'dart:async';
import 'dart:convert';
import 'package:flutter/material.dart';
import '/backend/api_requests/api_calls.dart';

dynamic queryPath(dynamic value, String path) {
  for (final key in path.replaceFirst(RegExp(r'^\$\.?'), '').replaceAll('[', '.').replaceAll(']', '').split('.').where((s) => s.isNotEmpty)) {
    if (value is Map) { value = value[key]; }
    else if (value is List) { final i = int.tryParse(key) ?? -1; value = i >= 0 && i < value.length ? value[i] : null; }
    else { return null; }
  }
  return value;
}
int queryLimit(Map<String,dynamic> q, int pageLimit) {
  final limit = (q['limit'] as num?)?.toInt() ?? 0;
  if (q['infinite_scroll'] != true) return limit;
  return limit > 0 && limit < pageLimit ? limit : pageLimit;
}

String queryRequestKey(String id, Map<String,dynamic> values, Object owner, bool appLevel) =>
  '${appLevel ? 'app' : identityHashCode(owner)}:$id:${jsonEncode(values, toEncodable: (value) => value.toString())}';
final Map<String, dynamic> _queryCache = {};
void clearQueryCache() => _queryCache.clear();
/// Clear Query Cache: forget the cached results of one named query, or only those of
/// one unique key when given.
void clearQueryCacheNamed(String id, {String? uniqueKey}) =>
  _queryCache.removeWhere((key, _) => key.contains(':$id:') && (uniqueKey == null || key.contains(uniqueKey)));

class BackendQuery extends StatefulWidget {
  /// The last result of each widget's query, by its id: read where its builder's value isn't in scope (a page's
  /// query, on its Scaffold, read by an App Bar action).
  static final Map<String, dynamic> lastResults = {};
  const BackendQuery({super.key, required this.requestKey, required this.stream, required this.builder,
    this.loading = const Center(child: CircularProgressIndicator()), this.empty,
    this.cache = false, this.overrideCache = false, this.hideIfEmpty = false,
    this.pageSize = 0, this.maxItems = 0, this.onData});
  final String requestKey;
  final Stream<dynamic> Function(int) stream;
  final Widget Function(BuildContext,dynamic) builder;
  final Widget loading;
  final Widget? empty;
  final bool cache, overrideCache, hideIfEmpty;
  final int pageSize, maxItems;
  /// On Data Change: run after each new result (the first one too).
  final Future<void> Function(dynamic)? onData;
  @override State<BackendQuery> createState() => _BackendQueryState();
}
class _BackendQueryState extends State<BackendQuery> {
  late Stream<dynamic> _stream;
  int _limit = 0;
  bool _hasMore = true;
  bool _loadingMore = false;
  @override void initState() { super.initState(); _reset(); }
  @override void didUpdateWidget(BackendQuery old) {
    super.didUpdateWidget(old);
    if (old.requestKey != widget.requestKey || old.pageSize != widget.pageSize ||
        (!old.overrideCache && widget.overrideCache)) {
      _reset();
    }
  }
  void _reset() { _limit = widget.pageSize; _hasMore = true; _subscribe(); }
  void _subscribe() {
    final cacheKey = '${widget.requestKey}:$_limit';
    if (widget.overrideCache) _queryCache.remove(cacheKey);
    if (widget.cache && !widget.overrideCache && _queryCache.containsKey(cacheKey)) {
      _stream = Stream.value(_queryCache[cacheKey]); return;
    }
    _loadingMore = true;
    _stream = Stream<dynamic>.multi((sink) {
      StreamSubscription<dynamic>? subscription;
      try {
        subscription = widget.stream(_limit).listen((data) {
          if (widget.cache) _queryCache[cacheKey] = data;
          BackendQuery.lastResults[widget.requestKey.split(':')[1]] = data;
          _loadingMore = false;
          if (data is List && widget.pageSize > 0) _hasMore = data.length >= _limit && (widget.maxItems <= 0 || data.length < widget.maxItems);
          sink.add(data);
          final onData = widget.onData;
          if (onData != null) WidgetsBinding.instance.addPostFrameCallback((_) { if (mounted) onData(data); });
        }, onError: (Object error, StackTrace stack) { _loadingMore = false; sink.addError(error,stack); }, onDone: sink.close);
      } catch (error, stack) { _loadingMore = false; sink.addError(error,stack); sink.close(); }
      sink.onCancel = () => subscription?.cancel();
    });
  }
  @override Widget build(BuildContext context) => NotificationListener<ScrollNotification>(
    onNotification: (notification) {
      if (widget.pageSize > 0 && _hasMore && !_loadingMore && notification.metrics.extentAfter < 100) {
        setState(() { _limit += widget.pageSize; _subscribe(); });
      }
      return false;
    }, child: StreamBuilder<dynamic>(stream: _stream, builder: (context,snapshot) {
      if (snapshot.hasError) return Text('Query failed: ${snapshot.error}', style: TextStyle(color:Theme.of(context).colorScheme.error));
      if (snapshot.connectionState == ConnectionState.waiting && !snapshot.hasData) return widget.loading;
      final data = snapshot.data;
      if (data == null || (data is List && data.isEmpty)) {
        if (widget.hideIfEmpty) return const SizedBox.shrink();
        if (widget.empty != null) return widget.empty!;
      }
      return widget.builder(context,data);
    }));
}

final Map<String, dynamic> backendConfigurations = (jsonDecode('{"425":{"kind":"Api","source":"get User Vocals","single":false,"limit":0,"single_time":false,"filters":[],"orders":[],"filter_any":false,"ignore_empty":false,"filter_null":false,"hide_if_empty":false,"infinite_scroll":false,"page_size":25,"listen_for_changes":false,"arguments":{},"reference":{"ty":"String","value":"","variable":null},"search":{"ty":"String","value":"","variable":null},"cache":{"enabled":true,"scope":"App Level","name":"userClone","unique_key":{"ty":"String","value":"","variable":null},"override_cache":{"ty":"Boolean","value":"false","variable":null}},"loading":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false},"show_empty":false,"empty":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false}}}') as Map).cast<String, dynamic>();

Stream<dynamic> backendStream(String id, Map<String, dynamic> values, int pageLimit) {
  switch (id) {
    case '425':
      return Stream.fromFuture(GetUserVocalsCall.call(bearerAuth: values['arg.BearerAuth']).then((response) { if (!response.succeeded) throw StateError('API returned HTTP ${response.statusCode}'); return response.jsonBody; }));
    default: return Stream.error(StateError('Unknown backend query: $id'));
  }
}

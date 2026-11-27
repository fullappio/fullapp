import 'dart:async';
import 'dart:convert';
import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:flutter/material.dart';
import '/core/inspector_runtime.dart';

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

final Map<String, dynamic> backendConfigurations = (jsonDecode('{"124":{"kind":"Collection","source":"","single":false,"limit":0,"single_time":false,"filters":[],"orders":[],"filter_any":false,"ignore_empty":false,"filter_null":false,"hide_if_empty":false,"infinite_scroll":false,"page_size":25,"listen_for_changes":false,"arguments":{},"reference":{"ty":"String","value":"","variable":null},"search":{"ty":"String","value":"","variable":null},"cache":{"enabled":false,"scope":"Page Level","name":"","unique_key":{"ty":"String","value":"","variable":null},"override_cache":{"ty":"Boolean","value":"false","variable":null}},"loading":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false},"show_empty":false,"empty":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false}},"4":{"kind":"Collection","source":"","single":false,"limit":0,"single_time":false,"filters":[],"orders":[],"filter_any":false,"ignore_empty":false,"filter_null":false,"hide_if_empty":false,"infinite_scroll":false,"page_size":25,"listen_for_changes":false,"arguments":{},"reference":{"ty":"String","value":"","variable":null},"search":{"ty":"String","value":"","variable":null},"cache":{"enabled":false,"scope":"Page Level","name":"","unique_key":{"ty":"String","value":"","variable":null},"override_cache":{"ty":"Boolean","value":"false","variable":null}},"loading":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false},"show_empty":false,"empty":{"kind":"Default","image_type":"Network","image":"","component":0,"width":100.0,"padding":0.0,"center":true,"view_in_builder":false}}}') as Map).cast<String, dynamic>();

Stream<dynamic> firestoreQuery(Map<String, dynamic> q, Map<String, dynamic> values, int pageLimit) {
  if (q['kind'] == 'Document') {
    final reference = values['reference'];
    final doc = reference is DocumentReference ? reference : reference is FirestoreDocumentData ? reference.reference : FirebaseFirestore.instance.doc(reference.toString().contains('/') ? reference.toString() : '${q['source']}/$reference');
    final stream = q['single_time'] == true ? Stream.fromFuture(doc.get()) : doc.snapshots();
    return stream.map((snap) => snap.exists ? FirestoreDocumentData(snap.reference, (snap.data() as Map).cast<String, dynamic>()) : null);
  }
  Query<Map<String, dynamic>> query = FirebaseFirestore.instance.collection(q['source'] as String);
  final conditions = <Filter>[];
  final filters = q['filters'] as List;
  for (var i = 0; i < filters.length; i++) {
    final f = filters[i] as Map; dynamic value = values['filter.$i'];
    if (value == null && q['filter_null'] != true) continue;
    if (value == '' && q['ignore_empty'] == true) continue;
    if (['In', 'Not In', 'Array Contains Any'].contains(f['relation']) && value is String) value = jsonDecode(value);
    final field = f['field'] as String;
    conditions.add(switch(f['relation']) {
      'Not Equal To' => Filter(field, isNotEqualTo: value),
      'Less Than' => Filter(field, isLessThan: value),
      'Less Than Or Equal To' => Filter(field, isLessThanOrEqualTo: value),
      'Greater Than' => Filter(field, isGreaterThan: value),
      'Greater Than Or Equal To' => Filter(field, isGreaterThanOrEqualTo: value),
      'In' => Filter(field, whereIn: value as Iterable),
      'Not In' => Filter(field, whereNotIn: value as Iterable),
      'Array Contains' => Filter(field, arrayContains: value),
      'Array Contains Any' => Filter(field, arrayContainsAny: value as Iterable),
      _ => value == null ? Filter(field, isNull: true) : Filter(field, isEqualTo: value),
    });
  }
  if (conditions.isNotEmpty) query = query.where(conditions.reduce((a, b) => q['filter_any'] == true ? Filter.or(a,b) : Filter.and(a,b)));
  for (final order in q['orders'] as List) { query = query.orderBy(order['field'] as String, descending: order['descending'] == true); }
  final limit = q['single'] == true ? 1 : queryLimit(q, pageLimit);
  if (limit > 0) query = query.limit(limit);
  if (q['infinite_scroll'] == true) {
    return listenToLoadedDocuments(query, q['listen_for_changes'] == true);
  }
  final stream = q['single_time'] == true ? Stream.fromFuture(query.get()) : query.snapshots();
  return stream.map((snapshot) {
    final docs = snapshot.docs.map((doc) => FirestoreDocumentData(doc.reference, doc.data())).toList();
    return q['single'] == true ? (docs.isEmpty ? null : docs.first) : docs;
  });
}

// paginationPropertiesWidget 0x1f73e84: listen to loaded documents only.
// Insertions, deletions and sort-field changes must not change list membership.
Stream<dynamic> listenToLoadedDocuments(Query<Map<String,dynamic>> query, bool listen) {
  final subscriptions = <StreamSubscription>[];
  var cancelled = false;
  late final StreamController<dynamic> controller;
  controller = StreamController<dynamic>(onListen: () async {
    try {
      final initial = await query.get();
      if (cancelled) return;
      final rows = initial.docs.map((doc) => FirestoreDocumentData(doc.reference, doc.data())).toList();
      controller.add(List<Map<String,dynamic>>.of(rows));
      if (!listen || initial.docs.isEmpty) { await controller.close(); return; }
      for (var index = 0; index < initial.docs.length; index++) {
        final slot = index;
        subscriptions.add(initial.docs[index].reference.snapshots().listen((snapshot) {
          if (cancelled || !snapshot.exists) return;
          rows[slot] = FirestoreDocumentData(snapshot.reference, snapshot.data()!);
          controller.add(List<Map<String,dynamic>>.of(rows));
        }, onError: (Object error, StackTrace stack) { if (!cancelled) controller.addError(error, stack); }));
      }
    } catch (error, stack) {
      if (!cancelled) { controller.addError(error, stack); await controller.close(); }
    }
  }, onCancel: () async {
    cancelled = true;
    final pending = subscriptions.map((subscription) => subscription.cancel()).toList();
    subscriptions.clear();
    await Future.wait(pending);
  });
  return controller.stream;
}

Stream<dynamic> backendStream(String id, Map<String, dynamic> values, int pageLimit) {
  final q = backendConfigurations[id] as Map<String, dynamic>;
  switch (id) {
    case '4':
      return firestoreQuery(q, values, pageLimit);
    case '124':
      return firestoreQuery(q, values, pageLimit);
    default: return Stream.error(StateError('Unknown backend query: $id'));
  }
}

import 'package:cloud_firestore/cloud_firestore.dart';

extension FFMapWithoutNulls on Map<String, dynamic> {
  Map<String, dynamic> get withoutNulls =>
      Map.fromEntries(entries.where((e) => e.value != null));
}

class UsersRecord {
  UsersRecord._(this.reference, this.snapshotData);

  final DocumentReference reference;
  final Map<String, dynamic> snapshotData;

  static CollectionReference get collection =>
      FirebaseFirestore.instance.collection('users');

  static UsersRecord getDocumentFromData(
          Map<String, dynamic> data, DocumentReference reference) =>
      UsersRecord._(reference, data);

  static Future<UsersRecord> getDocumentOnce(DocumentReference ref) => ref.get().then(
      (s) => UsersRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  static Stream<UsersRecord> getDocument(DocumentReference ref) => ref.snapshots().map(
      (s) => UsersRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  dynamic operator [](String field) => snapshotData[field];
  String? get displayName => snapshotData['display_name'] as String?;
}

Map<String, dynamic> createUsersRecordData({
  String? displayName,
}) =>
    <String, dynamic>{
    'display_name': displayName,
    }.withoutNulls;

class ChatsRecord {
  ChatsRecord._(this.reference, this.snapshotData);

  final DocumentReference reference;
  final Map<String, dynamic> snapshotData;

  static CollectionReference get collection =>
      FirebaseFirestore.instance.collection('chats');

  static ChatsRecord getDocumentFromData(
          Map<String, dynamic> data, DocumentReference reference) =>
      ChatsRecord._(reference, data);

  static Future<ChatsRecord> getDocumentOnce(DocumentReference ref) => ref.get().then(
      (s) => ChatsRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  static Stream<ChatsRecord> getDocument(DocumentReference ref) => ref.snapshots().map(
      (s) => ChatsRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  dynamic operator [](String field) => snapshotData[field];
  late final List<DocumentReference> users =
      (snapshotData['users'] as List?)?.whereType<DocumentReference>().toList() ?? [];
  DocumentReference? get userA => snapshotData['user_a'] as DocumentReference?;
  DocumentReference? get userB => snapshotData['user_b'] as DocumentReference?;
  String? get lastMessage => snapshotData['last_message'] as String?;
}

Map<String, dynamic> createChatsRecordData({
  List<DocumentReference>? users,
  DocumentReference? userA,
  DocumentReference? userB,
  String? lastMessage,
}) =>
    <String, dynamic>{
    'users': users,
    'user_a': userA,
    'user_b': userB,
    'last_message': lastMessage,
    }.withoutNulls;

class ChatMessagesRecord {
  ChatMessagesRecord._(this.reference, this.snapshotData);

  final DocumentReference reference;
  final Map<String, dynamic> snapshotData;

  static CollectionReference get collection =>
      FirebaseFirestore.instance.collection('chat_messages');

  static ChatMessagesRecord getDocumentFromData(
          Map<String, dynamic> data, DocumentReference reference) =>
      ChatMessagesRecord._(reference, data);

  static Future<ChatMessagesRecord> getDocumentOnce(DocumentReference ref) => ref.get().then(
      (s) => ChatMessagesRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  static Stream<ChatMessagesRecord> getDocument(DocumentReference ref) => ref.snapshots().map(
      (s) => ChatMessagesRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  dynamic operator [](String field) => snapshotData[field];
  DocumentReference? get user => snapshotData['user'] as DocumentReference?;
  DocumentReference? get chat => snapshotData['chat'] as DocumentReference?;
  String? get text => snapshotData['text'] as String?;
}

Map<String, dynamic> createChatMessagesRecordData({
  DocumentReference? user,
  DocumentReference? chat,
  String? text,
}) =>
    <String, dynamic>{
    'user': user,
    'chat': chat,
    'text': text,
    }.withoutNulls;

class ItemsRecord {
  ItemsRecord._(this.reference, this.snapshotData);

  final DocumentReference reference;
  final Map<String, dynamic> snapshotData;

  static CollectionReference get collection =>
      FirebaseFirestore.instance.collection('items');

  static ItemsRecord getDocumentFromData(
          Map<String, dynamic> data, DocumentReference reference) =>
      ItemsRecord._(reference, data);

  static Future<ItemsRecord> getDocumentOnce(DocumentReference ref) => ref.get().then(
      (s) => ItemsRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  static Stream<ItemsRecord> getDocument(DocumentReference ref) => ref.snapshots().map(
      (s) => ItemsRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));

  dynamic operator [](String field) => snapshotData[field];
  String? get name => snapshotData['name'] as String?;
  int? get count => snapshotData['count'] as int?;
  DocumentReference? get owner => snapshotData['owner'] as DocumentReference?;
}

Map<String, dynamic> createItemsRecordData({
  String? name,
  int? count,
  DocumentReference? owner,
}) =>
    <String, dynamic>{
    'name': name,
    'count': count,
    'owner': owner,
    }.withoutNulls;

import 'package:cloud_firestore/cloud_firestore.dart';
import 'package:firebase_auth/firebase_auth.dart';

/// The users of a chat action: one user's reference or a list of them.
List<DocumentReference> ffDocumentReferences(dynamic value) => value is Iterable
    ? value.whereType<DocumentReference>().toList()
    : value is DocumentReference
        ? [value]
        : [];

/// The signed-in user's document in the users collection.
DocumentReference? get currentUserReference {
  final uid = FirebaseAuth.instance.currentUser?.uid;
  return uid == null
      ? null
      : FirebaseFirestore.instance.collection('users').doc(uid);
}

/// A document of the "chats" collection: its users and, for a 1:1 chat, user_a and user_b.
class ChatsRecord {
  ChatsRecord._(this.reference, Map<String, dynamic> data)
      : users = List<DocumentReference>.from(data['users'] ?? const []),
        userA = data['user_a'] as DocumentReference?,
        userB = data['user_b'] as DocumentReference?;

  final DocumentReference reference;
  final List<DocumentReference> users;
  final DocumentReference? userA;
  final DocumentReference? userB;

  static CollectionReference get collection =>
      FirebaseFirestore.instance.collection('chats');

  static ChatsRecord getDocumentFromData(
          Map<String, dynamic> data, DocumentReference reference) =>
      ChatsRecord._(reference, data);

  static Stream<ChatsRecord> getDocument(DocumentReference ref) =>
      ref.snapshots().map((s) =>
          ChatsRecord._(ref, (s.data() as Map<String, dynamic>?) ?? {}));
}

class FFChatManager {
  FFChatManager._();

  static FFChatManager? _instance;
  static FFChatManager get instance => _instance ??= FFChatManager._();

  Future<ChatsRecord?> createChat(List<DocumentReference> otherUsers) async {
    final users = {currentUserReference!, ...otherUsers};
    // Group needs to have at least 3 members.
    if (users.length < 3) {
      return null;
    }
    final chatRef = ChatsRecord.collection.doc();
    final chatData = {'users': users.toList()};
    await chatRef.set(chatData);
    return ChatsRecord.getDocumentFromData(chatData, chatRef);
  }

  Future<ChatsRecord?> addGroupMembers(
      ChatsRecord? chat, List<DocumentReference> users) async {
    if (chat == null) {
      return null;
    }
    final newUsers = {...chat.users, ...users}.toList();
    // Cannot add users to a 1:1 chat.
    if (chat.userA != null || chat.userB != null || users.isEmpty) {
      return chat;
    }
    await chat.reference.update({'users': newUsers});
    chat.users
      ..clear()
      ..addAll(newUsers);
    return chat;
  }

  Future<ChatsRecord> removeGroupMembers(
      ChatsRecord chat, List<DocumentReference> users) async {
    final newUsers = (chat.users.toSet()..removeAll(users)).toList();
    // Can't reduce group chat to fewer than 3 members.
    if (newUsers.length < 3) {
      return chat;
    }
    await chat.reference.update({'users': newUsers});
    chat.users
      ..clear()
      ..addAll(newUsers);
    return chat;
  }
}

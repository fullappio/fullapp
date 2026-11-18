import 'package:cloud_firestore/cloud_firestore.dart';

import '/auth/auth_util.dart';
import '/backend/backend.dart';

/// The users of a chat action: one user's reference or a list of them.
List<DocumentReference> ffDocumentReferences(dynamic value) => value is Iterable
    ? value.whereType<DocumentReference>().toList()
    : value is DocumentReference
        ? [value]
        : [];

class FFChatManager {
  FFChatManager._();

  static FFChatManager? _instance;
  static FFChatManager get instance => _instance ??= FFChatManager._();

  /// The chat Navigate to Chat Page opened (the chat page shows it).
  ChatsRecord? currentChat;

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

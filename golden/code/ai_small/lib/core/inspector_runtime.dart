import 'dart:collection';
import 'package:cloud_firestore/cloud_firestore.dart';
export 'dart:convert' show jsonDecode;

/// A document of a query: its fields (`doc['name']`, its `'reference'` too) and its reference as the record classes
/// have it (`doc.reference`): the imported templates read a document both ways.
class FirestoreDocumentData extends MapView<String, dynamic> {
  FirestoreDocumentData(this.reference, Map<String, dynamic> data) : super(<String, dynamic>{...data, 'reference': reference});
  final DocumentReference reference;
}

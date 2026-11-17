import 'package:firebase_auth/firebase_auth.dart';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:image_picker/image_picker.dart';

String _firebasePathPrefix() =>
    'users/${FirebaseAuth.instance.currentUser?.uid}/uploads';

String getSignatureStoragePath([String? pathPrefix]) {
  pathPrefix ??= _firebasePathPrefix();
  final timestamp = DateTime.now().microsecondsSinceEpoch;
  return '$pathPrefix/signature_$timestamp.png';
}

void showUploadMessage(
  BuildContext context,
  String message, {
  bool showLoading = false,
}) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        duration: showLoading
            ? const Duration(minutes: 30)
            : const Duration(seconds: 4),
        content: Row(
          children: [
            if (showLoading)
              const Padding(
                padding: EdgeInsetsDirectional.only(end: 10.0),
                child: CircularProgressIndicator(),
              ),
            Text(message),
          ],
        ),
      ),
    );
}

/// The URLs of the uploaded files, by the Upload/Save Media action's output (Clear Uploaded Data forgets them).
final Map<String, String> ffUploadedFileUrls = {};

enum MediaSource { photoGallery, videoGallery, camera }

class SelectedFile {
  const SelectedFile({required this.storagePath, required this.bytes, this.originalFilename = ''});
  final String storagePath;
  final Uint8List bytes;
  final String originalFilename;
}

String _uploadPathPrefix() => 'users/${ffUploadUserId()}/uploads';

Future<List<SelectedFile>?> selectMedia({
  double? maxWidth,
  double? maxHeight,
  int? imageQuality,
  bool isVideo = false,
  MediaSource mediaSource = MediaSource.camera,
  bool multiImage = false,
}) async {
  final picker = ImagePicker();
  final source = mediaSource == MediaSource.camera ? ImageSource.camera : ImageSource.gallery;
  final List<XFile> picked;
  if (isVideo) {
    final video = await picker.pickVideo(source: source);
    picked = video == null ? [] : [video];
  } else if (multiImage) {
    picked = await picker.pickMultiImage(maxWidth: maxWidth, maxHeight: maxHeight, imageQuality: imageQuality);
  } else {
    final image = await picker.pickImage(source: source, maxWidth: maxWidth, maxHeight: maxHeight, imageQuality: imageQuality);
    picked = image == null ? [] : [image];
  }
  if (picked.isEmpty) {
    return null;
  }
  return Future.wait(picked.map((file) async {
    final extension = file.name.contains('.') ? file.name.split('.').last : (isVideo ? 'mp4' : 'jpg');
    return SelectedFile(
      storagePath: '${_uploadPathPrefix()}/${DateTime.now().microsecondsSinceEpoch}.$extension',
      bytes: await file.readAsBytes(),
      originalFilename: file.name,
    );
  }));
}

Future<List<SelectedFile>?> selectMediaWithSourceBottomSheet({
  required BuildContext context,
  double? maxWidth,
  double? maxHeight,
  int? imageQuality,
  required bool allowPhoto,
  bool allowVideo = false,
}) async {
  final choice = await showModalBottomSheet<MediaSource>(
    context: context,
    builder: (context) => SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const ListTile(title: Text('Choose Source', textAlign: TextAlign.center)),
          if (allowPhoto)
            ListTile(title: Text(allowVideo ? 'Gallery (Photo)' : 'Gallery'), onTap: () => Navigator.pop(context, MediaSource.photoGallery)),
          if (allowVideo)
            ListTile(title: Text(allowPhoto ? 'Gallery (Video)' : 'Gallery'), onTap: () => Navigator.pop(context, MediaSource.videoGallery)),
          ListTile(title: const Text('Camera'), onTap: () => Navigator.pop(context, MediaSource.camera)),
        ],
      ),
    ),
  );
  if (choice == null) {
    return null;
  }
  return selectMedia(
    maxWidth: maxWidth,
    maxHeight: maxHeight,
    imageQuality: imageQuality,
    isVideo: choice == MediaSource.videoGallery || (choice == MediaSource.camera && allowVideo && !allowPhoto),
    mediaSource: choice,
  );
}

bool validateFileFormat(String filePath, BuildContext context) {
  const allowed = ['jpg', 'jpeg', 'png', 'gif', 'webp', 'heic', 'mp4', 'mov', 'm4v'];
  if (allowed.contains(filePath.split('.').last.toLowerCase())) {
    return true;
  }
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text('Invalid file format: ${filePath.split('.').last}')));
  return false;
}

String ffUploadUserId() => FirebaseAuth.instance.currentUser?.uid ?? '';

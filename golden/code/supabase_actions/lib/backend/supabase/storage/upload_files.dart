import '/backend/supabase/supabase.dart';
import '/core/upload_data.dart';

/// The original's uploadSupabaseStorageFiles (pool, the Supabase storage template).
Future<List<String>> uploadSupabaseStorageFiles({
  required String bucketName,
  required List<SelectedFile> selectedFiles,
}) =>
    Future.wait(
      selectedFiles.map(
        (media) => uploadSupabaseStorageFile(
          bucketName: bucketName,
          selectedFile: media,
        ),
      ),
    );

Future<String> uploadSupabaseStorageFile({
  required String bucketName,
  required SelectedFile selectedFile,
}) async {
  final storageBucket = SupaFlow.client.storage.from(bucketName);
  await storageBucket.uploadBinary(
    selectedFile.storagePath,
    selectedFile.bytes,
    fileOptions: const FileOptions(contentType: null, upsert: true),
  );
  // A private bucket gives a signed URL, a public one its public URL (Project Settings › Backend › Supabase).
  return SupaFlow.fileUrl(selectedFile.storagePath, bucket: bucketName);
}

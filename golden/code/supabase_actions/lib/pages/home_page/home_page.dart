import '/core/app_theme.dart';
import '/core/util.dart';
import '/core/widgets.dart';
import '/pages/login_page/login_page.dart';
import 'package:flutter/material.dart';
import '/core/queries.dart';
import '/core/widgets/full_button.dart';

class HomePage extends StatefulWidget {
  const HomePage({super.key});


  static String routeName = 'HomePage';
  static String routePath = '/homePage';

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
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
            Text('Todos',
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            Text(currentUserEmail,
              style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
            ),
            _buildTodoListView(context),
            const _RowsButton(),
            const _FunctionsButton(),
            _buildUploadButton(context),
            _buildAccountButton(context),
            const _LogOutButton(),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildTodoListView(BuildContext context) {
    return BackendQuery(requestKey: queryRequestKey('9722:Supabase:todos', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, this, false),
      stream: (limit) => backendStream('9722', <String, dynamic>{'reference': '', 'search': '', 'unique': '', 'override': false}, limit),
      cache: false, overrideCache: false == true, hideIfEmpty: false, pageSize: 0, maxItems: 20,
      loading: const Center(child: Padding(padding: EdgeInsets.all(0), child: Center(child: CircularProgressIndicator()))),
      builder: (context, query9722) =>
      ListView(
        padding: EdgeInsets.zero,
        primary: false,
        shrinkWrap: true,
        scrollDirection: Axis.vertical,
        children: <Widget>[
          Text('Todo',
            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
          ),
        ].divide(const SizedBox(height: 8.0)),
      ),
    );
  }

  Widget _buildUploadButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        String uploadedFileUrl = '';
        {
        final selectedMedia = await selectMedia(isVideo: false, mediaSource: MediaSource.photoGallery, multiImage: false,);
        if (selectedMedia != null && selectedMedia.every((m) => validateFileFormat(m.storagePath, context))) {
          if (!context.mounted) return;
          showUploadMessage(context, 'Uploading file...', showLoading: true,);
          var downloadUrls = <String>[];
          try { downloadUrls = await uploadSupabaseStorageFiles(bucketName: 'media', selectedFiles: selectedMedia,); } finally { if (context.mounted) ScaffoldMessenger.of(context).hideCurrentSnackBar(); }
          if (downloadUrls.length == selectedMedia.length) { uploadedFileUrl = downloadUrls.first; safeSetState(() => uploadedFileUrls['uploadedFileUrl'] = uploadedFileUrl); if (!context.mounted) return; showUploadMessage(context, 'Success!',); } else { if (!context.mounted) return; showUploadMessage(context, 'Failed to upload data',); return; }
        }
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
      child: Text('Upload', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }

  Widget _buildAccountButton(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        await authManager.updateEmail(email: 'new@example.com', context: context,);
        safeSetState(() {});
        if (!context.mounted) return;
        await authManager.updatePassword(newPassword: 'new-password', context: context,);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Account', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _RowsButton extends StatelessWidget {
  const _RowsButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        // ignore: unused_local_variable
        final insertedRow = await TodosTable().insert({'title': 'From FullApp', 'completed': false});
        await TodosTable().update(data: {'completed': true}, matchingRows: (rows) => rows.eqOrNull('id', 1),);
        // ignore: unused_local_variable
        final rows = await TodosTable().queryRows(queryFn: (q) => q.gtOrNull('id', 0), limit: 5,);
        await TodosTable().delete(matchingRows: (rows) => rows.eqOrNull('id', 2),);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Rows', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

class _FunctionsButton extends StatelessWidget {
  const _FunctionsButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        // ignore: unused_local_variable
        final sum = await SupaFlow.client.rpc(
          'add_numbers',
          params: {
            'a': 2,
            'b': 3,
          },
        );
        final greetingResponse = await Supabase.instance.client.functions.invoke(
          'greet',
          body: {
            'name': 'Ada',
          },
        );
        // ignore: unused_local_variable
        final greeting = greetingResponse.data as String?;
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

class _LogOutButton extends StatelessWidget {
  const _LogOutButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 40.0, child: FullButton(
      onPressed: () async {
        await authManager.signOut();
        if (!context.mounted) return;
        context.goNamed(LoginPage.routeName);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: context.appColors.primary,
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
      ),
      loadingColor: const Color(0xFFFFFFFF),
      child: Text('Log Out', style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
  }
}

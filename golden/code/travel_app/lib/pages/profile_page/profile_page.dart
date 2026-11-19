import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class ProfilePage extends StatelessWidget {
  const ProfilePage({super.key});


  static String routeName = 'ProfilePage';
  static String routePath = '/profilePage';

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
          title: Text('ProfilePage', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(16.0, 24.0, 16.0, 16.0), child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Container(width: 96.0, height: 96.0, clipBehavior: Clip.antiAlias, decoration: const BoxDecoration(shape: BoxShape.circle),
                child: Image.network('https://picsum.photos/seed/5/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
              ),
              Text('Alex Doe',
                style: context.appTextStyles.headlineSmall.override(color: context.appColors.primaryText),
              ),
              Text('alex@example.com',
                style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
              ),
              Divider(height: 2.0, thickness: 1.0, color: context.appColors.alternate),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Edit profile', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                subtitle: Text('Name, photo and bio', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                trailing: Icon(Icons.person, color: context.appColors.primaryText, size: 24.0),
                tileColor: context.appColors.secondaryBackground,
                dense: false,
                contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Notifications', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                subtitle: Text('Choose what you hear about', style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText)),
                trailing: Icon(Icons.notifications, color: context.appColors.primaryText, size: 24.0),
                tileColor: context.appColors.secondaryBackground,
                dense: false,
                contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
              Material(color: Colors.transparent, child: ListTile(
                title: Text('Log out', style: context.appTextStyles.titleLarge.override(color: context.appColors.primaryText)),
                trailing: Icon(Icons.logout, color: context.appColors.primaryText, size: 24.0),
                tileColor: context.appColors.secondaryBackground,
                dense: false,
                contentPadding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 12.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
              )),
            ].divide(const SizedBox(height: 12.0)),
          ),
        ),
        ),
      ),
    );
  }
}

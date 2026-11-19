import '/core/app_theme.dart';
import '/core/util.dart';
import 'package:flutter/material.dart';

class SavedPage extends StatelessWidget {
  const SavedPage({super.key});


  static String routeName = 'SavedPage';
  static String routePath = '/savedPage';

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
          title: Text('SavedPage', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: false,
          elevation: 2.0,
        ),
        body: SafeArea(
          top: true,
          child:
        Padding(padding: const EdgeInsets.all(16.0), child:
          ListView(
            padding: EdgeInsets.zero,
            primary: false,
            shrinkWrap: true,
            scrollDirection: Axis.vertical,
            children: <Widget>[
              const _Item1Card(),
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/1/600',
                width: 64.0,
                height: 64.0,
                fit: BoxFit.cover,
              )),
              const _Item2Card(),
              const _Item3Card(),
              const _Item4Card(),
              const _Item5Card(),
            ].divide(const SizedBox(height: 12.0)),
          ),
        ),
        ),
      ),
    );
  }
}

class _Item1Card extends StatelessWidget {
  const _Item1Card();

  @override
  Widget build(BuildContext context) {
    return Card(
      clipBehavior: Clip.antiAliasWithSaveLayer,
      color: context.appColors.secondaryBackground,
      elevation: 2.0,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      child:
        Padding(padding: const EdgeInsets.all(12.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Expanded(flex: 1, child:
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text('Item 1',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                      Text('A short description',
                        style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                      ),
                    ].divide(const SizedBox(height: 4.0)),
                  ),
                ),
              ),
              Icon(Icons.chevron_right, color: context.appColors.secondaryText, size: 24.0),
            ],
          ),
        ),
    );
  }
}

class _Item2Card extends StatelessWidget {
  const _Item2Card();

  @override
  Widget build(BuildContext context) {
    return Card(
      clipBehavior: Clip.antiAliasWithSaveLayer,
      color: context.appColors.secondaryBackground,
      elevation: 2.0,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      child:
        Padding(padding: const EdgeInsets.all(12.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/2/600',
                width: 64.0,
                height: 64.0,
                fit: BoxFit.cover,
              )),
              Expanded(flex: 1, child:
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text('Item 2',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                      Text('A short description',
                        style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                      ),
                    ].divide(const SizedBox(height: 4.0)),
                  ),
                ),
              ),
              Icon(Icons.chevron_right, color: context.appColors.secondaryText, size: 24.0),
            ],
          ),
        ),
    );
  }
}

class _Item3Card extends StatelessWidget {
  const _Item3Card();

  @override
  Widget build(BuildContext context) {
    return Card(
      clipBehavior: Clip.antiAliasWithSaveLayer,
      color: context.appColors.secondaryBackground,
      elevation: 2.0,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      child:
        Padding(padding: const EdgeInsets.all(12.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/3/600',
                width: 64.0,
                height: 64.0,
                fit: BoxFit.cover,
              )),
              Expanded(flex: 1, child:
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text('Item 3',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                      Text('A short description',
                        style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                      ),
                    ].divide(const SizedBox(height: 4.0)),
                  ),
                ),
              ),
              Icon(Icons.chevron_right, color: context.appColors.secondaryText, size: 24.0),
            ],
          ),
        ),
    );
  }
}

class _Item4Card extends StatelessWidget {
  const _Item4Card();

  @override
  Widget build(BuildContext context) {
    return Card(
      clipBehavior: Clip.antiAliasWithSaveLayer,
      color: context.appColors.secondaryBackground,
      elevation: 2.0,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      child:
        Padding(padding: const EdgeInsets.all(12.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/4/600',
                width: 64.0,
                height: 64.0,
                fit: BoxFit.cover,
              )),
              Expanded(flex: 1, child:
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text('Item 4',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                      Text('A short description',
                        style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                      ),
                    ].divide(const SizedBox(height: 4.0)),
                  ),
                ),
              ),
              Icon(Icons.chevron_right, color: context.appColors.secondaryText, size: 24.0),
            ],
          ),
        ),
    );
  }
}

class _Item5Card extends StatelessWidget {
  const _Item5Card();

  @override
  Widget build(BuildContext context) {
    return Card(
      clipBehavior: Clip.antiAliasWithSaveLayer,
      color: context.appColors.secondaryBackground,
      elevation: 2.0,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12.0)),
      child:
        Padding(padding: const EdgeInsets.all(12.0), child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              ClipRRect(borderRadius: BorderRadius.circular(8.0), child: Image.network('https://picsum.photos/seed/5/600',
                width: 64.0,
                height: 64.0,
                fit: BoxFit.cover,
              )),
              Expanded(flex: 1, child:
                Padding(padding: const EdgeInsetsDirectional.fromSTEB(12.0, 0.0, 0.0, 0.0), child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text('Item 5',
                        style: context.appTextStyles.titleMedium.override(color: context.appColors.primaryText),
                      ),
                      Text('A short description',
                        style: context.appTextStyles.labelMedium.override(color: context.appColors.secondaryText),
                      ),
                    ].divide(const SizedBox(height: 4.0)),
                  ),
                ),
              ),
              Icon(Icons.chevron_right, color: context.appColors.secondaryText, size: 24.0),
            ],
          ),
        ),
    );
  }
}

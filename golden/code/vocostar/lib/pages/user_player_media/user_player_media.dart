import '/core/app_theme.dart';
import '/core/util.dart';
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/header_widget.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import '/core/widgets/full_animated_widget.dart';

class UserPlayerMedia extends StatefulWidget {
  const UserPlayerMedia({super.key, this.nameV, this.vocalID, this.imageV, this.mediaID, this.imageUrl, this.mediaType, this.mediaIndex});
  final String? nameV;
  final String? vocalID;
  final String? imageV;
  final String? mediaID;
  final String? imageUrl;
  final String? mediaType;
  final int? mediaIndex;


  static String routeName = 'UserPlayerMedia';
  static String routePath = '/userPlayerMedia';

  @override
  State<UserPlayerMedia> createState() => _UserPlayerMediaState();
}

class _UserPlayerMediaState extends State<UserPlayerMedia> {
  final Map<String, PageController> _pageControllers = {};

  @override
  void dispose() {
    for (final controller in _pageControllers.values) { controller.dispose(); }
    super.dispose();
  }
  List<dynamic> userListVocal = <dynamic>[];
  int mediaindex = 0;
  bool player = false;
  double progressUpdate = 0.0;
  String timePosition = '';
  String timeTotal = '';
  String currentMediaName = '';
  String currentMediaImage = 'false';
  String currentMedia = '';
  dynamic selectMedia = null;

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: const Color(0xFF010000),
        appBar: PreferredSize(preferredSize: const Size.fromHeight(0.0), child: AppBar(
          backgroundColor: const Color(0xFF000000),
          automaticallyImplyLeading: false,
          title: Text('', style: context.appTextStyles.headlineMedium.override(color: const Color(0xFFFFFFFF), fontSize: 22.0)),
          actions: const [],
          centerTitle: true,
          elevation: 4.0,
          toolbarHeight: 0.0,
        )),
        body: SafeArea(
          top: true,
          child:
        Container(
          width: MediaQuery.sizeOf(context).width * 1.00,
          height: MediaQuery.sizeOf(context).height * 1.00,
          decoration: const BoxDecoration(
            color: Color(0xFF000000),
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Stack(
              alignment: const AlignmentDirectional(-1.0, -1.0),
              children: <Widget>[
                _buildMediaplayerswap(context),
                Container(
                  width: MediaQuery.sizeOf(context).width * 1.00,
                  height: 60.0,
                  decoration: const BoxDecoration(
                    color: Colors.transparent,
                  ),
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  child:
                    const HeaderWidget(clean: false, menuVIew: false),
                ),
                const _NameColumn(),
              ],
            ),
        ),
        ),
      ),
    );
  }

  Widget _buildMediaplayerswap(BuildContext context) {
    return SizedBox(
      width: MediaQuery.sizeOf(context).width * 1.00,
      height: MediaQuery.sizeOf(context).height * 1.00,
      child: Stack(
        children: [
          PageView(
            controller: _pageControllers['304'] ??= PageController(initialPage: 0),
            scrollDirection: Axis.horizontal,
            children:
              (() {
                final items304 = (((() { final dynamic v_userListVocal = userListVocal; return (v_userListVocal); })()) as List? ?? const []);
                return List<Widget>.generate(items304.length, (userVocalIndex) {
                  // ignore: unused_local_variable
                  final userVocal = items304[userVocalIndex];
                  return [
                    SizedBox(
                      width: MediaQuery.sizeOf(context).width * 1.00,
                      height: MediaQuery.sizeOf(context).height * 1.00,
                      child:
                        Stack(
                          alignment: const AlignmentDirectional(-1.0, -1.0),
                          children: <Widget>[
                            Align(alignment: const AlignmentDirectional(0.0, 0.0), child:
                              SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, child:
                                custom_widgets.AppMediaPlayer(width: MediaQuery.sizeOf(context).width * 1.00, height: MediaQuery.sizeOf(context).height * 1.00, path: '', isVideo: false, image: '', autoPlay: true, looping: true, player: false,
                                  onPlayStateChanged: null,
                                  onProgressUpdate: null,
                                  onPositionUpdate: null,
                                  onTotalUpdate: null,
                                ),
                              ),
                            ),
                          ],
                        ),
                    ),
                  ].first;
                });
              })(),
          ),
        ],
      ),
    );
  }
}

class _NameColumn extends StatelessWidget {
  const _NameColumn();

  @override
  Widget build(BuildContext context) {
    return FullAnimatedWidget(id: '331', effects: const [<String, dynamic>{'effect': 'Fade', 'trigger': 0, 'curve': 'Ease In Out', 'duration': 600.0, 'delay': 0.0, 'originalUnits': true, 'begin': 0.0, 'end': 1.0}], options: (jsonDecode('[{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true},{"looping":false,"reverse":false,"hide_before":false,"apply_same":false,"apply_initial":true}]') as List), child:
      Padding(padding: const EdgeInsetsDirectional.fromSTEB(20.0, 0.0, 20.0, 0.0), child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.end,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const _NameRow(),
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Expanded(flex: 1, child:
                  Container(
                    height: 5.0,
                    decoration: const BoxDecoration(
                      color: Colors.transparent,
                    ),
                    alignment: const AlignmentDirectional(-1.0, -1.0),
                    child:
                      SizedBox(width: MediaQuery.sizeOf(context).width * 1.00, height: 5.0, child:
                        custom_widgets.AppBarProgress(width: MediaQuery.sizeOf(context).width * 1.00, height: 5.0, progressColor: const Color(0x00000000), backgroundColor: const Color(0x00000000), value: 0.0),
                      ),
                  ),
                ),
              ],
            ),
            Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 5.0, 0.0, 0.0), child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.position,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF)),
                  ),
                  Text(AppLocalizations.of(context)!.timeTotal,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF)),
                  ),
                ],
              ),
            ),
            const _Playstop(),
          ].addToEnd(const SizedBox(height: 20.0)),
        ),
      ),
    );
  }
}

class _NameRow extends StatelessWidget {
  const _NameRow();

  @override
  Widget build(BuildContext context) {
    return Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
      Row(
        mainAxisSize: MainAxisSize.max,
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        crossAxisAlignment: CrossAxisAlignment.end,
        children: <Widget>[
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.name2,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFFFFFFFF), fontSize: 20.0, fontWeight: FontWeight.w600),
              ),
            ],
          ),
          SizedBox(
            height: 80.0,
            child:
              Stack(
                alignment: const AlignmentDirectional(0.0, 1.0),
                children: <Widget>[
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 0.0, 0.0, 10.0), child:
                    Container(width: 70.0, height: 70.0, clipBehavior: Clip.antiAlias, decoration: const BoxDecoration(shape: BoxShape.circle),
                      child: Image.network('https://picsum.photos/seed/1/600', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
                    ),
                  ),
                  Container(
                    width: 20.0,
                    height: 20.0,
                    decoration: BoxDecoration(
                      color: const Color(0xFF000000),
                      borderRadius: BorderRadius.circular(20.0),
                    ),
                  ),
                  Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 0.0), child:
                    Icon(FontAwesomeIcons.plusCircle.data, color: context.appColors.primary, size: 24.0),
                  ),
                ],
              ),
          ),
        ],
      ),
    );
  }
}

class _Playstop extends StatelessWidget {
  const _Playstop();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        const Icon(Icons.delete, color: Color(0xFFFFFFFF), size: 26.0),
        const Icon(Icons.skip_previous_rounded, color: Color(0xFFFFFFFF), size: 40.0),
        [
          Material(
            color: const Color(0xFFFFFFFF),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(50.0)),
            clipBehavior: Clip.antiAlias,
            child: InkWell(
              onTap: () async {
              },
              child: SizedBox(width: 60.0, height: 60.0, child: Center(child: Icon(Icons.stop_sharp, color: context.appColors.alternate, size: 40.0))),
            ),
          ),
          Material(
            color: const Color(0xFFFFFFFF),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(50.0)),
            clipBehavior: Clip.antiAlias,
            child: InkWell(
              onTap: () async {
              },
              child: SizedBox(width: 60.0, height: 60.0, child: Center(child: Icon(Icons.play_arrow, color: context.appColors.alternate, size: 40.0))),
            ),
          ),
        ][0],
        const Icon(Icons.skip_next_rounded, color: Color(0xFFFFFFFF), size: 40.0),
        const Icon(Icons.share, color: Color(0xFFFFFFFF), size: 26.0),
      ].divide(const SizedBox(width: 40.0)),
    );
  }
}

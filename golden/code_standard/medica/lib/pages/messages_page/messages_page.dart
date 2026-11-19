import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/custom_code/functions/index.dart' as functions;
import '/custom_code/widgets/index.dart' as custom_widgets;
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/appointments_page/appointments_page.dart';
import '/pages/health_record_page/health_record_page.dart';
import '/pages/profile_page/profile_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

/// Messagerie
class MessagesPage extends StatefulWidget {
  const MessagesPage({super.key});


  static String routeName = 'MessagesPage';
  static String routePath = '/messages';

  @override
  State<MessagesPage> createState() => _MessagesPageState();
}

class _MessagesPageState extends State<MessagesPage> {
  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        backgroundColor: const Color(0xFFF6F8F7),
        body: SafeArea(
          top: true,
          child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
            Container(
              width: 226.0,
              height: double.infinity,
              decoration: const BoxDecoration(
                color: Color(0xFFFFFFFF),
                border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
              ),
              padding: const EdgeInsets.all(18.0),
              alignment: const AlignmentDirectional(-1.0, -1.0),
              child:
                const _VotreEspaceColumn(),
            ),
            Expanded(flex: 1, child:
              _buildMonEspaceSanteColumn(context),
            ),
          ],
        ),
        ),
      ),
    );
  }

  Widget _buildMonEspaceSanteColumn(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Container(
          height: 77.0,
          decoration: const BoxDecoration(
            color: Color(0xFFFFFFFF),
            border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          padding: const EdgeInsetsDirectional.fromSTEB(24.0, 16.0, 24.0, 16.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            const _MonEspaceSanteRow(),
        ),
        Expanded(flex: 1, child:
          _buildGardonsLeContactListView(context),
        ),
        if (responsiveVisibility(context: context, phone: true, tablet: true, tabletLandscape: false, desktop: false))
        Container(
          decoration: const BoxDecoration(
            color: Color(0xFFFFFFFF),
            border: Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          padding: const EdgeInsets.all(8.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            const _AccueilRow(),
        ),
      ],
    );
  }

  Widget _buildGardonsLeContactListView(BuildContext context) {
    return ListView(
      padding: EdgeInsets.zero,
      primary: false,
      shrinkWrap: true,
      scrollDirection: Axis.vertical,
      children: <Widget>[
        Container(
          width: double.infinity,
          decoration: const BoxDecoration(
            color: Color(0xFFF6F8F7),
          ),
          padding: const EdgeInsets.all(28.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                const _GardonsLeContactColumn(),
                Container(
                  decoration: BoxDecoration(
                    color: const Color(0xFFFFFFFF),
                    borderRadius: BorderRadius.circular(16.0),
                    border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
                  ),
                  padding: const EdgeInsets.all(26.0),
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  child:
                    _buildCabinetDuDrColumn(context),
                ),
                const _UneUrgenceNeContainer(),
                Container(
                  height: 6.0,
                  decoration: const BoxDecoration(
                    color: Colors.transparent,
                  ),
                ),
                const DemoNotice(),
              ].divide(const SizedBox(height: 24.0)),
            ),
        ),
      ],
    );
  }

  Widget _buildCabinetDuDrColumn(BuildContext context) {
    final messageSent = context.select<AppState, bool>((s) => s.messageSent);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        const _CabinetDuDrRow(),
        const Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
        Text(AppLocalizations.of(context)!.aujourdHui0915,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
        ),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFF6F8F7),
            borderRadius: BorderRadius.circular(14.0),
          ),
          padding: const EdgeInsets.all(20.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Text(AppLocalizations.of(context)!.secretariatMedical,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
                ),
                Text(AppLocalizations.of(context)!.bonjourCamilleVotreRendez,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 14.0),
                ),
              ].divide(const SizedBox(height: 10.0)),
            ),
        ),
        if (messageSent)
        const _VousMessageEnregistreContainer(),
        Container(
          height: 20.0,
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
        ),
        const SizedBox(width: double.infinity, height: 52.0, child:
          custom_widgets.DemoField(width: double.infinity, height: 52.0, field: 'messageDraft', hint: 'Écrire un message…'),
        ),
        _buildAucunMessageNRow(context),
      ].divide(const SizedBox(height: 22.0)),
    );
  }

  Widget _buildAucunMessageNRow(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Expanded(flex: 1, child:
          Text(AppLocalizations.of(context)!.aucunMessageNEst,
            style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
          ),
        ),
        SizedBox(height: 44.0, child: ElevatedButton.icon(
          onPressed: () async {
            final appState = context.read<AppState>();
            if (appState.messageDraft == '') {
              ScaffoldMessenger.of(context).hideCurrentSnackBar();
              ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(content: Text(AppLocalizations.of(context)!.ecrivezUnMessageAvant), duration: const Duration(milliseconds: 3000)),
              );
            } else {
              appState.sentMessage = functions.identityValue(appState.messageDraft);
              safeSetState(() {});
              appState.messageSent = true;
              safeSetState(() {});
              ScaffoldMessenger.of(context).hideCurrentSnackBar();
              ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(content: Text(AppLocalizations.of(context)!.messageEnregistreLocalementAucun), duration: const Duration(milliseconds: 3000)),
              );
            }
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          icon: const Icon(Icons.send_rounded, size: 24.0),
          label: Text(AppLocalizations.of(context)!.enregistrer, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
      ].divide(const SizedBox(width: 12.0)),
    );
  }
}

class _VotreEspaceColumn extends StatelessWidget {
  const _VotreEspaceColumn();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Container(
          decoration: const BoxDecoration(
            color: Color(0xFFFFFFFF),
          ),
          padding: const EdgeInsets.all(10.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            const MedicaBrand(),
        ),
        Container(
          height: 19.0,
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
        ),
        Padding(padding: const EdgeInsetsDirectional.fromSTEB(14.0, 0.0, 0.0, 5.0), child:
          Text(AppLocalizations.of(context)!.votreEspace,
            style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 9.0, fontWeight: FontWeight.w600),
          ),
        ),
        const _AccueilColumn(),
        const Spacer(flex: 1),
        const PatientHelp(),
        Container(
          height: 6.0,
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
        ),
        const _MonProfilContainer(),
        const Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
        const _PrenezSoinDeRow(),
      ].divide(const SizedBox(height: 10.0)),
    );
  }
}

class _AccueilColumn extends StatelessWidget {
  const _AccueilColumn();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        const _AccueilContainer2(),
        const _TrouverUnMedecinContainer(),
        const _MesRendezVousContainer(),
        InkWell(
          onTap: () async {
            context.pushNamed(HealthRecordPage.routeName);
          },
          child:
          Container(
            decoration: BoxDecoration(
              color: const Color(0xFFFFFFFF),
              borderRadius: BorderRadius.circular(9.0),
            ),
            padding: const EdgeInsets.all(13.0),
            alignment: const AlignmentDirectional(-1.0, -1.0),
            child:
              Row(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: <Widget>[
                  const Icon(Icons.folder_outlined, color: Color(0xFF7B8882), size: 20.0),
                  Expanded(flex: 1, child:
                    Text(AppLocalizations.of(context)!.dossierMedical,
                      style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF68786F), fontSize: 13.0),
                    ),
                  ),
                ].divide(const SizedBox(width: 12.0)),
              ),
          ),
        ),
        const _MessagesContainer(),
      ].divide(const SizedBox(height: 7.0)),
    );
  }
}

class _AccueilContainer2 extends StatelessWidget {
  const _AccueilContainer2();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(HomePage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(13.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.space_dashboard_outlined, color: Color(0xFF7B8882), size: 20.0),
              Expanded(flex: 1, child:
                Text(AppLocalizations.of(context)!.accueil,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF68786F), fontSize: 13.0),
                ),
              ),
            ].divide(const SizedBox(width: 12.0)),
          ),
      ),
    );
  }
}

class _TrouverUnMedecinContainer extends StatelessWidget {
  const _TrouverUnMedecinContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(DoctorsPage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(13.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.search_rounded, color: Color(0xFF7B8882), size: 20.0),
              Expanded(flex: 1, child:
                Text(AppLocalizations.of(context)!.trouverUnMedecin,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF68786F), fontSize: 13.0),
                ),
              ),
            ].divide(const SizedBox(width: 12.0)),
          ),
      ),
    );
  }
}

class _MesRendezVousContainer extends StatelessWidget {
  const _MesRendezVousContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(AppointmentsPage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(13.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.calendar_today_outlined, color: Color(0xFF7B8882), size: 20.0),
              Expanded(flex: 1, child:
                Text(AppLocalizations.of(context)!.mesRendezVous,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF68786F), fontSize: 13.0),
                ),
              ),
            ].divide(const SizedBox(width: 12.0)),
          ),
      ),
    );
  }
}

class _MessagesContainer extends StatelessWidget {
  const _MessagesContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(MessagesPage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFE4F1E9),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(13.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.chat_bubble_outline_rounded, color: Color(0xFF245C49), size: 20.0),
              Expanded(flex: 1, child:
                Text(AppLocalizations.of(context)!.messages,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
                ),
              ),
              Container(
                decoration: BoxDecoration(
                  color: const Color(0xFFE4F1E9),
                  borderRadius: BorderRadius.circular(5.0),
                ),
                padding: const EdgeInsets.all(4.0),
                alignment: const AlignmentDirectional(-1.0, -1.0),
                child:
                  Text(AppLocalizations.of(context)!.text1,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 10.0, fontWeight: FontWeight.w600),
                  ),
              ),
            ].divide(const SizedBox(width: 12.0)),
          ),
      ),
    );
  }
}

class _MonProfilContainer extends StatelessWidget {
  const _MonProfilContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(ProfilePage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(16.0),
        ),
        padding: const EdgeInsets.all(13.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Row(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.settings_outlined, color: Color(0xFF7B8882), size: 20.0),
              Text(AppLocalizations.of(context)!.monProfil,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 13.0),
              ),
            ].divide(const SizedBox(width: 12.0)),
          ),
      ),
    );
  }
}

class _PrenezSoinDeRow extends StatelessWidget {
  const _PrenezSoinDeRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 28.0,
          height: 28.0,
          decoration: BoxDecoration(
            color: const Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(12.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.favorite_border_rounded, color: Color(0xFF245C49), size: 22.0),
        ),
        Text(AppLocalizations.of(context)!.prenezSoinDeVous,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 10.0),
        ),
      ].divide(const SizedBox(width: 7.0)),
    );
  }
}

class _MonEspaceSanteRow extends StatelessWidget {
  const _MonEspaceSanteRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Text(AppLocalizations.of(context)!.monEspaceSante,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 13.0),
        ),
        const Spacer(flex: 1),
        if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
        const _ParisFranceContainer(),
        Material(
          color: const Color(0xFFF6F8F7),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: () async {
              await showDialog(
                context: context,
                builder: (alertDialogContext) => AlertDialog(
                  title: Text(AppLocalizations.of(context)!.vosNotifications),
                  content: Text(AppLocalizations.of(context)!.retrouvezLeDetailDe),
                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))],
                ),
              );
            },
            child: const SizedBox(width: 36.0, height: 36.0, child: Center(child: Icon(Icons.notifications_none_rounded, color: Color(0xFF203D32), size: 22.0))),
          ),
        ),
        if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
        InkWell(
          onTap: () async {
            context.pushNamed(ProfilePage.routeName);
          },
          child:
          Container(
            decoration: BoxDecoration(
              color: const Color(0xFFFFFFFF),
              borderRadius: BorderRadius.circular(16.0),
            ),
            alignment: const AlignmentDirectional(-1.0, -1.0),
            child:
              const PatientIdentity(),
          ),
        ),
      ].divide(const SizedBox(width: 18.0)),
    );
  }
}

class _ParisFranceContainer extends StatelessWidget {
  const _ParisFranceContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFFFFFFF),
        borderRadius: BorderRadius.circular(16.0),
      ),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
            Text(AppLocalizations.of(context)!.parisFrance,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
            ),
          ].divide(const SizedBox(width: 6.0)),
        ),
    );
  }
}

class _GardonsLeContactColumn extends StatelessWidget {
  const _GardonsLeContactColumn();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.gardonsLeContact,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.maMessagerie,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.lesEchangesAvecVotre,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 13.0),
                  ),
                ].divide(const SizedBox(height: 7.0)),
              ),
            ),
          ].divide(const SizedBox(width: 16.0)),
        ),
        Container(
          height: 5.0,
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
        ),
      ],
    );
  }
}

class _CabinetDuDrRow extends StatelessWidget {
  const _CabinetDuDrRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(width: 46.0, height: 46.0, clipBehavior: Clip.antiAlias, decoration: const BoxDecoration(shape: BoxShape.circle),
          child: Image.asset('assets/images/doctor_lea_1d7c830b55cbb775_35dd1506b5d2d7ff.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.cabinetDuDrLea,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 16.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.conversationDeDemonstration,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
              ),
            ].divide(const SizedBox(height: 5.0)),
          ),
        ),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(7.0),
          ),
          padding: const EdgeInsets.all(7.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Text(AppLocalizations.of(context)!.cabinetMedical,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
        ),
      ].divide(const SizedBox(width: 12.0)),
    );
  }
}

class _VousMessageEnregistreContainer extends StatelessWidget {
  const _VousMessageEnregistreContainer();

  @override
  Widget build(BuildContext context) {
    final sentMessage = context.select<AppState, String>((s) => s.sentMessage);

    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFE4F1E9),
        borderRadius: BorderRadius.circular(14.0),
      ),
      padding: const EdgeInsets.all(20.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(AppLocalizations.of(context)!.vousMessageEnregistre,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
            Text(AppLocalizations.of(context)!.sentMessage(sentMessage.toString()),
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 14.0),
            ),
            Text(AppLocalizations.of(context)!.nonEnvoyeDemonstrationLocale,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 10.0),
            ),
          ].divide(const SizedBox(height: 8.0)),
        ),
    );
  }
}

class _UneUrgenceNeContainer extends StatelessWidget {
  const _UneUrgenceNeContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFF1EEE5),
        borderRadius: BorderRadius.circular(14.0),
      ),
      padding: const EdgeInsets.all(22.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const Icon(Icons.info_outline_rounded, color: Color(0xFF245C49), size: 21.0),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.uneUrgenceNeDoit,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.cetteMessagerieNEst,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
                  ),
                ].divide(const SizedBox(height: 7.0)),
              ),
            ),
          ].divide(const SizedBox(width: 14.0)),
        ),
    );
  }
}

class _AccueilRow extends StatelessWidget {
  const _AccueilRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        const Expanded(flex: 1, child:
          _AccueilContainer(),
        ),
        const Expanded(flex: 1, child:
          _MedecinsContainer(),
        ),
        const Expanded(flex: 1, child:
          _RdvContainer(),
        ),
        const Expanded(flex: 1, child:
          _DossierContainer(),
        ),
        Expanded(flex: 1, child:
          InkWell(
            onTap: () async {
              context.pushNamed(ProfilePage.routeName);
            },
            child:
            Container(
              decoration: BoxDecoration(
                color: const Color(0xFFFFFFFF),
                borderRadius: BorderRadius.circular(9.0),
              ),
              padding: const EdgeInsets.all(8.0),
              alignment: const AlignmentDirectional(-1.0, -1.0),
              child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.center,
                  children: <Widget>[
                    const Icon(Icons.person_outline_rounded, color: Color(0xFF7B8882), size: 20.0),
                    Text(AppLocalizations.of(context)!.profil,
                      style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 9.0),
                    ),
                  ].divide(const SizedBox(height: 4.0)),
                ),
            ),
          ),
        ),
      ].divide(const SizedBox(width: 4.0)),
    );
  }
}

class _AccueilContainer extends StatelessWidget {
  const _AccueilContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(HomePage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(8.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.home_outlined, color: Color(0xFF7B8882), size: 20.0),
              Text(AppLocalizations.of(context)!.accueil,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 9.0),
              ),
            ].divide(const SizedBox(height: 4.0)),
          ),
      ),
    );
  }
}

class _MedecinsContainer extends StatelessWidget {
  const _MedecinsContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(DoctorsPage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(8.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.search_rounded, color: Color(0xFF7B8882), size: 20.0),
              Text(AppLocalizations.of(context)!.medecins,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 9.0),
              ),
            ].divide(const SizedBox(height: 4.0)),
          ),
      ),
    );
  }
}

class _RdvContainer extends StatelessWidget {
  const _RdvContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(AppointmentsPage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(8.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.calendar_today_outlined, color: Color(0xFF7B8882), size: 20.0),
              Text(AppLocalizations.of(context)!.rdv,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 9.0),
              ),
            ].divide(const SizedBox(height: 4.0)),
          ),
      ),
    );
  }
}

class _DossierContainer extends StatelessWidget {
  const _DossierContainer();

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: () async {
        context.pushNamed(HealthRecordPage.routeName);
      },
      child:
      Container(
        decoration: BoxDecoration(
          color: const Color(0xFFFFFFFF),
          borderRadius: BorderRadius.circular(9.0),
        ),
        padding: const EdgeInsets.all(8.0),
        alignment: const AlignmentDirectional(-1.0, -1.0),
        child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: <Widget>[
              const Icon(Icons.folder_outlined, color: Color(0xFF7B8882), size: 20.0),
              Text(AppLocalizations.of(context)!.dossier,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 9.0),
              ),
            ].divide(const SizedBox(height: 4.0)),
          ),
      ),
    );
  }
}

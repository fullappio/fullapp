import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/appointments_page/appointments_page.dart';
import '/pages/messages_page/messages_page.dart';
import '/pages/profile_page/profile_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

/// Dossier médical
class HealthRecordPage extends StatelessWidget {
  const HealthRecordPage({super.key});


  static String routeName = 'HealthRecordPage';
  static String routePath = '/dossier';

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
            const Expanded(flex: 1, child:
              _MonEspaceSanteColumn(),
            ),
          ],
        ),
        ),
      ),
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
        const _MonProfilContainer2(),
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
                  const Icon(Icons.folder_outlined, color: Color(0xFF245C49), size: 20.0),
                  Expanded(flex: 1, child:
                    Text(AppLocalizations.of(context)!.dossierMedical,
                      style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
              const Icon(Icons.chat_bubble_outline_rounded, color: Color(0xFF7B8882), size: 20.0),
              Expanded(flex: 1, child:
                Text(AppLocalizations.of(context)!.messages,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF68786F), fontSize: 13.0),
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

class _MonProfilContainer2 extends StatelessWidget {
  const _MonProfilContainer2();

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

class _MonEspaceSanteColumn extends StatelessWidget {
  const _MonEspaceSanteColumn();

  @override
  Widget build(BuildContext context) {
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
          ListView(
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
                  const _VotreSanteEnColumn2(),
              ),
            ],
          ),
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

class _VotreSanteEnColumn2 extends StatelessWidget {
  const _VotreSanteEnColumn2();

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        const _VotreSanteEnColumn(),
        const _MonProfilContainer(),
        const _InformationsDeSanteContainer(),
        const _MesDocumentsRow(),
        const _BilanBiologiqueContainer(),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFFFFFFF),
            borderRadius: BorderRadius.circular(14.0),
            border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          padding: const EdgeInsets.all(21.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            const _OrdonnanceDeSuiviRow(),
        ),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFFFFFFF),
            borderRadius: BorderRadius.circular(14.0),
            border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          padding: const EdgeInsets.all(21.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            const _CompteRenduDeRow(),
        ),
        const _VousGardezLeContainer(),
        Container(
          height: 6.0,
          decoration: const BoxDecoration(
            color: Colors.transparent,
          ),
        ),
        const DemoNotice(),
      ].divide(const SizedBox(height: 24.0)),
    );
  }
}

class _VotreSanteEnColumn extends StatelessWidget {
  const _VotreSanteEnColumn();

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
                  Text(AppLocalizations.of(context)!.votreSanteEnUn,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.monDossierMedical,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.vosInformationsEtVos,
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

class _MonProfilContainer extends StatelessWidget {
  const _MonProfilContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFFFFFFF),
        borderRadius: BorderRadius.circular(16.0),
        border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
      ),
      padding: const EdgeInsets.all(24.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        const _MonProfilRow(),
    );
  }
}

class _MonProfilRow extends StatelessWidget {
  const _MonProfilRow();

  @override
  Widget build(BuildContext context) {
    final patientName = context.select<AppState, String>((s) => s.patientName);
    final patientBirth = context.select<AppState, String>((s) => s.patientBirth);

    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 44.0,
          height: 44.0,
          decoration: BoxDecoration(
            color: const Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(12.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.person_outline_rounded, color: Color(0xFF245C49), size: 22.0),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.patientName(patientName.toString()),
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 20.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.neELeProfil(patientBirth.toString()),
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
              ),
            ].divide(const SizedBox(height: 6.0)),
          ),
        ),
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            context.pushNamed(ProfilePage.routeName);
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.monProfil, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ].divide(const SizedBox(width: 16.0)),
    );
  }
}

class _InformationsDeSanteContainer extends StatelessWidget {
  const _InformationsDeSanteContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFFFFFFF),
        borderRadius: BorderRadius.circular(16.0),
        border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
      ),
      padding: const EdgeInsets.all(24.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(AppLocalizations.of(context)!.informationsDeSante,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
            ),
            const _GroupeSanguinNonWrap(),
            Text(AppLocalizations.of(context)!.cesInformationsSontDes,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
            ),
          ].divide(const SizedBox(height: 17.0)),
        ),
    );
  }
}

class _GroupeSanguinNonWrap extends StatelessWidget {
  const _GroupeSanguinNonWrap();

  @override
  Widget build(BuildContext context) {
    return Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
      children: <Widget>[
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFF6F8F7),
            borderRadius: BorderRadius.circular(7.0),
          ),
          padding: const EdgeInsets.all(7.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Text(AppLocalizations.of(context)!.groupeSanguinNonRenseigne,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
        ),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFF6F8F7),
            borderRadius: BorderRadius.circular(7.0),
          ),
          padding: const EdgeInsets.all(7.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Text(AppLocalizations.of(context)!.allergiesACompleter,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
        ),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFF6F8F7),
            borderRadius: BorderRadius.circular(7.0),
          ),
          padding: const EdgeInsets.all(7.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Text(AppLocalizations.of(context)!.medecinTraitantDrLea,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
        ),
      ],
    );
  }
}

class _MesDocumentsRow extends StatelessWidget {
  const _MesDocumentsRow();

  @override
  Widget build(BuildContext context) {
    return Row(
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
              Text(AppLocalizations.of(context)!.mesDocuments,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.text3DocumentsDExemple,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
              ),
            ].divide(const SizedBox(height: 5.0)),
          ),
        ),
      ].divide(const SizedBox(width: 8.0)),
    );
  }
}

class _BilanBiologiqueContainer extends StatelessWidget {
  const _BilanBiologiqueContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFFFFFFF),
        borderRadius: BorderRadius.circular(14.0),
        border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
      ),
      padding: const EdgeInsets.all(21.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        const _BilanBiologiqueRow(),
    );
  }
}

class _BilanBiologiqueRow extends StatelessWidget {
  const _BilanBiologiqueRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 44.0,
          height: 44.0,
          decoration: BoxDecoration(
            color: const Color(0xFFEFF2EA),
            borderRadius: BorderRadius.circular(12.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.science_outlined, color: Color(0xFF245C49), size: 22.0),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.bilanBiologique,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.resultatsDAnalyse22,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
              ),
            ].divide(const SizedBox(height: 7.0)),
          ),
        ),
        Material(
          color: const Color(0xFFE4F1E9),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: () async {
              await showDialog(
                context: context,
                builder: (alertDialogContext) => AlertDialog(
                  title: Text(AppLocalizations.of(context)!.bilanBiologique),
                  content: Text(AppLocalizations.of(context)!.exempleDeDocumentBilan),
                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))],
                ),
              );
            },
            child: const SizedBox(width: 38.0, height: 38.0, child: Center(child: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0))),
          ),
        ),
      ].divide(const SizedBox(width: 16.0)),
    );
  }
}

class _OrdonnanceDeSuiviRow extends StatelessWidget {
  const _OrdonnanceDeSuiviRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 44.0,
          height: 44.0,
          decoration: BoxDecoration(
            color: const Color(0xFFEFF2EA),
            borderRadius: BorderRadius.circular(12.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.description_outlined, color: Color(0xFF245C49), size: 22.0),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.ordonnanceDeSuivi,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.ordonnance22Septembre2026,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
              ),
            ].divide(const SizedBox(height: 7.0)),
          ),
        ),
        Material(
          color: const Color(0xFFE4F1E9),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: () async {
              await showDialog(
                context: context,
                builder: (alertDialogContext) => AlertDialog(
                  title: Text(AppLocalizations.of(context)!.ordonnanceDeSuivi),
                  content: Text(AppLocalizations.of(context)!.exempleDOrdonnanceCe),
                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))],
                ),
              );
            },
            child: const SizedBox(width: 38.0, height: 38.0, child: Center(child: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0))),
          ),
        ),
      ].divide(const SizedBox(width: 16.0)),
    );
  }
}

class _CompteRenduDeRow extends StatelessWidget {
  const _CompteRenduDeRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          width: 44.0,
          height: 44.0,
          decoration: BoxDecoration(
            color: const Color(0xFFEFF2EA),
            borderRadius: BorderRadius.circular(12.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.article_outlined, color: Color(0xFF245C49), size: 22.0),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.compteRenduDeConsultation,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.compteRendu22Septembre,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
              ),
            ].divide(const SizedBox(height: 7.0)),
          ),
        ),
        Material(
          color: const Color(0xFFE4F1E9),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(0.0)),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: () async {
              await showDialog(
                context: context,
                builder: (alertDialogContext) => AlertDialog(
                  title: Text(AppLocalizations.of(context)!.compteRenduDeConsultation),
                  content: Text(AppLocalizations.of(context)!.exempleDeCompteRendu),
                  actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))],
                ),
              );
            },
            child: const SizedBox(width: 38.0, height: 38.0, child: Center(child: Icon(Icons.visibility_outlined, color: Color(0xFF245C49), size: 20.0))),
          ),
        ),
      ].divide(const SizedBox(width: 16.0)),
    );
  }
}

class _VousGardezLeContainer extends StatelessWidget {
  const _VousGardezLeContainer();

  @override
  Widget build(BuildContext context) {
    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFE4F1E9),
        borderRadius: BorderRadius.circular(14.0),
      ),
      padding: const EdgeInsets.all(21.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Row(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: <Widget>[
            const Icon(Icons.lock_outline_rounded, color: Color(0xFF245C49), size: 22.0),
            Expanded(flex: 1, child:
              Column(
                mainAxisSize: MainAxisSize.max,
                mainAxisAlignment: MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Text(AppLocalizations.of(context)!.vousGardezLeControle,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.cetteDemonstrationConserveVos,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
                  ),
                ].divide(const SizedBox(height: 6.0)),
              ),
            ),
          ].divide(const SizedBox(width: 15.0)),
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
          color: const Color(0xFFE4F1E9),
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
              const Icon(Icons.folder_outlined, color: Color(0xFF245C49), size: 20.0),
              Text(AppLocalizations.of(context)!.dossier,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
              ),
            ].divide(const SizedBox(height: 4.0)),
          ),
      ),
    );
  }
}

import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/custom_code/functions/index.dart' as functions;
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/doctor_detail_page/doctor_detail_page.dart';
import '/pages/confirmation_page/confirmation_page.dart';
import '/pages/appointments_page/appointments_page.dart';
import '/pages/health_record_page/health_record_page.dart';
import '/pages/messages_page/messages_page.dart';
import '/pages/profile_page/profile_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';

/// Prendre rendez-vous
class BookingPage extends StatelessWidget {
  const BookingPage({super.key});


  static String routeName = 'BookingPage';
  static String routePath = '/reserver';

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
              const Icon(Icons.search_rounded, color: Color(0xFF245C49), size: 20.0),
              Expanded(flex: 1, child:
                Text(AppLocalizations.of(context)!.trouverUnMedecin,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
        const Expanded(flex: 1, child:
          _RetourAuProfilListView(),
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

class _RetourAuProfilListView extends StatelessWidget {
  const _RetourAuProfilListView();

  @override
  Widget build(BuildContext context) {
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
                InkWell(
                  onTap: () async {
                    context.pushNamed(DoctorDetailPage.routeName);
                  },
                  child:
                  Text(AppLocalizations.of(context)!.retourAuProfil,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
                  ),
                ),
                const _ReservationColumn(),
                const _Container2(),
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
}

class _ReservationColumn extends StatelessWidget {
  const _ReservationColumn();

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
                  Text(AppLocalizations.of(context)!.reservation,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.votreProchainRendezVous,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
                  ),
                  Text(AppLocalizations.of(context)!.choisissezLesModalitesQui,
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

class _Container2 extends StatelessWidget {
  const _Container2();

  @override
  Widget build(BuildContext context) {
    final patientName = context.select<AppState, String>((s) => s.patientName);

    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFFFFFFF),
        borderRadius: BorderRadius.circular(18.0),
        border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
      ),
      padding: const EdgeInsets.all(28.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            const _Row2(),
            const _Row3(),
            const _AuCabinetWrap(),
            const _Row4(),
            const _Mer11NovWrap(),
            const _Row5(),
            const _Wrap2(),
            const _VotreSelectionContainer(),
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                const Icon(Icons.person_outline_rounded, color: Color(0xFF245C49), size: 20.0),
                Expanded(flex: 1, child:
                  Text(AppLocalizations.of(context)!.pour(patientName.toString()),
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 14.0, fontWeight: FontWeight.w600),
                  ),
                ),
              ].divide(const SizedBox(width: 10.0)),
            ),
            Text(AppLocalizations.of(context)!.laConfirmationEnregistreCe,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
            ),
            const _ConfirmerLeRendezButton(),
          ].divide(const SizedBox(height: 23.0)),
        ),
    );
  }
}

class _Row2 extends StatelessWidget {
  const _Row2();

  @override
  Widget build(BuildContext context) {
    final selectedDoctor = context.select<AppState, String>((s) => s.selectedDoctor);
    final selectedSpecialty = context.select<AppState, String>((s) => s.selectedSpecialty);
    final selectedPrice = context.select<AppState, String>((s) => s.selectedPrice);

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
            const Icon(Icons.medical_services_outlined, color: Color(0xFF245C49), size: 22.0),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.selectedDoctor(selectedDoctor.toString()),
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 19.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.selectedSpecialtySelectedPrice(selectedPrice.toString(), selectedSpecialty.toString()),
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 13.0),
              ),
            ].divide(const SizedBox(height: 6.0)),
          ),
        ),
      ].divide(const SizedBox(width: 14.0)),
    );
  }
}

class _Row3 extends StatelessWidget {
  const _Row3();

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
              Text(AppLocalizations.of(context)!.text1LeTypeDe,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
              ),
            ].divide(const SizedBox(height: 5.0)),
          ),
        ),
      ].divide(const SizedBox(width: 8.0)),
    );
  }
}

class _AuCabinetWrap extends StatelessWidget {
  const _AuCabinetWrap();

  @override
  Widget build(BuildContext context) {
    final consultationMode = context.select<AppState, String>((s) => s.consultationMode);

    return Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
      children: <Widget>[
        const _AuCabinetColumn(),
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            if (functions.sameValue(consultationMode, 'En vidéo'))
            SizedBox(height: 44.0, child: ElevatedButton(
              onPressed: () async {
                final appState = context.read<AppState>();
                appState.consultationMode = 'En vidéo';
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF245C49),
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
              ),
              child: Text(AppLocalizations.of(context)!.enVideo, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
            if (functions.differentValue(consultationMode, 'En vidéo'))
            SizedBox(height: 44.0, child: ElevatedButton(
              onPressed: () async {
                final appState = context.read<AppState>();
                appState.consultationMode = 'En vidéo';
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFFFFFFFF),
                foregroundColor: const Color(0xFF245C49),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
              ),
              child: Text(AppLocalizations.of(context)!.enVideo, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
            )),
          ],
        ),
      ],
    );
  }
}

class _AuCabinetColumn extends StatelessWidget {
  const _AuCabinetColumn();

  @override
  Widget build(BuildContext context) {
    final consultationMode = context.select<AppState, String>((s) => s.consultationMode);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(consultationMode, 'Au cabinet'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.consultationMode = 'Au cabinet';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.auCabinet, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(consultationMode, 'Au cabinet'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.consultationMode = 'Au cabinet';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.auCabinet, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Row4 extends StatelessWidget {
  const _Row4();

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
              Text(AppLocalizations.of(context)!.text2LaDate,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
              ),
            ].divide(const SizedBox(height: 5.0)),
          ),
        ),
      ].divide(const SizedBox(width: 8.0)),
    );
  }
}

class _Mer11NovWrap extends StatelessWidget {
  const _Mer11NovWrap();

  @override
  Widget build(BuildContext context) {
    final selectedDate = context.select<AppState, String>((s) => s.selectedDate);

    return Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
      children: <Widget>[
        const _Mer11NovColumn(),
        const _Jeu12NovColumn(),
        const _Ven13NovColumn(),
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            if (functions.sameValue(selectedDate, 'Lundi 16 novembre 2026'))
            SizedBox(height: 44.0, child: ElevatedButton(
              onPressed: () async {
                final appState = context.read<AppState>();
                appState.selectedDate = 'Lundi 16 novembre 2026';
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF245C49),
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
              ),
              child: Text(AppLocalizations.of(context)!.lun16Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
            if (functions.differentValue(selectedDate, 'Lundi 16 novembre 2026'))
            SizedBox(height: 44.0, child: ElevatedButton(
              onPressed: () async {
                final appState = context.read<AppState>();
                appState.selectedDate = 'Lundi 16 novembre 2026';
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFFFFFFFF),
                foregroundColor: const Color(0xFF245C49),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
              ),
              child: Text(AppLocalizations.of(context)!.lun16Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
            )),
          ],
        ),
      ],
    );
  }
}

class _Mer11NovColumn extends StatelessWidget {
  const _Mer11NovColumn();

  @override
  Widget build(BuildContext context) {
    final selectedDate = context.select<AppState, String>((s) => s.selectedDate);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedDate, 'Mercredi 11 novembre 2026'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedDate = 'Mercredi 11 novembre 2026';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.mer11Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedDate, 'Mercredi 11 novembre 2026'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedDate = 'Mercredi 11 novembre 2026';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.mer11Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Jeu12NovColumn extends StatelessWidget {
  const _Jeu12NovColumn();

  @override
  Widget build(BuildContext context) {
    final selectedDate = context.select<AppState, String>((s) => s.selectedDate);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedDate, 'Jeudi 12 novembre 2026'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedDate = 'Jeudi 12 novembre 2026';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.jeu12Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedDate, 'Jeudi 12 novembre 2026'))
        SizedBox(width: 100.0, height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedDate = 'Jeudi 12 novembre 2026';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 5.5,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(34.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.jeu12Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Ven13NovColumn extends StatelessWidget {
  const _Ven13NovColumn();

  @override
  Widget build(BuildContext context) {
    final selectedDate = context.select<AppState, String>((s) => s.selectedDate);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedDate, 'Vendredi 13 novembre 2026'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedDate = 'Vendredi 13 novembre 2026';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.ven13Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedDate, 'Vendredi 13 novembre 2026'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedDate = 'Vendredi 13 novembre 2026';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.ven13Nov, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Row5 extends StatelessWidget {
  const _Row5();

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
              Text(AppLocalizations.of(context)!.text3LeCreneau,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
              ),
            ].divide(const SizedBox(height: 5.0)),
          ),
        ),
      ].divide(const SizedBox(width: 8.0)),
    );
  }
}

class _Wrap2 extends StatelessWidget {
  const _Wrap2();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
      children: <Widget>[
        const _Column2(),
        const _Column3(),
        const _Column4(),
        const _Column5(),
        const _Column6(),
        const _Column7(),
        const _Column8(),
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            if (functions.sameValue(selectedTime, '17:00'))
            SizedBox(height: 44.0, child: ElevatedButton(
              onPressed: () async {
                final appState = context.read<AppState>();
                appState.selectedTime = '17:00';
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF245C49),
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
              ),
              child: Text(AppLocalizations.of(context)!.text1700, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
            if (functions.differentValue(selectedTime, '17:00'))
            SizedBox(height: 44.0, child: ElevatedButton(
              onPressed: () async {
                final appState = context.read<AppState>();
                appState.selectedTime = '17:00';
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFFFFFFFF),
                foregroundColor: const Color(0xFF245C49),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
              ),
              child: Text(AppLocalizations.of(context)!.text1700, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
            )),
          ],
        ),
      ],
    );
  }
}

class _Column2 extends StatelessWidget {
  const _Column2();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedTime, '09:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '09:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text0900, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedTime, '09:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '09:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text0900, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Column3 extends StatelessWidget {
  const _Column3();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedTime, '09:30'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '09:30';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text0930, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedTime, '09:30'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '09:30';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text0930, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Column4 extends StatelessWidget {
  const _Column4();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedTime, '10:30'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '10:30';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1030, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedTime, '10:30'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '10:30';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1030, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Column5 extends StatelessWidget {
  const _Column5();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedTime, '11:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '11:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1100, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedTime, '11:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '11:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1100, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Column6 extends StatelessWidget {
  const _Column6();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedTime, '14:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '14:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1400, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedTime, '14:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '14:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1400, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Column7 extends StatelessWidget {
  const _Column7();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedTime, '15:30'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '15:30';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1530, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedTime, '15:30'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '15:30';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1530, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _Column8 extends StatelessWidget {
  const _Column8();

  @override
  Widget build(BuildContext context) {
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        if (functions.sameValue(selectedTime, '16:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '16:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFF245C49),
            foregroundColor: const Color(0xFFFFFFFF),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1600, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
        )),
        if (functions.differentValue(selectedTime, '16:00'))
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.selectedTime = '16:00';
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.text1600, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _VotreSelectionContainer extends StatelessWidget {
  const _VotreSelectionContainer();

  @override
  Widget build(BuildContext context) {
    final selectedDate = context.select<AppState, String>((s) => s.selectedDate);
    final selectedTime = context.select<AppState, String>((s) => s.selectedTime);
    final consultationMode = context.select<AppState, String>((s) => s.consultationMode);
    final selectedAddress = context.select<AppState, String>((s) => s.selectedAddress);

    return Container(
      decoration: BoxDecoration(
        color: const Color(0xFFE4F1E9),
        borderRadius: BorderRadius.circular(12.0),
      ),
      padding: const EdgeInsets.all(20.0),
      alignment: const AlignmentDirectional(-1.0, -1.0),
      child:
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(AppLocalizations.of(context)!.votreSelection,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 12.0, fontWeight: FontWeight.w600),
            ),
            Text(AppLocalizations.of(context)!.selectedDateASelectedTime(selectedDate.toString(), selectedTime.toString()),
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
            ),
            Text(AppLocalizations.of(context)!.consultationModeSelectedAddress(consultationMode.toString(), selectedAddress.toString()),
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
            ),
          ].divide(const SizedBox(height: 9.0)),
        ),
    );
  }
}

class _ConfirmerLeRendezButton extends StatelessWidget {
  const _ConfirmerLeRendezButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(width: double.infinity, height: 44.0, child: ElevatedButton.icon(
      onPressed: () async {
        final appState = context.read<AppState>();
        appState.bookedDoctor = functions.identityValue(appState.selectedDoctor);
        appState.bookedSpecialty = functions.identityValue(appState.selectedSpecialty);
        appState.bookedDate = functions.identityValue(appState.selectedDate);
        appState.bookedTime = functions.identityValue(appState.selectedTime);
        appState.bookedMode = functions.identityValue(appState.consultationMode);
        appState.bookedAddress = functions.identityValue(appState.selectedAddress);
        appState.bookedPrice = functions.identityValue(appState.selectedPrice);
        appState.hasBooking = true;
        if (appState.editingAppointment == true) {
          appState.defaultAppointment = false;
        }
        appState.editingAppointment = false;
        context.pushNamed(ConfirmationPage.routeName);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: const Color(0xFF245C49),
        foregroundColor: const Color(0xFFFFFFFF),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
      ),
      icon: const Icon(Icons.check_rounded, size: 24.0),
      label: Text(AppLocalizations.of(context)!.confirmerLeRendezVous, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
    ));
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
              const Icon(Icons.search_rounded, color: Color(0xFF245C49), size: 20.0),
              Text(AppLocalizations.of(context)!.medecins,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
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

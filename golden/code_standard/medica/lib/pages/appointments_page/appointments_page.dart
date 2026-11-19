import '/core/app_theme.dart';
import '/core/util.dart';
import '/app_state.dart';
import '/components/medica_brand.dart';
import '/components/patient_identity.dart';
import '/components/privacy_note.dart';
import '/components/patient_help.dart';
import '/components/demo_notice.dart';
import '/pages/home_page/home_page.dart';
import '/pages/doctors_page/doctors_page.dart';
import '/pages/booking_page/booking_page.dart';
import '/pages/health_record_page/health_record_page.dart';
import '/pages/messages_page/messages_page.dart';
import '/pages/profile_page/profile_page.dart';
import '/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:provider/provider.dart';
import '/core/widgets/full_button.dart';

/// Mes rendez-vous
class AppointmentsPage extends StatelessWidget {
  const AppointmentsPage({super.key});


  static String routeName = 'AppointmentsPage';
  static String routePath = '/rendez-vous';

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
              const Icon(Icons.calendar_today_outlined, color: Color(0xFF245C49), size: 20.0),
              Expanded(flex: 1, child:
                Text(AppLocalizations.of(context)!.mesRendezVous,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 13.0, fontWeight: FontWeight.w600),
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
        Expanded(flex: 1, child:
          ListView(
            padding: EdgeInsets.zero,
            primary: false,
            shrinkWrap: true,
            scrollDirection: Axis.vertical,
            children: <Widget>[
              const _VotreAgendaSanteColumn(),
              Container(
                width: double.infinity,
                decoration: const BoxDecoration(
                  color: Color(0xFFF6F8F7),
                ),
                padding: const EdgeInsets.all(28.0),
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

class _VotreAgendaSanteColumn extends StatelessWidget {
  const _VotreAgendaSanteColumn();

  @override
  Widget build(BuildContext context) {
    final hasBooking = context.select<AppState, bool>((s) => s.hasBooking);
    final defaultAppointment = context.select<AppState, bool>((s) => s.defaultAppointment);

    return Column(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Column(
          mainAxisSize: MainAxisSize.max,
          mainAxisAlignment: MainAxisAlignment.start,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            const _VotreAgendaSanteRow(),
            Container(
              height: 5.0,
              decoration: const BoxDecoration(
                color: Colors.transparent,
              ),
            ),
          ],
        ),
        const _AVenirWrap(),
        if (hasBooking)
        const _ConfirmeContainer(),
        if (defaultAppointment)
        const _AVenirContainer(),
        const _ConsultationsPasseesRow(),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFFFFFFF),
            borderRadius: BorderRadius.circular(16.0),
            border: const Border.fromBorderSide(BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          padding: const EdgeInsets.all(22.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            const _BilanAnnuelDrRow(),
        ),
        const PrivacyNote(),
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

class _VotreAgendaSanteRow extends StatelessWidget {
  const _VotreAgendaSanteRow();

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
              Text(AppLocalizations.of(context)!.votreAgendaSante,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 10.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.mesRendezVous,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 29.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.tousVosRendezVous,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 13.0),
              ),
            ].divide(const SizedBox(height: 7.0)),
          ),
        ),
        if (responsiveVisibility(context: context, phone: false, tablet: false, tabletLandscape: true, desktop: true))
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFFFFFFF),
            borderRadius: BorderRadius.circular(16.0),
          ),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            SizedBox(height: 44.0, child: ElevatedButton.icon(
              onPressed: () async {
                context.pushNamed(DoctorsPage.routeName);
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFF245C49),
                foregroundColor: const Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0)),
              ),
              icon: const Icon(Icons.add_rounded, size: 24.0),
              label: Text(AppLocalizations.of(context)!.nouveauRendezVous, style: context.appTextStyles.titleSmall.override(color: const Color(0xFFFFFFFF))),
            )),
        ),
      ].divide(const SizedBox(width: 16.0)),
    );
  }
}

class _AVenirWrap extends StatelessWidget {
  const _AVenirWrap();

  @override
  Widget build(BuildContext context) {
    return Wrap(spacing: 10.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
      children: <Widget>[
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(7.0),
          ),
          padding: const EdgeInsets.all(7.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Text(AppLocalizations.of(context)!.aVenir2,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
        ),
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFFFFFFF),
            borderRadius: BorderRadius.circular(7.0),
          ),
          padding: const EdgeInsets.all(7.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Text(AppLocalizations.of(context)!.historique,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
        ),
      ],
    );
  }
}

class _ConfirmeContainer extends StatelessWidget {
  const _ConfirmeContainer();

  @override
  Widget build(BuildContext context) {
    final bookedDate = context.select<AppState, String>((s) => s.bookedDate);
    final bookedTime = context.select<AppState, String>((s) => s.bookedTime);
    final bookedMode = context.select<AppState, String>((s) => s.bookedMode);
    final bookedAddress = context.select<AppState, String>((s) => s.bookedAddress);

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
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Container(
                  decoration: BoxDecoration(
                    color: const Color(0xFFE4F1E9),
                    borderRadius: BorderRadius.circular(7.0),
                  ),
                  padding: const EdgeInsets.all(7.0),
                  alignment: const AlignmentDirectional(-1.0, -1.0),
                  child:
                    Text(AppLocalizations.of(context)!.confirme,
                      style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
                    ),
                ),
                const Spacer(flex: 1),
                Text(AppLocalizations.of(context)!.rendezVousDeDemonstration,
                  style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 11.0),
                ),
              ].divide(const SizedBox(width: 8.0)),
            ),
            Text(AppLocalizations.of(context)!.bookedDateBookedTime(bookedDate.toString(), bookedTime.toString()),
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 21.0, fontWeight: FontWeight.w600),
            ),
            const _Row2(),
            Text(AppLocalizations.of(context)!.bookedModeBookedAddress(bookedAddress.toString(), bookedMode.toString()),
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 13.0),
            ),
            const Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
            const _ModifierLeCreneauWrap(),
          ].divide(const SizedBox(height: 20.0)),
        ),
    );
  }
}

class _Row2 extends StatelessWidget {
  const _Row2();

  @override
  Widget build(BuildContext context) {
    final bookedDoctor = context.select<AppState, String>((s) => s.bookedDoctor);
    final bookedSpecialty = context.select<AppState, String>((s) => s.bookedSpecialty);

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
              Text(AppLocalizations.of(context)!.bookedDoctor(bookedDoctor.toString()),
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.bookedSpecialty(bookedSpecialty.toString()),
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
              ),
            ].divide(const SizedBox(height: 6.0)),
          ),
        ),
      ].divide(const SizedBox(width: 12.0)),
    );
  }
}

class _ModifierLeCreneauWrap extends StatelessWidget {
  const _ModifierLeCreneauWrap();

  @override
  Widget build(BuildContext context) {
    return Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
      children: <Widget>[
        SizedBox(height: 44.0, child: ElevatedButton.icon(
          onPressed: () async {
            context.pushNamed(BookingPage.routeName);
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          icon: const Icon(Icons.edit_calendar_outlined, size: 24.0),
          label: Text(AppLocalizations.of(context)!.modifierLeCreneau, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
        SizedBox(height: 44.0, child: ElevatedButton.icon(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.hasBooking = false;
            ScaffoldMessenger.of(context).hideCurrentSnackBar();
            ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(content: Text(AppLocalizations.of(context)!.rendezVousAnnuleSur), duration: const Duration(milliseconds: 3000)),
            );
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          icon: const Icon(Icons.close_rounded, size: 24.0),
          label: Text(AppLocalizations.of(context)!.annuler, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _AVenirContainer extends StatelessWidget {
  const _AVenirContainer();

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
            const _AVenirRow(),
            Text(AppLocalizations.of(context)!.jeudi12Novembre2026,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 21.0, fontWeight: FontWeight.w600),
            ),
            const _DrLeaBernardRow(),
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                const Icon(Icons.place_outlined, color: Color(0xFF7B8882), size: 17.0),
                Expanded(flex: 1, child:
                  Text(AppLocalizations.of(context)!.text18RueDeLa,
                    style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 13.0),
                  ),
                ),
              ].divide(const SizedBox(width: 6.0)),
            ),
            const Divider(thickness: 1.0, color: Color(0xFFE8EDE9)),
            const _PreparerMaConsultationWrap(),
          ].divide(const SizedBox(height: 20.0)),
        ),
    );
  }
}

class _AVenirRow extends StatelessWidget {
  const _AVenirRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(7.0),
          ),
          padding: const EdgeInsets.all(7.0),
          alignment: const AlignmentDirectional(-1.0, -1.0),
          child:
            Text(AppLocalizations.of(context)!.aVenir,
              style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 11.0, fontWeight: FontWeight.w600),
            ),
        ),
        const Spacer(flex: 1),
        Text(AppLocalizations.of(context)!.consultationAuCabinet,
          style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
        ),
      ].divide(const SizedBox(width: 8.0)),
    );
  }
}

class _DrLeaBernardRow extends StatelessWidget {
  const _DrLeaBernardRow();

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.max,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[
        Container(width: 58.0, height: 58.0, clipBehavior: Clip.antiAlias, decoration: const BoxDecoration(shape: BoxShape.circle),
          child: Image.asset('assets/images/doctor_martin_ec38a7b666397cc0_5cd7e4f0e4fbe494.jpg', width: double.infinity, height: double.infinity, fit: BoxFit.cover),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.drLeaBernard,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 17.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.medecinGeneraliste,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
              ),
            ].divide(const SizedBox(height: 6.0)),
          ),
        ),
      ].divide(const SizedBox(width: 12.0)),
    );
  }
}

class _PreparerMaConsultationWrap extends StatelessWidget {
  const _PreparerMaConsultationWrap();

  @override
  Widget build(BuildContext context) {
    return Wrap(spacing: 12.0, runSpacing: 0.0, direction: Axis.horizontal, alignment: WrapAlignment.start, runAlignment: WrapAlignment.start, crossAxisAlignment: WrapCrossAlignment.start, verticalDirection: VerticalDirection.down, clipBehavior: Clip.none,
      children: <Widget>[
        SizedBox(height: 44.0, child: FullButton(
          onPressed: () async {
            await showDialog(
              context: context,
              builder: (alertDialogContext) => AlertDialog(
                title: Text(AppLocalizations.of(context)!.avantVotreRendezVous),
                content: Text(AppLocalizations.of(context)!.pourVotreConsultationPensez),
                actions: [TextButton(onPressed: () => Navigator.pop(alertDialogContext), child: const Text('Ok'))],
              ),
            );
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          icon: const Icon(Icons.checklist_rounded, size: 24.0),
          loadingColor: const Color(0xFF245C49),
          child: Text(AppLocalizations.of(context)!.preparerMaConsultation, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
        const _DeplacerButton(),
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            final appState = context.read<AppState>();
            appState.defaultAppointment = false;
            ScaffoldMessenger.of(context).hideCurrentSnackBar();
            ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(content: Text(AppLocalizations.of(context)!.rendezVousDExemple), duration: const Duration(milliseconds: 3000)),
            );
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.annuler, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ],
    );
  }
}

class _DeplacerButton extends StatelessWidget {
  const _DeplacerButton();

  @override
  Widget build(BuildContext context) {
    return SizedBox(height: 44.0, child: ElevatedButton.icon(
      onPressed: () async {
        final appState = context.read<AppState>();
        appState.selectedDoctor = 'Dr Léa Bernard';
        appState.selectedSpecialty = 'Médecin généraliste';
        appState.selectedAddress = '18 rue de la Paix, 75002 Paris';
        appState.selectedPrice = '30 €';
        appState.selectedBio = 'Médecin généraliste depuis 12 ans, je vous accompagne dans votre suivi de santé, avec une attention particulière à la prévention et à l’écoute. Adultes et enfants à partir de 6 ans.';
        appState.selectedExperience = '12 ans';
        appState.selectedRating = '4,9';
        appState.editingAppointment = true;
        context.pushNamed(BookingPage.routeName);
      },
      style: ElevatedButton.styleFrom(
        backgroundColor: const Color(0xFFFFFFFF),
        foregroundColor: const Color(0xFF245C49),
        elevation: 0.0,
        padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
      ),
      icon: const Icon(Icons.edit_calendar_outlined, size: 24.0),
      label: Text(AppLocalizations.of(context)!.deplacer, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
    ));
  }
}

class _ConsultationsPasseesRow extends StatelessWidget {
  const _ConsultationsPasseesRow();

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
              Text(AppLocalizations.of(context)!.consultationsPassees,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 18.0, fontWeight: FontWeight.w600),
              ),
            ].divide(const SizedBox(height: 5.0)),
          ),
        ),
      ].divide(const SizedBox(width: 8.0)),
    );
  }
}

class _BilanAnnuelDrRow extends StatelessWidget {
  const _BilanAnnuelDrRow();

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
            color: const Color(0xFFE4F1E9),
            borderRadius: BorderRadius.circular(12.0),
          ),
          alignment: const AlignmentDirectional(0.0, 0.0),
          child:
            const Icon(Icons.task_alt_rounded, color: Color(0xFF245C49), size: 22.0),
        ),
        Expanded(flex: 1, child:
          Column(
            mainAxisSize: MainAxisSize.max,
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Text(AppLocalizations.of(context)!.bilanAnnuelDrLea,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF203D32), fontSize: 15.0, fontWeight: FontWeight.w600),
              ),
              Text(AppLocalizations.of(context)!.text22Septembre2026Consultation,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF7B8882), fontSize: 12.0),
              ),
            ].divide(const SizedBox(height: 7.0)),
          ),
        ),
        SizedBox(height: 44.0, child: ElevatedButton(
          onPressed: () async {
            context.pushNamed(HealthRecordPage.routeName);
          },
          style: ElevatedButton.styleFrom(
            backgroundColor: const Color(0xFFFFFFFF),
            foregroundColor: const Color(0xFF245C49),
            elevation: 0.0,
            padding: const EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10.0), side: const BorderSide(color: Color(0xFFE8EDE9), width: 1.0)),
          ),
          child: Text(AppLocalizations.of(context)!.documents, style: context.appTextStyles.titleSmall.override(color: const Color(0xFF245C49))),
        )),
      ].divide(const SizedBox(width: 15.0)),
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
              const Icon(Icons.calendar_today_outlined, color: Color(0xFF245C49), size: 20.0),
              Text(AppLocalizations.of(context)!.rdv,
                style: context.appTextStyles.bodyMedium.override(color: const Color(0xFF245C49), fontSize: 9.0, fontWeight: FontWeight.w600),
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

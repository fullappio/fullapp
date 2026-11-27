
import '/custom_code/functions/doctor_matches.dart';
bool noDoctors(String query, String filter) {
  return !doctorMatches('Dr Léa Bernard Médecin généraliste Paris', 'Généraliste', query, filter)
      && !doctorMatches('Dr Thomas Martin Cardiologue Paris', 'Cardiologie', query, filter)
      && !doctorMatches('Dr Sarah Moreau Dermatologue Paris', 'Dermatologie', query, filter);
}

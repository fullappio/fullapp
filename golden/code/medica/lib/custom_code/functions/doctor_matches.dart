
String _normal(String s) => s.toLowerCase().replaceAll('é','e').replaceAll('è','e').replaceAll('ê','e').replaceAll('à','a');
bool doctorMatches(String doctor, String specialty, String query, String filter) {
  return (filter == 'Tous' || filter == specialty) && _normal(doctor).contains(_normal(query.trim()));
}

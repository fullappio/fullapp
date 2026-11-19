// Automatic FullApp imports
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

Future<int> userCreditsUpdate(
  int? usercredits,
  int? mediacredits,
) async {
  // Add your function code here!
  if (usercredits != null && mediacredits != null) {
    return usercredits - mediacredits;
  } else {
    return Future.value(null);
  }
}
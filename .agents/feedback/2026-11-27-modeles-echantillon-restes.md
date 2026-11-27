---
date: 2026-11-27
type: fonctionnalite
cible: src/ff_import_actions.rs, src/actions.rs, src/codegen/page.rs, src/custom.rs (export des modèles)
statut: ouvert
---

## Observation

Échantillon de 40 modèles (branche `marketplace-leftovers`, hors Meal Planner, Kitty, Hotel UI/UX, Apartment Rental,
FinWallet) : 32 passent `flutter analyze` sans erreur et `flutter build web`. Restent :

- Content Creator Toolkit `3dvSVO0Mrlce1J7AL5E1` : analyse sans erreur, build web en échec dans les paquets du modèle
  (`flutter_html 3.0.0` : `Method not found: 'matches'` ; fleather : `TextInputStyle`, `decodeLazy`) avec Flutter 3.38.
- Sorties d'action lues hors de leur flux : `movies` (Movie Template `KKHcxPSRRy4M9V385M4E`), `getProfileResult`
  (Adapty `Mf1oFJcqngHzERZSPNA8`), `agendaEmpresa` (`WTia2vocFBedGeNC49J4`).
- `algoliaResults` dans un composant et `toggle` d'un callback (Legacy `dkCSfozkTY7tF7KWQbit`) ; `query581`
  (`WTia2vocFBedGeNC49J4`).
- Classe de page non importée par un composant (`Login`, `Onboarding` : ChatMate `rGBJ38VZsLyYVuXOLJw5`, `WTia…`).
- `List<dynamic>` donné à une liste typée d'un widget personnalisé (thetrailmix `P0d4Nm53uwnmw6x69nyH`, Adapty,
  `List<DocumentReference>`) ; deux Insert Row d'un même flux nommés `insertedRow` (`Z0EVsHZsitxdrCpigM9D`).
- Code propre au modèle : paramètre mal orthographié (`foregrondColor`), `FFLibraryValues`, nullabilité d'Adapty.

## Contexte

`fullapp --export <dossier> --flutterflow marketplace-local/fullapp/<id>.zip` dans un projet fait par
`flutter create --platforms=web --empty`, puis `flutter analyze` et `flutter build web --release`.

## Action proposée

Lire une sortie d'action dans le flux où elle existe (sinon la déclarer, comme FlutterFlow le fait au niveau de la
page) ; numéroter les sorties de même nom d'un flux ; importer les pages qu'ouvre un composant par une action d'un
emplacement ou d'un callback ; convertir les listes passées aux widgets personnalisés quand le paramètre est
`List<…>` déclaré par la signature Dart. Pour 3dvS : version de `flutter_html` compatible (surcharge), comme `http`.

## Critère de vérification

Les 8 modèles listés passent `flutter analyze` sans erreur et `flutter build web`.

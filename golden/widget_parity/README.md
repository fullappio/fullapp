# Parité des widgets remplacés (PLAN_CODE_PROPRE.md, lot 4e)

Chaque widget maison que le style standard remplace par des widgets Flutter (ancien `FullButton` + `FullButtonOptions`,
`FullIconButton`, `ToggleIcon`, `FullDropDown`) est dessiné à côté du code que le style standard écrit à sa place, dans
les mêmes états (repos, survol, appui, focus, roue de chargement, menu ouvert, choix fait, désactivé), et les deux
images sont comparées pixel par pixel. Un contrôle négatif (deux couleurs) vérifie que la comparaison voit une
différence.

    cd golden/widget_parity && flutter pub get --offline && flutter test

`lib/old_widgets.dart` : les widgets d'avant (copiés du `widgets.dart` exporté avant le lot 4e) ; `lib/new_widgets.dart` :
le `FullButton` du style standard (`STANDARD_BUTTON`, src/widgets/support.rs).

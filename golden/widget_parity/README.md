# Parité des widgets remplacés (PLAN_CODE_PROPRE.md, lot 4e)

Chaque widget maison que le style standard remplace par des widgets Flutter (ancien `FullButton` + `FullButtonOptions`,
`FullIconButton`, `ToggleIcon`, `FullDropDown`) est dessiné à côté du code que le style standard écrit à sa place, dans
les mêmes états (repos, survol, appui, focus, roue de chargement, menu ouvert, choix fait, désactivé), et les deux
images sont comparées pixel par pixel. Un contrôle négatif (deux couleurs) vérifie que la comparaison voit une
différence.

    cd golden/widget_parity && flutter pub get --offline && flutter test

`lib/old_widgets.dart` : les widgets d'avant (copiés du `widgets.dart` exporté avant le lot 4e) ; `lib/new_widgets.dart` :
le `FullButton` du style standard (`STANDARD_BUTTON`, src/widgets/support.rs).

Lot 4i : le RadioButton du style standard met ses `Radio` dans un `RadioGroup` (Flutter 3.35) au lieu de donner à
chacun `groupValue` et `onChanged` (dépréciés). `lib/radio_widgets.dart` : l'ancien (`OldRadioButton`) et le nouveau
(`NewRadioButton`), copiés de `lib/core/widgets/full_radio_button.dart`. Comparés au repos, au survol, à l'appui, au
focus, choix fait, changé, désélectionné et désactivé : identiques. Un écart voulu, non comparé : au clavier, le
`RadioGroup` donne le focus au bouton choisi, l'ancien au premier bouton (navigation au clavier de Flutter).

Phase 6 : l'export met `if (!context.mounted) return;` après un `await`, avant de relire `context`
(`use_build_context_synchronously`, src/codegen/standard_mounted.rs). `test/mounted_guard_test.dart` vérifie ce que
la garde change : une action dont la page a été fermée pendant qu'elle attendait lève, sans la garde, « Looking up a
deactivated widget's ancestor is unsafe » ; avec la garde, elle s'arrête là, sans erreur.

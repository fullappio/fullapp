# Live Activities — compilation de l’extension iOS (24/11/2026)

But : vérifier que l’extension Swift générée par Settings › Live Activities compile dans Xcode.

Projet exporté : `golden/projects/vocostar.json` avec
`live_activities.enabled = true` et
`live_activities.list = [{"name":"Order","template":"Progress"}]`,
exporté par `target/debug/fullapp --export /tmp/live-export --project /tmp/live.json` (215 fichiers).

Fichiers produits :

- `ios/LiveActivitiesWidget/LiveActivitiesWidget.swift`
- `ios/Runner.xcodeproj/project.pbxproj` (target `LiveActivitiesWidget`, scheme du même nom)
- `lib/live_activities/live_activities.dart`

Commande de compilation (Xcode 26.6, Flutter 3.38.9) :

```sh
cd /tmp/live-export
flutter pub get --offline
xcodebuild -project ios/Runner.xcodeproj -target LiveActivitiesWidget \
  -sdk iphonesimulator -configuration Debug CODE_SIGNING_ALLOWED=NO build
```

Résultat : **BUILD SUCCEEDED**, produit
`ios/build/Debug-iphonesimulator/LiveActivitiesWidget.appex`.

La compilation du Runner complet via le scheme échoue sur `GeneratedPluginRegistrant` (pods non installés dans l’export) ; l’extension seule, qui est l’objet de la tâche, compile.

---
date: 2026-11-29
type: fonctionnalite
cible: module/build/core/src/setting/integration/appwrite.rs
statut: ouvert
---

**Observation** — Avec Appwrite, trois actions d'authentification ne se traduisent pas une à une : « Update Email » et
« Update Password » demandent le mot de passe actuel (le SDK client l'exige), que l'action ne fournit pas ; « Delete
User » ne peut pas supprimer le compte depuis l'app (il faut la clé API serveur, qu'une app n'a jamais) ; le SDK
`appwrite` 28.x, qui suit le serveur 2.7, tire aussi `flutter_local_notifications`, `flutter_background_service` et
`mqtt5_client`, d'où le désucrage Java obligatoire sur Android.

**Contexte** — Ajout d'Appwrite comme 4e type d'authentification (email et mot de passe seulement, 29/11). L'export
demande le mot de passe actuel dans une boîte de dialogue, et « Delete User » bloque le compte
(`account.updateStatus()`) au lieu de le supprimer ; `android/app/build.gradle` reçoit `coreLibraryDesugaringEnabled`.

**Action proposée** — Donner aux actions Update Email / Update Password un paramètre « Current password » (lié à un
champ de la page) quand le type est Appwrite, et proposer pour Delete User une fonction Appwrite côté serveur
(qui tient la clé) plutôt que le blocage ; revoir la version du paquet si Appwrite publie un SDK sans le push.

**Critère de vérification** — Une page Appwrite qui change l'email ne montre plus de boîte de dialogue : le mot de
passe vient d'un champ ; « Delete User » supprime le compte (l'API Users ne le trouve plus).

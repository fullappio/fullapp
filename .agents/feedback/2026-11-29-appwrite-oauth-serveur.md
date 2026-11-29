---
date: 2026-11-29
type: fonctionnalite
cible: module/build/core/src/setting/integration/appwrite.rs
statut: ouvert
---

**Observation** — Sur le serveur Appwrite de test (2.7.2), Anonymous est activé mais Google et Apple ne le sont pas :
`GET /account/sessions/oauth2/google` et `/apple` répondent 412 `project_provider_disabled`. L'API Projects lue avec la
clé donne `authMethods` mais pas les fournisseurs OAuth. La connexion Google et Apple n'est donc couverte que par les
tests du code généré (session OAuth2, activité de rappel Android, `web/auth.html`), pas sur le serveur.

**Contexte** — Ajout de Google, Apple et de la connexion anonyme au type d'authentification Appwrite (29/11). Le test
de bout en bout couvre l'email et la session anonyme ; une plateforme Flutter Linux est désormais déclarée dans la
console, le client n'est plus refusé (« Invalid Origin »).

**Action proposée** — Une fois Google et Apple activés dans la console (identifiants OAuth réels), ajouter un test
manuel ou piloté par navigateur : l'app web exportée ouvre la fenêtre de connexion, `web/auth.html` rend la main, la
variable Authenticated User a l'uid et l'email du compte Google.

**Critère de vérification** — Les deux appels ci-dessus répondent 301 vers Google et Apple, et une connexion Google
réelle depuis l'app web exportée affiche l'email du compte sur la page connectée.

# Banc d'essai IA (porte T7 de PLAN_MIGRATION.md)

Mesure ce que vaut l'agent sur le builder, avant et après chaque phase : réussite, essais ratés, temps et tokens.

## Méthode

1. Copier le projet indiqué (`golden/projects/<projet>.json`) dans un dossier neuf et l'ouvrir dans FlowCraft.
2. Envoyer la demande telle quelle dans AI Builder (même agent et même modèle pour tous les passages).
3. Relever dans `results/<date>-<phase>.md` :
   - **réussite** : 2 = fait et juste, 1 = fait en partie, 0 = échec ;
   - **essais ratés** : vérifications ou appels d'outil refusés avant la réussite ;
   - **temps** du tour et **tokens** (entrée + sortie) indiqués par l'agent ;
   - **erreurs silencieuses** : réglages demandés absents du résultat sans message.
4. Le projet résultant est gardé à côté (`results/<date>-<phase>/<n°>.json`) pour comparer.

## Demandes

| n° | projet | demande |
|---|---|---|
| 1 | tiny | Ajoute une page de connexion avec e-mail, mot de passe et un bouton « Se connecter ». |
| 2 | tiny | Mets le titre de la page d'accueil en gras, taille 28, couleur primaire. |
| 3 | tiny | Ajoute une variable d'état `isLoggedIn` (booléen, persistée). |
| 4 | tasks | Ajoute un bouton qui ouvre Page2. |
| 5 | tasks | Transforme la liste des tâches en liste qu'on peut réordonner. |
| 6 | tasks | Ajoute un champ de recherche au-dessus de la liste. |
| 7 | travel_app | Ajoute une page « Paramètres » avec trois interrupteurs (notifications, mode sombre, localisation). |
| 8 | travel_app | Change la couleur de tous les boutons de la page d'accueil en couleur secondaire. |
| 9 | travel_app | Ajoute une barre de navigation en bas avec Accueil, Favoris et Profil. |
| 10 | travel_app | Crée un composant « DestinationCard » à partir de la carte de la page d'accueil et utilise-le. |
| 11 | rendez_vous | Ajoute un calendrier pour choisir la date du rendez-vous. |
| 12 | rendez_vous | Affiche un message de confirmation après la prise de rendez-vous. |
| 13 | rendez_vous | Ajoute un type de données `Appointment` (date, médecin, motif) et une liste d'état de ce type. |
| 14 | medica | Ajoute un bouton « Appeler » sur la page du médecin. |
| 15 | medica | Change la police des titres de toutes les pages en taille 22. |
| 16 | vocostar | Ajoute une page « À propos » avec le logo, un texte et un lien vers le site. |
| 17 | vocostar | Ajoute un indicateur de chargement pendant le chargement de la page d'accueil. |
| 18 | ai_small | Crée une app de liste de courses : une page liste, une page d'ajout, l'état qui garde les articles. |
| 19 | ai_small | Ajoute un mode sombre et un bouton pour basculer. |
| 20 | ai_small | Corrige toutes les erreurs du projet. |

Les demandes 14, 15 et 17 portent sur les gros projets : elles mesurent ce qui se passe quand la page ne tient pas
dans le contexte de l'agent (voir les tailles de `get_page` dans PLAN_MIGRATION.md, « Mesures de départ »).

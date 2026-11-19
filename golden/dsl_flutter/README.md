# Corpus « Flutter spontané » pour le lecteur du format des pages

Ce dossier contient 42 pages : 32 écrites comme un modèle de langage les écrit spontanément, sans connaître le format maison de
FlowCraft, et 10 (33 à 42) écrites par un agent réel (voir plus bas). Il sert à mesurer si le lecteur accepte le Flutter ordinaire qu'une IA produit sans réfléchir.

Chaque fichier contient une seule expression, sans `import` :
`final <nom> = Page(name: '…', route: '/…', root: <arbre de widgets>);`. Les valeurs sont littérales ; les callbacks
(`onPressed`, `onTap`, `onChanged`) se limitent à naviguer, revenir, afficher une SnackBar, modifier l'état de l'app ou
appeler une custom action.

## Contexte supposé

- Pages : HomePage `/home`, LoginPage `/login`, SignupPage `/signup`, ProductsPage `/products`, ProductDetailPage
  `/productDetail`, CartPage `/cart`, ProfilePage `/profile`, SettingsPage `/settings`, OnboardingPage `/onboarding`,
  DashboardPage `/dashboard`. Plusieurs fichiers reprennent le même nom de page : ce sont des variantes.
- Navigation : go_router (`context.pushNamed`, `context.goNamed`, `context.pop`) et Navigator (`Navigator.pushNamed`,
  `Navigator.pop`), les deux styles sont mélangés.
- État : `AppState` (Provider, ChangeNotifier) avec `userName`, `isLoggedIn`, `darkMode`, `cartCount`,
  `notificationsEnabled`, `favorites` ; lu par `context.watch<AppState>()`, écrit par `context.read<AppState>()` ou
  `AppState.instance`.
- Custom actions : `actions.logout()`, `actions.trackEvent('…')`, avec ou sans `await`.
- Images du projet : `logo.png` et `onboarding_shopping.png` (écrites `assets/images/…` comme dans l'app exportée).
- Thème Material 3 (`Theme.of(context).colorScheme…`, `.textTheme…`).

## Formes non représentables (volontaires)

Six fichiers contiennent chacun UNE forme que le format ne peut pas garder ; le lecteur doit la signaler proprement :

| Fichier | Forme |
|---|---|
| `05_home_greeting.dart` | interpolation `'Bonjour ${context.watch<AppState>().userName} 👋'` |
| `09_login_controller.dart` | `controller: _emailController` / `_passwordController` |
| `14_settings_setstate.dart` | `setState(() => shareStats = value ?? false)` (et la variable locale `shareStats`) |
| `18_products_map.dart` | liste générée `products.map((p) => ListTile(...)).toList()` |
| `23_login_loading.dart` | condition `isLoading ? SizedBox(CircularProgressIndicator) : Text(…)` |
| `29_product_detail_wide.dart` | `MediaQuery.of(context).size.width * 0.8` |

Les 26 autres n'en ont pas.

## Fichiers

| Fichier | Page | Contenu |
|---|---|---|
| `01_login.dart` | LoginPage | connexion : e-mail, mot de passe, FilledButton, liens |
| `02_signup.dart` | SignupPage | inscription : champs, CheckboxListTile, `ElevatedButton.styleFrom`, `async` |
| `03_products_list.dart` | ProductsPage | liste de Card + ListTile avec images, Navigator |
| `04_products_grid.dart` | ProductsPage | `GridView.count` de cartes, InkWell |
| `05_home_greeting.dart` | HomePage | **non représentable** : salutation par interpolation |
| `06_product_detail.dart` | ProductDetailPage | image, note, prix, `FilledButton.icon` en bas, SnackBar |
| `07_cart.dart` | CartPage | articles, récapitulatif avec BoxShadow, paiement |
| `08_profile.dart` | ProfilePage | CircleAvatar, menu de ListTile, déconnexion `await actions.logout()` |
| `09_login_controller.dart` | LoginPage | **non représentable** : champs avec contrôleurs, Image.asset |
| `10_settings.dart` | SettingsPage | SwitchListTile liés à AppState, Slider, DropdownButton |
| `11_onboarding.dart` | OnboardingPage | illustration Image.asset, Spacer, points de progression, `Color(0xFF…)` |
| `12_dashboard.dart` | DashboardPage | cartes d'indicateurs (Container + BoxDecoration), activité récente |
| `13_about.dart` | SettingsPage | à propos : logo, texte centré, liens |
| `14_settings_setstate.dart` | SettingsPage | **non représentable** : case à cocher avec `setState` |
| `15_contact.dart` | ProfilePage | formulaire de contact : bandeau bordé, DropdownButtonFormField, `ElevatedButton.icon` |
| `16_search.dart` | ProductsPage | recherche : TextField dans l'AppBar, Wrap d'ActionChip, résultats |
| `17_notifications.dart` | HomePage | notifications : ListTile sur fond `Colors.indigo.shade50` |
| `18_products_map.dart` | ProductsPage | **non représentable** : liste générée par `.map(...).toList()`, FAB |
| `19_order_confirmed.dart` | CartPage | commande confirmée : icône dans un cercle, numéro, boutons |
| `20_forgot_password.dart` | LoginPage | mot de passe oublié : `textTheme.headlineSmall?.copyWith(...)` |
| `21_empty_cart.dart` | CartPage | état vide : icône, texte, bouton |
| `22_error.dart` | HomePage | erreur réseau : icône, message, réessayer |
| `23_login_loading.dart` | LoginPage | **non représentable** : bouton avec `isLoading ? … : …` |
| `24_faq.dart` | SettingsPage | FAQ en ExpansionTile dans des Card |
| `25_checkout.dart` | CartPage | paiement : Flexible avec `flex`, DropdownButton, Checkbox |
| `26_dashboard_admin.dart` | DashboardPage | LinearProgressIndicator, menu de gestion, `FloatingActionButton.extended` |
| `27_home_feed.dart` | HomePage | bannière DecorationImage, catégories en ListView horizontale, FAB |
| `28_onboarding_interests.dart` | OnboardingPage | CheckboxListTile, SwitchListTile sur `AppState.instance` |
| `29_product_detail_wide.dart` | ProductDetailPage | **non représentable** : largeur par MediaQuery |
| `30_profile_edit.dart` | ProfilePage | édition : GestureDetector sur l'avatar, `TextButton.styleFrom`, Flexible |
| `31_settings_appearance.dart` | SettingsPage | Switch et Checkbox dans des Row, pastilles de couleur, Spacer |
| `32_home_tiles.dart` | HomePage | tuiles GestureDetector + Container colorés, Card ambre |

## Pages écrites par un agent (33 à 42)

Écrites « de zéro » par Claude Code (`claude-fable-5-1`) le 19/11/2026 avec `agent_pages.py` : un dossier de tour
d'AI Builder préparé sur le projet du corpus (`write_the_corpus_project`), la demande en français, une seule écriture,
sans commande ni contrôle. Gardées telles que l'agent les a écrites (premier jet).

| Fichier | Demande (résumé) | Premier coup au départ (`fe3417d`, autre écriture) | Premier coup, `abc60f7` (ce fichier) | Ce fichier aujourd'hui |
|---|---|---|---|---|
| `33_recipe.dart` | recette : photo, durée, ingrédients, favoris | oui | oui | oui |
| `34_chat.dart` | discussion : AppBar avec avatar, bulles, champ d'envoi | non (8) | oui | oui |
| `35_player.dart` | lecteur de musique : pochette, Slider, commandes | non (4) | oui | oui |
| `36_booking.dart` | réservation : DropdownButton 1 à 6, case, SnackBar, retour | oui | non : `DropdownMenuItem(value: 1)` | oui |
| `37_weather.dart` | météo : température, rangée de cartes | non (5) | oui | oui |
| `38_orders.dart` | commandes : cartes, badges de statut, navigation | non (13) | oui | oui |
| `39_stats.dart` | suivi sportif : tuiles, LinearProgressIndicator, FAB | non (12) | non : `ClipRRect` autour d'une barre | oui (avertissement) |
| `40_event.dart` | concert : image, lieu, `launchUrl` | oui | oui | oui |
| `41_plans.dart` | abonnements : cartes, POST `http.post` | non (11) | non : `colorScheme.primary.withOpacity(…)` | oui (avertissement) |
| `42_support.dart` | support : champs, état de l'app, lien `tel:` | non (1) | oui | oui |

Premier coup : 3 / 10 au départ (le même script avec le binaire, les instructions et le lecteur de `fe3417d` : l'agent
y a écrit d'autres fichiers, non gardés ; entre parenthèses, le nombre de problèmes relevés), 7 / 10 à `abc60f7`. Les
trois formes refusées à `abc60f7` sont lues depuis (PLAN_CODE_PROPRE.md, phase 0) : mesuré sur ces mêmes fichiers, le
10 / 10 d'aujourd'hui n'est donc pas un « premier coup ».

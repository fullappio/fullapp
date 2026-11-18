"""INVENTORY.md: the original's functions (its Dart module names and its action classes, read in the evidence of
FlutterFlow 7.2.41) and where each one is in the rebuild.

    python3 -I scripts/inventory.py          writes INVENTORY.md
    python3 -I scripts/inventory.py --check  says whether INVENTORY.md is what it would write (exit 1 if not)

Read from the original (evidence/, kept outside git): the function names of its module (snapshot addNames.py), each
action class's function and strings (editor-chrome-deep20261112/action-catalog.json), hence the counts, the addresses
and the actions' labels. Kept here, by hand: where each module and action is in the rebuild and the remarks (the
tables below); an action is « intégré » only if each of its catalogue ids is in src/actions.rs, a module only if its
row names a place (or it is the shared components). Replaces evidence/editor-chrome-deep20261112/inventory.py (13/11), which found the places by
searching the sources and no longer gave the table kept up to date by hand."""
import collections, json, re, sys
from pathlib import Path

APP = Path(__file__).resolve().parent.parent
EVIDENCE = APP / 'evidence'
SNAP = EVIDENCE / 'page-overview-deep20261111/snapshot'
CATALOG = EVIDENCE / 'editor-chrome-deep20261112/action-catalog.json'
names = re.findall(r'"(flutter_webapp\$src\$[^"]+)"', (SNAP / 'ida_script/addNames.py').read_text())
actions_rs = (APP / 'src/actions.rs').read_text()

# Action class → (the rebuild's catalogue ids, remark).
ACTIONS = {
    'CustomInterfaceMethodCallActionClass': ('class_call_method, class_set_field, class_call_static_method, class_set_static_field', 'ajouté (src/custom_classes.rs)'),
    'CancelStreamingResponseSubscriptionActionClass': ('cancel_streaming_response', "ajouté avec les réponses d'API en continu (« Process Streaming Response ») ; export selon le pool 0x6bbf0"),
    'CustomCloudFunctionCallActionClass': ('cloud_function_call', 'ajouté ; export selon le pool 0x6b820…0x6b900 (cloud_functions)'),
    'DeleteDataActionClass': ('delete_data', 'ajouté ; Firebase Storage ou Supabase Storage (pool 0x6b270…0x6b290)'),
    'GenerateCurrentPageLinkActionClass': ('generate_current_page_link', 'ajouté ; lien profond ordinaire (Firebase Dynamic Links arrêté) ; les liens courts FlutterFlow Dynamic Links dépendent du compte FlutterFlow'),
    'ChatActionActionClass': ('group_chat', 'ajouté ; FFChatManager sur Firestore (pool 0x6bb38…0x6bb90)'),
    'SupabaseEdgeFunctionCallActionClass': ('supabase_edge_function_call', "ajouté ; Edge Functions déclarées dans l'onglet Cloud Functions (pool 0x6b770…0x6b7c8)"),
    'SupabaseRpcCallActionClass': ('supabase_rpc_call', 'ajouté ; fonctions Postgres du schéma importé (pool 0x6b628…0x6b698)'),
    'AiAgentActionClass': ('ai_agent', ''),
    'AdMobActionClass': ('admob', ''),
    'AddLocalAppEventHandlerActionClass': ('add_local_app_event_handler', 'ajouté ; export selon 0x1134ec0'),
    'AlgoliaSearchActionClass': ('algolia_search', ''),
    'AnimationActionClass': ('widget_animation', ''),
    'AuthActionClass': ('login', ''),
    'BiometricVerificationActionClass': ('biometric_verification', 'ajouté'),
    'BottomSheetActionClass': ('bottom_sheet', ''),
    'BraintreeActionClass': ('braintree', ''),
    'CallNumberActionClass': ('call_number', 'ajouté'),
    'CancelLocalAppEventHandlerActionClass': ('cancel_local_app_event_handler', 'ajouté ; export selon 0x1140a74'),
    'MultiselectWidgetActionClass': ('multiselect', ''),
    'ClearQueryCacheActionClass': ('clear_query_cache', 'ajouté ; export selon 0x1141860'),
    'ClearSignatureActionClass': ('clear_signatures', 'ajouté ; export selon 0x1141cc0'),
    'ClearTextFieldActionActionClass': ('clear_text_fields', ''),
    'ClearUploadedDataActionClass': ('clear_uploaded_data', ''),
    'ColorPickerActionClass': ('color_picker', ''),
    'CarouselActionClass': ('carousel', ''),
    'DataTableActionClass': ('data_table', ''),
    'ControlFlippableCardActionClass': ('flippable_card', ''),
    'PageViewActionClass': ('page_view', ''),
    'SwipeableStackActionClass': ('swipeable_stack', ''),
    'TabBarActionClass': ('tab_bar', ''),
    'CopyToClipboardActionClass': ('copy_to_clipboard', ''),
    'CustomActionActionClass': ('custom_action', ''),
    'DatePickerActionClass': ('date_time_picker', 'ajouté'),
    'DebugLogActionClass': ('debug_log', ''),
    'DisableActionClass': ('—', "option « Disable Action » de l'éditeur d'actions"),
    'AlertDialogActionClass': ('alert_dialog', ''),
    'DownloadFileActionClass': ('download_file', ''),
    'DrawerActionClass': ('open_drawer', ''),
    'ExecuteCallbackActionClass': ('execute_callback', ''),
    'CustomCodeCallActionClass': ('custom_function', ''),
    'ExpandImageActionClass': ('expand_image', ''),
    'GeminiActionClass': ('gemini', ''),
    'FirebaseAnalyticsActionActionClass': ('firebase_analytics', ''),
    'GoogleMapActionClass': ('google_map', ''),
    'HapticFeedbackActionClass': ('haptic_feedback', ''),
    'HideSnackBarActionClass': ('hide_snack_bar', ''),
    'AiImageGenActionClass': ('image_gen', ''),
    'MapLauncherActionClass': ('map_launcher', ''),
    'LaunchUrlActionClass': ('launch_url', ''),
    'NavigateActionClass': ('navigate_to', ''),
    'OneSignalActionClass': ('onesignal', ''),
    'PlaySoundActionClass': ('play_sound', 'ajouté'),
    'ExecuteActionComponentActionClass': ('action_block', ''),
    'RazorpayActionClass': ('razorpay', ''),
    'RefreshDatabaseRequestActionClass': ('refresh_database_request', ''),
    'RequestPermissionsActionClass': ('request_permissions', ''),
    'ResetFormFieldActionClass': ('reset_form_fields', ''),
    'RevenueCatActionClass': ('revenuecat', ''),
    'DatabaseActionClass': ('create_document', ''),
    'AiSttActionClass': ('speech_to_text', ''),
    'BarcodeScannerActionClass': ('scan_barcode', 'ajouté'),
    'ScrollToPercentageClass': ('scroll_to', 'refait selon scrollToPercentageActionCode 0x1159d5c (cible, type de décalage, durée, courbe)'),
    'ScrollToIndexClass': ('scroll_to_index', 'fait selon scrollToIndexActionCode 0x1159960 et _generatePositionedListViewCode 0x45cb04 (liste générée en ScrollablePositionedList, erreurs 0x11cc2bc)'),
    'SemanticsAnnounceActionClass': ('semantics_announce', ''),
    'SendEmailActionClass': ('send_email', 'ajouté'),
    'SendSMSActionClass': ('send_sms', 'ajouté'),
    'SetAppLanguageActionClass': ('set_app_language', ''),
    'SetDarkModeSettingActionClass': ('set_dark_mode', ''),
    'SetFormFieldActionClass': ('set_form_field', ''),
    'ShareActionClass': ('share', ''),
    'SnackBarActionClass': ('show_snack_bar', ''),
    'SimpleSearchActionClass': ('simple_search', ''),
    'StartAudioRecordActionClass': ('start_audio_recording', ''),
    'StartPeriodicActionClass': ('start_periodic_action', 'ajouté'),
    'StopAudioRecordActionClass': ('stop_audio_recording', ''),
    'StopPeriodicActionClass': ('stop_periodic_action', 'ajouté'),
    'StopSoundActionClass': ('stop_sound', 'ajouté'),
    'StripeActionClass': ('stripe_payment', ''),
    'AiTtsActionClass': ('text_to_speech', ''),
    'TimerActionClass': ('timer', ''),
    'ToggleExpandableWidgetActionClass': ('toggle_expandable', ''),
    'TriggerAppEventActionClass': ('trigger_app_event', 'export selon 0x11629a8'),
    'TriggerPushNotificationActionClass': ('trigger_push_notification', ''),
    'UpdateAppBadgeCountClass': ('update_app_badge_count', ''),
    'LocalStateUpdateActionClass': ('update_page_state', ''),
    'RebuildActionClass': ('rebuild', ''),
    'UpdateTextScalingFactorActionClass': ('update_text_scaling', ''),
    'UploadDataActionClass': ('upload_save_media', ''),
    'UploadSignatureActionClass': ('upload_signature', "ajouté ; envoi vers Firebase Storage (dossier de l'utilisateur) selon 0x1166948"),
    'ValidateFormActionActionClass': ('validate_form', ''),
    'AiVideoGenActionClass': ('video_gen', ''),
    'WaitActionActionClass': ('wait', ''),
    'WalkthroughActionClass': ('walkthrough', ''),
}

# (group, original module) → (status, where in the rebuild, remark).
MODULES = {
    ('Modules principaux', 'agent_builder'): ('intégré', 'AI Agents → dialogs.rs, left.rs, schema.rs', ''),
    ('Modules principaux', 'api_config_page'): ('intégré', 'API Calls → app.rs, dialogs.rs, inspector.rs; API Call → actions.rs, app.rs, audit.rs', ''),
    ('Modules principaux', 'app_events'): ('intégré', 'App Events → dialogs.rs, left.rs, schema.rs', ''),
    ('Modules principaux', 'app_settings_page'): ('intégré', 'Settings → actions.rs, app.rs, audit.rs', 'détail ci-dessous'),
    ('Modules principaux', 'auth_v2'): ('non intégré (service en ligne)', '—', 'connexion au compte FlutterFlow (service en ligne)'),
    ('Modules principaux', 'branch'): ('intégré', 'Branches → project_settings.rs, settings.rs', ''),
    ('Modules principaux', 'common'): ('intégré', '—', 'composants partagés'),
    ('Modules principaux', 'community'): ('non intégré (service en ligne)', '—', 'communauté FlutterFlow (service en ligne)'),
    ('Modules principaux', 'dashboard_page'): ('intégré', 'Dashboard → app.rs, audit.rs, dashboard.rs; Back to Dashboard → app.rs', ''),
    ('Modules principaux', 'data_schema_page'): ('intégré', 'Data Types → left.rs, schema.rs, settings.rs; Enums → audit.rs, left.rs, project_settings.rs', ''),
    ('Modules principaux', 'database_page'): ('intégré', 'Firestore → app.rs, audit.rs, dialogs.rs', ''),
    ('Modules principaux', 'debug'): ('intégré', 'Logs → app.rs, dialogs.rs, localrun.rs', ''),
    ('Modules principaux', 'firebase_analytics'): ('intégré', 'Google Analytics → provider_pages.rs, settings.rs; Log Firebase Event → actions.rs', ''),
    ('Modules principaux', 'firebase_crashlytics'): ('intégré', 'Crashlytics → integration_pages.rs, settings.rs', ''),
    ('Modules principaux', 'firebase_performance_monitoring'): ('intégré', 'Performance Monitoring → integration_pages.rs, settings.rs', ''),
    ('Modules principaux', 'firestore_content_manager'): ('non intégré (service en ligne)', '—', 'édition des données Firestore hébergées (service en ligne)'),
    ('Modules principaux', 'flutter_render_page'): ('intégré', 'Fit → actions.rs, audit.rs, bindings.rs; canevas → canvas.rs, layout/, text_engine/', 'rendu du canevas : moteur exact (mise en page de Flutter, texte SkParagraph), seul moteur depuis le 18/11'),
    ('Modules principaux', 'local_screenshot'): ('intégré', 'Download screenshot → canvas.rs', ''),
    ('Modules principaux', 'marketplace_page'): ('non intégré (service en ligne)', '—', 'marketplace FlutterFlow (service en ligne ; la reconstruction ouvre le site dans le navigateur et garde une bibliothèque locale des projets et modèles de la personne, src/marketplace.rs)'),
    ('Modules principaux', 'preview'): ('intégré', 'Preview → actions.rs, ai_builder.rs, app.rs', ''),
    ('Modules principaux', 'project_page'): ('intégré', 'Search or run a command → app.rs, audit_browser.rs, dialogs.rs', "coque de l'éditeur"),
    ('Modules principaux', 'restricted_feature_widgets'): ('non intégré (service en ligne)', '—', "limites d'offre payante (service en ligne)"),
    ('Modules principaux', 'run'): ('intégré', 'Run → actions.rs, ai_builder.rs, ai_tool_groups.rs; Test Mode → dart_preview.rs, dialogs.rs, inspector.rs', ''),
    ('Modules principaux', 'screenshot_util'): ('intégré', 'Download screenshot → canvas.rs', ''),
    ('Modules principaux', 'search_page'): ('intégré', 'Search → actions.rs, ai_builder.rs, ai_tool_groups.rs', ''),
    ('Modules principaux', 'share'): ('non intégré (service en ligne)', '—', 'partage du projet avec un compte (service en ligne)'),
    ('Modules principaux', 'snapshot'): ('intégré', 'Snapshot → versions.rs', ''),
    ('Modules principaux', 'theme_settings_page'): ('intégré', 'Theme → actions.rs, ai_builder.rs, app.rs', ''),
    ('Modules principaux', 'training_example_screenshot'): ('hors périmètre', '—', 'captures pour entraînement interne'),
    ('Modules principaux', 'view_code'): ('intégré', 'View Code → app.rs, codegen/', ''),
    ('Modules principaux', 'workspace_page'): ('intégré', 'Widget Tree → audit_browser.rs, canvas.rs, dialogs.rs', 'détail ci-dessous'),
    ('Réglages du projet', 'admob'): ('intégré', 'AdMob → actions.rs, provider_pages.rs, settings.rs', ''),
    ('Réglages du projet', 'algolia'): ('intégré', 'Algolia → actions.rs, audit.rs, inspector.rs', ''),
    ('Réglages du projet', 'app_values'): ('intégré', 'App Values → app.rs, left.rs, schema.rs; App State → actions.rs, app.rs, audit.rs', ''),
    ('Réglages du projet', 'auth'): ('intégré', 'Authentication → actions.rs, audit.rs, action_exports_files.rs', ''),
    ('Réglages du projet', 'braintree'): ('intégré', 'Braintree → actions.rs, audit.rs, provider_pages.rs', ''),
    ('Réglages du projet', 'codemagic'): ('intégré', 'Deploy to App Store → deployment_pages.rs, settings.rs; Deploy to Play Store → deployment_pages.rs', ''),
    ('Réglages du projet', 'collaboration'): ('intégré', 'Collaboration → audit.rs, project_settings.rs, settings.rs', ''),
    ('Réglages du projet', 'custom_code'): ('intégré', 'Custom Code → actions.rs, audit_browser.rs, bindings.rs', ''),
    ('Réglages du projet', 'dependencies'): ('intégré', 'Project Dependencies → audit.rs, codegen/pubspec.rs, project_settings.rs, settings.rs; Custom Pub Dependencies → settings.rs, setup_pages.rs', ''),
    ('Réglages du projet', 'deployment'): ('intégré', 'Deployment → audit.rs, deployment_pages.rs, integration_pages.rs', ''),
    ('Réglages du projet', 'dynamic_links'): ('intégré', 'Dynamic Links → integration_pages.rs, settings.rs', ''),
    ('Réglages du projet', 'firebase'): ('intégré', 'Firebase → actions.rs, audit.rs, bindings.rs', ''),
    ('Réglages du projet', 'gemini'): ('intégré', 'Gemini → actions.rs, ai_builder.rs, audit.rs', ''),
    ('Réglages du projet', 'general'): ('intégré', 'App Details → general_settings.rs, settings.rs', ''),
    ('Réglages du projet', 'github'): ('intégré', 'GitHub → actions.rs, app.rs, audit.rs', ''),
    ('Réglages du projet', 'google_maps'): ('intégré', 'Google Maps → provider_pages.rs, settings.rs', ''),
    ('Réglages du projet', 'media_assets'): ('intégré', 'App Assets → audit.rs, general_settings.rs, settings.rs; Media → actions.rs, app.rs, audit.rs', ''),
    ('Réglages du projet', 'mux_broadcast'): ('intégré', 'Mux Livestream → provider_pages.rs, settings.rs', ''),
    ('Réglages du projet', 'one_signal'): ('intégré', 'OneSignal → actions.rs, provider_pages.rs, settings.rs', ''),
    ('Réglages du projet', 'postgres'): ('intégré', 'Postgres → project_settings.rs', ''),
    ('Réglages du projet', 'project_publishing'): ('intégré', 'Publish as Library → audit.rs, deployment_pages.rs, settings.rs', ''),
    ('Réglages du projet', 'push_notifications'): ('intégré', 'Push Notifications → audit.rs, deployment_pages.rs, settings.rs', ''),
    ('Réglages du projet', 'razorpay'): ('intégré', 'Razorpay → actions.rs, audit.rs, provider_pages.rs', ''),
    ('Réglages du projet', 'revenue_cat'): ('intégré', 'RevenueCat → actions.rs, audit.rs, bindings.rs', ''),
    ('Réglages du projet', 'skills'): ('intégré', 'AI Skills → audit_browser.rs, settings.rs, skills.rs; Skills → audit_browser.rs, schema.rs, settings.rs', ''),
    ('Réglages du projet', 'sqlite'): ('intégré', 'SQLite → actions.rs, audit.rs, inspector.rs', ''),
    ('Réglages du projet', 'stripe'): ('intégré', 'Stripe → actions.rs, audit.rs, integration_pages.rs', ''),
    ('Réglages du projet', 'supabase'): ('intégré', 'Supabase → audit.rs, deployment_pages.rs, inspector.rs', ''),
    ('Réglages du projet', 'web'): ('intégré', 'Web Deployment → audit.rs, deployment_pages.rs, settings.rs; Web Publishing → deployment_pages.rs', ''),
    ('Éditeur (workspace)', 'actions_editor'): ('intégré', 'Action Flow Editor → actions.rs, app.rs, custom.rs; Open → actions.rs, ai_builder.rs, app.rs', ''),
    ('Éditeur (workspace)', 'actions_panel'): ('intégré', 'Actions → actions.rs, app.rs, audit.rs', ''),
    ('Éditeur (workspace)', 'animations_panel'): ('intégré', 'Animations → app.rs, audit.rs, inspector.rs; + Add Animation → inspector.rs', ''),
    ('Éditeur (workspace)', 'annotations'): ('non intégré (service en ligne)', '—', 'commentaires sur le canevas, stockés en ligne (service en ligne)'),
    ('Éditeur (workspace)', 'canvas_selector_widgets'): ('intégré', 'Fit → actions.rs, audit.rs, bindings.rs', ''),
    ('Éditeur (workspace)', 'canvas_settings'): ('intégré', 'Device frames → page_overview.rs, screen.rs; Show device frame → canvas.rs', ''),
    ('Éditeur (workspace)', 'insert_dialog'): ('intégré', 'Add Page → left.rs, storyboard.rs; Add Component → left.rs', ''),
    ('Éditeur (workspace)', 'new_widget_class_dialog'): ('intégré', 'Create component → general_settings.rs; New page → app.rs, dialogs.rs', ''),
    ('Éditeur (workspace)', 'option_menus'): ('intégré', 'Duplicate → actions.rs, dashboard.rs, inspector.rs; Delete → actions.rs, app.rs, audit_browser.rs', ''),
    ('Éditeur (workspace)', 'overlay_widget'): ('intégré', 'Drag Widgets Into → render.rs', ''),
    ('Éditeur (workspace)', 'page_selection_panel'): ('intégré', 'View All Pages → dialogs.rs, left.rs, page_overview.rs; Search pages → audit_browser.rs, left.rs, page_overview.rs', ''),
    ('Éditeur (workspace)', 'project_tests'): ('intégré', 'Test Pilot → app.rs, dialogs.rs, left.rs; All test runs → test_pilot.rs', ''),
    ('Éditeur (workspace)', 'project_walkthroughs'): ('intégré', 'Walkthrough → actions.rs, audit.rs, general_settings.rs', ''),
    ('Éditeur (workspace)', 'state_management'): ('intégré', 'Page State → actions.rs, bindings.rs, inspector.rs; Local State → inspector.rs; Component State → actions.rs, bindings.rs, inspector.rs', ''),
    ('Éditeur (workspace)', 'storyboard_v2'): ('intégré', 'Storyboard → app.rs, audit.rs, dialogs.rs', ''),
    ('Éditeur (workspace)', 'widget_palette_panel'): ('intégré', 'Widget Palette → audit_browser.rs, dialogs.rs, left.rs; Layout Elements → model.rs', ''),
    ('Éditeur (workspace)', 'widget_properties'): ('intégré', 'Search properties → right.rs; panneaux des widgets → widgets/panel.rs, widgets/<widget>.rs', ''),
    ('Éditeur (workspace)', 'workspace_options_bar'): ('intégré', 'Hide keyboard → canvas.rs; Show keyboard → canvas.rs', ''),
    ('Fonctions du projet', 'collaboration'): ('intégré', 'Collaboration → audit.rs, project_settings.rs, settings.rs', ''),
    ('Fonctions du projet', 'comments'): ('non intégré (service en ligne)', '—', 'commentaires du projet, stockés en ligne (service en ligne)'),
    ('Fonctions du projet', 'component_generator'): ('non intégré (service en ligne)', '—', '« Generate Component » par IA FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'genie'): ('non intégré (service en ligne)', '—', 'génération IA FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'marketplace'): ('non intégré (service en ligne)', '—', 'marketplace FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'onboarding'): ('intégré', 'Walkthrough → actions.rs, audit.rs, general_settings.rs', ''),
    ('Fonctions du projet', 'page_generator'): ('non intégré (service en ligne)', '—', '« Generate Page » par IA FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'runner'): ('intégré', 'Local Run → actions.rs, ai_builder.rs, app.rs', ''),
    ('Fonctions du projet', 'versions'): ('intégré', 'Version history → app.rs, versions.rs; Versions → app.rs, audit.rs, versions.rs', ''),
}

PREFIX = {'Modules principaux': 'flutter_webapp$src$pages$', 'Réglages du projet': 'flutter_webapp$src$pages$app_settings_page$',
          'Éditeur (workspace)': 'flutter_webapp$src$pages$workspace_page$', 'Fonctions du projet': 'flutter_webapp$src$pages$project_page$'}

# Four action classes aren't named *ActionClass (action_catalog.py missed them): class, function, label.
EXTRA = [('ScrollToPercentageClass', '0xc260d8', 'Scroll To'), ('ScrollToIndexClass', '0xc24720', 'Scroll To Index'),
         ('UpdateAppBadgeCountClass', '0xc37aa0', 'Update App Badge Count'), ('DisableActionClass', '0xc14aec', 'Disable Action')]
# Classes whose last string is a hint: the picker's label.
LABELS = {'LocalStateUpdate': 'Update App State / Page / Component State', 'TriggerAppEvent': 'Trigger App Event',
          'Auth': 'Authentication', 'Navigate': 'Navigate To / Navigate Back', 'AddLocalAppEventHandler': 'Add Local App Event Handler',
          'CancelLocalAppEventHandler': 'Cancel Local App Event Handler',
          'CustomInterfaceMethodCall': 'Call Method / Set Field / Call Static Method / Set Static Field'}


def label_of(row):
    """The picker label: the last capitalised string the class loads (hints and warnings skipped)."""
    key = row['cls'][:-len('ActionClass')]
    skip = ('The', 'There', 'Enable', 'Configure', 'Turn on', 'Connect', 'No ', 'Add a ', '+ ')
    candidates = [s for s in row['strings'] if s and s[0].isupper() and len(s) < 50 and not s.startswith(skip)]
    return LABELS.get(key, candidates[-1] if candidates else re.sub(r'(?<!^)(?=[A-Z])', ' ', key))


def action_status(cls, rebuild):
    if cls == 'DisableActionClass':
        return 'intégré'  # an option of the action editor, not a catalogue action
    ids = [i.strip() for i in rebuild.split(',') if i.strip() and i.strip() != '—']
    return 'intégré' if ids and all(f'a("{i}"' in actions_rs for i in ids) else 'non intégré'


def module_status(where, note):
    if where != '—' or note == 'composants partagés':
        return 'intégré'
    if 'service en ligne' in note:
        return 'non intégré (service en ligne)'
    return 'hors périmètre' if 'interne' in note else 'non intégré'


rows = [(row['cls'], row['function'], label_of(row)) for row in json.loads(CATALOG.read_text())] + EXTRA
actions = []
for cls, function, label in rows:
    rebuild, note = ACTIONS[cls]
    actions.append(dict(cls=cls, function=function, label=label, rebuild=rebuild, note=note, status=action_status(cls, rebuild)))
tally = collections.Counter(a['status'] for a in actions)
lines = ['# Inventaire des fonctions de FlutterFlow 7.2.41 et intégration dans la reconstruction', '',
         "Source : les noms de fonctions du programme original (App.framework, SHA-256 f83aba2e…e0, "
         f"{len(names)} fonctions de l'application FlutterFlow) et ses {len(actions)} classes d'actions "
         "(`flutter_webapp/src/actions/actions/*`). Chaque ligne indique où la fonction se trouve dans la "
         "reconstruction. Généré par `scripts/inventory.py`.", '',
         f"## Actions ({len(actions)} dans l'original)", '',
         f"intégré : {tally['intégré']} · non intégré : {tally['non intégré']} · partiel : {tally['partiel']}. Toutes "
         "s'exportent en code Flutter, celui des générateurs de l'original : `src/actions.rs` (catalogue, éditeur, aperçu, "
         "générateurs des premières actions), `src/online_actions.rs` (les huit qui appellent les services du projet), "
         "`src/action_exports.rs` et `action_exports_code.rs`, `_dart.rs`, `_files.rs` (les 51 qui n'écrivaient qu'un "
         "commentaire avant le 17/11) ; le test `every_catalogue_action_exports_code` le garde. Détails : MECHANICS.md, "
         "première section.", '',
         '| Action (original) | Fonction | Dans la reconstruction | Statut | Remarque |', '|---|---|---|---|---|']
for a in sorted(actions, key=lambda a: (a['status'] != 'non intégré', a['label'])):
    lines.append(f"| {a['label']} (`{a['cls']}`) | {a['function']} | {a['rebuild']} | {a['status']} | {a['note']} |")
for group, prefix in PREFIX.items():
    counts = collections.Counter()
    for n in names:
        if n.startswith(prefix):
            rest = n[len(prefix):].split('$')
            if len(rest) > 1:
                counts[rest[0]] += 1
    missing = [m for (g, m) in MODULES if g == group and m not in counts] + [m for m in counts if (group, m) not in MODULES]
    if missing:
        sys.exit(f"{group}: modules without a row or not in the original: {missing}")
    mods = [(m, counts[m], *MODULES[(group, m)]) for m in sorted(counts)]
    tally = collections.Counter(module_status(where, note) for _, _, _, where, note in mods)
    lines += ['', f"## {group} ({len(mods)} modules)", '', ' · '.join(f"{k} : {v}" for k, v in sorted(tally.items())), '',
              '| Module original | Fonctions | Statut | Où dans la reconstruction | Remarque |', '|---|---|---|---|---|']
    for module, functions, status, where, note in mods:
        computed = module_status(where, note)
        if computed != status:
            sys.exit(f"{group}/{module}: the table says {status}, its row gives {computed}")
        lines.append(f"| {module} | {functions} | {status} | {where} | {note} |")
lines += ['', "Limites : « intégré » veut dire que la fonction existe et est reliée dans la reconstruction, "
          "pas qu'elle se comporte à 100 % comme l'original. Les services en ligne de FlutterFlow (compte, "
          "Firebase hébergé, génération IA en ligne, publication) ne peuvent pas être reproduits hors ligne."]
text = '\n'.join(lines) + '\n'
target = APP / 'INVENTORY.md'
if '--check' in sys.argv[1:]:
    same = target.read_text() == text
    print('INVENTORY.md est à jour.' if same else 'INVENTORY.md diffère de ce que le script écrit.')
    sys.exit(0 if same else 1)
target.write_text(text)
print(f"INVENTORY.md : {len(actions)} actions ({dict(collections.Counter(a['status'] for a in actions))}).")

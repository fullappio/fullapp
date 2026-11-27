"""INVENTORY.md: the original's functions (its Dart module names and its action classes, read in the evidence of
FlutterFlow 7.2.41) and where each one is in the rebuild.

    python3 -I script/inventory.py          writes INVENTORY.md
    python3 -I script/inventory.py --check  says whether INVENTORY.md is what it would write (exit 1 if not)

Read from the original (evidence/, kept outside git): the function names of its module (snapshot addNames.py), each
action class's function and strings (editor-chrome-deep20261112/action-catalog.json), hence the counts, the addresses
and the actions' labels. Kept here, by hand: where each module and action is in the rebuild and the remarks (the
tables below); an action is « intégré » only if each of its catalogue ids is in module/build/src/action/mod.rs, a module only if its
row names a place (or it is the shared components). Replaces evidence/editor-chrome-deep20261112/inventory.py (13/11), which found the places by
searching the sources and no longer gave the table kept up to date by hand."""
import collections, json, re, sys
from pathlib import Path

APP = Path(__file__).resolve().parent.parent
EVIDENCE = APP / 'evidence'
SNAP = EVIDENCE / 'page-overview-deep20261111/snapshot'
CATALOG = EVIDENCE / 'editor-chrome-deep20261112/action-catalog.json'
names = re.findall(r'"(flutter_webapp\$src\$[^"]+)"', (SNAP / 'ida_script/addNames.py').read_text())
actions_rs = (APP / 'module/build/core/src/action/mod.rs').read_text()

# Action class → (the rebuild's catalogue ids, remark).
ACTIONS = {
    'CustomInterfaceMethodCallActionClass': ('class_call_method, class_set_field, class_call_static_method, class_set_static_field', 'ajouté (module/build/src/editor/data/custom_classes.rs)'),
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
    ('Modules principaux', 'agent_builder'): ('intégré', 'AI Agents → studio/dialogs.rs, editor/left/mod.rs, editor/data/schema.rs', ''),
    ('Modules principaux', 'api_config_page'): ('intégré', 'API Calls → studio/mod.rs, studio/dialogs.rs, editor/property/inspector.rs; API Call → action/mod.rs, studio/mod.rs, gate/audit.rs', ''),
    ('Modules principaux', 'app_events'): ('intégré', 'App Events → studio/dialogs.rs, editor/left/mod.rs, editor/data/schema.rs', ''),
    ('Modules principaux', 'app_settings_page'): ('intégré', 'Settings → action/mod.rs, studio/mod.rs, gate/audit.rs', 'détail ci-dessous'),
    ('Modules principaux', 'auth_v2'): ('non intégré (service en ligne)', '—', 'connexion au compte FlutterFlow (service en ligne)'),
    ('Modules principaux', 'branch'): ('intégré', 'Branches → setting/project_setup/collab/branch.rs, setting/project_setup/collab/page.rs', ''),
    ('Modules principaux', 'common'): ('intégré', '—', 'composants partagés'),
    ('Modules principaux', 'community'): ('non intégré (service en ligne)', '—', 'communauté FlutterFlow (service en ligne)'),
    ('Modules principaux', 'dashboard_page'): ('intégré', 'Dashboard → studio/mod.rs, gate/audit.rs, dashboard/mod.rs; Back to Dashboard → studio/mod.rs', ''),
    ('Modules principaux', 'data_schema_page'): ('intégré', 'Data Types → editor/left/mod.rs, editor/data/schema.rs, setting/mod.rs; Enums → gate/audit.rs, editor/left/mod.rs, editor/data/schema.rs', ''),
    ('Modules principaux', 'database_page'): ('intégré', 'Firestore → studio/mod.rs, gate/audit.rs, studio/dialogs.rs', ''),
    ('Modules principaux', 'debug'): ('intégré', 'Logs → studio/mod.rs, studio/dialogs.rs, run/localrun.rs', ''),
    ('Modules principaux', 'firebase_analytics'): ('intégré', 'Google Analytics → setting/integration/analytics.rs, setting/mod.rs; Log Firebase Event → action/mod.rs', ''),
    ('Modules principaux', 'firebase_crashlytics'): ('intégré', 'Crashlytics → setting/project_setup/firebase/export.rs, setting/project_setup/firebase/page.rs', ''),
    ('Modules principaux', 'firebase_performance_monitoring'): ('intégré', 'Performance Monitoring → setting/project_setup/firebase/export.rs, setting/project_setup/firebase/page.rs', ''),
    ('Modules principaux', 'firestore_content_manager'): ('non intégré (service en ligne)', '—', 'édition des données Firestore hébergées (service en ligne)'),
    ('Modules principaux', 'flutter_render_page'): ('intégré', 'Fit → action/mod.rs, gate/audit.rs, core/bindings.rs; canevas → editor/canvas/mod.rs, layout/, text_engine/', 'rendu du canevas : moteur exact (mise en page de Flutter, texte SkParagraph), seul moteur depuis le 18/11'),
    ('Modules principaux', 'local_screenshot'): ('intégré', 'Download screenshot → editor/canvas/mod.rs', ''),
    ('Modules principaux', 'marketplace_page'): ('non intégré (service en ligne)', '—', 'marketplace FlutterFlow (service en ligne ; la reconstruction ouvre le site dans le navigateur et garde une bibliothèque locale des projets et modèles de la personne, module/build/src/marketplace/mod.rs)'),
    ('Modules principaux', 'preview'): ('intégré', 'Preview → action/mod.rs, ai_builder/, studio/mod.rs', ''),
    ('Modules principaux', 'project_page'): ('intégré', 'Search or run a command → studio/mod.rs, gate/audit_browser.rs, studio/dialogs.rs', "coque de l'éditeur"),
    ('Modules principaux', 'restricted_feature_widgets'): ('non intégré (service en ligne)', '—', "limites d'offre payante (service en ligne)"),
    ('Modules principaux', 'run'): ('intégré', 'Run → action/mod.rs, ai_builder/, ai/tool_groups.rs; Test Mode → run/dart_preview/mod.rs, studio/dialogs.rs, editor/property/inspector.rs', ''),
    ('Modules principaux', 'screenshot_util'): ('intégré', 'Download screenshot → editor/canvas/mod.rs', ''),
    ('Modules principaux', 'search_page'): ('intégré', 'Search → action/mod.rs, ai_builder/, ai/tool_groups.rs', ''),
    ('Modules principaux', 'share'): ('non intégré (service en ligne)', '—', 'partage du projet avec un compte (service en ligne)'),
    ('Modules principaux', 'snapshot'): ('intégré', 'Snapshot → editor/versions.rs', ''),
    ('Modules principaux', 'theme_settings_page'): ('intégré', 'Theme → action/mod.rs, ai_builder/, studio/mod.rs', ''),
    ('Modules principaux', 'training_example_screenshot'): ('hors périmètre', '—', 'captures pour entraînement interne'),
    ('Modules principaux', 'view_code'): ('intégré', 'View Code → studio/mod.rs, codegen/', ''),
    ('Modules principaux', 'workspace_page'): ('intégré', 'Widget Tree → gate/audit_browser.rs, editor/canvas/mod.rs, studio/dialogs.rs', 'détail ci-dessous'),
    ('Réglages du projet', 'admob'): ('intégré', 'AdMob → action/mod.rs, setting/integration/admob.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'algolia'): ('intégré', 'Algolia → action/mod.rs, gate/audit.rs, editor/property/inspector.rs', ''),
    ('Réglages du projet', 'app_values'): ('intégré', 'App Values → studio/mod.rs, editor/left/mod.rs, editor/data/schema.rs; App State → action/mod.rs, studio/mod.rs, gate/audit.rs', ''),
    ('Réglages du projet', 'auth'): ('intégré', 'Authentication → action/mod.rs, gate/audit.rs, action/export/files.rs', ''),
    ('Réglages du projet', 'braintree'): ('intégré', 'Braintree → action/mod.rs, gate/audit.rs, setting/integration/payment/page.rs', ''),
    ('Réglages du projet', 'codemagic'): ('intégré', 'Deploy to App Store → setting/app_setting/mobile_deployment.rs, setting/mod.rs; Deploy to Play Store → setting/app_setting/mobile_deployment.rs', ''),
    ('Réglages du projet', 'collaboration'): ('intégré', 'Collaboration → gate/audit.rs, setting/project_setup/collab/page.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'custom_code'): ('intégré', 'Custom Code → action/mod.rs, gate/audit_browser.rs, core/bindings.rs', ''),
    ('Réglages du projet', 'dependencies'): ('intégré', 'Project Dependencies → gate/audit.rs, codegen/pubspec.rs, setting/project_setup/dependency/model.rs, setting/project_setup/dependency/page.rs; Custom Pub Dependencies → setting/project_setup/dependency/model.rs, setting/project_setup/dependency/page.rs', ''),
    ('Réglages du projet', 'deployment'): ('intégré', 'Deployment → gate/audit.rs, setting/app_setting/mobile_deployment.rs, setting/app_setting/web_deployment/mod.rs', ''),
    ('Réglages du projet', 'dynamic_links'): ('intégré', 'Dynamic Links → setting/project_setup/dynamic_links.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'firebase'): ('intégré', 'Firebase → action/mod.rs, gate/audit.rs, core/bindings.rs', ''),
    ('Réglages du projet', 'gemini'): ('intégré', 'Gemini → action/mod.rs, ai_builder/, gate/audit.rs', ''),
    ('Réglages du projet', 'general'): ('intégré', 'App Details → setting/general/app_details.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'github'): ('intégré', 'GitHub → action/mod.rs, studio/mod.rs, gate/audit.rs', ''),
    ('Réglages du projet', 'google_maps'): ('intégré', 'Google Maps → setting/integration/maps.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'media_assets'): ('intégré', 'App Assets → setting/general/app_assets.rs, gate/audit.rs, setting/mod.rs; Media → action/mod.rs, studio/mod.rs, gate/audit.rs', ''),
    ('Réglages du projet', 'mux_broadcast'): ('intégré', 'Mux Livestream → setting/integration/mux.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'one_signal'): ('intégré', 'OneSignal → action/mod.rs, setting/integration/onesignal.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'postgres'): ('intégré', 'Postgres → setting/integration/supabase/backend.rs', ''),
    ('Réglages du projet', 'project_publishing'): ('intégré', 'Publish as Library → gate/audit.rs, setting/app_setting/library/mod.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'push_notifications'): ('intégré', 'Push Notifications → gate/audit.rs, setting/app_setting/push.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'razorpay'): ('intégré', 'Razorpay → action/mod.rs, gate/audit.rs, setting/integration/payment/page.rs', ''),
    ('Réglages du projet', 'revenue_cat'): ('intégré', 'RevenueCat → action/mod.rs, gate/audit.rs, core/bindings.rs', ''),
    ('Réglages du projet', 'skills'): ('intégré', 'AI Skills → gate/audit_browser.rs, setting/mod.rs, ai/skills.rs; Skills → gate/audit_browser.rs, editor/data/schema.rs, setting/mod.rs', ''),
    ('Réglages du projet', 'sqlite'): ('intégré', 'SQLite → action/mod.rs, gate/audit.rs, editor/property/inspector.rs', ''),
    ('Réglages du projet', 'stripe'): ('intégré', 'Stripe → action/mod.rs, gate/audit.rs, setting/integration/payment/page.rs', ''),
    ('Réglages du projet', 'supabase'): ('intégré', 'Supabase → gate/audit.rs, editor/property/inspector.rs, setting/integration/supabase/page.rs', ''),
    ('Réglages du projet', 'web'): ('intégré', 'Web Deployment → gate/audit.rs, setting/mod.rs, setting/app_setting/web_deployment/mod.rs; Web Publishing → setting/app_setting/web_deployment/mod.rs', ''),
    ('Éditeur (workspace)', 'actions_editor'): ('intégré', 'Action Flow Editor → action/mod.rs, studio/mod.rs, editor/code/custom.rs; Open → action/mod.rs, ai_builder/, studio/mod.rs', ''),
    ('Éditeur (workspace)', 'actions_panel'): ('intégré', 'Actions → action/mod.rs, studio/mod.rs, gate/audit.rs', ''),
    ('Éditeur (workspace)', 'animations_panel'): ('intégré', 'Animations → studio/mod.rs, gate/audit.rs, editor/property/inspector.rs; + Add Animation → editor/property/inspector.rs', ''),
    ('Éditeur (workspace)', 'annotations'): ('non intégré (service en ligne)', '—', 'commentaires sur le canevas, stockés en ligne (service en ligne)'),
    ('Éditeur (workspace)', 'canvas_selector_widgets'): ('intégré', 'Fit → action/mod.rs, gate/audit.rs, core/bindings.rs', ''),
    ('Éditeur (workspace)', 'canvas_settings'): ('intégré', 'Device frames → editor/canvas/page_overview.rs, editor/canvas/screen.rs; Show device frame → editor/canvas/mod.rs', ''),
    ('Éditeur (workspace)', 'insert_dialog'): ('intégré', 'Add Page → editor/left/mod.rs, editor/canvas/storyboard.rs; Add Component → editor/left/mod.rs', ''),
    ('Éditeur (workspace)', 'new_widget_class_dialog'): ('intégré', 'Create component → setting/general/nav_bar_component.rs; New page → studio/mod.rs, studio/dialogs.rs', ''),
    ('Éditeur (workspace)', 'option_menus'): ('intégré', 'Duplicate → action/mod.rs, dashboard/mod.rs, editor/property/inspector.rs; Delete → action/mod.rs, studio/mod.rs, gate/audit_browser.rs', ''),
    ('Éditeur (workspace)', 'overlay_widget'): ('intégré', 'Drag Widgets Into → render/mod.rs', ''),
    ('Éditeur (workspace)', 'page_selection_panel'): ('intégré', 'View All Pages → studio/dialogs.rs, editor/left/mod.rs, editor/canvas/page_overview.rs; Search pages → gate/audit_browser.rs, editor/left/mod.rs, editor/canvas/page_overview.rs', ''),
    ('Éditeur (workspace)', 'project_tests'): ('intégré', 'Test Pilot → studio/mod.rs, studio/dialogs.rs, editor/left/mod.rs; All test runs → editor/test_pilot.rs', ''),
    ('Éditeur (workspace)', 'project_walkthroughs'): ('intégré', 'Walkthrough → action/mod.rs, gate/audit.rs, setting/general/walkthroughs.rs', ''),
    ('Éditeur (workspace)', 'state_management'): ('intégré', 'Page State → action/mod.rs, core/bindings.rs, editor/property/inspector.rs; Local State → editor/property/inspector.rs; Component State → action/mod.rs, core/bindings.rs, editor/property/inspector.rs', ''),
    ('Éditeur (workspace)', 'storyboard_v2'): ('intégré', 'Storyboard → studio/mod.rs, gate/audit.rs, studio/dialogs.rs', ''),
    ('Éditeur (workspace)', 'widget_palette_panel'): ('intégré', 'Widget Palette → gate/audit_browser.rs, studio/dialogs.rs, editor/left/mod.rs; Layout Elements → core/model/mod.rs', ''),
    ('Éditeur (workspace)', 'widget_properties'): ('intégré', 'Search properties → editor/property/mod.rs; panneaux des widgets → widget/panel.rs, widget/<widget>.rs', ''),
    ('Éditeur (workspace)', 'workspace_options_bar'): ('intégré', 'Hide keyboard → editor/canvas/mod.rs; Show keyboard → editor/canvas/mod.rs', ''),
    ('Fonctions du projet', 'collaboration'): ('intégré', 'Collaboration → gate/audit.rs, setting/project_setup/collab/page.rs, setting/mod.rs', ''),
    ('Fonctions du projet', 'comments'): ('non intégré (service en ligne)', '—', 'commentaires du projet, stockés en ligne (service en ligne)'),
    ('Fonctions du projet', 'component_generator'): ('non intégré (service en ligne)', '—', '« Generate Component » par IA FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'genie'): ('non intégré (service en ligne)', '—', 'génération IA FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'marketplace'): ('non intégré (service en ligne)', '—', 'marketplace FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'onboarding'): ('intégré', 'Walkthrough → action/mod.rs, gate/audit.rs, setting/general/walkthroughs.rs', ''),
    ('Fonctions du projet', 'page_generator'): ('non intégré (service en ligne)', '—', '« Generate Page » par IA FlutterFlow (service en ligne)'),
    ('Fonctions du projet', 'runner'): ('intégré', 'Local Run → action/mod.rs, ai_builder/, studio/mod.rs', ''),
    ('Fonctions du projet', 'versions'): ('intégré', 'Version history → studio/mod.rs, editor/versions.rs; Versions → studio/mod.rs, gate/audit.rs, editor/versions.rs', ''),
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
         "reconstruction. Généré par `script/inventory.py`.", '',
         f"## Actions ({len(actions)} dans l'original)", '',
         f"intégré : {tally['intégré']} · non intégré : {tally['non intégré']} · partiel : {tally['partiel']}. Toutes "
         "s'exportent en code Flutter, celui des générateurs de l'original : `module/build/src/action/mod.rs` (catalogue, éditeur, aperçu, "
         "générateurs des premières actions), `module/build/src/action/online.rs` (les huit qui appellent les services du projet), "
         "`module/build/src/action/export/mod.rs` et `action/export/code.rs`, `_dart.rs`, `_files.rs` (les 51 qui n'écrivaient qu'un "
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
target = APP / 'doc/inventaire/INVENTORY.md'
if '--check' in sys.argv[1:]:
    same = target.read_text() == text
    print('INVENTORY.md est à jour.' if same else 'INVENTORY.md diffère de ce que le script écrit.')
    sys.exit(0 if same else 1)
target.write_text(text)
print(f"INVENTORY.md : {len(actions)} actions ({dict(collections.Counter(a['status'] for a in actions))}).")

# Inventaire des fonctions de FlutterFlow 7.2.41 et intégration dans la reconstruction

Source : les noms de fonctions du programme original (App.framework, SHA-256 f83aba2e…e0, 43879 fonctions de l'application FlutterFlow) et ses 94 classes d'actions (`flutter_webapp/src/actions/actions/*`). Chaque ligne indique où la fonction se trouve dans la reconstruction. Généré par `script/inventory.py`.

## Actions (94 dans l'original)

intégré : 94 · non intégré : 0 · partiel : 0. Toutes s'exportent en code Flutter, celui des générateurs de l'original : `module/build/src/action/mod.rs` (catalogue, éditeur, aperçu, générateurs des premières actions), `module/build/src/action/online.rs` (les huit qui appellent les services du projet), `module/build/src/action/export/mod.rs` et `action/export/code.rs`, `_dart.rs`, `_files.rs` (les 51 qui n'écrivaient qu'un commentaire avant le 17/11) ; le test `every_catalogue_action_exports_code` le garde. Détails : MECHANICS.md, première section.

| Action (original) | Fonction | Dans la reconstruction | Statut | Remarque |
|---|---|---|---|---|
| AI Agent (`AiAgentActionClass`) | 0x2449258 | ai_agent | intégré |  |
| AdMob (`AdMobActionClass`) | 0x2448d24 | admob | intégré |  |
| Add Local App Event Handler (`AddLocalAppEventHandlerActionClass`) | 0x2448bd4 | add_local_app_event_handler | intégré | ajouté ; export selon 0x1134ec0 |
| Algolia Search (`AlgoliaSearchActionClass`) | 0x2449f04 | algolia_search | intégré |  |
| Animation (`AnimationActionClass`) | 0x2449fdc | widget_animation | intégré |  |
| Authentication (`AuthActionClass`) | 0x244a080 | login | intégré |  |
| Biometric Verification (`BiometricVerificationActionClass`) | 0x244a62c | biometric_verification | intégré | ajouté |
| Bottom Sheet (`BottomSheetActionClass`) | 0x244a774 | bottom_sheet | intégré |  |
| Braintree Payment (`BraintreeActionClass`) | 0x244a9e0 | braintree | intégré |  |
| Call Method / Set Field / Call Static Method / Set Static Field (`CustomInterfaceMethodCallActionClass`) | 0x244c680 | class_call_method, class_set_field, class_call_static_method, class_set_static_field | intégré | ajouté (module/build/src/editor/data/custom_classes.rs) |
| Call Number (`CallNumberActionClass`) | 0x244aaf0 | call_number | intégré | ajouté |
| Cancel Local App Event Handler (`CancelLocalAppEventHandlerActionClass`) | 0x244ac04 | cancel_local_app_event_handler | intégré | ajouté ; export selon 0x1140a74 |
| Cancel Streaming Response Subscription (`CancelStreamingResponseSubscriptionActionClass`) | 0x244ad50 | cancel_streaming_response | intégré | ajouté avec les réponses d'API en continu (« Process Streaming Response ») ; export selon le pool 0x6bbf0 |
| Clear All/Select All (`MultiselectWidgetActionClass`) | 0x24506c4 | multiselect | intégré |  |
| Clear Query Cache (`ClearQueryCacheActionClass`) | 0x244b12c | clear_query_cache | intégré | ajouté ; export selon 0x1141860 |
| Clear Signatures (`ClearSignatureActionClass`) | 0x244b28c | clear_signatures | intégré | ajouté ; export selon 0x1141cc0 |
| Clear Text Fields/Pin Codes (`ClearTextFieldActionActionClass`) | 0x244b358 | clear_text_fields | intégré |  |
| Clear Uploaded Data (`ClearUploadedDataActionClass`) | 0x244b424 | clear_uploaded_data | intégré |  |
| Color Picker (`ColorPickerActionClass`) | 0x244b668 | color_picker | intégré |  |
| Control Carousel (`CarouselActionClass`) | 0x244aee8 | carousel | intégré |  |
| Control Data Table (`DataTableActionClass`) | 0x244d16c | data_table | intégré |  |
| Control Flippable Card (`ControlFlippableCardActionClass`) | 0x244b804 | flippable_card | intégré |  |
| Control Page View (`PageViewActionClass`) | 0x24512c0 | page_view | intégré |  |
| Control Swipeable Stack (`SwipeableStackActionClass`) | 0x24556dc | swipeable_stack | intégré |  |
| Control Tab Bar (`TabBarActionClass`) | 0x2455814 | tab_bar | intégré |  |
| Copy to Clipboard (`CopyToClipboardActionClass`) | 0x244b9b4 | copy_to_clipboard | intégré |  |
| Custom Action (`CustomActionActionClass`) | 0x244bab4 | custom_action | intégré |  |
| Custom Cloud Function Call (`CustomCloudFunctionCallActionClass`) | 0x244c9a4 | cloud_function_call | intégré | ajouté ; export selon le pool 0x6b820…0x6b900 (cloud_functions) |
| Date/Time Picker (`DatePickerActionClass`) | 0x244e398 | date_time_picker | intégré | ajouté |
| Debug Log (`DebugLogActionClass`) | 0x244e4bc | debug_log | intégré |  |
| Delete Data (`DeleteDataActionClass`) | 0x244e614 | delete_data | intégré | ajouté ; Firebase Storage ou Supabase Storage (pool 0x6b270…0x6b290) |
| Disable Action (`DisableActionClass`) | 0xc14aec | — | intégré | option « Disable Action » de l'éditeur d'actions |
| Dismiss Custom Dialog (`AlertDialogActionClass`) | 0x2449bfc | alert_dialog | intégré |  |
| Download File (`DownloadFileActionClass`) | 0x244e748 | download_file | intégré |  |
| Drawer (`DrawerActionClass`) | 0x244e884 | open_drawer | intégré |  |
| Execute Callback (`ExecuteCallbackActionClass`) | 0x244f5b4 | execute_callback | intégré |  |
| Execute Custom Code (`CustomCodeCallActionClass`) | 0x244d018 | custom_function | intégré |  |
| Expand Image (`ExpandImageActionClass`) | 0x244f6dc | expand_image | intégré |  |
| Gemini (`GeminiActionClass`) | 0x244f908 | gemini | intégré |  |
| Generate Current Page Link (`GenerateCurrentPageLinkActionClass`) | 0x244fc5c | generate_current_page_link | intégré | ajouté ; lien profond ordinaire (Firebase Dynamic Links arrêté) ; les liens courts FlutterFlow Dynamic Links dépendent du compte FlutterFlow |
| Google Analytics Event (`FirebaseAnalyticsActionActionClass`) | 0x244f7e8 | firebase_analytics | intégré |  |
| Google Map (`GoogleMapActionClass`) | 0x244fe30 | google_map | intégré |  |
| Group Chat Action (`ChatActionActionClass`) | 0x244b020 | group_chat | intégré | ajouté ; FFChatManager sur Firestore (pool 0x6bb38…0x6bb90) |
| Haptic Feedback (`HapticFeedbackActionClass`) | 0x244ff74 | haptic_feedback | intégré |  |
| Hide Snack Bar (`HideSnackBarActionClass`) | 0x2450098 | hide_snack_bar | intégré |  |
| Image Generation Agent (`AiImageGenActionClass`) | 0x2449490 | image_gen | intégré |  |
| Launch Map (`MapLauncherActionClass`) | 0x24505fc | map_launcher | intégré |  |
| Launch URL (`LaunchUrlActionClass`) | 0x24501b8 | launch_url | intégré |  |
| Navigate To / Navigate Back (`NavigateActionClass`) | 0x2450860 | navigate_to | intégré |  |
| OneSignal (`OneSignalActionClass`) | 0x2451004 | onesignal | intégré |  |
| Play Sound (`PlaySoundActionClass`) | 0x24513f8 | play_sound | intégré | ajouté |
| Project App Action Blocks (`ExecuteActionComponentActionClass`) | 0x244eb04 | action_block | intégré |  |
| Razorpay Payment (`RazorpayActionClass`) | 0x2451510 | razorpay | intégré |  |
| Refresh Database Request (`RefreshDatabaseRequestActionClass`) | 0x24517d0 | refresh_database_request | intégré |  |
| Request Permissions (`RequestPermissionsActionClass`) | 0x245188c | request_permissions | intégré |  |
| Reset Form Fields (`ResetFormFieldActionClass`) | 0x24519f8 | reset_form_fields | intégré |  |
| RevenueCat (`RevenueCatActionClass`) | 0x2451d68 | revenuecat | intégré |  |
| SQLite Query (`DatabaseActionClass`) | 0x244d23c | create_document | intégré |  |
| STT Agent (`AiSttActionClass`) | 0x2449674 | speech_to_text | intégré |  |
| Scan Barcode/QR Code (`BarcodeScannerActionClass`) | 0x244a548 | scan_barcode | intégré | ajouté |
| Scroll To (`ScrollToPercentageClass`) | 0xc260d8 | scroll_to | intégré | refait selon scrollToPercentageActionCode 0x1159d5c (cible, type de décalage, durée, courbe) |
| Scroll To Index (`ScrollToIndexClass`) | 0xc24720 | scroll_to_index | intégré | fait selon scrollToIndexActionCode 0x1159960 et _generatePositionedListViewCode 0x45cb04 (liste générée en ScrollablePositionedList, erreurs 0x11cc2bc) |
| Semantics Announce (`SemanticsAnnounceActionClass`) | 0x245323c | semantics_announce | intégré |  |
| Send Email (`SendEmailActionClass`) | 0x24533b8 | send_email | intégré | ajouté |
| Send SMS (`SendSMSActionClass`) | 0x24534c4 | send_sms | intégré | ajouté |
| Set App Language (`SetAppLanguageActionClass`) | 0x24535e8 | set_app_language | intégré |  |
| Set Dark Mode Settings (`SetDarkModeSettingActionClass`) | 0x2453758 | set_dark_mode | intégré |  |
| Set Form Field (`SetFormFieldActionClass`) | 0x2453820 | set_form_field | intégré |  |
| Share (`ShareActionClass`) | 0x245407c | share | intégré |  |
| Show Snack Bar (`SnackBarActionClass`) | 0x2454238 | show_snack_bar | intégré |  |
| Simple Search (On Device) (`SimpleSearchActionClass`) | 0x2454178 | simple_search | intégré |  |
| Start Audio Recording (`StartAudioRecordActionClass`) | 0x245443c | start_audio_recording | intégré |  |
| Start Periodic Action (`StartPeriodicActionClass`) | 0x2454578 | start_periodic_action | intégré | ajouté |
| Stop Audio Recording (`StopAudioRecordActionClass`) | 0x245468c | stop_audio_recording | intégré |  |
| Stop Periodic Action (`StopPeriodicActionClass`) | 0x2454918 | stop_periodic_action | intégré | ajouté |
| Stop Sound (`StopSoundActionClass`) | 0x2454a4c | stop_sound | intégré | ajouté |
| Stripe Payment (`StripeActionClass`) | 0x2454ccc | stripe_payment | intégré |  |
| Supabase Edge Function Call (`SupabaseEdgeFunctionCallActionClass`) | 0x2454ddc | supabase_edge_function_call | intégré | ajouté ; Edge Functions déclarées dans l'onglet Cloud Functions (pool 0x6b770…0x6b7c8) |
| Supabase Rpc Call (`SupabaseRpcCallActionClass`) | 0x24551c4 | supabase_rpc_call | intégré | ajouté ; fonctions Postgres du schéma importé (pool 0x6b628…0x6b698) |
| TTS Agent (`AiTtsActionClass`) | 0x2449858 | text_to_speech | intégré |  |
| Timer (`TimerActionClass`) | 0x2455998 | timer | intégré |  |
| Toggle Expandable Widget (`ToggleExpandableWidgetActionClass`) | 0x2455b4c | toggle_expandable | intégré |  |
| Trigger App Event (`TriggerAppEventActionClass`) | 0x2455d08 | trigger_app_event | intégré | export selon 0x11629a8 |
| Trigger Push Notification (`TriggerPushNotificationActionClass`) | 0x2455e4c | trigger_push_notification | intégré |  |
| Update App Badge Count (`UpdateAppBadgeCountClass`) | 0xc37aa0 | update_app_badge_count | intégré |  |
| Update App State / Page / Component State (`LocalStateUpdateActionClass`) | 0x24502d8 | update_page_state | intégré |  |
| Update State (`RebuildActionClass`) | 0x2451620 | rebuild | intégré |  |
| Update Text Scaling Factor (`UpdateTextScalingFactorActionClass`) | 0x245605c | update_text_scaling | intégré |  |
| Upload Data (`UploadDataActionClass`) | 0x2456200 | upload_save_media | intégré |  |
| Upload Signature (`UploadSignatureActionClass`) | 0x2456614 | upload_signature | intégré | ajouté ; envoi vers Firebase Storage (dossier de l'utilisateur) selon 0x1166948 |
| Validate Form (`ValidateFormActionActionClass`) | 0x24566e0 | validate_form | intégré |  |
| Video Generation Agent (`AiVideoGenActionClass`) | 0x2449a30 | video_gen | intégré |  |
| Wait (Delay) (`WaitActionActionClass`) | 0x24567ac | wait | intégré |  |
| Walkthrough (`WalkthroughActionClass`) | 0x2456870 | walkthrough | intégré |  |

## Modules principaux (31 modules)

hors périmètre : 1 · intégré : 24 · non intégré (service en ligne) : 6

| Module original | Fonctions | Statut | Où dans la reconstruction | Remarque |
|---|---|---|---|---|
| agent_builder | 340 | intégré | AI Agents → studio/dialogs.rs, editor/left/mod.rs, editor/data/schema.rs |  |
| api_config_page | 1336 | intégré | API Calls → studio/mod.rs, studio/dialogs.rs, editor/property/inspector.rs; API Call → action/mod.rs, studio/mod.rs, gate/audit.rs |  |
| app_events | 146 | intégré | App Events → studio/dialogs.rs, editor/left/mod.rs, editor/data/schema.rs |  |
| app_settings_page | 5992 | intégré | Settings → action/mod.rs, studio/mod.rs, gate/audit.rs | détail ci-dessous |
| auth_v2 | 131 | non intégré (service en ligne) | — | connexion au compte FlutterFlow (service en ligne) |
| branch | 894 | intégré | Branches → setting/project_setup/collab/branch.rs, setting/project_setup/collab/page.rs |  |
| common | 8 | intégré | — | composants partagés |
| community | 4 | non intégré (service en ligne) | — | communauté FlutterFlow (service en ligne) |
| dashboard_page | 1689 | intégré | Dashboard → studio/mod.rs, gate/audit.rs, dashboard/mod.rs; Back to Dashboard → studio/mod.rs |  |
| data_schema_page | 350 | intégré | Data Types → editor/left/mod.rs, editor/data/schema.rs, setting/mod.rs; Enums → gate/audit.rs, editor/left/mod.rs, editor/data/schema.rs |  |
| database_page | 233 | intégré | Firestore → studio/mod.rs, gate/audit.rs, studio/dialogs.rs |  |
| debug | 662 | intégré | Logs → studio/mod.rs, studio/dialogs.rs, run/localrun.rs |  |
| firebase_analytics | 17 | intégré | Google Analytics → setting/integration/analytics.rs, setting/mod.rs; Log Firebase Event → action/mod.rs |  |
| firebase_crashlytics | 3 | intégré | Crashlytics → setting/project_setup/firebase/export.rs, setting/project_setup/firebase/page.rs |  |
| firebase_performance_monitoring | 4 | intégré | Performance Monitoring → setting/project_setup/firebase/export.rs, setting/project_setup/firebase/page.rs |  |
| firestore_content_manager | 183 | non intégré (service en ligne) | — | édition des données Firestore hébergées (service en ligne) |
| flutter_render_page | 546 | intégré | Fit → action/mod.rs, gate/audit.rs, core/bindings.rs; canevas → editor/canvas/mod.rs, layout/, text_engine/ | rendu du canevas : moteur exact (mise en page de Flutter, texte SkParagraph), seul moteur depuis le 18/11 |
| local_screenshot | 1 | intégré | Download screenshot → editor/canvas/mod.rs |  |
| marketplace_page | 25 | non intégré (service en ligne) | — | marketplace FlutterFlow (service en ligne ; la reconstruction ouvre le site dans le navigateur et garde une bibliothèque locale des projets et modèles de la personne, module/build/src/marketplace/mod.rs) |
| preview | 162 | intégré | Preview → action/mod.rs, ai_builder/, studio/mod.rs |  |
| project_page | 2834 | intégré | Search or run a command → studio/mod.rs, gate/audit_browser.rs, studio/dialogs.rs | coque de l'éditeur |
| restricted_feature_widgets | 116 | non intégré (service en ligne) | — | limites d'offre payante (service en ligne) |
| run | 35 | intégré | Run → action/mod.rs, ai_builder/, ai/tool_groups.rs; Test Mode → run/dart_preview/mod.rs, studio/dialogs.rs, editor/property/inspector.rs |  |
| screenshot_util | 10 | intégré | Download screenshot → editor/canvas/mod.rs |  |
| search_page | 123 | intégré | Search → action/mod.rs, ai_builder/, ai/tool_groups.rs |  |
| share | 12 | non intégré (service en ligne) | — | partage du projet avec un compte (service en ligne) |
| snapshot | 11 | intégré | Snapshot → editor/versions.rs |  |
| theme_settings_page | 1184 | intégré | Theme → action/mod.rs, ai_builder/, studio/mod.rs |  |
| training_example_screenshot | 6 | hors périmètre | — | captures pour entraînement interne |
| view_code | 137 | intégré | View Code → studio/mod.rs, codegen/ |  |
| workspace_page | 5781 | intégré | Widget Tree → gate/audit_browser.rs, editor/canvas/mod.rs, studio/dialogs.rs | détail ci-dessous |

## Réglages du projet (29 modules)

intégré : 29

| Module original | Fonctions | Statut | Où dans la reconstruction | Remarque |
|---|---|---|---|---|
| admob | 24 | intégré | AdMob → action/mod.rs, setting/integration/admob.rs, setting/mod.rs |  |
| algolia | 29 | intégré | Algolia → action/mod.rs, gate/audit.rs, editor/property/inspector.rs |  |
| app_values | 151 | intégré | App Values → studio/mod.rs, editor/left/mod.rs, editor/data/schema.rs; App State → action/mod.rs, studio/mod.rs, gate/audit.rs |  |
| auth | 36 | intégré | Authentication → action/mod.rs, gate/audit.rs, action/export/files.rs |  |
| braintree | 26 | intégré | Braintree → action/mod.rs, gate/audit.rs, setting/integration/payment/page.rs |  |
| codemagic | 229 | intégré | Deploy to App Store → setting/app_setting/mobile_deployment.rs, setting/mod.rs; Deploy to Play Store → setting/app_setting/mobile_deployment.rs |  |
| collaboration | 458 | intégré | Collaboration → gate/audit.rs, setting/project_setup/collab/page.rs, setting/mod.rs |  |
| custom_code | 1205 | intégré | Custom Code → action/mod.rs, gate/audit_browser.rs, core/bindings.rs |  |
| dependencies | 387 | intégré | Project Dependencies → gate/audit.rs, codegen/pubspec.rs, setting/project_setup/dependency/model.rs, setting/project_setup/dependency/page.rs; Custom Pub Dependencies → setting/project_setup/dependency/model.rs, setting/project_setup/dependency/page.rs |  |
| deployment | 39 | intégré | Deployment → gate/audit.rs, setting/app_setting/mobile_deployment.rs, setting/app_setting/web_deployment/mod.rs |  |
| dynamic_links | 392 | intégré | Dynamic Links → setting/project_setup/dynamic_links.rs, setting/mod.rs |  |
| firebase | 539 | intégré | Firebase → action/mod.rs, gate/audit.rs, core/bindings.rs |  |
| gemini | 37 | intégré | Gemini → action/mod.rs, ai_builder/, gate/audit.rs |  |
| general | 697 | intégré | App Details → setting/general/app_details.rs, setting/mod.rs |  |
| github | 58 | intégré | GitHub → action/mod.rs, studio/mod.rs, gate/audit.rs |  |
| google_maps | 10 | intégré | Google Maps → setting/integration/maps.rs, setting/mod.rs |  |
| media_assets | 297 | intégré | App Assets → setting/general/app_assets.rs, gate/audit.rs, setting/mod.rs; Media → action/mod.rs, studio/mod.rs, gate/audit.rs |  |
| mux_broadcast | 17 | intégré | Mux Livestream → setting/integration/mux.rs, setting/mod.rs |  |
| one_signal | 21 | intégré | OneSignal → action/mod.rs, setting/integration/onesignal.rs, setting/mod.rs |  |
| postgres | 74 | intégré | Postgres → setting/integration/supabase/backend.rs |  |
| project_publishing | 159 | intégré | Publish as Library → gate/audit.rs, setting/app_setting/library/mod.rs, setting/mod.rs |  |
| push_notifications | 138 | intégré | Push Notifications → gate/audit.rs, setting/app_setting/push.rs, setting/mod.rs |  |
| razorpay | 25 | intégré | Razorpay → action/mod.rs, gate/audit.rs, setting/integration/payment/page.rs |  |
| revenue_cat | 33 | intégré | RevenueCat → action/mod.rs, gate/audit.rs, core/bindings.rs |  |
| skills | 66 | intégré | AI Skills → gate/audit_browser.rs, setting/mod.rs, ai/skills.rs; Skills → gate/audit_browser.rs, editor/data/schema.rs, setting/mod.rs |  |
| sqlite | 150 | intégré | SQLite → action/mod.rs, gate/audit.rs, editor/property/inspector.rs |  |
| stripe | 31 | intégré | Stripe → action/mod.rs, gate/audit.rs, setting/integration/payment/page.rs |  |
| supabase | 269 | intégré | Supabase → gate/audit.rs, editor/property/inspector.rs, setting/integration/supabase/page.rs |  |
| web | 221 | intégré | Web Deployment → gate/audit.rs, setting/mod.rs, setting/app_setting/web_deployment/mod.rs; Web Publishing → setting/app_setting/web_deployment/mod.rs |  |

## Éditeur (workspace) (18 modules)

intégré : 17 · non intégré (service en ligne) : 1

| Module original | Fonctions | Statut | Où dans la reconstruction | Remarque |
|---|---|---|---|---|
| actions_editor | 407 | intégré | Action Flow Editor → action/mod.rs, studio/mod.rs, editor/code/custom.rs; Open → action/mod.rs, ai_builder/, studio/mod.rs |  |
| actions_panel | 340 | intégré | Actions → action/mod.rs, studio/mod.rs, gate/audit.rs |  |
| animations_panel | 157 | intégré | Animations → studio/mod.rs, gate/audit.rs, editor/property/inspector.rs; + Add Animation → editor/property/inspector.rs |  |
| annotations | 115 | non intégré (service en ligne) | — | commentaires sur le canevas, stockés en ligne (service en ligne) |
| canvas_selector_widgets | 55 | intégré | Fit → action/mod.rs, gate/audit.rs, core/bindings.rs |  |
| canvas_settings | 101 | intégré | Device frames → editor/canvas/page_overview.rs, editor/canvas/screen.rs; Show device frame → editor/canvas/mod.rs |  |
| insert_dialog | 221 | intégré | Add Page → editor/left/mod.rs, editor/canvas/storyboard.rs; Add Component → editor/left/mod.rs |  |
| new_widget_class_dialog | 37 | intégré | Create component → setting/general/nav_bar_component.rs; New page → studio/mod.rs, studio/dialogs.rs |  |
| option_menus | 113 | intégré | Duplicate → action/mod.rs, dashboard/mod.rs, editor/property/inspector.rs; Delete → action/mod.rs, studio/mod.rs, gate/audit_browser.rs |  |
| overlay_widget | 135 | intégré | Drag Widgets Into → render/mod.rs |  |
| page_selection_panel | 511 | intégré | View All Pages → studio/dialogs.rs, editor/left/mod.rs, editor/canvas/page_overview.rs; Search pages → gate/audit_browser.rs, editor/left/mod.rs, editor/canvas/page_overview.rs |  |
| project_tests | 1339 | intégré | Test Pilot → studio/mod.rs, studio/dialogs.rs, editor/left/mod.rs; All test runs → editor/test_pilot.rs |  |
| project_walkthroughs | 165 | intégré | Walkthrough → action/mod.rs, gate/audit.rs, setting/general/walkthroughs.rs |  |
| state_management | 126 | intégré | Page State → action/mod.rs, core/bindings.rs, editor/property/inspector.rs; Local State → editor/property/inspector.rs; Component State → action/mod.rs, core/bindings.rs, editor/property/inspector.rs |  |
| storyboard_v2 | 330 | intégré | Storyboard → studio/mod.rs, gate/audit.rs, studio/dialogs.rs |  |
| widget_palette_panel | 191 | intégré | Widget Palette → gate/audit_browser.rs, studio/dialogs.rs, editor/left/mod.rs; Layout Elements → core/model/mod.rs |  |
| widget_properties | 935 | intégré | Search properties → editor/property/mod.rs; panneaux des widgets → widget/panel.rs, widget/<widget>.rs |  |
| workspace_options_bar | 238 | intégré | Hide keyboard → editor/canvas/mod.rs; Show keyboard → editor/canvas/mod.rs |  |

## Fonctions du projet (9 modules)

intégré : 4 · non intégré (service en ligne) : 5

| Module original | Fonctions | Statut | Où dans la reconstruction | Remarque |
|---|---|---|---|---|
| collaboration | 11 | intégré | Collaboration → gate/audit.rs, setting/project_setup/collab/page.rs, setting/mod.rs |  |
| comments | 193 | non intégré (service en ligne) | — | commentaires du projet, stockés en ligne (service en ligne) |
| component_generator | 82 | non intégré (service en ligne) | — | « Generate Component » par IA FlutterFlow (service en ligne) |
| genie | 25 | non intégré (service en ligne) | — | génération IA FlutterFlow (service en ligne) |
| marketplace | 144 | non intégré (service en ligne) | — | marketplace FlutterFlow (service en ligne) |
| onboarding | 40 | intégré | Walkthrough → action/mod.rs, gate/audit.rs, setting/general/walkthroughs.rs |  |
| page_generator | 85 | non intégré (service en ligne) | — | « Generate Page » par IA FlutterFlow (service en ligne) |
| runner | 571 | intégré | Local Run → action/mod.rs, ai_builder/, studio/mod.rs |  |
| versions | 32 | intégré | Version history → studio/mod.rs, editor/versions.rs; Versions → studio/mod.rs, gate/audit.rs, editor/versions.rs |  |

Limites : « intégré » veut dire que la fonction existe et est reliée dans la reconstruction, pas qu'elle se comporte à 100 % comme l'original. Les services en ligne de FlutterFlow (compte, Firebase hébergé, génération IA en ligne, publication) ne peuvent pas être reproduits hors ligne.

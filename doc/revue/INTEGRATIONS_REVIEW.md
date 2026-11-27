# Compétences des agents · 12 novembre 2026

AI Skills est maintenant raccordé aux réglages, à la sauvegarde et à l’export,
ainsi qu’à chaque message envoyé aux agents. Les captures, règles observées,
contrôles et limites sont dans [le rapport](evidence/skills-completion20261112/README.md).
Les services authentifiés décrits ci-dessous restent soumis aux limites indiquées.

---

# Eleven integration pages

The eleven previous generic forms now use dedicated pages in `src/provider_pages.rs`, routed through the same card/header as the preceding seven integration pages. Settings search uses the corrected field definitions. The payment and integration menus follow the order visible in the official captures.

| Page | Retained reference | Implemented structure |
| --- | --- | --- |
| Braintree | `evidence/eleven-integrations/braintree-frame-367.png`, official Braintree documentation | Sandbox and Production credential cards, tokenization key, optional Apple/Google merchant IDs, production selector and deployment section |
| Razorpay | `razorpay-deploy.NQUXc0rr_ZV6rDC.webp` | Enable payments, production selector, deployment, separate test/production credentials |
| SQLite | `sqlite-img.DXMTGCHW_Z1wVUkq.webp`, SQLite quickstart | Database Configuration, Read Queries, Update Queries; database name/file; editable SQL, variables and read output columns |
| GitHub | `github-push-reference-0.png` | Full Repository URL, Associate Repo, Advanced Settings, Run "dart fix" |
| Google Analytics | `analytics-enable-google-analytics.ChcSV_FH_2naYnh.webp` | Enable analytics and four predefined event switches, with the shown defaults |
| Google Maps | `maps-g-maps-settings.CTUJCbD3_15gBps.webp` | Expandable API Keys section; Android, iOS, Web |
| AdMob | `admob-admob-settings.DC4Hd67G_nrqrQ.webp`, AdMob documentation | App keys, test ads, launch consent, audience flags and content filtering |
| Algolia | `algolia-reference-10.png` | Application ID/Search API Key, Indexed Collections checkboxes populated from the project's actual collections |
| Mux Livestream | `mux-reference-13.png` | Enable Mux Broadcast, Deployment Status, Token ID/Token Secret |
| OneSignal | official OneSignal documentation and current original binary labels | Deployment, App ID, API Key, Organization API Key |
| Gemini | official Gemini documentation and current original binary labels | Enable Gemini, web/Android/iOS keys, web fallback description and restriction acknowledgement |

All referenced captures are under `evidence/eleven-integrations`. The HTML, plain text, walkthrough JSON, extracted reference frames, native string results and SHA256 manifest are retained there. Each `*-assets.json` records the official documentation URL. Original App.framework universal binary SHA256: `803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.

Current native evidence takes precedence over older documentation where they differ: OneSignal now names Organization API Key; Gemini has platform-specific keys and a web-key restriction acknowledgement. Those labels and fallback descriptions were observed in native strings; this task did not recover their UI function arrangement. The remaining font, icon, spacing and responsive adaptations reuse the existing egui editor; exact visual parity with the current native FlutterFlow application is not established.

The local editor saves configuration, selects actual Firestore collections and supports adding, editing, cancelling and deleting SQLite query definitions. Historical payment credentials migrate once to their selected mode without overwriting the other pair. Historical SQLite query rows are retained and copied into read/update groups by their leading SQL keyword; the old list is preserved. Query editing is a local adapter and does not execute SQL or generate a SQLite runtime in exported apps.

FlutterFlow account association, GitHub pushing and Firebase Cloud Function deployment remain disabled with an explanation. No payment, notification, search, advertisement, live stream or Gemini service was called or presented as connected. Unverified generic controls such as a web Analytics Measurement ID, a configurable GitHub branch, a separate Braintree PayPal enable switch, global AdMob ad-unit fields and arbitrary Algolia index mappings have been removed from these pages.

Validation uses native egui input tests for state changes and persistence, plus `--audit ... --provider-pages-only` to render each screen at 1100×700 and 1600×1000. The resulting gallery is reviewed in Chrome; this is a browser review of actual egui renders, not interactive browser execution of the native editor or a test of external services. Final results are recorded in `evidence/eleven-integrations/validation.json`.

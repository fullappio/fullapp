# Six FlutterFlow settings pages — 10 November 2026

Implemented in `src/deployment_pages.rs`, reached from the normal Settings content
route. Existing section indices and saved settings keys are retained. The search
catalogue now describes the displayed fields instead of the previous generic forms.

## Sources used

The original `App.framework/Versions/A/App` has SHA-256
`803557ba4d25d2e8d055f4b59fd4a31852fd264226d7cd0497d5023a09eb0fb4`.
Three original string searches are saved in `evidence/deployment-reference/aotDeployment*.json`.
Their Craft evidence IDs are:

- `ev_3e6d743c012a996acbc6e991287aaf18788340dbd57ee60b3492521a704798da`
- `ev_4dec31b80274cf1b5bfd6456fa9736e940fe8463aa708eaf7121708f0985cbdc`
- `ev_3b7f5cdc36a64f48bd588b583ba458647dfd593761173e14fb101acaffc20226`

The strings establish labels and messages, not layout or recovered Dart algorithms.
Page structure comes from the following official documentation and its linked demos,
downloaded in `evidence/deployment-reference/`:

- [Development Environments](https://docs.flutterflow.io/testing/dev-environments/):
  demo `yR8P5pFPOKtuQ0jFSOJ7`, steps 2/4/6/7. Environment chips, New Environment
  modal and the active environment's Name / Data Type / Value / Is Private / Actions
  table. Fresh projects show Production only. The historical Development column
  stays at index 1 so existing exports and saved values retain their meaning.
- [Firebase authentication](https://docs.flutterflow.io/integrations/authentication/firebase/initial-setup/):
  `authentication-0.webp`. Enable Authentication, Authentication Type and Initial
  Page with Entry Page / Logged In Page. The UI shows Firebase and retains the
  existing stored `Firebase Auth` value.
- [Custom authentication](https://docs.flutterflow.io/integrations/authentication/custom-authentication/):
  Persist Auth Sessions, Associate User Data Type and conditional User Data Type.
  Legacy provider flags remain saved but their invented settings switches are removed.
- [Push notifications](https://docs.flutterflow.io/concepts/notifications/push-notifications/):
  `push-0.webp`. Enable Push Notifications, Allow Scheduling, Automatically Prompt
  Users for Permission, Deployment Status and Deploy. Existing permission flag
  is reused. No success or deployed state is fabricated.
- [App Store](https://docs.flutterflow.io/deployment/apple-app-store-deployment/):
  demo `qQdK8wDgQyxHplVt4LyP`, steps 2/3. A single mobile page contains Deployment
  Source, shared Version, App Store (Issuer ID, Private Key, Key ID, App ID), Privacy
  Manifest Configurations, Deployment History and Google Play Store.
- [Google Play](https://docs.flutterflow.io/deployment/google-playstore-deployment/):
  Google Play Track, Service Account Credentials and advanced Upload Keystore.
- [Web publishing](https://docs.flutterflow.io/deployment/web-publishing/):
  `web-3.webp` and `web-7.webp`. General Information, Site URL suffix, SEO Title,
  Site Description, Page Title, Favicon, Status Bar Color, Social Share Image URL,
  publishing switches, Custom Domain, Custom Headers and Deployment History.
  The previous invented Web/Build tabs are removed. Mobile and web settings use
  separate keys for non-production environments, without falling back to production
  credentials or domains.
- [Libraries](https://docs.flutterflow.io/resources/projects/libraries/):
  demo `CTuBPgISjpRWy5TT6rRD`, steps 2/7, and `vGIveMr1UmSlaiOreYmR`, step 2.
  Version, Description, Publish, Publish History and Library Values. Add Library
  Value uses Name, Data Type, Nullable, Cancel/Create. Existing name/type/default
  rows retain their default values; nullable is appended as the fourth column.
  The former reversible Publish as Library checkbox is removed.

## Validation and limits

`cargo build` succeeds with the 18 pre-existing warnings. The full Rust suite passes
125 tests with 1 pre-existing ignored test. Four new regression tests exercise real
egui inputs for authentication, push and library modals, plus save/reload, legacy
environment column preservation, duplicate rejection and deployment environment
isolation. Existing tests continue to pass.

34 real egui CPU renders at 1100×700 and 1600×1000 are in
`shots/deployment-pages/`, including off/on states, custom auth, modals, top/bottom
sections and disabled Web. Representative PNGs and the native rebuild screenshot
were visually inspected. These are rendered-layout checks, not browser checks.

Browser validation was attempted but not completed: Craft's Chromium launch
requires approval and was refused under the current `never` approval policy;
CUA reported its browser host unavailable and denied access to the already-open
Vivaldi app. CUA also denied access to the original FlutterFlow app. No alternative
browser launch or UI automation bypass was used. The temporary local gallery server
was stopped. A browser review and exact original-app visual comparison remain open.

`rebuild_check` passes compilation, native startup/drawing (1459×986) and the
mechanics inventory. This does not certify visual equivalence or remote services.

FlutterFlow account, Firebase function deployment, store submissions, hosting,
domain connection, library commits/releases and cloud histories are not connected.
Their buttons are disabled with an explanatory tooltip. The new custom auth and
publishing fields save configuration; this change does not implement their missing
generated runtime or cloud backend. File selection stores a local path and never
claims an upload took place. No original Dart settings function was decompiled in
this change. Fonts, spacing and renderer-specific controls are egui adaptations.

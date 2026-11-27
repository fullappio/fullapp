# module/build/src/setting/integration/supabase/page.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::studio::FlowApp;`

```text
INTEGRATIONS › Supabase as FlutterFlow Studio 7.2.44 draws it, measured on its captures
(evidence/settings-parite-20261121/flutterflow/06-integrations/01-supabase, 1600×1000): the folding « Connection »
card and its two tabs (Supabase OAuth, Self-hosted), the self-hosted switch, API URL (a text, or a variable: the
« Set Variable » panel, Combine Text and the constants) and API key (its dots and its eye), the « Stored key » row
that names the key from its prefix (publishable, secret, legacy anon or service_role JWT, unrecognised) with the
warnings of a secret or legacy key, and « Get schema » with its « Enter secret key » dialog.

The settings are the project's: `supabase.enabled` (the self-hosted connection), `supabase.url`,
`supabase.anon_key` and `supabase.url_variable` (the URL's variable, JSON), each of them per environment
(`dev_environment::connection`). Turning the connection off resets them (« Supabase Self Hosted Config:
reset to default »). The exported app initialises Supabase with them (`project_settings`, SUPABASE_CODE).
Where the original keeps a Combine Text that Cancel was pressed on, FullApp gives back the value from before.
```

# module/build/src/setting/integration/payment/model.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::Project;`

```text
IN APP PURCHASES & SUBSCRIPTIONS (Stripe, Braintree, RevenueCat, Razorpay): the settings the pages edit
(`payments_page`), the messages the Issues list shows for them (FlutterFlow Studio 7.2.44's own words,
evidence/settings-parite-20261121/flutterflow/05-in-app-purchases), the fields' checks, and what they change in the
exported app: the packages, `main()`'s initialisation, the keys of the mode chosen (test or production) in the
payment files and the Cloud Functions.

Turning a service off keeps what was typed (the original wipes every value without warning, and resets
RevenueCat's « Load data after app launch »): the settings stay in the project, unused while the service is off.
```

# module/build/src/setting/integration/payment/page.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use crate::core::model::Project;`

```text
IN APP PURCHASES & SUBSCRIPTIONS > Stripe, Braintree, RevenueCat and Razorpay as FlutterFlow Studio 7.2.44 lays
them out (evidence/settings-parite-20261121/flutterflow/05-in-app-purchases, 1600×1000): the service's switch, which
reveals « Production mode » (or RevenueCat's two switches) and the folding cards of keys, merchant and deployment.
A field holding text has its buttons (copy with its « Copy » tooltip, clear); a secret key its eye.

Where the original goes wrong FullApp does not follow it, with the same look: turning a service off keeps the values
typed, RevenueCat keeps « Load data after app launch », Razorpay's card says which keys production mode uses, and
an empty required field (or a value that cannot work: a country code, a merchant ID, a paywall link) says so under
it. The settings, the Issues messages and the export are in `crate::setting::integration::payment::model`.
```

## ligne 29 — `const CARD_W: f32 = 1040.0;`

```text
Card geometry, measured on the captures: the card is the page's width, its content 24 inside it; a column of
fields is 480 wide, 16 between two.
```

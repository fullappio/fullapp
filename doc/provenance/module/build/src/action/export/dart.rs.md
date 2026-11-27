# module/build/src/action/export/dart.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 10 — `"stripe_payment" => {`

```text
processStripePayment (pool 0x6a480…0x6a528).
```

## ligne 24 — `"braintree" => {`

```text
The Braintree drop-in (pool 0x6bc60…0x6bdb0): its nonce, then processBraintreePayment.
```

## ligne 45 — `"razorpay" => {`

```text
processRazorpayPayment (pool 0x6ab50…0x6abf0).
```

## ligne 55 — `"revenuecat" => {`

```text
The RevenueCat generator (pool 0x6aa48…0x6ab28).
```

## ligne 74 — `"admob" => {`

```text
The AdMob generator (pool 0x6c680…0x6c6d8): load the interstitial, then show it.
```

## ligne 86 — `"onesignal" => {`

```text
OneSignal Add User / Delete User (pool 0x69990…0x69a10): the project's Cloud Functions.
```

## ligne 104 — `"gemini" => {`

```text
geminiGenerateText (pool 0x6b0f0…0x6b150).
```

## ligne 111 — `"ai_agent" => {`

```text
callAiAgent and the media agents (pool 0x6c278…0x6c678): the agent's Cloud Function.
```

## ligne 139 — `pub fn page_imports(p: &Project) -> String {`

```text
The prefixed imports the original gives a page for these actions (RevenueCat, AdMob: pool 0x6aa50, 0x6c6a0).
```

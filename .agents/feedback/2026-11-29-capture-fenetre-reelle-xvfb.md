---
date: 2026-11-29
type: amelioration
cible: AGENTS.md (Comparer au pixel avec une base, captures sous Xvfb)
statut: ouvert
---

## Observation

L'écran de connexion du compte n'existe que dans la vraie fenêtre : `--screenshot` lance une scène, qui reste en mode
local et ne le montre jamais (voulu). mabzawork n'a ni `xwd` ni `xdotool` ni ImageMagick pour capturer une fenêtre
lancée normalement sous Xvfb.

## Contexte

Vérification de la branche `appwrite-comptes-studio` : capture faite en lançant `Xvfb :94 -fbdir <dossier>`, la fenêtre
avec `HOME=<dossier vide> FULLAPP_ACCOUNT_NO_KEYCHAIN=1`, puis en convertissant `<dossier>/Xvfb_screen0` (XWD) en PNG par
un petit script Python sans dépendance.

## Action proposée

Documenter dans `AGENTS.md` la capture d'une fenêtre réelle (`Xvfb -fbdir` + conversion XWD → PNG), ou ajouter à
FullApp une option de capture qui garde le lancement normal (écran de connexion compris) au lieu de la scène.

## Critère de vérification

Un agent capture l'écran de connexion au lancement sur mabzawork sans réinventer la conversion XWD.

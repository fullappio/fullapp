#!/bin/sh
# Construit « FullApp Dev.app », la version de travail, sans toucher à
# « FullApp.app » (FullApp Studio, la version publiée).
#
#   ./script/build_dev_mac.sh            # binaire de développement (rapide)
#   ./script/build_dev_mac.sh --release  # binaire optimisé
#
# Le paquet est écrit dans dist/FullApp Dev.app ; pour l'installer :
#   rm -rf "/Applications/FullApp Dev.app" && cp -R "dist/FullApp Dev.app" /Applications/
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"

PROFILE=debug
CARGO_FLAGS=""
if [ "${1:-}" = "--release" ]; then
    PROFILE=release
    CARGO_FLAGS="--release"
fi

VERSION=$(grep -m1 '^version = ' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')
test -n "$VERSION"

# Identifiants des clients OAuth (Supabase, Google…) gardés hors du dépôt : le
# binaire les lit par option_env! quand ils ne sont pas dans l'environnement.
OAUTH_ENV="$HOME/.config/fullapp/oauth.env"
if [ -f "$OAUTH_ENV" ]; then
    set -a
    . "$OAUTH_ENV"
    set +a
fi

FULLAPP_DEV=1 cargo build $CARGO_FLAGS -p fullapp

APP="dist/FullApp Dev.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "target/$PROFILE/fullapp" "$APP/Contents/MacOS/fullapp"
cp asset/icon/fullapp.icns "$APP/Contents/Resources/FullApp.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>FullApp Dev</string>
  <key>CFBundleDisplayName</key><string>FullApp Dev</string>
  <key>CFBundleIdentifier</key><string>dev.fullapp.studio.dev</string>
  <key>CFBundleExecutable</key><string>fullapp</string>
  <key>CFBundleIconFile</key><string>FullApp</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# signer APRÈS toute modification du binaire
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict "$APP"

echo "$APP ($VERSION, profil $PROFILE)"
#!/bin/bash
# Install Narwhal.app on macOS: build the Rust binary, wrap it in an .app
# bundle with the narwhal icon, pair the YubiKey, fetch the bridge token and
# add it to the Dock. Safe to re-run.
#
#   ./macos/install.sh            # build (if needed), install, add to Dock
#   ./macos/install.sh --build    # force a fresh `cargo build --release`
#   ./macos/install.sh --no-dock  # install without touching the Dock
#   ./macos/install.sh --uninstall
#
# Settings live in ~/.narwhal: bridge.token (600), yubikey_allowed_signers,
# optionally bridges (one bridge URL per line, tried in order), and code/,
# the coding agent (moved here from ~/.forge on the first run).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
APP="$HOME/Applications/Narwhal.app"
BUNDLE_ID="com.skep13.narwhal"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$PROJECT_DIR/Cargo.toml" | head -1)"
CONF="$HOME/.narwhal"
# Where the bridge token lives on lab3 (the one the phone uses).
LAB3_SSH="${NARWHAL_LAB3_SSH:-lab3}"
LAB3_TOKEN="${NARWHAL_LAB3_TOKEN:-/etc/appliance/phone.token}"

ADD_TO_DOCK=1 FORCE_BUILD=0 UNINSTALL=0
for arg in "$@"; do
  case "$arg" in
    --no-dock)   ADD_TO_DOCK=0 ;;
    --build)     FORCE_BUILD=1 ;;
    --uninstall) UNINSTALL=1 ;;
    -h|--help)   sed -n '2,14p' "$0"; exit 0 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

if [ "$UNINSTALL" = "1" ]; then
  rm -rf "$APP"
  if defaults read com.apple.dock persistent-apps 2>/dev/null | grep -q "Narwhal.app"; then
    /usr/bin/python3 - <<'PY'
import plistlib, subprocess
pl = plistlib.loads(subprocess.run(["defaults", "export", "com.apple.dock", "-"], capture_output=True).stdout)
pl["persistent-apps"] = [a for a in pl.get("persistent-apps", []) if "Narwhal.app" not in
    a.get("tile-data", {}).get("file-data", {}).get("_CFURLString", "")]
subprocess.run(["defaults", "import", "com.apple.dock", "-"], input=plistlib.dumps(pl))
PY
    killall Dock 2>/dev/null || true
  fi
  echo "removed Narwhal.app (~/.narwhal left in place)"
  exit 0
fi

# --- 1. build -------------------------------------------------------------
BIN="$PROJECT_DIR/target/release/narwhal-app"
if [ "$FORCE_BUILD" = "1" ] || [ ! -x "$BIN" ] || [ -n "$(find "$PROJECT_DIR/src" "$PROJECT_DIR/ui" -newer "$BIN" -print -quit)" ]; then
  command -v cargo >/dev/null 2>&1 || { echo "error: cargo not found (brew install rust)" >&2; exit 1; }
  echo "building…"
  ( cd "$PROJECT_DIR" && cargo build --release )
fi

# --- 2. app bundle --------------------------------------------------------
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m 0755 "$BIN" "$APP/Contents/MacOS/Narwhal"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Narwhal</string>
  <key>CFBundleDisplayName</key><string>Narwhal</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleExecutable</key><string>Narwhal</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>Narwhal</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSRequiresAquaSystemAppearance</key><false/>
  <key>NSLocalNetworkUsageDescription</key>
  <string>Narwhal talks to its models on lab3 over your local network.</string>
  <key>NSAppTransportSecurity</key>
  <dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict>
</plist>
PLIST

PY=/usr/bin/python3
[ -x "$HOME/marina/.venv/bin/python" ] && PY="$HOME/marina/.venv/bin/python"
if command -v iconutil >/dev/null 2>&1 && "$PY" -c 'import PIL' >/dev/null 2>&1; then
  TMP="$(mktemp -d)"
  "$PY" "$SCRIPT_DIR/make_icon.py" "$TMP/Narwhal.iconset"
  iconutil -c icns "$TMP/Narwhal.iconset" -o "$APP/Contents/Resources/Narwhal.icns"
  rm -rf "$TMP"
else
  echo "note: skipped the icon (needs Pillow and iconutil)"
fi
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true
touch "$APP"
LSREG=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
[ -x "$LSREG" ] && "$LSREG" -f "$APP" 2>/dev/null || true
echo "installed $APP"

# --- 3. YubiKey ------------------------------------------------------------
# Narwhal opens only after a tap on the YubiKey whose SSH key is
# ~/.ssh/id_ed25519_sk; pin its public key so no other key can unlock it.
mkdir -p "$CONF" && chmod 700 "$CONF"
SIGNERS="$CONF/yubikey_allowed_signers"
if [ -f "$SIGNERS" ]; then
  echo "YubiKey already paired"
elif [ -f "$HOME/.ssh/id_ed25519_sk.pub" ]; then
  ( umask 077; printf 'narwhal %s\n' "$(cut -d' ' -f1,2 "$HOME/.ssh/id_ed25519_sk.pub")" > "$SIGNERS" )
  echo "paired the YubiKey"
else
  echo "warning: no ~/.ssh/id_ed25519_sk.pub, so Narwhal will stay locked"
fi

# --- 4. bridge token ------------------------------------------------------
# Copied straight from lab3 into a 600 file; it is never shown.
TOKEN="$CONF/bridge.token"
if [ -s "$TOKEN" ]; then
  echo "bridge token already there"
else
  echo "fetching the bridge token from $LAB3_SSH (tap your YubiKey if ssh asks)…"
  if ( umask 077; ssh -o ConnectTimeout=8 "$LAB3_SSH" "cat $LAB3_TOKEN" > "$TOKEN.tmp" ) && [ -s "$TOKEN.tmp" ]; then
    mv "$TOKEN.tmp" "$TOKEN"; chmod 600 "$TOKEN"; echo "saved the bridge token"
  else
    rm -f "$TOKEN.tmp"
    echo "warning: couldn't fetch it. Put the bridge token in $TOKEN (chmod 600) by hand."
  fi
fi

# --- 5. coding agent (View → Code) ----------------------------------------
# DeepSeek Harness + its config live in ~/.narwhal/code. They used to be
# ~/.forge, from when the agent was a separate app called Forge; move them
# over once and rename what the config calls it.
CODE="$CONF/code"
REPO="$(cd "$PROJECT_DIR/.." && pwd)"
if [ -d "$HOME/.forge" ] && [ ! -e "$CODE" ]; then
  mv "$HOME/.forge" "$CODE"
  echo "moved ~/.forge to $CODE"
fi
if [ -d "$CODE/home" ]; then
  "$PY" - "$CODE" "$REPO/code/theme" <<'PY'
import json, pathlib, re, sys
code, theme = pathlib.Path(sys.argv[1]), sys.argv[2]
def edit(path, fn):
    p = code / path
    if p.exists():
        old = p.read_text(); new = fn(old)
        if new != old: p.write_text(new); print(f"updated {p}")
def patch(s):
    s = s.replace("FORGE_LAB3_KEY", "NARWHAL_LAB3_KEY").replace("/.forge/", "/.narwhal/code/")
    s = s.replace("Forge Deep ·", "Narwhal Deep ·").replace("Forge ·", "Narwhal ·")
    # Comments only: the model ids (forge, forge-deep) are llama-swap's names on lab3.
    return "\n".join(re.sub(r"\bForge\b", "Narwhal", l) if l.lstrip().startswith("#") else l for l in s.split("\n"))
edit("home/cordis.patch.yml", patch)
edit("home/AGENTS.md", lambda s: s.replace("# Forge — working rules", "# Narwhal — working rules")
     .replace("You are Forge, a coding agent", "You are Narwhal's coding agent,"))
def pkg(s):
    d = json.loads(s)
    deps = d.setdefault("dependencies", {}); deps.pop("dsh-forge-theme", None)
    deps["dsh-narwhal-theme"] = "link:" + theme
    b = d["dsh"]["profile"]["bundles"]
    d["dsh"]["profile"]["bundles"] = [x for x in b if x != "dsh-forge-theme"] + ([] if "dsh-narwhal-theme" in b else ["dsh-narwhal-theme"])
    return json.dumps(d, indent=2) + "\n"
edit("home/profiles/web/package.json", pkg)
nm = code / "home/profiles/web/node_modules"
nm.mkdir(parents=True, exist_ok=True)
(nm / "dsh-forge-theme").unlink(missing_ok=True)
link = nm / "dsh-narwhal-theme"
if link.is_symlink() or link.exists(): link.unlink()
link.symlink_to(theme)
PY
  python3 "$REPO/code/theme/build.py" >/dev/null && echo "built the coding agent's theme"
  # The `narwhal` command (the old `forge` one, renamed).
  mkdir -p "$HOME/.local/bin"
  ln -sf "$REPO/code/bin/narwhal" "$HOME/.local/bin/narwhal"
  rm -f "$HOME/.local/bin/forge"
  echo "installed the narwhal command in ~/.local/bin"
else
  echo "note: no coding agent in $CODE, so View → Code won't start (see code/README.md)"
fi

# Forge.app is now part of Narwhal: take the old app and its Dock tile away.
if [ -d "$HOME/Applications/Forge.app" ]; then
  pkill -f "Forge.app/Contents/MacOS/Forge" 2>/dev/null || true
  rm -rf "$HOME/Applications/Forge.app"
  echo "removed Forge.app"
fi
if defaults read com.apple.dock persistent-apps 2>/dev/null | grep -q "Forge.app"; then
  /usr/bin/python3 - <<'PY'
import plistlib, subprocess
pl = plistlib.loads(subprocess.run(["defaults", "export", "com.apple.dock", "-"], capture_output=True).stdout)
pl["persistent-apps"] = [a for a in pl.get("persistent-apps", []) if "Forge.app" not in
    a.get("tile-data", {}).get("file-data", {}).get("_CFURLString", "")]
subprocess.run(["defaults", "import", "com.apple.dock", "-"], input=plistlib.dumps(pl))
PY
  killall Dock 2>/dev/null || true
  echo "removed Forge from the Dock"
fi

# --- 6. Dock --------------------------------------------------------------
if [ "$ADD_TO_DOCK" = "1" ] && ! defaults read com.apple.dock persistent-apps 2>/dev/null | grep -q "Narwhal.app"; then
  defaults write com.apple.dock persistent-apps -array-add \
    "<dict><key>tile-data</key><dict><key>file-data</key><dict><key>_CFURLString</key><string>$APP/</string><key>_CFURLStringType</key><integer>0</integer></dict><key>file-label</key><string>Narwhal</string></dict></dict>"
  killall Dock 2>/dev/null || true
  echo "added to the Dock"
fi
echo "done: open Narwhal from the Dock or ~/Applications"

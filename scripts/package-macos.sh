#!/usr/bin/env bash
# Build the native host architecture. Set CARGO_TARGET_DIR to reuse a build cache.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -s) == Darwin ]] || { echo "Build this DMG on macOS." >&2; exit 1; }
for tool in cargo rustc hdiutil codesign plutil; do
    command -v "$tool" >/dev/null || { echo "Missing $tool" >&2; exit 1; }
done
version=$(awk -F'"' '/^version *=/ {print $2; exit}' Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo 'Expected a numeric version in Cargo.toml' >&2; exit 1; }
host=$(rustc -vV | awk '/^host:/ {print $2}')
work=$(mktemp -d "${TMPDIR:-/tmp}/auroratex-dmg.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$work/target"}
cargo build --locked --release --bin aurora-tex
stage="$work/disk"
contents="$stage/AuroraTex.app/Contents"
mkdir -p "$contents"/{MacOS,Resources} dist
install -m755 "$CARGO_TARGET_DIR/release/aurora-tex" "$contents/MacOS/aurora-tex"
cp packaging/aurora-tex.icns LICENSE COMMERCIAL-LICENSE.md "$contents/Resources/"
cp assets/tabler/LICENSE "$contents/Resources/Tabler-Icons-LICENSE"
cp assets/lucide/LICENSE "$contents/Resources/Lucide-LICENSE"
cp assets/simple/LICENSE "$contents/Resources/Simple-Icons-LICENSE"
cat > "$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>io.github.theonegis.AuroraTex</string>
<key>CFBundleName</key><string>AuroraTex</string>
<key>CFBundleDisplayName</key><string>AuroraTex</string>
<key>CFBundleExecutable</key><string>aurora-tex</string>
<key>CFBundleIconFile</key><string>aurora-tex.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>NSHighResolutionCapable</key><true/>
<key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
</dict></plist>
PLIST
plutil -lint "$contents/Info.plist"
codesign --force --sign "${CODESIGN_IDENTITY:--}" "$stage/AuroraTex.app"
codesign --verify --strict "$stage/AuroraTex.app"
ln -s /Applications "$stage/Applications"
out="dist/AuroraTex-$version-${host%%-*}.dmg"
hdiutil create -quiet -volname AuroraTex -srcfolder "$stage" -format UDZO -fs HFS+ "$work/AuroraTex.dmg"
hdiutil verify -quiet "$work/AuroraTex.dmg"
mv -f "$work/AuroraTex.dmg" "$out"
echo "Built $out"

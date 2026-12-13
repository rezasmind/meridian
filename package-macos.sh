#!/bin/sh
set -eu

version=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml)
bundle="${1:-target/bundles/$version/Meridian.app}"
if [ -e "$bundle" ]; then
    echo "Choose a new output path to preserve $bundle." >&2
    exit 1
fi
cargo build --release --locked
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
install -m 755 target/release/meridian "$bundle/Contents/MacOS/Meridian"
install -m 644 LICENSE-RustUI LICENSE-Lucide assets/Meridian.icns "$bundle/Contents/Resources/"
cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>app.meridian.desktop</string>
    <key>CFBundleName</key><string>Meridian</string>
    <key>CFBundleExecutable</key><string>Meridian</string>
    <key>CFBundleIconFile</key><string>Meridian.icns</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>5</string>
    <key>NSLocationUsageDescription</key><string>Meridian requests optional device location access so you can manage its permission in Location Services. IP syncing does not use GPS.</string>
    <key>NSLocationWhenInUseUsageDescription</key><string>Manage Meridian’s optional location permission in Location Services. IP syncing does not use GPS.</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --sign - --options runtime "$bundle"
codesign --verify --strict "$bundle"

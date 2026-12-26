#!/bin/sh
# Build DocGit.app for Apple silicon and sign it ad hoc. Needs Xcode or its command line tools,
# Rust and Node. The glass of macOS 26 needs its SDK. An older one builds the older look.
#   sh mac/build.sh        build
#   sh mac/build.sh test   build, then run the app's own checks
set -eu
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=15.0
target=aarch64-apple-darwin
out=target/mac
app=$out/DocGit.app

npm run build
rustup target add $target
cargo build --locked --release -p docgit-desktop --lib --target $target

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/page" "$out/DocGit.iconset"
swiftc -O -whole-module-optimization -swift-version 5 -target arm64-apple-macosx15.0 \
  -import-objc-header mac/docgit.h mac/Sources/*.swift \
  target/$target/release/libdocgit_desktop.a \
  -framework AppKit -framework WebKit -framework SwiftUI -framework UserNotifications \
  -o "$app/Contents/MacOS/DocGit"
cp mac/Info.plist "$app/Contents/Info.plist"
# The page without its WebAssembly: here the core is in the app.
for file in index.html app.js style.css editor.css LICENSES.txt; do
  cp "dist/$file" "$app/Contents/Resources/page/"
done
for size in 16 32 128 256 512; do
  sips -z $size $size desktop/packaging/docgit-1024.png \
    --out "$out/DocGit.iconset/icon_${size}x$size.png" >/dev/null
  double=$((size * 2))
  sips -z $double $double desktop/packaging/docgit-1024.png \
    --out "$out/DocGit.iconset/icon_${size}x$size@2x.png" >/dev/null
done
iconutil -c icns "$out/DocGit.iconset" -o "$app/Contents/Resources/DocGit.icns"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
(cd $out && ditto -c -k --keepParent DocGit.app DocGit-mac-arm64.zip &&
  shasum -a 256 DocGit-mac-arm64.zip >DocGit-mac-arm64.zip.sha256)
echo "Built $app"

if [ "${1:-}" = test ]; then
  rm -rf "$out/checks" && mkdir -p "$out/checks"
  "$app/Contents/MacOS/DocGit" --self-test "$PWD/$out/checks"
fi

#!/bin/sh
# Build DocGit.app for Apple silicon and sign it. It first checks the tools it needs, and names each
# one that is missing with the way to get it. The signature is that of the self-signed certificate
# "DocGit Release" in the keychain, or of the one named in DOCGIT_CERTIFICATE. Without a certificate
# the app is signed ad hoc, which is enough for this Mac but not for a release.
#   sh mac/build.sh          build
#   sh mac/build.sh check    only check the tools
#   sh mac/build.sh open     build, then open the app
#   sh mac/build.sh install  build, then put the app in /Applications
#   sh mac/build.sh test     build, then run the app's own checks
#   sh mac/build.sh release  the same, but only with the certificate and from a clean commit
set -eu
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=15.0
# macOS 27 refuses to load the macros of Rust 1.92 once they are stripped for this target. They only
# run during the build, and are not in the app.
export CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_STRIP=none
what=${1:-build}
case $what in
build | check | open | install | test | release) ;;
*)
  echo "Unknown: $what. Use check, open, install, test or release, or nothing to build." >&2
  exit 2
  ;;
esac

missing=0
need() {
  missing=1
  printf 'Missing: %s\n  %s\n' "$1" "$2" >&2
}
[ "$(uname -s)" = Darwin ] || need "macOS" "The Mac app can only be built on a Mac."
if ! xcrun --sdk macosx --show-sdk-version >/dev/null 2>&1; then
  need "Apple's command line tools" "xcode-select --install"
else
  sdk=$(xcrun --sdk macosx --show-sdk-version)
  # The glass of macOS 26 needs its SDK. An older one builds the older look.
  [ "${sdk%%.*}" -ge 26 ] || echo "Note: macOS SDK $sdk. The app gets the look from before macOS 26."
fi
# A window opened before the installation does not know Rust yet.
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
command -v rustup >/dev/null || need "Rust" "Install it from https://rustup.rs"
if ! command -v node >/dev/null || ! command -v npm >/dev/null; then
  need "Node 24" "Install it from https://nodejs.org, or with: brew install node@24"
else
  node=$(node -p 'process.versions.node')
  [ "${node%%.*}" -ge 22 ] || need "Node 24 (this is $node)" "Install it from https://nodejs.org"
  [ "${node%%.*}" = 24 ] || echo "Note: Node $node. The project is tested with Node 24."
fi
certificate=${DOCGIT_CERTIFICATE:-DocGit Release}
# A certificate that this Mac does not trust can still sign, so all of them are looked at.
if security find-identity -p codesigning 2>/dev/null | grep -qF "\"$certificate\""; then
  identity=$certificate
else
  identity=-
  if [ "$what" = release ]; then
    need "The certificate \"$certificate\"" "See docs/MAC_RELEASE_HANDOVER.md, step 1."
  else
    echo "Note: no certificate \"$certificate\". The app is signed ad hoc, for this Mac."
  fi
fi
if [ "$what" = release ] && [ -n "$(git status --porcelain)" ]; then
  need "A clean folder" "Commit or put away the changes, so that the release matches its commit."
fi
if [ $missing = 1 ]; then
  echo "Install what is missing, then run this again." >&2
  exit 1
fi
echo "All the tools are here."
[ "$what" = check ] && exit 0
target=aarch64-apple-darwin
out=target/mac
app=$out/DocGit.app

# The packages of the page, again only when their list has changed.
if [ ! -d node_modules ] || [ package-lock.json -nt node_modules/.package-lock.json ]; then
  npm ci
fi
# The pinned version of Rust, with what it needs for the page and for the app.
rustup show active-toolchain >/dev/null 2>&1 || rustup toolchain install
rustup target add wasm32-unknown-unknown $target
npm run build
cargo build --locked --release -p docgit-desktop --lib --target $target

# Apple's language model came with macOS 26. The app also starts without it.
model=
[ "${sdk%%.*}" -lt 26 ] || model="-Xlinker -weak_framework -Xlinker FoundationModels"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/page" "$out/DocGit.iconset"
swiftc -O -whole-module-optimization -swift-version 5 -target arm64-apple-macosx15.0 \
  -import-objc-header mac/docgit.h mac/Sources/*.swift \
  target/$target/release/libdocgit_desktop.a \
  $model -framework Security -framework CoreFoundation -framework AppKit -framework WebKit -framework UserNotifications \
  -o "$app/Contents/MacOS/DocGit"
cp mac/Info.plist "$app/Contents/Info.plist"
# The page without its WebAssembly: here the core is in the app.
for file in index.html app.js licences.js style.css editor.css LICENSES.txt; do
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
codesign --force --sign "$identity" "$app"
# A self-signed certificate is not trusted, which is no fault here. Anything else is.
if ! said=$(codesign --verify --strict "$app" 2>&1); then
  case $said in
  *CSSMERR_TP_NOT_TRUSTED*) ;;
  *)
    echo "$said" >&2
    exit 1
    ;;
  esac
fi
# What macOS recognises the next version by. An ad hoc signature gives only the hash of this build.
codesign --display --requirements - "$app" 2>/dev/null
(cd $out && ditto -c -k --keepParent DocGit.app DocGit-mac-arm64.zip &&
  shasum -a 256 DocGit-mac-arm64.zip >DocGit-mac-arm64.zip.sha256)
echo "Built $app"

case $what in
open) open "$app" ;;
install)
  # An older copy goes to the trash first, never a project: those are in Documents.
  if [ -d /Applications/DocGit.app ]; then
    mv /Applications/DocGit.app "$HOME/.Trash/DocGit $(date +%Y%m%d-%H%M%S).app"
  fi
  ditto "$app" /Applications/DocGit.app
  echo "Installed in /Applications"
  ;;
test | release)
  rm -rf "$out/checks" && mkdir -p "$out/checks"
  "$app/Contents/MacOS/DocGit" --self-test "$PWD/$out/checks"
  ;;
esac

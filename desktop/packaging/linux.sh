#!/bin/sh
# Build the Linux app and a package for Debian and Ubuntu. Needs the development files of
# WebKitGTK 4.1 and libxdo: apt-get install libwebkit2gtk-4.1-dev libxdo-dev
set -eu
cd "$(dirname "$0")/../.."
npm run build
cargo build --locked --release -p docgit-desktop --features shell --bin docgit

version=$(sed -n 's/^version = "\(.*\)"/\1/p' desktop/Cargo.toml)
machine=$(dpkg --print-architecture)
out=target/linux
root=$out/root
rm -rf "$root"
install -Dm755 target/release/docgit "$root/usr/bin/docgit"
install -Dm644 desktop/packaging/docgit.desktop "$root/usr/share/applications/docgit.desktop"
install -Dm644 desktop/packaging/docgit.xml "$root/usr/share/mime/packages/docgit.xml"
install -Dm644 desktop/packaging/docgit-256.png \
  "$root/usr/share/icons/hicolor/256x256/apps/docgit.png"
install -Dm644 LICENSE "$root/usr/share/doc/docgit/copyright"
install -Dm644 dist/LICENSES.txt "$root/usr/share/doc/docgit/LICENSES.txt"
mkdir -p "$root/DEBIAN"
cat >"$root/DEBIAN/control" <<END
Package: docgit
Version: $version
Architecture: $machine
Maintainer: DocGit
Section: editors
Priority: optional
Depends: libwebkit2gtk-4.1-0, libgtk-3-0t64 | libgtk-3-0, libxdo3, curl, pkexec | policykit-1
Description: Keep every version of your text
 A preview. Use only fictional or public texts.
END
file=$out/docgit_${version}_$machine.deb
dpkg-deb --root-owner-group --build "$root" "$file" >/dev/null
(cd $out && sha256sum "$(basename "$file")" >"$(basename "$file").sha256")
echo "Built $file"

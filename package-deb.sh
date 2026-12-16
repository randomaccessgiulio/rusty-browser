#!/bin/sh
set -eu

project_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
output_dir=$(dirname -- "$project_dir")
package_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$project_dir/Cargo.toml" | head -n 1)
if [ -z "$package_version" ]; then
    echo "Impossibile leggere la versione da Cargo.toml" >&2
    exit 1
fi
architecture=$(dpkg --print-architecture)

if [ "$architecture" != "amd64" ]; then
    echo "Questa build del pacchetto supporta amd64; architettura rilevata: $architecture" >&2
    exit 1
fi

cargo build --release --offline --manifest-path "$project_dir/Cargo.toml"
stage_dir=$(mktemp -d)
trap 'rm -rf "$stage_dir"' EXIT HUP INT TERM

install -D -m 0755 "$project_dir/target/release/haumea-browser" \
    "$stage_dir/usr/bin/haumea-browser"
install -D -m 0644 "$project_dir/packaging/haumea-browser.desktop" \
    "$stage_dir/usr/share/applications/haumea-browser.desktop"
install -D -m 0644 "$project_dir/assets/haumea-browser.svg" \
    "$stage_dir/usr/share/icons/hicolor/scalable/apps/haumea-browser.svg"
install -D -m 0644 "$project_dir/README.md" \
    "$stage_dir/usr/share/doc/haumea-browser/README.md"

mkdir -p "$stage_dir/DEBIAN"
cat > "$stage_dir/DEBIAN/control" <<EOF
Package: haumea-browser
Version: $package_version
Section: web
Priority: optional
Architecture: $architecture
Depends: libc6, libwebkit2gtk-4.1-0 (>= 2.34.0), curl
Conflicts: rusty-browser
Replaces: rusty-browser
Maintainer: Local package <local@localhost>
Description: Browser web scritto in Rust con motore WebKitGTK
 Browser desktop minimale con supporto JavaScript, CSS, cookie,
 contenuti interattivi, navigazione avanti e indietro.
EOF

package_path="$output_dir/haumea-browser_${package_version}_${architecture}.deb"
dpkg-deb --build --root-owner-group "$stage_dir" "$package_path"
install -D -m 0644 "$package_path" \
    "$project_dir/dist/haumea-browser_${package_version}_${architecture}.deb"
echo "Pacchetto creato: $package_path"

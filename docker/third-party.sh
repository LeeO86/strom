#!/bin/bash
# Lists the third-party software in the image and collects its licence texts.
#   docker/third-party.sh mxl OUT SRC     libmxl and libgstmxl, built from SRC
#   docker/third-party.sh strom OUT       the program and the web UI, from this workspace
#   docker/third-party.sh page ROWS...    the whole page, from the rows of the two runs
# The first two write OUT/rows and OUT/licenses/<name>. The Dockerfile runs all
# three. THIRD_PARTY_LICENSES.md in the repository is a copy of the page.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cargo_home=${CARGO_HOME:-$HOME/.cargo}

# text FILE NAME: store a licence text once, print where it is
text() {
    local sum
    sum=$(sha256sum < "$1" | cut -c1-64)
    if ! grep -q "^$sum " "$out/sums"; then
        cp "$1" "$out/licenses/$2"
        chmod 644 "$out/licenses/$2"
        echo "$sum $2" >> "$out/sums"
    fi
    sed -n "s/^$sum //p" "$out/sums"
}

# crates USE CARGO-TREE-ARGS...: one row for each crate that is linked in
crates() {
    local use=$1 name version kind licence source dir file files list
    shift
    list=$(cargo tree --locked -e normal --prefix none -f '{p}|{l}|{r}' "$@")
    while IFS='|' read -r package licence source; do
        read -r name version kind <<< "$package"
        case "$kind" in
            *"(/"*) continue ;; # part of the workspace itself
            *"(http"*)
                source=$(sed 's/.*(\(http[^#?)]*\).*/\1/' <<< "$kind")
                dir=$(echo "$cargo_home/git/checkouts/$(basename "$source" .git)"-*/"$(sed 's/.*#\([0-9a-f]\{7\}\).*/\1/' <<< "$kind")"*)
                ;;
            *) dir=$(echo "$cargo_home"/registry/src/*/"$name-${version#v}") ;;
        esac
        files=
        for file in "$dir"/{LICEN,licen,COPYING,UNLICENSE,NOTICE}*; do
            [ -f "$file" ] && files="$files${files:+ }$(text "$file" "$name-${version#v}-$(basename "$file")")"
        done
        echo "| $name | ${version#v} | ${licence:-see the text} | $source | $use | ${files:-no text in the crate} |" >> "$out/rows"
    done < <(sed 's/ (\*)$//; s/ (\*)|/|/' <<< "$list" | sort -u)
}

mode=$1
shift
if [ "$mode" = page ]; then
    cat <<'TEXT'
# Third-party software in the image

Made by `docker/third-party.sh`. Strom itself is MIT or Apache-2.0. In the image this file and the licence texts (`licenses/`) are in `/usr/share/doc/strom/`.

- **MXL** (`libmxl.so`, `libgstmxl.so`), <https://github.com/dmf-mxl/mxl>: Apache-2.0.
- **GStreamer** 1.26 of Ubuntu with its plugin packages, loaded at run time: LGPL-2.1-or-later. Two of these packages bring in GPL-2.0-or-later software: `gstreamer1.0-libav` uses Ubuntu's FFmpeg, which is built with x264 and x265, and `gstreamer1.0-plugins-ugly` uses x264, a52dec, libdvdread and libmpeg2. That is why the image label names the GPL.
- **libgstdecklink.so**, patched from GStreamer 1.22 (see `tools/patched-gstreamer-plugins`): LGPL-2.1-or-later.
- **Ubuntu 25.10**: names and versions of all packages are in `ubuntu-packages.txt` next to this file in the image, licence texts in `/usr/share/doc/<package>/copyright`, sources at <https://launchpad.net/ubuntu>.
- Only in `strom-full`: **gstcefsrc** (<https://github.com/centricular/gstcefsrc>), the **Chromium Embedded Framework** (BSD-3-Clause, with the licences of Chromium) and more Ubuntu packages (Xvfb, NSS).

The libraries below are linked into Strom, its web UI and MXL. The Rust crates are linked statically, also the ones under LGPL-3.0-or-later (`gst-plugins-lsp`, `lsp-dsp-lib`, `lsp-dsp-units`) and MPL-2.0. The source and the build files of Strom are public, so it can be built again with changed versions of them.

| Name | Version | Licence | Source | Use | Text |
| --- | --- | --- | --- | --- | --- |
TEXT
    sort -fu "$@"
    exit
fi

out=$1
mkdir -p "$out/licenses"
: > "$out/rows"
: > "$out/sums"
case "$mode" in
mxl)
    src=$2
    text "$src/LICENSE.txt" MXL-LICENSE.txt > /dev/null
    for port in fmt spdlog stduuid ms-gsl picojson; do
        share=$(echo "$src"/build/vcpkg_installed/*/share/"$port")
        version=$(sed -n '/"versionInfo"/{s/.*: "\(.*\)".*/\1/p;q}' "$share/vcpkg.spdx.json")
        case "$port" in picojson) licence=BSD-2-Clause ;; *) licence=MIT ;; esac
        echo "| $port | $version | $licence | https://github.com/microsoft/vcpkg/tree/master/ports/$port | libmxl | $(text "$share/copyright" "$port-copyright") |" >> "$out/rows"
    done
    cd "$src/rust"
    crates libgstmxl -p gst-mxl-rs --features mxl/mxl-not-built
    ;;
strom)
    cd "$here/.."
    crates program -p strom --features "${STROM_FEATURES:-no-gui,efp,mxl}"
    crates "web UI" -p strom-frontend --target wasm32-unknown-unknown
    ;;
esac
rm "$out/sums"
if grep -q 'no text in the crate' "$out/rows"; then echo "crates without a licence file: see the licence column" >&2; fi

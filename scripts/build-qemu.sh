#!/usr/bin/env bash
# Builds the QEMU the tests and scripts/dist/build.sh run boards' executables
# under (`qemu-system-arm`, `qemu-system-riscv32`, `qemu-system-avr`) from
# source, into the directory given:
#   scripts/build-qemu.sh <prefix>
# and leaves the three in <prefix>/bin. Does nothing when they are there.
#
# For CI's Intel Macs. Homebrew has no QEMU built for them, and building its
# formula builds everything the formula depends on as well, over an hour of
# it. The boards need none of that: no display, no network, no disk format.
# What is left needs glib, ninja, pkg-config, git, a C compiler and python3.
# The one library fetched besides QEMU's source, dtc, QEMU takes from its own
# git repository at the commit the source names.
set -euo pipefail

version=11.1.4
sha256=2ec793f6eb71425797906837e05f7539df2ba580810d5bcfcbb06f2dc9b07458

[ $# -eq 1 ] || { echo "usage: $0 <prefix>" >&2; exit 2; }
mkdir -p "$1"
prefix="$(cd "$1" && pwd)"

programs="qemu-system-arm qemu-system-riscv32 qemu-system-avr"
missing=""
for program in $programs; do
    [ -x "$prefix/bin/$program" ] || missing="$missing $program"
done
[ -n "$missing" ] || exit 0

for tool in curl git shasum tar make ninja pkg-config python3; do
    command -v "$tool" >/dev/null 2>&1 || { echo "error: $tool not found" >&2; exit 1; }
done

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

curl -fL --retry 5 --retry-all-errors -o "$work/qemu.tar.xz" "https://download.qemu.org/qemu-$version.tar.xz"
echo "$sha256  $work/qemu.tar.xz" | shasum -a 256 -c - >/dev/null ||
    { echo "error: qemu-$version.tar.xz is not the file expected (SHA-256)" >&2; exit 1; }
tar -C "$work" -xf "$work/qemu.tar.xz"

mkdir "$work/build"
cd "$work/build"
"$work/qemu-$version/configure" --prefix="$prefix" \
    --target-list=arm-softmmu,riscv32-softmmu,avr-softmmu \
    --without-default-features --enable-system --enable-tcg --enable-fdt=internal \
    --disable-install-blobs
make -j "${QEMU_JOBS:-$(getconf _NPROCESSORS_ONLN)}"
make install

for program in $programs; do
    "$prefix/bin/$program" --version
done

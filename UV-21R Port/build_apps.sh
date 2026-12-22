#!/bin/sh
# Builds every app for the UV-21R and packs them as .app files.
#   sh build_apps.sh FIRMWARE_SOURCE WORK_DIR OUT_DIR
# Use a short WORK_DIR (C:/t/...). `--cfg uv21r` gives the apps that talk to
# the RF chip themselves this radio's pins. Never install a UV-5RM or AR-5RM
# build of TEXT, SCRAMBLE LAB, TX LAB or APRS RX here: their pins are keypad
# rows on the UV-21R.
set -e
root=$1 work=$2 out=$3
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$work/elf" "$work/target" "$out"
export RUSTFLAGS="-C link-arg=-Tapp.x -C link-arg=--nmagic --cfg uv21r"
find "$root/apps" -name app.x -not -path '*/target/*' | while read -r x; do
    dir=$(dirname "$x") name=$(basename "$(dirname "$x")")
    case $dir in */satellite/*|*/hello) continue ;; esac
    (cd "$dir" && cargo +1.99.1 build --release --target thumbv7em-none-eabi --target-dir "$work/target/$name")
    cp "$work/target/$name/thumbv7em-none-eabi/release/$name" "$work/elf/$name"
done
python "$here/../UV-5RM Custom Firmware/source-changes/pack_apps.py" "$root" "$work/elf" "$out"

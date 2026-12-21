#!/bin/sh
# Membangun pustaka HSS + GDExtension untuk Linux dan menaruhnya di bin/. Jalankan dari folder ini.
# Butuh: Rust (cargo), gcc.
set -e
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
( cd "$ROOT" && cargo build --release -p hsl-api )
mkdir -p "$HERE/bin"
cp "$ROOT/target/release/libhsl_api.so" "$HERE/bin/"
gcc -Wall -shared -fPIC -o "$HERE/bin/libhsl_gdext.so" "$ROOT/adapters/godot/gdextension/hsl_gdext.c" \
  -I"$ROOT/adapters/godot/gdextension" -L"$ROOT/target/release" -lhsl_api -Wl,-rpath,'$ORIGIN'
mkdir -p "$HERE/.godot" && echo 'res://hsl.gdextension' > "$HERE/.godot/extension_list.cfg"
echo "Selesai. Buka folder ini di Godot 4.4+ lalu jalankan (F5)."

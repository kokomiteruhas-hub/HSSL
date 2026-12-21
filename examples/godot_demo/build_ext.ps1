# Membangun pustaka HSS + GDExtension untuk Windows (x64). Jalankan dari "x64 Native Tools Command Prompt"
# atau PowerShell setelah memuat vcvars64.bat. Butuh: Rust (cargo) dan MSVC (cl).
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$root = (Resolve-Path "$here/../..").Path
Push-Location $root; cargo build --release -p hsl-api; Pop-Location
New-Item -ItemType Directory -Force "$here/bin" | Out-Null
Copy-Item "$root/target/release/hsl_api.dll" "$here/bin/"
cl /nologo /O2 /LD "$root/adapters/godot/gdextension/hsl_gdext.c" /I"$root/adapters/godot/gdextension" /Fe:"$here/bin/hsl_gdext.dll" /Fo:"$here/bin/" /link "$root/target/release/hsl_api.dll.lib"
if ($LASTEXITCODE -ne 0) { throw "gagal membangun ekstensi" }
New-Item -ItemType Directory -Force "$here/.godot" | Out-Null
"res://hsl.gdextension" | Out-File -Encoding ascii "$here/.godot/extension_list.cfg"
Write-Host "Selesai. Buka folder ini di Godot 4.4+ lalu jalankan (F5)."

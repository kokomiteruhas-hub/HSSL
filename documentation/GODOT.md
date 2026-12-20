# Adapter Godot (.NET)

Status: Implemented. Pengujian dilakukan di CI (`.github/workflows/godot.yml`, Godot 4.4.1 mono, Linux headless); hasil di bagian "Bukti" setelah CI berjalan. Belum diuji di Godot Windows, macOS, Android, atau Godot versi lain.

## Berkas
| Berkas | Fungsi |
|---|---|
| `adapters/unity/HslSimulation.cs` | pembungkus C ABI (dipakai bersama Unity) |
| `adapters/godot/HslNode.cs` | `Node` C#: `CallJson`, `AbiVersion`, `SaveRoot` (export) |
| `adapters/godot/HslSmokeNode.cs` | uji asap, properti `Passed` |
| `adapters/godot/hsl_client.gd` | pembungkus GDScript (`HslClient.call_op(Dictionary) -> Dictionary`) |
| `tests/godot/` | proyek uji (main.gd, csproj, project.godot) |

## Pemakaian
1. Gunakan Godot 4 build **.NET**. Salin `HslSimulation.cs`, `HslNode.cs`, `HslSmokeNode.cs`, `hsl_client.gd` ke proyek; tambahkan `.csproj` bila belum ada.
2. Taruh `hsl_api.dll` (Windows), `libhsl_api.so` (Linux), atau `libhsl_api.dylib` (macOS) di folder yang dapat dicari pemuat pustaka (di samping executable atau `LD_LIBRARY_PATH`).
3. GDScript: `const HslClientScript = preload("res://hsl_client.gd")` (atau `class_name HslClient` setelah proyek dibuka di editor/`--import`), lalu `var hsl = HslClientScript.new(); add_child(hsl); var r := hsl.call_op({"op": "status"})`.

## Batas
- Adapter C# butuh Godot build .NET. Untuk GDScript murni (Godot standar) pakai GDExtension native di bawah.
- Satu panggilan sinkron memblokir thread pemanggil; langkah simulasi panjang sebaiknya di thread lain (satu sesi aman dari banyak thread, panggilan diserialkan).
- Angka dari `JSON.parse_string` berupa float; id harus dikonversi ke int sebelum dikirim kembali.

## GDExtension native (GDScript murni, tanpa .NET)

Status: Implemented dan Tested di CI (Linux dan Windows, Godot 4.4.1 standar, headless).

| Berkas | Fungsi |
|---|---|
| `adapters/godot/gdextension/hsl_gdext.c` | ekstensi C murni (tanpa godot-cpp); kelas `HslSim` (RefCounted): `call_json(String) -> String`, `abi_version()`, `set_save_root(String)` |
| `adapters/godot/gdextension/gdextension_interface.h` | header resmi Godot 4.4.1 (`--dump-gdextension-interface`, lisensi MIT Godot) |
| `adapters/godot/gdextension/hsl.gdextension` | deskriptor (`entry_symbol = hsl_gdext_init`, minimum 4.4) |
| `tests/godot_native/` | proyek uji GDScript murni |

Pakai: salin `hsl.gdextension` ke proyek, taruh `libhsl_gdext.so` + `libhsl_api.so` (Linux) atau `hsl_gdext.dll` + `hsl_api.dll` (Windows) di `res://bin/`
(pustaka hsl_api harus satu folder dengan ekstensi), buka proyek sekali di editor agar terdaftar, lalu:
`var s = HslSim.new(); var r = JSON.parse_string(s.call_json('{"op":"status"}'))`.

Bukti: run GitHub Actions 50614895090 (`gdext.yml`): `gdext-linux` (gcc) dan `gdext-windows` (MSVC) sukses; 13 pemeriksaan GDScript lolos
(ABI 1.0, dua sesi independen identik, 30 NPC, op tak dikenal -> ok=false, UTF-8, dialog, pemain, integrity), "GDEXTENSION NATIVE: LOLOS".

Batasan: belum diuji di Godot selain 4.4.1, belum di build ekspor game, Android, macOS (di luar cakupan), maupun editor non-headless.

## Bukti adapter C# (Godot 4.4.1 mono, headless)
Run 50613939475 (`godot.yml`): job Linux dan Windows sukses; 8 pemeriksaan C# + 13 GDScript lolos, "GODOT ADAPTER: LOLOS", kode keluar 0 di Windows.

# Adapter Godot (.NET)

Status: Implemented. Pengujian dilakukan di CI (`.github/workflows/godot.yml`, Godot 4.4.1 mono, Linux headless); hasil dicatat di bagian "Bukti" setelah CI berjalan. Belum diuji di Godot Windows, macOS, Android, atau Godot versi lain.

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
- GDScript murni tanpa C# tidak bisa memuat pustaka: GDExtension native (godot-cpp / gdextension_interface) Not implemented.
- Satu panggilan sinkron memblokir thread pemanggil; langkah simulasi panjang sebaiknya di thread lain (satu sesi aman dari banyak thread, panggilan diserialkan).
- Angka dari `JSON.parse_string` berupa float; id harus dikonversi ke int sebelum dikirim kembali.

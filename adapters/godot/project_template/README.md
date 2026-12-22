# Proyek Godot siap pakai (HSS SDK)

Tidak ada langkah kompilasi. Cukup:
1. Ekstrak paket SDK, buka folder `godot_project/` di **Godot 4.4 atau lebih baru (edisi standar)**. Edisi .NET/C# tidak diperlukan.
2. Tekan **F5**.

Pustaka ada di `bin/`: `hsl_api.dll` (Windows 64-bit) dan/atau `libhsl_api.so` (Linux 64-bit). Satu berkas itu sudah berisi
simulasi dan kelas `HslSim`. Jika berkas untuk sistem Anda tidak ada di `bin/`, salin dari folder `lib/` paket SDK
(paket dari HSS Lab di Windows hanya memuat `hsl_api.dll`).

Demo: buat dunia, maju 1 jam/1 hari/30 hari, jalankan otomatis, lihat statistik dan daftar NPC, dialog, simpan dan muat.
Uji tanpa tampilan: `godot --headless --path . -- --selftest` (mencetak `DEMO GODOT: LOLOS`).

## Inti pemakaian
```gdscript
var sim = HslSim.new()                       # atau ClassDB.instantiate("HslSim")
sim.set_save_root(OS.get_user_data_dir() + "/hss_saves")
var r = JSON.parse_string(sim.call_json(JSON.stringify({"op": "create", "seed": 1, "config": {"population": 40}})))
```
Semua operasi lewat `call_json`; daftar op ada di `docs/API.md` pada paket SDK. `abi_version()` mengembalikan `"1.0"`.
Dua `HslSim` adalah dua dunia yang terpisah.

## Catatan
- Pustaka dimuat melalui `hsl.gdextension` (`entry_symbol = "hsl_gdext_init"`, minimum Godot 4.4). Berkas `.godot/extension_list.cfg`
  sudah disertakan agar proyek juga bisa dijalankan tanpa mengimpor dulu.
- macOS dan Android belum didukung oleh paket ini.
- `JSON.parse_string` membuat semua angka menjadi float (1 menjadi 1.0). Id dan jam yang dikirim kembali ke `call_json` harus diubah ke `int(...)` lebih dulu.

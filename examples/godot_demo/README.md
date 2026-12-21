# Contoh proyek Godot 4 memakai SDK HSS

Proyek kecil (GDScript murni, tanpa C#/.NET) yang memakai GDExtension HSS: membuat dunia, memajukan waktu,
menampilkan statistik masyarakat dan daftar NPC, dialog, pemain otomatis, simpan/muat.

## Menjalankan
1. Bangun pustaka (sekali): `./build_ext.sh` (Linux) atau `build_ext.ps1` (Windows, MSVC). Hasil masuk ke `bin/`.
2. Buka folder ini di **Godot 4.4 atau lebih baru** (edisi standar), tekan F5.
3. Tombol: Dunia baru, +1 jam, +1 hari, +30 hari, Mulai/Jeda otomatis (maju 6 jam per detik), Dialog (pilih NPC dulu), Simpan+Muat.

Uji tanpa tampilan: `godot --headless --path . -- --selftest` (mencetak `DEMO GODOT: LOLOS`).

## Memakai paket SDK hasil ekspor, bukan sumber repo
Ekspor paket di HSS Lab (menu Project, "Ekspor paket SDK"), lalu salin `lib/` ke `bin/` dan
`adapters/godot/gdextension/hsl.gdextension` ke folder proyek. Berkas `hsl_gdext` (ekstensi) tetap dibangun dari
`hsl_gdext.c`, lihat `build_ext.*`. Panduan: halaman "Integrasi" dan [GODOT](../../documentation/GODOT.md).

## Inti pemakaian
```gdscript
var sim = ClassDB.instantiate("HslSim")
sim.set_save_root(OS.get_user_data_dir() + "/hss_saves")
var r = JSON.parse_string(sim.call_json(JSON.stringify({"op": "create", "seed": 1, "config": {"population": 40}})))
```
Semua operasi memakai satu fungsi `call_json`; daftar op ada di API Reference.

## Status
Dibangun mengikuti pola tes `tests/godot_native` (Implemented & Tested di CI Linux dan Windows dengan Godot 4.4.1).
Antarmuka demo ini sendiri baru diuji lewat `--selftest` di CI; tampilan grafisnya belum pernah dijalankan oleh saya.

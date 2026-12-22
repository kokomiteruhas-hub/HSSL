# Membangun, menyebarkan, dan mengatasi masalah

Bagian **Membangun** di bawah ditujukan bagi developer yang membangun HSS dari sumber. Jika Anda hanya memakai aplikasi, lewati ke **Mengatasi masalah**.

## Membangun (developer)
| Tujuan | Perintah | Status |
|---|---|---|
| Semua pustaka dan alat | `cargo build --release --offline` | Tested (Linux, Windows CI) |
| Uji penuh | `cargo test --release --offline` | Tested |
| Uji C ABI | `tests/cabi/run.sh` (Linux), `tools\windows_cabi.cmd` (Windows) | Tested |
| Paket SDK | `python3 tools/package_sdk.py --out dist/hss-sdk --modules api --adapters generic` | Tested (Linux) |
| Aplikasi desktop + installer | `cargo tauri build` (Tauri CLI v2) | Tested di CI Windows (`windows.yml`) |
| Android `.so` | `portable.yml` (NDK, API 24) | Built di CI; tidak dijalankan |

## Menyertakan HSS ke game (deployment)
Sertakan **hanya** pustaka `hsl_api` (`.dll`/`.so`), header, dan adapter yang Anda pakai. Jangan sertakan HSS Lab. Sertakan SHA-256 dari `SDK_MANIFEST.json` bila ingin memeriksa integritas. Tidak ada lisensi pihak ketiga di inti (tanpa crate eksternal). **Lisensi proyek ini belum ditetapkan** (tidak ada berkas LICENSE): putuskan sebelum mendistribusikan.

## Mengatasi masalah (troubleshooting)
| Gejala | Penyebab / tindakan |
|---|---|
| `{"ok":false,"error":"..."}` | baca pesan `error`; semua penolakan berupa kalimat jelas, tanpa crash |
| `butuh application/json` | permintaan POST `/api` wajib `Content-Type: application/json` |
| `403 host ditolak` | server hanya menerima `127.0.0.1:PORT` / `localhost:PORT` |
| `X berada di Y, pemain di Z` | pemain hanya berinteraksi dengan NPC di lokasi yang sama: `player_move` dulu |
| `X sedang tidur` | tunggu (`step`) sampai NPC terjaga |
| `pemain N tidak terdaftar` | id pemain dimulai di 1.000.000; pakai id dari `player_create` |
| `populasi harus 2..2000` | batas konfigurasi |
| Pustaka tidak termuat | Windows: `hsl_api.dll` harus di folder exe atau PATH; Linux: `LD_LIBRARY_PATH` atau rpath |
| `HslSim`/`HslEngine` tidak ditemukan di Godot | pastikan `bin/` berisi `hsl_api.dll`/`libhsl_api.so` (SDK) atau `hsl_gdext_engines` (engine mentah) untuk sistem Anda, dan Godot 4.4+ standar |
| Data lebih baru ditolak | `schema_version` lebih tinggi dari runtime: perbarui pustaka |
| Populasi menyusut di siklus hidup | atur `config.demography` (preset, `birth_rates`, `birth_min_money`); batasannya: [DEMOGRAPHY](#DEMOGRAPHY) |
| GUI tampak diam | simulasi dijeda; tekan *Jalankan* atau *+1 hari* |
| Dunia lambat | kurangi populasi atau ukur dengan benchmark: [PERFORMANCE](#PERFORMANCE) |

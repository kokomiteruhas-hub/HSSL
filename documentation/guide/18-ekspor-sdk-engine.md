# Ekspor SDK dan engine mentah

Halaman ini menjelaskan dua jenis ekspor. Pilih sesuai kebutuhan:

| | Paket SDK | Engine mentah |
|---|---|---|
| Isi | Simulation Core + API lengkap (`hsl_api`), adapter, skema, contoh | Hanya 1–4 engine (NPC, Love, Moral, Random Event) |
| Ada dunia/masyarakat? | Ya (`hsl_create`, `hsl_call`) | **Tidak**. Engine tidak punya dunia; Anda yang menyimpan status |
| Cocok untuk | Game yang ingin memakai simulasi masyarakat utuh | Game yang sudah punya dunia sendiri dan hanya butuh otak NPC, ikatan cinta, moral, atau pemicu kejadian |
| Status | Implemented & Tested (paket Linux; dibangun juga di CI Windows) | Implemented & Tested (ekspor + bangun mandiri diuji di Linux) |

Semua ekspor ditulis ke `<folder simpan>/exports/<nama>`. Folder simpan adalah folder tempat HSS Lab menyimpan dunia (`--saves` pada `hsl-server`).

## A. Tutorial: mengekspor paket SDK

### Cara 1: dari HSS Lab (paling mudah)
1. Buka HSS Lab, pilih menu **Project**.
2. Pada kartu **Ekspor paket SDK**, isi *Nama* (huruf, angka, `-`, `_`), misalnya `sdk-gameku`.
3. Klik tombol ekspor. Hasilnya muncul sebagai folder, jumlah berkas, dan daftar peringatan bila ada.
4. Buka folder `exports/sdk-gameku`. Berkas `MANIFEST.json` mencantumkan SHA-256 setiap berkas.

Ekuivalen API (bisa dijalankan tanpa dunia):
```hss-request
{"op":"sdk_export","name":"panduan-sdk"}
```
Isi tipikal: `include/hsl.h`, adapter (`generic`, `godot`), contoh, dokumen, dan `lib/` berisi pustaka `hsl_api` bila ditemukan di samping aplikasi. Bila pustaka tidak ditemukan, hasil memuat peringatan, bukan kegagalan diam-diam.

### Cara 2: dari baris perintah (paket lengkap)
Butuh Python 3 dan hasil `cargo build --release`:
```
cargo build --release
python tools/package_sdk.py --out paket-sdk --lib-dir target/release
```
Opsi: `--modules api,npc,love,moral,events` (pustaka mana yang disertakan), `--adapters generic,godot,unity,unreal`, `--static`. Folder tujuan harus kosong. Hasil: `lib/`, `include/hsl.h`, `adapters/`, `docs/`, `schemas/` (skema JSON), `examples/`, dan `SDK_MANIFEST.json`.

### Memverifikasi paket
`MANIFEST.json` / `SDK_MANIFEST.json` berisi `path`, `bytes`, dan `sha256` per berkas. Hitung ulang hash berkas (mis. `sha256sum lib/libhsl_api.so`) dan bandingkan. Ini mendeteksi berkas rusak atau berubah, bukan menjamin keamanan sumbernya.

### Memakai di game
1. Salin `lib/` dan `include/hsl.h` ke proyek game.
2. Tautkan pustaka `hsl_api`; panggil `hsl_create`, `hsl_call` (JSON masuk, JSON keluar), bebaskan string dengan `hsl_free_string`, lalu `hsl_destroy`. Lihat [Integrasi](#12-integrasi).
3. Untuk Godot ikuti [GODOT](#GODOT). Adapter Unity/Unreal berstatus Implemented but Untested (ditunda).

### Batasan
- Pustaka yang disertakan hanya untuk platform tempat Anda membangunnya (Windows `.dll`, Linux `.so`). macOS tidak didukung.
- Lisensi proyek belum ditetapkan; putuskan sebelum mendistribusikan paket.

## B. Engine mentah

### Apa itu engine mentah?
Engine mentah adalah satu pustaka mandiri per engine: `hsl_npc`, `hsl_love`, `hsl_moral`, `hsl_events`. Tiap engine adalah fungsi murni: Anda mengirim JSON (status + masukan) dan menerima JSON (status baru). Engine **tidak** menyimpan dunia, jam, atau daftar NPC. Anda memegang statusnya (mis. objek `bond` dari Love) dan mengirimkannya kembali pada panggilan berikutnya. Hasil sama untuk masukan sama (deterministik).

| Engine | Fungsi C | Operasi |
|---|---|---|
| NPC | `hsl_npc_call` / `hsl_npc_free` | new_mind, tick, experience, retrieve, consolidate, learn, learn_fact, decide |
| Love | `hsl_love_call` / `hsl_love_free` | new_bond, apply, decay, describe |
| Moral | `hsl_moral_call` / `hsl_moral_free` | evaluate, aftermath, standard_norms |
| Random Event | `hsl_events_call` / `hsl_events_free` | default_defs, step |

Aturan memori: setiap string hasil `*_call` wajib dibebaskan dengan `*_free` dari pustaka yang sama.

### Yang disertakan dan yang tidak
Disertakan: sumber engine + `shared` (JSON, RNG), header `hsl.h`/`hsl.hpp`, dokumen engine, pustaka terbangun (bila ada), `README.txt`, dan `MANIFEST.json` dengan SHA-256. **Tidak** disertakan: Simulation Core, API dunia, GUI, adapter engine game.

### Cara 1: dari HSS Lab
1. Menu **Project**, kartu **Ekspor engine mentah**.
2. Isi nama, centang engine yang diinginkan.
3. Centang **Sumber** (proyek Rust yang bisa dibangun ulang) dan/atau **Pustaka** (biner yang sudah terbangun).
4. Klik ekspor. Hasil menampilkan folder, jumlah berkas, dan peringatan.

### Cara 2: lewat API
```hss-request
{"op":"engine_export","name":"panduan-engine","engines":["moral","events"],"source":true,"libraries":false}
```
Argumen: `name`; `engines` = `"all"` atau daftar (`npc`, `love`, `moral`, `events`); `source` (bawaan true); `libraries` (bawaan true). Ditolak bila nama tidak valid, engine tidak dikenal, daftar kosong, atau `source` dan `libraries` sama-sama false. Nama yang sudah dipakai juga ditolak agar ekspor lama tidak tertimpa.

### Cara 3: dari baris perintah
```
python tools/export_engine.py moral ./engine-moral
python tools/export_engine.py all ./engine-semua
```
Menyalin `core/shared` dan engine terpilih menjadi workspace Cargo mandiri (folder tujuan harus kosong).

### Struktur hasil (`engine_export`)
```
exports/<nama>/
  README.txt        petunjuk singkat hasil ekspor
  MANIFEST.json     path, bytes, sha256 tiap berkas; contains_simulation=false
  include/          hsl.h, hsl.hpp
  docs/             halaman engine dan INTEGRATION.md
  source/           Cargo.toml (workspace) + shared + engine terpilih
  lib/              pustaka engine bila ditemukan di samping aplikasi
```

### Tutorial: membangun dan memakai engine mentah
1. Ekspor `moral` dan `events` seperti di atas.
2. Bangun dari `source/` (tanpa jaringan, tidak ada dependensi luar):
```
cd exports/panduan-engine/source
cargo build --release
```
Hasil: `target/release/libhsl_moral.so` dan `libhsl_events.so` (di Windows `hsl_moral.dll`, `hsl_events.dll`). Alur ini diuji otomatis di `api/tests/engine_export.rs`.
3. Dari C: sertakan `hsl.h`, tautkan `-lhsl_moral`, panggil `hsl_moral_call` dengan `{"op":"standard_norms"}` lalu bebaskan hasilnya dengan `hsl_moral_free`.
4. Simpan status yang dikembalikan engine di sisi game, dan kirim lagi pada panggilan berikutnya.

Contoh C yang dikompilasi dan dijalankan oleh pengujian panduan:
```c verify
#include <stdio.h>
#include <string.h>
#include "hsl.h"
int main(void) {
    char *out = hsl_moral_call("{\"op\":\"standard_norms\"}");
    if (!out) return 1;
    int ok = strstr(out, "error") == NULL && strlen(out) > 2;
    hsl_moral_free(out);
    printf("moral standard_norms ok=%d\n", ok);
    return ok ? 0 : 1;
}
```

### Batasan engine mentah
- Tidak ada dunia: tidak ada waktu, lokasi, populasi, kelahiran, atau interaksi antar-NPC kecuali Anda yang membangunnya.
- Engine Love membutuhkan temperamen NPC yang dikirim dari sisi Anda; Engine Moral membutuhkan norma dan konteks.
- Pustaka terbangun hanya ikut bila ditemukan di folder aplikasi (`.`, `resources`, atau `lib`; installer Windows menaruhnya di `lib`). Bila tidak ada, hasil ekspor memuat peringatan; gunakan `source/` dan bangun sendiri dengan `cargo build --release`.
- Belum diuji di engine game mana pun selain lewat C ABI dan adapter Godot.

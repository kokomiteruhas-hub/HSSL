# Ekspor SDK dan engine mentah (untuk dipakai di game)

Halaman ini menjelaskan cara "mengeluarkan" HSS dari HSS Lab supaya bisa dipakai di game Anda. Ada dua pilihan. Pilih satu.

## Mana yang saya pilih?

| | **Paket SDK** | **Engine mentah** |
|---|---|---|
| Analoginya | Mobil yang sudah dirakit | Mesin mobil saja |
| Isinya | Dunia penuh: penduduk, keluarga, ekonomi, kejadian, dialog | Satu sampai empat "otak" kecil: NPC, Love (cinta), Moral, Random Event |
| Siapa yang menyimpan data? | HSS | **Game Anda** |
| Cocok jika | Anda ingin masyarakat yang hidup tanpa membangunnya sendiri | Game Anda sudah punya dunia sendiri dan hanya butuh otaknya |

Jika ragu, pilih **Paket SDK**.

Di mana hasilnya? Selalu di folder `exports/<nama>` di dalam folder simpan HSS Lab. Aplikasi menampilkan lokasi lengkapnya setelah ekspor selesai.

Dua istilah yang muncul:
- **Pustaka** (DLL di Windows, `.so` di Linux): berkas berisi kode HSS yang sudah jadi. Game memakainya, Anda tidak perlu membangunnya.
- **Godot standar**: Godot 4.4 atau lebih baru, edisi biasa. Edisi ".NET/C#" tidak diperlukan.

---

## A. Ekspor paket SDK

### Langkah demi langkah (di HSS Lab)
1. Buka HSS Lab, lalu pilih menu **Project**.
2. Cari kartu **Ekspor paket SDK (runtime saja, tanpa GUI)**.
3. Isi kotak nama (bawaan `sdk-uji`), misalnya `sdk-gameku`. Boleh huruf, angka, `-`, dan `_`.
4. Klik tombol **Ekspor**.
5. Baca hasilnya. Jika ada **peringatan**, baca dulu. Peringatan umum: pustaka tidak ditemukan.
6. Buka folder `exports/sdk-gameku`. Baris hasil berbunyi `Ditulis ke <folder>: N berkas, M pustaka.`

Hal yang sama bisa dilakukan lewat perintah (dijalankan otomatis oleh pengujian panduan ini):
```hss-request
{"op":"sdk_export","name":"panduan-sdk"}
```

### Apa isi paketnya?
| Folder atau berkas | Gunanya |
|---|---|
| `godot_project/` | Proyek Godot yang langsung bisa dibuka. Lihat bagian "Memakai di Godot" |
| `lib/` | Pustaka HSS (`hsl_api.dll` atau `libhsl_api.so`) |
| `include/hsl.h` | Daftar fungsi untuk game berbahasa C/C++ |
| `adapters/` | Pembungkus untuk engine game (Godot, Unity, Unreal) |
| `docs/` | Dokumentasi |
| `MANIFEST.json` | Daftar semua berkas beserta "sidik jari" (SHA-256) masing-masing |

### Apakah paketnya utuh? (opsional)
Setiap berkas di `MANIFEST.json` punya sidik jari SHA-256. Hitung ulang sidik jari berkas (misalnya `sha256sum lib/libhsl_api.so`), lalu bandingkan. Jika sama, berkas tidak rusak atau berubah. Ini bukan jaminan keamanan sumbernya.

### Memakai di Godot 4 standar (tanpa kompilasi)
1. Buka folder `godot_project/` di Godot 4.4 atau lebih baru.
2. Tekan **F5**. Demo muncul: buat dunia, majukan waktu, lihat penduduk, dialog, simpan, dan muat.
3. Untuk memakainya di skrip Anda sendiri:
```gdscript
var sim = HslSim.new()
var hasil = JSON.parse_string(sim.call_json('{"op":"status"}'))
```
`call_json` adalah satu-satunya pintu masuk. Kirim perintah dalam bentuk teks JSON, terima jawaban teks JSON. Daftar perintah ada di [API Reference](#16-api-reference).

Tiga fungsi `HslSim`: `call_json(teks)`, `abi_version()` (mengembalikan "1.0"), dan `set_save_root(folder)` (panggil sebelum perintah pertama jika ingin mengatur folder simpanan). Dua `HslSim` adalah dua dunia yang terpisah.

**Status jujur:** diuji otomatis di GitHub Actions pada Linux dan Windows dengan Godot 4.4.1 dan 4.8, menjalankan hasil ekspor apa adanya (lihat [GODOT](#GODOT)). Belum diuji: hasil ekspor game (export template), editor yang dibuka manual, Android, dan macOS.

### Cara lain: lewat baris perintah
Butuh Python 3 dan hasil `cargo build --release`:
```
python tools/package_sdk.py --out paket-sdk --modules api --adapters generic,godot
```
Folder tujuan harus kosong. Hasilnya sama, termasuk `godot_project/`.

### Batasan
- Pustaka hanya untuk sistem tempat ia dibangun. Ekspor dari HSS Lab di Windows hanya berisi `hsl_api.dll`. Untuk Linux, ambil `libhsl_api.so` dari hasil build Linux dan taruh di `godot_project/bin/`.
- macOS dan Android belum didukung oleh paket ini.
- Lisensi proyek belum ditetapkan. Putuskan sebelum membagikan paket.

---

## B. Ekspor engine mentah

### Apa itu engine mentah?
Satu engine adalah "otak" kecil yang tidak punya ingatan. Anda menyerahkan data (misalnya kondisi seorang NPC), ia menghitung, lalu mengembalikan hasil. Setelah itu ia lupa semuanya.

Artinya **game Anda yang menyimpan datanya** dan menyerahkannya lagi pada panggilan berikutnya. Seperti koki yang hanya memasak apa yang diberikan: bahan dan resep datang dari Anda.

| Engine | Gunanya | Nama pemanggilan |
|---|---|---|
| NPC | Memutuskan apa yang dilakukan seorang NPC | `npc` |
| Love | Hubungan, rasa suka, dan cinta antar dua orang | `love` |
| Moral | Menilai apakah suatu tindakan benar atau salah | `moral` |
| Random Event | Memunculkan kejadian acak | `events` |

Engine mentah **tidak** punya dunia, jam, daftar penduduk, kelahiran, atau keluarga. Jika butuh itu, pakai Paket SDK.

### Langkah demi langkah (di HSS Lab)
1. Buka menu **Project**, kartu **Ekspor engine mentah (NPC, Love, Moral, Random Event)**.
2. Isi kotak nama (bawaan `engine-uji`).
3. Centang **npc**, **love**, **moral**, **events** sesuai kebutuhan. **Hanya yang dicentang yang ikut.** Bawaannya semua tercentang.
4. Centang **pustaka** (siap pakai) dan/atau **sumber** (kode, jika ingin membangun sendiri).
5. Klik **Ekspor engine** dan baca peringatan jika ada.

Lewat perintah (diuji otomatis):
```hss-request
{"op":"engine_export","name":"panduan-engine","engines":["moral","events"],"source":true,"libraries":false}
```
Pilihan: `engines` berisi `"all"` atau daftar nama engine. `source` dan `libraries` bernilai `true` atau `false`. Keduanya tidak boleh `false` bersamaan. Nama yang sudah dipakai ditolak, supaya ekspor lama tidak tertimpa.

### Apa isi hasilnya?
```
exports/<nama>/
  godot_project/   Proyek Godot siap pakai (buka, F5)
  lib/             Pustaka engine yang Anda pilih + jembatan Godot
  source/          Kode sumber (workspace Cargo mandiri)
  include/         Daftar fungsi untuk C/C++
  docs/            Penjelasan tiap engine
  README.txt       Petunjuk singkat
  MANIFEST.json    Daftar berkas + SHA-256
```
Jika pustaka tidak ditemukan di folder aplikasi, hasilnya tetap dibuat, disertai **peringatan** yang menyebut pustaka mana yang hilang.

### Memakai di Godot 4 standar (tanpa kompilasi)
1. Buka `godot_project/` di Godot 4.4 atau lebih baru.
2. Tekan **F5**. Hasil panggilan engine muncul di panel *Output*.
3. Di skripmu sendiri:
```gdscript
var eng = HslEngine.new()
var hasil = JSON.parse_string(eng.moral('{"op":"standard_norms"}'))
```
Metode yang tersedia: `eng.npc(teks)`, `eng.love(teks)`, `eng.moral(teks)`, `eng.events(teks)`.

Jika Anda memanggil engine yang **tidak** ikut dalam paket, Anda mendapat jawaban ini (bukan crash):
```json
{"ok": false, "error": "engine npc tidak disertakan dalam paket ini"}
```

Contoh alur cinta (data hubungan dibawa oleh game): buat hubungan dengan `love.new_bond`, lalu setiap ada kejadian kirim `love.apply` dengan hubungan terakhir, dan simpan hubungan baru dari jawabannya. Kode lengkapnya ada di `godot_project/main.gd`.

**Cara kerjanya:** `bin/` berisi jembatan `hsl_gdext_engines` ditambah pustaka engine yang dipilih. Jembatan membuka pustaka engine hanya saat dipakai. Itu sebabnya engine yang tidak dipilih benar-benar tidak ikut paket.

**Status jujur:** sama seperti Paket SDK (diuji di CI Linux dan Windows, Godot 4.4.1 dan 4.8).

**Hati-hati angka di Godot:** `JSON.parse_string` mengubah semua angka menjadi desimal (1 menjadi 1.0), padahal id, tick, dan hitungan harus bilangan bulat. Sebelum mengirim ulang data yang diterima dari engine, ubah setiap angka desimal yang bulat (1.0, 0.0) kembali menjadi bilangan bulat; engine tetap menerima bilangan bulat untuk field desimal. Contoh fungsinya (`fix_ints`) ada di `godot_project/main.gd`.

### Cara lain: baris perintah
```
python tools/export_engine.py moral ./engine-moral
python tools/export_engine.py all ./engine-semua
```
Folder tujuan harus kosong. Pustaka diambil dari `target/release` (ubah dengan `--lib-dir`).

### Membangun sendiri dari sumber (opsional)
Jika Anda memilih **Sumber**, buka terminal di folder `source/`:
```
cargo build --release --offline
```
Tidak perlu internet dan tidak ada pustaka tambahan. Hasilnya ada di `source/target/release`. Pengujian otomatis (`api/tests/engine_export.rs`) memeriksa bahwa proyek hasil ekspor memang bisa dibangun.

### Memakai dari C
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
Aturan penting: hasil `hsl_moral_call` harus dibebaskan dengan `hsl_moral_free` dari pustaka yang sama.

### Batasan
- Tidak ada dunia, waktu, atau populasi. Anda yang membangunnya di game.
- Engine Love butuh data kepribadian (temperamen) dari Anda. Engine Moral butuh norma dan konteks.
- Pustaka hanya ikut bila ditemukan di folder aplikasi. Jika tidak, bangun dari `source/`.
- Belum diuji di engine game selain lewat C dan Godot.

# Pemasangan dan menjalankan HSS Lab

Ada tiga cara. Pilih yang paling mudah untuk Anda.

## Cara 1: pasang aplikasi Windows (paling mudah)
1. Unduh installer dari hasil build di GitHub (halaman *Actions*, artifact `hsl-windows`).
2. Jalankan installer, lalu buka **Human Society Simulator Lab** dari menu Start.
3. Buka menu **World Configuration**, lalu klik **Buat dunia**.

Installer ini hanya untuk Windows 64-bit. macOS tidak didukung.

## Cara 2: jalankan dari sumber di Windows
Butuh Rust dan C++ Build Tools (diperlukan untuk membangun di Windows).
1. Buka folder proyek.
2. Klik dua kali `run-windows.bat`. Skrip ini membangun lalu membuka HSS Lab di browser Anda.

## Cara 3: server lokal (Linux atau Windows)
```
cargo build --release --offline
target/release/hsl-server --port 8787 --saves saves
```
Lalu buka `http://127.0.0.1:8787` di browser. Server hanya bisa dibuka dari komputer Anda sendiri.

Tanpa tampilan (hanya angka): `target/release/hsl-cli --npcs 100 --days 30`.

## Yang dibutuhkan untuk membangun sendiri
| Kebutuhan | Keterangan |
|---|---|
| Rust (versi 1.97.0 dipakai di CI) | Bahasa pemrograman untuk membangun inti HSS |
| C++ Build Tools | Hanya di Windows |
| Python 3 | Opsional: untuk contoh dan pembuat paket SDK |
| Tauri CLI v2 | Hanya untuk membangun aplikasi desktop |

## Mengatur dunia
Di **World Configuration** Anda bisa mengatur dunia sebelum membuatnya. Pengaturan yang paling sering dipakai:

| Pengaturan | Arti | Bawaan |
|---|---|---|
| Seed | Angka awal. Seed sama berarti dunia sama | 1 |
| Jumlah penduduk | Banyaknya NPC (2 sampai 2000) | 100 |
| Siklus hidup | Menyalakan penuaan, kematian, kelahiran, dan warisan | mati |
| Politik | Menyalakan pemilu, kebijakan, dan perubahan norma | mati |
| Demografi | Pola kelahiran dan kematian (hanya jika siklus hidup menyala) | standar |

Daftar lengkap semua pengaturan ada di [Konfigurasi lanjutan](#19-konfigurasi-lanjutan).

Contoh di bawah dijalankan otomatis oleh pengujian panduan ini:
```hss-request
{"op":"default_config"}
{"op":"create","seed":7,"config":{"population":30,"lifecycle":true,"politics":true}}
{"op":"version"}
```

## Platform yang didukung (apa adanya)
| Platform | Status |
|---|---|
| Linux 64-bit (pustaka, uji C ABI, paket SDK) | Implemented & Tested |
| Windows 64-bit (aplikasi, installer, uji) | Implemented & Tested di GitHub Actions |
| Android (pustaka `.so`) | Hanya dibangun di CI; belum dijalankan di perangkat. Aplikasi Android: Planned |
| macOS | Unsupported |

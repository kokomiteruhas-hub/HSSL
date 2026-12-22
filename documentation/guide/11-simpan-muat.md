# Menyimpan dan memuat dunia

## Apa yang disimpan?
Simpanan adalah sebuah **folder berisi berkas JSON** (teks biasa): NPC, hubungan, ekonomi, kejadian, dan seterusnya. Berkas yang tidak berubah tidak ditulis ulang. Setiap simpanan mencatat nomor versi formatnya (sekarang **5**).

- Simpanan dari versi lama dibaca dan disesuaikan otomatis.
- Simpanan dari versi yang lebih baru ditolak, supaya data tidak rusak.

## Cara memakainya di HSS Lab
Buka menu **Project**. Di sana Anda bisa:
1. menyimpan ke sebuah slot dan memuatnya kembali,
2. melihat dan menghapus slot,
3. mengekspor atau mengimpor seluruh dunia sebagai satu dokumen JSON,
4. mengekspor paket untuk game: [Ekspor SDK dan engine](#18-ekspor-sdk-engine).

Nama slot boleh huruf, angka, `-`, dan `_` (1 sampai 40 karakter).

## Perintah yang tersedia
| Tujuan | Perintah |
|---|---|
| Simpan atau muat slot | `save`, `load` (dengan `slot`) |
| Satu dokumen JSON | `export`, `import` |
| Daftar atau hapus slot | `slots`, `slot_delete` |
| Periksa konsistensi | `integrity` |

Contoh (dijalankan otomatis oleh pengujian panduan): simpan, muat, lalu cek konsistensi.
```hss-request
{"op":"create","seed":5,"config":{"population":20}}
{"op":"step","hours":48}
{"op":"save","slot":"contoh-panduan"}
{"op":"load","slot":"contoh-panduan"}
{"op":"slots"}
{"op":"integrity"}
{"op":"slot_delete","slot":"contoh-panduan"}
```

## Hal yang perlu diketahui
- Simpan, muat, lalu lanjut menghasilkan dunia yang **sama** dengan berjalan terus tanpa henti. Ini sudah diuji di Linux.
- Folder tempat menyimpan ditentukan oleh game atau aplikasi (parameter `save_root`), bukan oleh HSS.
- Ukuran: sekitar 35 MB untuk 1000 NPC setelah 20 hari. Bagian terbesar adalah catatan alasan keputusan (`traces`). Catatan ini sengaja disimpan utuh agar keputusan tetap bisa dijelaskan.

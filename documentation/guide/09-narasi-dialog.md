# Narasi dan dialog

## Prinsipnya
HSS **tidak menulis cerita sendiri** dan tidak memakai AI yang menghasilkan teks. Penulis (Anda) menyiapkan **pustaka dialog** berisi kalimat-kalimat. HSS hanya memilih kalimat yang **cocok** dengan keadaan saat itu: hubungan kedua orang, suasana hati, apa yang diketahui, pekerjaan, dan penanda khusus. Hasil pilihannya selalu sama untuk keadaan yang sama.

Analoginya seperti kotak kartu percakapan. Anda menulis kartunya. HSS memilih kartu yang pas.

## Langkah-langkah
1. **Periksa dan simpan pustaka.** `dialogue_validate` memeriksa, `dialogue_import` menyimpan. Kesalahan menolak pustaka. Peringatan hanya dilaporkan.
2. **Minta NPC bicara.** `dialogue_say`: seorang NPC mengucapkan satu kalimat kepada lawan bicara (NPC lain atau pemain), sesuai topik.
3. **Pemain memilih jawaban.** `dialogue_choose`: setelah pilihan, kalimat berikutnya dipilih ulang.
4. **Cari tahu kenapa.** `dialogue_explain` menjelaskan kenapa sebuah kalimat lolos atau gugur. `dialogue_test` menguji pustaka: berapa banyak kalimat yang terjangkau dan mana yang tidak pernah muncul.

Penting: ucapan **tidak** mengubah hubungan. Jika ingin ucapan berakibat, game memakai `suggested_action` (saran tindakan) dari hasilnya.

Format pustaka dan daftar perintah lengkap: [DIALOGUE](#DIALOGUE). Contoh pustaka: `examples/dialogue/village.json`.

## Contoh (dijalankan otomatis oleh pengujian panduan)
```hss-request
{"op":"create","seed":7,"config":{"population":30}}
{"op":"step","hours":72}
{"op":"dialogue_import","library":"@file:examples/dialogue/village.json"}
{"op":"dialogue_say","library":"village","speaker":1,"listener":2}
```
Catatan: tulisan `"@file:path"` hanya singkatan di dokumen ini. Dalam praktik, kirim **isi** berkas JSON itu sebagai nilai `library`.

## Di HSS Lab
Buka menu **Narrative Lab**. Anda bisa memuat contoh, memeriksa, menyimpan, memilih konteks, membuat NPC bicara, menjelaskan, menguji cakupan, dan melihat riwayat.

## Status dan batasan
**Implemented & Tested** (uji unit dan integrasi di Linux; adapter Godot lolos di CI).

Belum ada: dialog yang muncul otomatis dari simulasi, dialog NPC dengan NPC yang mengubah keadaan, dan terjemahan.

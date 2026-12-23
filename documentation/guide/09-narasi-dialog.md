# Narasi dan dialog

## Apa ini?
HSS **tidak menulis cerita sendiri** dan tidak memakai AI yang menghasilkan teks. Anda (penulis) menyiapkan **pustaka dialog** berisi kalimat-kalimat. HSS memilih kalimat yang **cocok** dengan keadaan saat itu: hubungan kedua orang, suasana hati, pekerjaan, dan penanda khusus. Untuk keadaan yang sama, hasilnya selalu sama.

Analoginya seperti kotak kartu percakapan. Anda menulis kartunya. HSS memilih kartu yang pas.

## Kapan dipakai?
Saat Anda ingin tahu kalimat apa yang akan diucapkan seorang warga kepada warga lain, atau ingin menguji pustaka kalimat buatan Anda sebelum dipakai di game.

## Langkah demi langkah di HSS Lab
1. Buat dunia dulu (menu **World Configuration** lalu **Buat dunia**), dan jalankan beberapa jam supaya warga punya hubungan.
2. Buka menu **Narrative Lab**.
3. Klik **Muat contoh**. Pustaka contoh (id `village`) terisi.
4. Klik **Validasi** untuk memeriksa pustaka. Kesalahan membuat pustaka ditolak, peringatan hanya dilaporkan.
5. Klik **Impor** untuk memakai pustaka itu.
6. Pilih **Pembicara** dan **Lawan bicara**. Keduanya harus **warga yang berbeda**. Jika sama, muncul pesan `lawan bicara N tidak sah`.
7. Klik **Konteks** untuk melihat keadaan yang dipakai HSS (hubungan, suasana hati, dan lain-lain).
8. Klik **Ucapkan** untuk melihat kalimat yang dipilih.
9. Klik **Jelaskan** untuk tahu kenapa sebuah kalimat lolos atau gugur.
10. Klik **Uji cakupan** untuk melihat berapa kalimat yang bisa terjangkau dan mana yang tidak pernah muncul.

Rincian tiap tombol ada di [Menu uji](#25-menu-uji).

## Hal yang perlu diketahui
- Ucapan **tidak mengubah hubungan**. Hasil hanya berupa kalimat.
- **Ucapkan** tidak mencatat ke riwayat, jadi **Riwayat** biasanya kosong.
- Di HSS Lab belum ada tombol untuk memilih jawaban pemain; itu hanya tersedia lewat SDK (lihat [Contoh perintah](#26-contoh-perintah)).

## Status dan batasan
**Implemented & Tested** (uji unit dan integrasi di Linux; adapter Godot lolos di CI).

Belum ada: dialog yang muncul otomatis dari simulasi, dialog NPC dengan NPC yang mengubah keadaan, dan terjemahan.

Untuk developer: perintah `dialogue_validate`, `dialogue_import`, `dialogue_say`, `dialogue_choose`, `dialogue_explain`, `dialogue_test` dan format pustaka ada di [DIALOGUE](#DIALOGUE) dan [Contoh perintah](#26-contoh-perintah).

# Tutorial langkah demi langkah

Tutorial ini membawa Anda dari layar kosong sampai dunia yang berjalan, disimpan, dan terbukti bisa diulang. Semua langkah memakai tombol di HSS Lab. Anda tidak perlu menulis kode. Waktu yang dibutuhkan sekitar 20 menit. Ikuti urutannya.

Bila layar tidak sama dengan yang dijelaskan, lihat [Mengatasi masalah](#27-mengatasi-masalah).

## 1. Buat dunia pertama
1. Klik **World Configuration** di menu kiri.
2. Di kartu **Parameter dunia**, ubah **Populasi** menjadi `50`. Biarkan yang lain.
3. Klik **Buat dunia**.

**Yang seharusnya terlihat:** jam di bagian atas menjadi `H0 00:00 · 50 NPC · seed 1 · jeda`.
**Artinya:** dunia berisi 50 penduduk sudah ada, tetapi waktu belum berjalan.

## 2. Jalankan 30 hari
1. Klik **Simulation Control**.
2. Di kartu **Waktu**, klik **+30 hari**.
3. Klik **Dashboard**.

**Yang seharusnya terlihat:** jam menjadi `H30 00:00`. Di Dashboard, kartu **Hidup** bernilai 50, dan tabel **Harian (10 terakhir)** terisi. Tulisan "Siklus hidup nonaktif" muncul. Itu wajar karena kita belum menyalakan kelahiran dan kematian.
**Artinya:** 30 hari berlalu. NPC bekerja, makan, bertemu, dan berpacaran sendiri.

## 3. Lihat satu NPC
1. Klik **NPC Database**. Klik satu nama, misalnya baris pertama.
2. Aplikasi membuka **Life Monitor**. Baca kartu **Kebutuhan**, **Emosi**, dan **Memori episodik (terkuat)**.
3. Klik **Relationship Explorer**. Lihat **Graf relasi** dan klik satu baris di tabel **Ikatan dari NPC ini**.
4. Klik **Engine Inspector**. Lihat kenapa NPC itu memilih tindakan terakhirnya.

**Yang seharusnya terlihat:** angka kebutuhan dan emosi, daftar ingatan, graf dengan beberapa tokoh, dan tabel keputusan dengan kolom **Total**.
**Artinya:** tiap NPC punya perasaan, ingatan, dan hubungan sendiri. Anda bisa melacak sebab di balik perilakunya.
Jika tabel ingatan atau keputusan kosong, jalankan **+30 hari** sekali lagi.

## 4. Lihat kerja empat engine
Klik **Engine Progress**.

**Yang seharusnya terlihat:** bagian **Love Engine**, **Moral Engine**, **Random Event Engine**, dan **NPC Engine** dengan angka dan tabel.
**Artinya:** cinta, moral, kejadian acak, dan pengambilan keputusan semuanya bekerja bersama.

## 5. Tambahkan pemain dan biarkan bergerak sendiri
1. Klik **Player**.
2. Di kartu **Buat pemain**, biarkan isian bawaan lalu klik **Buat**.
3. Klik **Nyalakan pemain otomatis**.
4. Tunggu sekitar satu menit sambil membaca kartu **Laporan kegiatan pemain (otomatis berjalan)**.
5. Klik tombol yang sama untuk mematikannya.

**Yang seharusnya terlihat:** baris-baris seperti "H31 09:00 Pemain mengobrol dengan … → diterima".
**Artinya:** pemain berkenalan dengan NPC, dan NPC menanggapinya sesuai kepribadian dan hubungan mereka.

## 6. Coba kendali manual
1. Buka **Life Monitor**, pilih seorang NPC di **Pilih NPC**, lalu catat kartu **Lokasi** dan **Aktivitas**-nya (misalnya lokasi `work:2`, aktivitas `work`). Pilih NPC yang aktivitasnya bukan tidur.
2. Klik **Player**, lalu klik **Kendali manual (tindakan dan kotak masuk)**.
3. Ketik lokasi tadi di kotak **Lokasi**, klik **Pindah**.
4. Di kotak **Target**, pilih NPC itu, lalu klik **chat**.
5. Lihat hasilnya di **Riwayat tindakan**: `accepted`, `neutral`, atau `rejected` beserta alasannya.

**Artinya:** NPC hanya bisa diajak berinteraksi bila ia terjaga dan berada di tempat yang sama dengan pemain. Jika kotak **Target** menampilkan "(tidak ada NPC di lokasi ini)", pemain belum berada di tempat yang sama dengan NPC mana pun.

## 7. Coba kelahiran, kematian, dan pemilu (opsional)
1. Klik **World Configuration**.
2. Ubah **Populasi** menjadi `60`. Centang **Siklus hidup (lahir/mati)** dan **Politik desa (pemilu)**. Ubah **Hari per tahun** menjadi `60`.
3. Klik **Buat dunia**, lalu **OK** pada pertanyaan "Ganti dunia saat ini?".
4. Klik **Simulation Control**, lalu klik **+30 hari** sebanyak empat kali (dunia berjalan 120 hari, kira-kira 2 tahun di dunia ini).
5. Klik **Society**.

**Yang seharusnya terlihat:** kartu **Demografi** dengan jumlah kelahiran dan kematian (`births`, `deaths`), lalu kartu **Kepala desa**, **Fase**, dan **Pemilu berikutnya (hari)**, serta **Kebijakan berlaku** dan **Norma masyarakat**. Setelah ada pemilu, muncul juga **Pemilu terakhir**.
Di **Dashboard**, baris kartu atas (Lahir, Meninggal) ikut berubah.
Perlu diketahui: penduduk cenderung menyusut dalam jangka panjang. Lihat [Menjalankan simulasi](#10-simulasi).

## 8. Buktikan bahwa hasilnya bisa diulang
1. Klik **Scenarios & Seeds**.
2. Di kartu **Manajemen seed: uji determinisme**, biarkan **Jam** `240`, klik **Uji**.

**Yang seharusnya terlihat:** satu baris hijau `IDENTIK · seed 1 · 60 NPC · 240 jam …` dengan dua potongan kode yang sama di ujungnya.
**Artinya:** dunia dengan seed dan pengaturan yang sama selalu menghasilkan hasil yang sama persis. Ini yang membuat eksperimen bisa dipercaya.

## 9. Periksa dan simpan
1. Klik **Simulation Control**, klik **Periksa integritas**. Harus muncul **LOLOS**.
2. Isi nama slot, misalnya `tutorial`, klik **Simpan**. Kotak pesan "Tersimpan: …" muncul.
3. Klik **Muat** dengan nama yang sama untuk memastikan simpanan bisa dibaca.

**Artinya:** dunia aman tersimpan. Detailnya di [Menyimpan dan memuat](#11-simpan-muat).

## Selanjutnya
- Mengenal tiap menu: [Mengenal tampilan HSS Lab](#14-hss-lab).
- Memakai HSS di game: [Memakai HSS di game](#12-integrasi) dan [Ekspor SDK dan engine](#18-ekspor-sdk-engine).
- Bingung istilah? [Glosarium](#17-glosarium).
- Perintah setara untuk developer: [Contoh perintah](#26-contoh-perintah).

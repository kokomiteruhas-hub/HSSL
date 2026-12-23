# Menu untuk menguji dan bereksperimen

Menu di halaman ini dipakai untuk **mencoba dan mengukur**: skenario "bagaimana jika", bukti bahwa hasil bisa diulang, kecepatan mesin Anda, dialog, dan pemeriksaan bawaan.

---

## Scenarios & Seeds

**Fungsi.** Menjalankan dunia percobaan tanpa mengganggu dunia Anda, membuktikan bahwa hasilnya bisa diulang, dan mengukur kecepatan.
**Cara membuka.** Klik **Scenarios & Seeds**. Menu ini bisa dibuka walau belum ada dunia.

### Kartu "Parameter skenario"
Menjalankan beberapa dunia baru yang kecil lalu menampilkan rata-ratanya. **Dunia yang sedang Anda buka tidak berubah.**

| Isian | Artinya | Bawaan |
|---|---|---|
| **Populasi** | Jumlah NPC per dunia percobaan (nilai awal diambil dari dunia Anda, paling banyak 100) | dari dunia Anda |
| **Tingkat kerja** | Seperti di **World Configuration** | dari dunia Anda |
| **Hujan awal** | Seperti **Curah hujan awal** | dari dunia Anda |
| **Hari** | Berapa hari tiap dunia dijalankan (1 sampai 180) | 30 |
| **Jumlah seed** | Berapa dunia percobaan dengan seed berbeda (1 sampai 8) | 3 |
| **Seed awal** | Seed pertama; sisanya mengikuti angka berikutnya | 1 |

**Langkah:**
1. Atur isian di atas.
2. Klik **Jalankan**. Tunggu sampai tabel **Hasil** muncul.
3. Baca tabel: tiap baris satu seed. Kolom: Seed, Hidup, Mood, Percaya, Menganggur, Harga, Event, Mencuri, dan ms (lama hitung). Baris "Rata-rata" merangkum semuanya.

**Batas tidak ditegur.** Nilai yang melewati batas (misalnya Hari 400 atau Jumlah seed 50) tidak menimbulkan pesan galat. Aplikasi memotongnya diam-diam ke batas terdekat (180 hari, 8 seed). Periksa kolom hasil: jumlah baris menunjukkan berapa seed yang benar-benar dijalankan.

Tombol **Bandingkan kerja 0,3 vs 0,9** menjalankan dua skenario dengan **Tingkat kerja** 0,3 dan 0,9, lalu menampilkan keduanya berdampingan. Hasilnya dirata-rata atas seed yang dipilih. Sampelnya kecil, jadi ini petunjuk, bukan bukti statistik.

### Kartu "Manajemen seed: uji determinisme"
**Fungsi.** Membuktikan bahwa seed yang sama menghasilkan dunia yang sama.
1. Isi **Jam** (bawaan 240; nilai yang diterima 1 sampai 1440, di luar itu dipotong diam-diam).
2. Klik **Uji**. HSS menjalankan dunia Anda dua kali dari seed yang sama, lalu membandingkan "sidik jari" (SHA-256) seluruh keadaannya.
3. Hasil berupa satu baris, misalnya `IDENTIK · seed 1 · 100 NPC · 240 jam · 520 ms · 5bd923f19cea7c80… / 5bd923f19cea7c80…`. **IDENTIK** (hijau) berarti kedua dunia sama persis, dan dua potongan kode di ujung baris sama. **BERBEDA** (merah) berarti ada masalah: laporkan.
Tombol **Seed acak di World Configuration** hanya mengisi kolom **Seed** dengan angka acak di halaman **World Configuration**. Dunia baru belum dibuat sampai Anda menekan **Buat dunia**.

### Kartu "Benchmark"
**Fungsi.** Mengukur seberapa cepat komputer Anda.
1. Isi **Populasi** (paling banyak 2000) dan **Hari** (paling banyak 30). Nilai di luar batas dipotong diam-diam.
2. Klik **Ukur**. Tabel menampilkan lama membuat dunia, lama menjalankan, ms per hari simulasi, lama simpan dan muat, dan ukuran simpanan.
Ini hanya satu kali pengukuran di mesin ini, bukan rata-rata. Contoh dari mesin pengembang (hanya gambaran): 50 NPC sekitar 22 ms per hari simulasi, 2000 NPC sekitar 1,7 detik per hari simulasi. Komputer Anda bisa berbeda.

### Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| Tulisan "Menjalankan skenario…" lama | Wajar bila Hari atau Jumlah seed besar. Kurangi angkanya |
| Hasil tidak sesuai isian (misalnya hanya 8 baris) | Nilai di luar batas dipotong diam-diam. Lihat batas di tiap tabel |

---

## Narrative Lab: mencoba dialog

**Fungsi.** Mencoba pustaka dialog: kumpulan kalimat yang ditulis penulis, yang dipilih HSS sesuai keadaan NPC. HSS **tidak menulis kalimat sendiri**.
**Kapan dipakai.** Saat Anda penulis game dan ingin tahu kalimat mana yang akan muncul.
**Cara membuka.** Klik **Narrative Lab**. Perlu dunia yang sudah ada.

### Langkah
1. Di kartu **Pustaka**, klik **Muat contoh**. Kotak teks terisi contoh pustaka (pustaka `village`).
2. Klik **Validasi** untuk memeriksa pustaka tanpa menyimpannya. Hasilnya tampil sebagai satu baris teks di bawah kotak (berisi kesalahan dan peringatan bila ada).
3. Klik **Impor** untuk menyimpannya. Setelah berhasil, baris "Terimpor:" di kartu **Pustaka** menampilkan nama pustaka, versi, dan jumlah barisnya.
4. Di kartu **Uji ucapan**, pilih **Pembicara** dan **Lawan bicara**. Pilih **dua NPC yang berbeda**: saat halaman dibuka, kedua kotak bisa sama-sama menunjuk NPC nomor 1, dan itu menghasilkan galat. Isi **topik** (misalnya `greeting`) atau biarkan kosong untuk semua topik. Kotak **Flags JSON** dibiarkan `{}` kecuali Anda sedang menguji alur cerita.
5. Klik salah satu tombol:

| Tombol | Fungsi |
|---|---|
| **Konteks** | Menampilkan data keadaan yang dipakai untuk memilih kalimat (perasaan, hubungan, ingatan, waktu) |
| **Ucapkan (tanpa catat)** | NPC mengucapkan satu kalimat. Tidak dicatat, jadi bisa diulang |
| **Jelaskan** | Menjelaskan kenapa tiap kalimat lolos atau gugur |
| **Uji cakupan** | Mencoba banyak kali: kalimat mana yang tidak pernah muncul, dan topik mana yang sering tanpa kalimat |
| **Riwayat** | Daftar ucapan yang sudah dicatat. Tombol **Ucapkan (tanpa catat)** tidak mencatat, jadi daftar ini biasanya kosong di menu ini |

### Hasil yang seharusnya muncul
Di bawah tombol muncul kotak hasil. Untuk **Ucapkan**, ada kalimat yang dipilih beserta jumlah kalimat yang memenuhi syarat. Hasilnya ditampilkan sebagai teks yang bisa dibaca. Untuk keadaan yang sama, kalimatnya sama.

### Contoh nyata
Jalankan **+3 hari** di **Simulation Control**, buka **Narrative Lab**, klik **Muat contoh**, **Impor**, isi topik `greeting`, lalu **Ucapkan (tanpa catat)**. Coba pasangan Pembicara dan Lawan bicara yang berbeda, dan lihat kalimatnya berubah menurut hubungan mereka.

### Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| `pustaka dialog '...' belum diimpor (dialogue_import)` | Klik **Impor** dulu |
| Pesan tentang JSON | Isi kotak teks pustaka tidak valid. Klik **Muat contoh** untuk melihat bentuk yang benar |
| `lawan bicara N tidak sah` | **Pembicara** dan **Lawan bicara** sama. Ganti salah satunya |
| Pesan merah soal **Flags JSON** | Isian harus JSON, misalnya `{}` atau `{"quest1": true}` |
| Pustaka hilang setelah memuat dunia | Pustaka dialog disimpan di sesi, bukan di simpanan dunia. Impor ulang |

Pustaka dialog yang memakai fitur pilihan jawaban hanya bisa diuji sebagian di menu ini. Menu ini tidak punya tombol untuk memilih jawaban. Untuk developer: [Narasi dan dialog](#09-narasi-dialog).

---

## Evaluation & SDK

**Fungsi.** Menjalankan pemeriksaan bawaan pada engine, dan melihat informasi paket SDK. Ini menu untuk developer game dan peneliti. Pemain biasa tidak perlu membukanya.
**Cara membuka.** Klik **Evaluation & SDK**.

### Kartu "Evaluasi ilmiah (tingkat engine)"
1. Klik **Jalankan**.
2. Di bawah tombol muncul ringkasan "N lulus, M gagal" dan tabel pemeriksaan: **ID**, **Hasil** (angka yang diukur), dan **Status** (**LULUS**, **GAGAL**, atau **info**).
3. Pemeriksaan ini menguji engine satu per satu (misalnya apakah kemarahan mereda sewajarnya dan ingatan memudar). Pemeriksaan perilaku populasi butuh puluhan hari simulasi dan dijalankan oleh alat terpisah. Teks di kartu menyebut alat itu (`hsl-eval`) dan sebuah berkas dokumentasi developer. Pemakai aplikasi tidak perlu membukanya.

### Kartu "SDK"
Menampilkan versi ABI, versi API, versi skema, nama paket, dan folder aplikasi. Di bawahnya tabel **Pustaka ditemukan** (berkas pustaka di folder aplikasi beserta ukurannya). Jika tertulis "Tidak ada di folder aplikasi", pustaka tidak ikut terpasang bersama aplikasi, dan ekspor SDK akan memberi peringatan. Kartu ini juga menampilkan dua baris perintah (**Buat paket** dan **Verifikasi**) untuk developer yang membangun dari kode sumber. Pemakai aplikasi cukup memakai kartu ekspor di menu **Project**.

Cara mengeluarkan SDK atau engine ada di menu **Project**: [Ekspor SDK dan engine mentah](#18-ekspor-sdk-engine).

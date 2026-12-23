# Pemain dan NPC Editor

Dua menu ini **mengubah** dunia, tidak seperti menu pengamatan. Pemain bertindak di dunia. NPC Editor mengubah sifat NPC.

---

## Player: tokoh pemain

**Fungsi.** Menambahkan satu tokoh yang Anda kendalikan, atau yang bergerak sendiri (otomatis), lalu melihat bagaimana masyarakat menanggapinya.
**Kapan dipakai.** Saat ingin melihat NPC bereaksi pada seseorang: diajak ngobrol, diberi hadiah, dihina, dirayu, dilamar.
**Cara membuka.** Klik **Player**.

### Langkah A: membuat pemain
1. Isi kartu **Buat pemain** (di halaman yang masih kosong, kartu ini ada di atas. Setelah ada pemain, kartu ini pindah ke bagian paling bawah halaman): **Nama** (1 sampai 40 karakter), **Umur** (14 sampai 100), **Gender (L|P)**, dan **Tertarik pada (L|P|LP)**. Bawaan: `Pemain`, 25, `P`, `L`.
2. Klik **Buat**.
3. Pemain baru muncul di **taman** dengan uang 50. Pemain boleh dibuat lebih dari satu. Pilih pemain lewat kotak **Pilih pemain** di bagian atas halaman.

Arti isian: `L` laki-laki, `P` perempuan. **Tertarik pada** menentukan siapa yang mungkin menjadi pasangannya: `L`, `P`, atau `LP` (keduanya).

### Langkah B: pemain otomatis (cara termudah)
1. Klik **Nyalakan pemain otomatis**. Tulisan tombol berubah menjadi "Pemain otomatis: AKTIF (klik untuk mematikan)". Waktu di dunia ikut berjalan bila belum berjalan.
2. Pemain bergerak sendiri: menjawab pendekatan NPC, pindah ke tempat yang ramai, lalu mengobrol, menolong, merayu, berpacaran, dan menikah sesuai tingkat keakraban.
3. Baca kartu **Laporan kegiatan pemain (otomatis berjalan)**. Setiap baris berisi waktu dan kalimat kegiatan.
4. Klik tombol yang sama untuk mematikannya. Klik **Jalankan 5 langkah sekali** bila Anda hanya ingin menjalankannya sebentar.

Kartu di atas laporan menunjukkan **Waktu**, **Lokasi**, **Uang**, **Pasangan**, **Undangan menunggu**, dan **Dikenal oleh** (berapa NPC yang mengenal pemain).

### Langkah C: kendali manual
Klik **Kendali manual (tindakan dan kotak masuk)** untuk membukanya.
1. Pilih **Target** (NPC) di kotak pilihan. Isinya hanya NPC yang hidup dan **berada di lokasi yang sama** dengan pemain.
2. Klik satu tombol tindakan.

| Tombol | Artinya |
|---|---|
| chat | mengobrol |
| gift | memberi hadiah |
| help | menolong |
| comfort | menghibur |
| insult | menghina |
| steal | mencuri |
| flirt | merayu |
| date | mengajak kencan |
| propose | melamar |
| marry | menikah |
| breakup | putus |

3. Hasilnya tercatat di kartu **Riwayat tindakan** dengan tanggapan NPC: **accepted** (diterima), **neutral** (biasa saja), atau **rejected** (ditolak), disertai alasan.
4. Untuk berpindah tempat, isi kotak **Lokasi** lalu klik **Pindah**. Tempat yang disarankan: `taman`, `pasar`, `warkop`. Untuk menemui NPC tertentu, buka **Life Monitor** dan lihat kartu **Lokasi** NPC itu. Lalu ketik lokasi yang sama di kotak **Lokasi**. NPC yang sedang bekerja atau di rumah punya lokasi seperti `work:2` atau `home:3`.
5. **Kotak masuk** menampilkan NPC yang mendatangi pemain. Klik **accept** atau **decline** pada baris yang berstatus `pending`.

### Membaca kartu lain
- **Reputasi di masyarakat (dengan bukti):** apa kata masyarakat tentang pemain, beserta bukti kejadiannya.
- **Ikatan NPC → pemain:** seberapa hangat tiap NPC pada pemain (kolom Kehangatan).
- **Kerabat:** keluarga yang terbentuk, misalnya setelah menikah.

### Contoh nyata
Buat pemain, klik **Nyalakan pemain otomatis**, biarkan sekitar satu menit, lalu baca **Laporan kegiatan pemain**. Matikan, lalu buka **Reputasi di masyarakat** untuk melihat bagaimana kesan NPC terbentuk.

### Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| `(tidak ada NPC di lokasi ini)` di kotak Target | Tidak ada NPC hidup di lokasi pemain. Pindahkan pemain ke tempat yang ramai (`pasar`, `warkop`, `taman`) atau ke lokasi NPC yang dituju, lalu coba lagi |
| `<nama> berada di <lokasi>, pemain di <lokasi>: interaksi hanya dengan yang hadir` | Pemain dan NPC tidak di tempat yang sama. Klik **Pindah** ke lokasi NPC |
| `<nama> sedang tidur` | NPC tidur. Jalankan waktu beberapa jam di **Simulation Control**, lalu coba lagi |
| `nama pemain 1-40 karakter` atau `usia pemain 14-100` | Perbaiki isian **Nama** atau **Umur** |
| Tindakan ditolak terus | Wajar bila hubungan belum akrab. Mulailah dengan **chat** atau **help**, baru **flirt** atau **date** |
| **propose** ditolak dengan alasan "tidak ada ketertarikan yang mungkin" | Gender, umur, atau hubungan keluarga membuat hubungan itu tidak mungkin. Pilih NPC lain |
| Laporan otomatis kosong | Pemain otomatis mati, atau belum ada langkah. Klik **Nyalakan pemain otomatis** |

---

## NPC Editor: mengubah sifat NPC

**Fungsi.** Mengubah kepribadian dan nilai moral satu NPC, atau menambah penduduk baru.
**Kapan dipakai.** Saat ingin mencoba "bagaimana jika NPC ini lebih jujur atau lebih pemarah?".
**Cara membuka.** Klik **NPC Editor**.

### Mengubah NPC yang ada
1. Pilih NPC di kotak **Pilih NPC**.
2. Geser slider di kartu **Sunting <nama>**. Angka di sebelah slider menunjukkan nilainya (0 sampai 1).
   - **Kepribadian (Big Five)**: lima sifat dasar: keterbukaan (openness), ketelitian (conscientiousness), ekstroversi (extraversion), keramahan (agreeableness), dan kecenderungan cemas (neuroticism).
   - **Nilai moral**: empati (empathy), kejujuran (honesty), keadilan (fairness), kesetiaan (loyalty), tanggung jawab (responsibility), dan prinsip (principle).
3. Klik **Terapkan**. Muncul pesan "Disimpan".

Perubahan langsung memengaruhi keputusan NPC berikutnya dan dicatat sebagai aktivitas `lab_edit`.

### Menambah warga baru
1. Isi kartu **Buat warga baru (dewasa, rumah tangga sendiri, tanpa ikatan)**: **Nama**, **Umur** (18 sampai 100), **Gender (L|P)**, **Tertarik (L|P|LP)**, dan **Uang**. Bawaan: `Warga Baru`, 30, `P`, `L`, 100.
2. Klik **Buat**. Warga baru ikut dipilih otomatis.
Warga baru hidup sendiri dan belum punya hubungan.

### Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| `usia NPC buatan Lab 18-100` | Isi **Umur** antara 18 dan 100 |
| Slider kembali ke nilai lama | Anda belum menekan **Terapkan** |

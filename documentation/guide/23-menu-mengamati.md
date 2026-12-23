# Menu untuk mengamati dunia

Semua menu di halaman ini **hanya menampilkan**. Tidak ada yang mengubah dunia. Jalankan waktu lebih dulu di **Simulation Control** supaya ada yang bisa dilihat. Angka di hari pertama masih sedikit.

Dua istilah yang sering muncul:
- **Waktu** ditulis `H30 14:00` artinya hari ke-30 jam 14:00.
- **Bilah dan angka 0 sampai 1**: 0 berarti tidak ada sama sekali, 1 berarti penuh.

---

## Dashboard
**Fungsi.** Ringkasan keadaan masyarakat dalam satu layar. **Cara membuka.** Klik **Dashboard**.

**Cara membaca:**
- **Baris kartu atas:** Hidup, Meninggal, Lahir, Pasangan menikah, Pasangan (belum menikah), Lajang dewasa, Anak (<18), Pernikahan tercatat, Putus tercatat.
- Jika muncul tulisan "Siklus hidup nonaktif", itu wajar: di dunia tanpa **Siklus hidup** tidak ada kelahiran dan kematian alami. Nyalakan di **World Configuration**.
- **Kejadian hidup terbaru:** lahir, meninggal, menikah, putus, promosi, lengkap dengan waktunya.
- **Baris kartu tengah:** NPC hidup, Ikatan (jumlah hubungan), Memori aktif, Memori terlupa, Posting, **Suasana hati** (rata-rata mood, 0 sampai 1), **Kepercayaan** (rata-rata, 0 sampai 1), **Pengangguran** (persen), **Indeks harga** (1,0 berarti harga awal).
- **Emosi masyarakat**, **Peristiwa berlangsung** (kejadian yang masih aktif dan sampai kapan), **Trending 48 jam**, dan **Harian (10 terakhir)** (ringkasan per hari).

**Jika bermasalah.** Semua angka nol dan kosong: waktu belum dijalankan. Klik **+30 hari** di **Simulation Control**.

---

## NPC Database
**Fungsi.** Daftar semua penduduk. **Kapan dipakai.** Mencari satu NPC. **Cara membuka.** Klik **NPC Database**.

**Langkah:**
1. Ketik di kotak **cari nama, pekerjaan, lokasi…** untuk menyaring daftar.
2. Klik satu baris. Aplikasi membuka **Life Monitor** untuk NPC itu.

**Kolom:** ID, Nama, Usia, L/P, Pekerjaan, Akun, Pasangan, Uang, Mood, dan Status. Status menampilkan kegiatan NPC sekarang (misalnya `work`, `eat`, `leisure`) atau `meninggal`. Judul kartu menunjukkan jumlah NPC terdaftar.

---

## Life Monitor
**Fungsi.** Melihat kehidupan satu NPC. **Cara membuka.** Klik satu NPC di **NPC Database**, atau buka **Life Monitor** lalu pilih di kotak **Pilih NPC**.

**Cara membaca:**
- **Kartu ringkas:** Usia, Aktivitas, Lokasi, Uang, Pekerjaan, Pasangan, Kesehatan.
- **Kebutuhan** (energi, makan, teman, rasa aman, tujuan, hiburan) dan **Emosi** (senang, sedih, marah, takut, stres). Makin tinggi angkanya, makin kuat.
- **Keluarga dan kelompok.**
- **Tujuan dan sikap:** tujuan NPC beserta prioritasnya, dan sikapnya pada topik tertentu.
- **Memori episodik (terkuat):** hal yang paling diingat. **Valensi** menunjukkan enak atau tidaknya kenangan itu: positif menyenangkan, negatif menyakitkan. **Retensi** menunjukkan seberapa kuat kenangan itu masih diingat.
- **Pengetahuan:** apa yang diketahui NPC, tentang siapa, dari mana sumbernya, dan seberapa yakin.
- **Riwayat NPC ini** dan **Kehidupan masyarakat terkini.**

**Jika bermasalah.** Kartu memori kosong: NPC belum mengalami apa-apa. Jalankan waktu lebih lama.

---

## Relationship Explorer
**Fungsi.** Melihat siapa berhubungan dengan siapa, dan seberapa hangat. **Cara membuka.** Klik **Relationship Explorer**.

**Langkah:**
1. Pilih NPC di kotak **Pilih NPC**.
2. Atur **Kedalaman**: **1** menampilkan kenalan langsung, **2** menambah kenalan dari kenalan.
3. Lihat **Graf relasi**. NPC yang dipilih ada di tengah. Warna garis: **merah** bila dendam di atas 0,4, **ungu** untuk pasangan, **hijau** untuk keluarga, **biru** untuk teman, **abu-abu** untuk kenalan. Garis yang lebih tebal berarti hubungan lebih hangat. **Jingga** menandai pemain. Hubungan yang lemah antar-tetangga sengaja disembunyikan supaya graf terbaca; angka di judul graf (misalnya "24 tokoh, 163 hubungan") menghitung semuanya.
4. Klik satu tokoh di graf untuk memusatkannya.
5. Di tabel **Ikatan dari NPC ini**, klik satu baris untuk melihat dimensi hubungan dan riwayat perubahannya.

**Cara membaca tabel:** Kepada, Konteks (kata Inggris seperti `acquaintance`, `family`, `partner`, `spouse`), Jenis (jenis cinta atau hubungan), **Kehangatan saya** (perasaan NPC ini pada dia), **Kehangatan dia** (perasaan dia pada NPC ini), dan **Jenis menurut dia**. Hubungan dua arah dihitung terpisah, jadi angkanya bisa berbeda.

Kartu rincian menampilkan sembilan dimensi: kasih sayang (affection), kepercayaan (trust), ketertarikan (attraction), keterikatan (attachment), komitmen (commitment), cemburu (jealousy), dendam (resentment), duka (grief), dan keakraban (familiarity). Tabel riwayat menjelaskan **kenapa** hubungan berubah.

---

## Social Media
**Fungsi.** Melihat media sosial masyarakat. **Cara membuka.** Klik **Social Media**.

- **Trending:** topik yang ramai dalam 48 jam terakhir, dengan skor, jumlah posting, komentar, like, penulis, opini rata-rata, dan pertumbuhan.
- **Feed publik:** unggahan terbaru, beserta penulis, waktu, jumlah like dan komentar, dan **sumber pengetahuan** (dari kabar apa unggahan itu berasal).

Jika "Belum ada posting": jalankan waktu lebih lama. Jika **Pemakai medsos** di **World Configuration** diisi sangat kecil, hanya sedikit NPC yang punya akun, jadi unggahan juga sedikit.

---

## Event History
**Fungsi.** Melihat kejadian yang terjadi di dunia (hujan lebat, kejadian pribadi, dan lain-lain) dan **kenapa** terjadi. **Cara membuka.** Klik **Event History**.

**Kolom:** nomor, Kapan, Peristiwa (dengan kategorinya), Subjek (siapa yang terkena, atau "dunia"), Penyebab ("kondisi dunia" atau "rantai dari #N" untuk kejadian susulan), **Syarat terpenuhi** (misalnya `rainfall 0.8 > 0.62`), **Peluang**, dan **Dampak**.

Cara membaca satu baris: kejadian terjadi karena kondisi dunia memenuhi syaratnya, lalu keberuntungan (peluang) mengizinkan. Dampaknya adalah efek yang ia berikan.

---

## Engine Inspector
**Fungsi.** Menjelaskan **kenapa** seorang NPC memilih sebuah tindakan. **Kapan dipakai.** Saat Anda heran dengan perilaku NPC. **Cara membuka.** Klik **Engine Inspector**, lalu pilih NPC di **Pilih NPC**.

**Cara membaca:**
- Bagian atas: **Kepribadian (Big Five)**, **Nilai moral**, dan **Nilai aksi yang dipelajari**.
- Di bawahnya satu kartu per keputusan terbaru: tabel **skor utilitas** (tiap pilihan beserta nilai total dan komponen penyusunnya), memori yang diingat saat memutuskan, dan penilaian moral (skor, pertentangan batin, pembenaran). Pilihan dengan **Total** tertinggi yang menang.
- Baris "Dipertimbangkan" menunjukkan pilihan buruk yang sempat dipikirkan lalu ditolak.
- Daftar poin di akhir tiap kartu menjelaskan akibat keputusan itu.

Jika kosong: NPC itu belum mengambil keputusan yang tercatat. Jalankan waktu lebih lama.

---

## Engine Progress
**Fungsi.** Ringkasan kerja empat engine untuk seluruh penduduk. **Cara membuka.** Klik **Engine Progress**. Angka baru terisi setelah simulasi berjalan beberapa hari.

- **Love Engine:** jumlah ikatan, pasangan atau menikah, mantan, permusuhan, berduka; jenis cinta dominan; konteks hubungan; rata-rata dimensi; pasangan terkuat.
- **Moral Engine:** jumlah penilaian, skor rata-rata, yang memiliki pertentangan batin, yang dibenarkan pelaku, aksi dengan penilaian paling buruk, dan norma masyarakat.
- **Random Event Engine:** jumlah kejadian, kejadian berantai, yang sedang berlangsung, per kategori, dan sepuluh kejadian terakhir.
- **NPC Engine:** aksi yang paling sering dipilih.

---

## Society
**Fungsi.** Kependudukan dan politik desa. **Cara membuka.** Klik **Society**.

- **Demografi:** angka kependudukan: jumlah penduduk hidup, kelahiran dan kematian, kelompok umur (0-17, 18-39, 40-64, 65+), umur rata-rata, rasio ketergantungan, preset demografi yang dipakai, dan panjang satu tahun. Nama-nama isiannya ditampilkan dalam bahasa Inggris (misalnya `births`, `deaths`, `mean_age`). Di dunia tanpa **Siklus hidup**, kelahiran dan kematian tetap 0.
- **Politik:** bila **Politik desa (pemilu)** tidak dicentang saat dunia dibuat, muncul kartu **Politik** berisi "Politik nonaktif. Aktifkan config.politics (dan lifecycle untuk demografi) di World Configuration". Maksudnya: centang **Politik desa (pemilu)** dan **Siklus hidup (lahir/mati)** di **World Configuration**, lalu buat dunia baru. Bila politik aktif, kartu **Politik** diganti kartu-kartu ini: **Kepala desa**, **Fase**, **Pemilu berikutnya (hari)**, dan **Pemilu berlangsung** (sebenarnya jumlah pemilu yang sudah diadakan), lalu **Kebijakan berlaku**, **Norma masyarakat**, **Kandidat** (saat masa pemilu), dan **Pemilu terakhir (alasan memilih tercatat)**.

---

## Logs
**Fungsi.** Catatan teknis. **Kapan dipakai.** Saat mencari tahu kenapa sebuah tombol gagal. **Cara membuka.** Klik **Logs**.

- **Log panggilan API (sesi ini):** tiap permintaan dari layar ke mesin, dengan status **ok** atau **gagal**, lama (ms), dan pesan galat.
- **Aktivitas simulasi terbaru:** kejadian di dunia (kapan, jenis, pelaku, target, asal, teks).

Anda tidak perlu membukanya untuk pemakaian biasa.

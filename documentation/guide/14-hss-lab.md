# Mengenal tampilan HSS Lab

HSS Lab adalah aplikasi untuk **menjalankan dan mengamati** dunia HSS. Semuanya lewat tombol, angka, dan grafik. Anda tidak perlu menulis kode.

## Bagian-bagian layar
- **Menu di sisi kiri.** Klik nama menu untuk berpindah halaman. Menu yang sedang dibuka ditandai. Pada jendela yang sempit (kurang dari sekitar 720 piksel), menu berubah menjadi satu baris di bagian atas yang bisa digeser ke samping.
- **Judul aplikasi** "Human Society Simulator Lab" ada di bagian paling atas.
- **Jam di bagian atas.** Contoh: `H30 00:00 · 50 NPC · seed 1 · jeda`. Artinya: hari ke-30 jam 00:00, ada 50 NPC, seed 1, dan waktu sedang **jeda**. Kata `berjalan` muncul saat waktu berjalan. Sebelum dunia dibuat, jam bertuliskan `belum ada dunia`.
- **Tulisan merah di sebelah jam.** Di sinilah pesan kesalahan muncul (misalnya "populasi harus 2..2000"). Jika tombol terasa tidak bekerja, lihat tempat ini dulu.
- **Tombol Help** di pojok atas, atau tekan **F1**. Isinya panduan ini, bisa dibuka tanpa internet.

## Pertama kali dibuka
Belum ada dunia, jadi kebanyakan menu hanya menampilkan kartu **Belum ada dunia**. Anda punya dua pilihan:
1. Klik **Buat 100 NPC** di kartu itu. Dunia langsung dibuat dengan seed 1 dan 100 penduduk. Cara paling cepat.
2. Buka menu **World Configuration** untuk mengatur dunia lebih dulu, lalu klik **Buat dunia**. Lihat [Menu untuk mengatur dunia dan waktu](#22-menu-dunia-waktu).

Menu **World Configuration** dan **Help** selalu bisa dibuka, bahkan sebelum ada dunia.

## Daftar menu
Urutannya sama seperti di aplikasi. **Help** selalu paling bawah.

| Menu | Untuk apa | Panduan |
|---|---|---|
| Dashboard | ringkasan keadaan masyarakat | [Mengamati dunia](#23-menu-mengamati) |
| Simulation Control | menjalankan waktu, simpan dan muat cepat, periksa integritas | [Mengatur dunia dan waktu](#22-menu-dunia-waktu) |
| Life Monitor | melihat satu NPC: kebutuhan, perasaan, ingatan | [Mengamati dunia](#23-menu-mengamati) |
| NPC Database | daftar semua NPC dan pencarian | [Mengamati dunia](#23-menu-mengamati) |
| Relationship Explorer | peta hubungan antar NPC | [Mengamati dunia](#23-menu-mengamati) |
| Social Media | tren dan unggahan | [Mengamati dunia](#23-menu-mengamati) |
| Event History | kejadian beserta penyebabnya | [Mengamati dunia](#23-menu-mengamati) |
| Engine Inspector | alasan keputusan NPC | [Mengamati dunia](#23-menu-mengamati) |
| Engine Progress | ringkasan kerja empat engine | [Mengamati dunia](#23-menu-mengamati) |
| Player | tokoh pemain: otomatis atau manual | [Pemain dan NPC Editor](#24-menu-pemain) |
| Society | kependudukan dan politik | [Mengamati dunia](#23-menu-mengamati) |
| Narrative Lab | mencoba pustaka dialog | [Menu uji dan eksperimen](#25-menu-uji) |
| Evaluation & SDK | pemeriksaan engine dan info paket SDK | [Menu uji dan eksperimen](#25-menu-uji) |
| Project | simpan slot, ekspor dan impor dunia, ekspor SDK dan engine | [Mengatur dunia dan waktu](#22-menu-dunia-waktu) |
| NPC Editor | mengubah kepribadian dan nilai moral, menambah warga | [Pemain dan NPC Editor](#24-menu-pemain) |
| Scenarios & Seeds | skenario, uji hasil bisa diulang, pengukuran kecepatan | [Menu uji dan eksperimen](#25-menu-uji) |
| Logs | catatan panggilan dan aktivitas | [Mengamati dunia](#23-menu-mengamati) |
| World Configuration | pengaturan dunia baru | [Mengatur dunia dan waktu](#22-menu-dunia-waktu) |
| Help | panduan ini | halaman ini |

## Alur kerja untuk pemula
1. **World Configuration**: atur dunia, lalu **Buat dunia**.
2. **Simulation Control**: klik **+30 hari** atau **Jalankan**.
3. **Dashboard** dan **Engine Progress**: lihat perkembangannya.
4. **NPC Database**: klik satu nama untuk melihat kehidupannya.
5. **Player**: buat pemain, lalu **Nyalakan pemain otomatis**.
6. **Simulation Control**: **Periksa integritas**, lalu **Simpan**.

Untuk latihan langkah demi langkah dengan hasil yang akan Anda lihat: [Tutorial](#13-tutorial).

## Tentang pembaruan layar
Saat waktu berjalan, layar diperbarui otomatis sekitar tiap 1,5 detik. Halaman **World Configuration**, **Simulation Control**, **Player**, dan **Help** tidak digambar ulang, jadi isian Anda tidak hilang. Di halaman **Player** hanya panel laporan yang diperbarui.

## Mencari bantuan
Tekan **F1** atau klik **Help**. Di kotak pencarian bagian atas Help, ketik kata kunci. Daftar isi ada di sisi kiri halaman Help, tombol **← Kembali** membawa Anda ke halaman sebelumnya. Jika ada masalah, lihat [Mengatasi masalah](#27-mengatasi-masalah).

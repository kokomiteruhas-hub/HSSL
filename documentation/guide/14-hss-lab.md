# Menggunakan HSS Lab

HSS Lab adalah aplikasi untuk **menjalankan dan mengamati** dunia HSS: ada tombol, angka, dan grafik, tanpa perlu menulis kode. Menu ada di sisi kiri. Berikut fungsi tiap menu:

| Menu | Untuk apa |
|---|---|
| Dashboard | ringkasan: hidup, meninggal, lahir, pasangan menikah/berpasangan, lajang, kejadian hidup terbaru, emosi, event berlangsung |
| Simulation Control | jalankan/jeda, +1 jam/+1 hari/+30 hari, reset, simpan/muat slot, Integrity Checker |
| Life Monitor | kebutuhan, emosi, memori, pengetahuan, riwayat satu NPC |
| NPC Database | semua NPC, cari, klik untuk membuka Life Monitor |
| Relationship Explorer | graf relasi dan riwayat perubahan hubungan |
| Social Media | tren dan feed |
| Event History | event beserta penyebabnya |
| Engine Inspector | alasan keputusan NPC: skor utilitas, penilaian moral |
| **Engine Progress** | progres Love, Moral, Random Event, dan NPC Engine |
| Player | pemain otomatis atau manual, kotak masuk, reputasi |
| Society | demografi dan politik |
| Narrative Lab | uji pustaka dialog |
| Evaluation & SDK | kriteria engine dan info SDK |
| World Configuration | parameter dunia baru |
| Project | slot, ekspor/impor, ekspor paket SDK, ekspor engine mentah (lihat [Ekspor SDK dan engine](#18-ekspor-sdk-engine)) |
| NPC Editor | ubah kepribadian/nilai moral; buat warga baru |
| Scenarios & Seeds | skenario, uji determinisme, benchmark |
| Logs | log panggilan API dan aktivitas |
| **Help** | Help Center ini (F1 atau tombol Help di kepala jendela) |

## Alur kerja yang disarankan (urutan untuk pemula)
1. **World Configuration** → atur populasi/seed (aktifkan *Siklus hidup* bila ingin lahir/mati) → *Buat dunia*.
2. **Simulation Control** → *Jalankan* (kecepatan jam/detik) atau *+30 hari*.
3. **Dashboard** dan **Engine Progress** untuk melihat perkembangan.
4. **Player** → nyalakan pemain otomatis; baca laporan kegiatan.
5. **Simulation Control → Periksa integritas** sebelum menyimpan.

## Tentang tampilan saat berjalan
Saat simulasi berjalan, layar diperbarui otomatis tiap 1,5 detik. Halaman **Player** tidak digambar ulang, jadi isian Anda tidak hilang. Hanya panel laporannya yang diperbarui.

## Mencari bantuan
Tekan **F1** atau tombol **Help** untuk membuka panduan ini kapan saja. Panduan tersimpan di dalam aplikasi, jadi bisa dibuka tanpa internet. Gunakan kotak pencarian untuk menemukan topik.

Detail: [LAB](#LAB).

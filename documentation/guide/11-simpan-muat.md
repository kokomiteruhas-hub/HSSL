# Menyimpan dan memuat dunia

## Apa yang disimpan?
Simpanan berisi seluruh isi dunia: NPC, hubungan, ekonomi, kejadian, dan seterusnya. Berkas yang tidak berubah tidak ditulis ulang, jadi menyimpan kedua kalinya lebih cepat.

- Simpan lalu muat, lalu lanjut berjalan, menghasilkan dunia yang **sama** dengan berjalan terus tanpa berhenti (diuji di Linux).
- Simpanan dari versi HSS yang lebih lama dibaca dan disesuaikan otomatis.
- Simpanan dari versi yang lebih baru ditolak, supaya data tidak rusak.
- Ukuran: sekitar 35 MB untuk 1000 NPC setelah 20 hari. Bagian terbesarnya adalah catatan alasan keputusan NPC, yang sengaja disimpan utuh supaya keputusan tetap bisa dijelaskan.

## Dua cara menyimpan di HSS Lab
**Cara cepat: Simulation Control.**
1. Buka **Simulation Control**, kartu **Simpan dan muat**.
2. Isi nama slot (bawaan `dunia-1`).
3. Klik **Simpan**. Muncul kotak pesan "Tersimpan: N berkas ditulis, M tidak berubah". Klik OK.
4. Untuk kembali ke keadaan itu: isi nama slot yang sama, klik **Muat**.

**Cara lengkap: Project.**
1. Buka **Project**, kartu **Proyek (slot simpanan)**. Nama slot bawaannya `proyek1`.
2. **Simpan** dan **Muat** bekerja sama seperti di atas, hanya pesan setelah **Simpan** berbunyi "Ditulis N, tidak berubah M". **Muat** bertanya dulu "Ganti dunia saat ini dengan slot ini?".
3. Tabel di bawahnya mendaftar semua slot dengan kolom **Slot**, **Hari/tick**, **Skema** (nomor versi format), dan **Ukuran (byte)**. Klik **Pilih** untuk mengisi nama slot, atau **Hapus** untuk menghapusnya setelah konfirmasi "Hapus slot ...?".

Nama slot boleh huruf, angka, `-`, dan `_` (1 sampai 40 karakter). Spasi tidak boleh.

## Memindahkan dunia ke komputer lain
Di **Project**, kartu **Impor / ekspor dunia (JSON)**:
- **Ekspor dunia saat ini** mengunduh satu berkas `dunia-<seed>-h<hari>.json`.
- **Impor** membaca berkas seperti itu. Pilih berkasnya dulu, lalu klik **Impor** dan konfirmasi.

## Di mana berkasnya?
Slot disimpan di folder **saves** milik aplikasi. Di aplikasi Windows, folder itu ada di `AppData\Roaming\lab.hsl.simulator\saves` di dalam profil pengguna Anda. Setiap slot adalah satu folder. Hasil ekspor SDK dan engine ada di `saves\exports\<nama>`.

## Sebelum menyimpan
Klik **Periksa integritas** di **Simulation Control**. Jika hasilnya **LOLOS**, dunia sehat. Jika **GAGAL**, jangan menimpa simpanan lama yang sehat.

## Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| `nama slot hanya huruf, angka, - dan _` | Nama memakai spasi atau simbol. Ganti |
| `manifest tidak terbaca: No such file or directory` | Slot dengan nama itu tidak ada. Lihat daftar di **Project** |
| `dokumen tanpa schema_version` saat **Impor** | Berkas bukan hasil **Ekspor dunia saat ini** dari HSS |
| Simpanan dari versi lebih baru ditolak | Perbarui HSS Lab ke versi terbaru |

Perintah setara untuk developer: [Contoh perintah](#26-contoh-perintah).

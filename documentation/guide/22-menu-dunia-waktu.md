# Menu untuk mengatur dunia dan waktu

Halaman ini menjelaskan tiga menu: **World Configuration** (membuat dunia), **Simulation Control** (menjalankan waktu), dan **Project** (menyimpan, memindahkan, dan mengeluarkan dunia).

---

## World Configuration: membuat dunia baru

**Fungsi.** Menentukan seperti apa dunia yang akan dibuat: berapa penduduknya, apakah ada kelahiran dan kematian, dan seterusnya.
**Kapan dipakai.** Saat memulai dunia baru, atau saat ingin mencoba pengaturan lain.
**Cara membuka.** Klik **World Configuration** di menu kiri.

### Langkah
1. Isi kartu **Parameter dunia**.
2. (Opsional) Centang pilihan di kartu **Masyarakat**.
3. (Opsional) Pilih **Preset** di kartu **Demografi**.
4. Klik **Buat dunia**.
5. Jika sudah ada dunia, aplikasi bertanya "Ganti dunia saat ini? Perubahan yang belum disimpan hilang." Klik OK hanya jika Anda memang ingin mengganti.

### Arti setiap pengaturan
| Pengaturan | Artinya | Bawaan | Batas |
|---|---|---|---|
| **Seed** | Angka awal. Seed dan pengaturan yang sama selalu menghasilkan dunia yang sama persis | 1 | bilangan bulat |
| **Populasi** | Jumlah NPC (penduduk) | 100 | 2 sampai 2000 |
| **Tingkat kerja** | Seberapa besar bagian penduduk yang punya pekerjaan. 0,75 berarti kira-kira tiga dari empat orang | 0,75 | 0 sampai 1 |
| **Pemakai medsos** | Seberapa besar bagian penduduk yang punya akun media sosial | 0,7 | 0 sampai 1 |
| **Curah hujan awal** | Seberapa basah cuaca di hari pertama. Hujan lebat bisa memicu kejadian | 0,45 | 0 sampai 1 |
| **Siklus hidup (lahir/mati)** | Bila dicentang, NPC menua, bisa meninggal, dan bayi lahir. Bila tidak, penduduk tetap sama | mati | |
| **Politik desa (pemilu)** | Bila dicentang, ada kepala desa, pemilu, kebijakan, dan norma yang bisa berubah | mati | |
| **Hari per tahun** | Berapa hari dihitung sebagai satu tahun di dunia ini. Dipakai untuk umur, kelahiran, dan kematian | 360 | 30 sampai 720 |
| **Preset** (Demografi) | Pola kelahiran dan kematian. Hanya berlaku jika **Siklus hidup** dicentang | standar | lihat di bawah |

**Preset demografi:**
- **standar**: nilai lama bawaan.
- **stabil**, **tumbuh**, **menua**: hasil penyetelan lewat simulasi.
- **indonesia**: memakai angka dari data publik.

Aplikasi menampilkan "Harapan hidup yang diimplikasikan model" setiap Anda memilih preset. Angka-angka di kotak teks bisa Anda ubah untuk pola sendiri. Jujur saja: belum ada preset yang terbukti menjaga jumlah penduduk tetap stabil dalam jangka panjang di dunia kecil. Penduduk cenderung menyusut. Lihat [Menjalankan simulasi](#10-simulasi).

Kartu **Lanjutan: norma sosial dan definisi event** berisi teks JSON untuk pengguna yang sudah paham. Jika Anda pemula, jangan diubah. Isinya aman dibiarkan.

### Hasil yang akan terlihat
- Jam di atas berubah, misalnya `H0 00:00 · 100 NPC · seed 1 · jeda`.
- Menu lain sekarang terisi.

### Contoh nyata
Ingin dunia kecil dengan kelahiran dan pemilu: isi **Populasi** 60, centang **Siklus hidup (lahir/mati)** dan **Politik desa (pemilu)**, isi **Hari per tahun** 60 supaya satu tahun berlalu cepat, lalu klik **Buat dunia**.

### Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| `populasi harus 2..2000` | Populasi di luar batas. Isi antara 2 dan 2000 |
| `employment_rate harus 0..1` (atau `social_media_rate`, `start_rainfall`) | Isian Tingkat kerja, Pemakai medsos, atau Curah hujan awal harus antara 0 dan 1 |
| `year_days harus 30..720` | **Hari per tahun** harus antara 30 dan 720 |
| Pesan tentang JSON | Kotak teks Demografi atau Lanjutan rusak. Pilih ulang **Preset**, dan jangan ubah kotak Lanjutan |

---

## Simulation Control: menjalankan waktu

**Fungsi.** Memajukan waktu di dunia, menyimpan dan memuat cepat, dan memeriksa apakah dunia masih konsisten.
**Kapan dipakai.** Setelah dunia dibuat dan Anda ingin melihat apa yang terjadi seiring waktu.
**Cara membuka.** Klik **Simulation Control**.

### Kartu Waktu
| Tombol | Fungsi |
|---|---|
| Pilihan kecepatan (**1, 4, 12, 48, 120 jam/detik**) | Seberapa cepat waktu berjalan saat **Jalankan**. Bawaan 12 jam/detik, jadi satu hari simulasi berlalu sekitar 2 detik |
| **Jalankan** | Waktu berjalan terus sampai Anda menekan **Jeda** |
| **Jeda** | Menghentikan waktu |
| **+1 jam**, **+1 hari**, **+30 hari** | Memajukan waktu sekali, lalu berhenti sendiri |
| **Reset** | Mengulang dunia dari seed yang sama. Aplikasi bertanya "Ulang dunia dari seed yang sama?" |

Dunia besar berjalan lebih lambat. Dengan populasi ribuan, pilih kecepatan rendah atau gunakan **+1 hari**.

### Kartu Simpan dan muat
1. Isi nama slot (bawaan `dunia-1`). Boleh huruf, angka, `-`, dan `_`.
2. Klik **Simpan**. Muncul kotak pesan "Tersimpan: N berkas ditulis, M tidak berubah".
3. Untuk kembali ke keadaan itu nanti, klik **Muat** dengan nama slot yang sama.

### Periksa integritas
Klik **Periksa integritas**. Aplikasi memeriksa apakah dunia masih konsisten (misalnya uang tidak bocor). Hasilnya:
- **LOLOS: N pemeriksaan, 0 masalah**: dunia sehat.
- **GAGAL: N masalah**: tabel di bawahnya menampilkan kode dan pesannya. Jangan menyimpan dunia itu sebagai satu-satunya salinan. Laporkan kodenya.

Biasakan memeriksa sebelum menyimpan.

### Contoh nyata
Buat dunia, pilih **48 jam/detik**, klik **Jalankan**, lihat jam di atas melaju, lalu klik **Jeda**. Klik **Periksa integritas**, lalu **Simpan** dengan nama `percobaan-1`.

### Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| Jam tidak bergerak | Waktu sedang **jeda**. Klik **Jalankan** atau **+1 hari** |
| `nama slot hanya huruf, angka, - dan _` | Nama slot memakai spasi atau simbol lain. Ganti |
| `manifest tidak terbaca: No such file or directory` saat **Muat** | Slot dengan nama itu tidak ada (pesannya memang kurang jelas). Lihat daftar slot di menu **Project** |
| Layar terasa lambat | Turunkan kecepatan, atau buat dunia dengan populasi lebih kecil |

---

## Project: slot, pindah dunia, dan ekspor

**Fungsi.** Mengelola simpanan dunia dan mengeluarkan dunia atau engine untuk dipakai di tempat lain.
**Cara membuka.** Klik **Project**.

### Kartu "Proyek (slot simpanan)"
- Isi nama slot (bawaan `proyek1`), klik **Simpan** atau **Muat**.
- Setelah **Simpan**, muncul pesan "Ditulis N, tidak berubah M" (N berkas ditulis, M tidak berubah).
- **Muat** menggantikan dunia saat ini, jadi aplikasi bertanya "Ganti dunia saat ini dengan slot ini?".
- Tabel di bawahnya mendaftar slot yang ada dengan kolom **Slot**, **Hari/tick**, **Skema**, dan **Ukuran (byte)**. Tombol **Pilih** mengisi nama slot, tombol **Hapus** menghapus slot (setelah konfirmasi).

### Kartu "Impor / ekspor dunia (JSON)"
- **Ekspor dunia saat ini**: browser mengunduh satu berkas JSON bernama `dunia-<seed>-h<hari>.json`.
- **Impor**: pilih berkas JSON dunia di kotak berkas, klik **Impor**, lalu konfirmasi "Ganti dunia saat ini dengan berkas ini?". Bila belum memilih berkas, muncul pesan "pilih berkas dulu".

### Kartu "Ekspor paket SDK (runtime saja, tanpa GUI)" dan "Ekspor engine mentah (NPC, Love, Moral, Random Event)"
Untuk memakai HSS di game. Kartu SDK punya kotak nama paket (bawaan `sdk-uji`) dan tombol **Ekspor**. Kartu engine mentah punya kotak nama (bawaan `engine-uji`), pilihan **npc**, **love**, **moral**, **events**, **sumber**, **pustaka** (semuanya tercentang), dan tombol **Ekspor engine**. Setelah selesai, satu baris di bawah tombol menyebut folder hasil, jumlah berkas dan pustaka, dan peringatan bila ada. Langkah lengkapnya ada di [Ekspor SDK dan engine mentah](#18-ekspor-sdk-engine).

### Di mana berkasnya?
Simpanan slot dan hasil ekspor SDK atau engine ada di folder **saves** milik aplikasi. Di aplikasi Windows, folder itu ada di dalam data aplikasi pengguna (`AppData\Roaming\lab.hsl.simulator\saves`). Hasil ekspor ada di `saves\exports\<nama>`. Setelah ekspor selesai, aplikasi menulis lokasi lengkapnya di bawah tombol.

### Jika bermasalah
| Yang terlihat | Penyebab dan tindakan |
|---|---|
| Peringatan di hasil ekspor SDK/engine | Baca teksnya. Peringatan yang umum: pustaka tidak ditemukan di folder aplikasi |
| `dokumen tanpa schema_version` saat **Impor** | Berkas bukan hasil **Ekspor dunia saat ini** dari HSS. Gunakan berkas hasil ekspor aplikasi ini |
| `pilih minimal satu engine` | Pada kartu ekspor engine mentah, centang minimal satu engine |
| `paket '...' sudah ada; hapus atau pilih nama lain` | Nama paket sudah dipakai. Pilih nama lain |

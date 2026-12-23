# Mengatasi masalah

Halaman ini mengumpulkan pesan dan keadaan yang paling sering ditemui di HSS Lab. Pesan merah muncul di pojok atas jendela.

## Tampilan kosong atau tidak ada data
| Yang terlihat | Penyebab | Yang dilakukan |
|---|---|---|
| Kartu **Belum ada dunia** | Belum ada dunia | Klik **Buat 100 NPC**, atau buka **World Configuration** lalu klik **Buat dunia** |
| Jam di atas berbunyi **belum ada dunia** | Sama seperti di atas | Buat dunia atau muat slot di menu **Project** |
| Angka tidak bergerak | Simulasi sedang **jeda** | Buka **Simulation Control**, klik **Jalankan** atau **+1 jam** |
| Layar **World Configuration**, **Simulation Control**, **Player**, atau **Help** tidak menyegarkan sendiri | Memang tidak, supaya isian Anda tidak terhapus | Pindah menu lalu kembali, atau klik tombolnya lagi |

## Pesan kesalahan
| Pesan | Artinya | Solusi |
|---|---|---|
| `manifest tidak terbaca: No such file or directory` | Slot yang dimuat tidak ada | Lihat tabel slot di **Project**, klik **Pilih** pada slot yang ada |
| `dokumen tanpa schema_version` | Berkas yang diimpor bukan ekspor dunia HSS | Impor berkas yang dibuat tombol **Ekspor dunia saat ini** |
| `pilih berkas dulu` | Tombol **Impor** diklik tanpa memilih berkas | Pilih berkas lalu klik **Impor** |
| `pilih minimal satu engine` | Ekspor engine tanpa centang engine | Centang **npc**, **love**, **moral**, atau **events** |
| `paket '...' sudah ada; hapus atau pilih nama lain` | Nama ekspor sudah dipakai | Isi nama yang lain |
| `lawan bicara N tidak sah` | Di **Narrative Lab**, pembicara dan lawan bicara sama | Pilih dua warga yang berbeda |
| `year_days harus 30..720` | **Hari per tahun** di luar batas | Isi angka 30 sampai 720 |

## Hasil yang tidak sesuai harapan
| Masalah | Penjelasan |
|---|---|
| Penduduk tidak pernah bertambah atau berkurang | **Siklus hidup (lahir/mati)** belum dicentang di **World Configuration** |
| Menu **Society** berkata politik nonaktif | Centang **Politik desa (pemilu)** (dan **Siklus hidup**) saat membuat dunia |
| Pemilu belum terjadi | Satu tahun bawaan 360 hari. Isi **Hari per tahun** lebih kecil, misalnya 60 |
| Angka di **Skenario** atau **Benchmark** lebih kecil dari yang diisi | Nilai di luar batas dipotong diam-diam (hari 1 sampai 180, seed 1 sampai 8, benchmark maksimal 2000 populasi dan 30 hari) |
| Hasil **Uji determinisme** tidak IDENTIK | Catat seed dan pengaturannya, lalu laporkan sebagai masalah |
| **Riwayat** di **Narrative Lab** kosong | Wajar: **Ucapkan** tidak mencatat riwayat |
| Ekspor engine tidak berisi pustaka | Baca baris peringatan di bawah tombol **Ekspor engine**. Pastikan memakai aplikasi versi terbaru dan **pustaka** tercentang |

## Pencarian dan bantuan
- Tekan **F1** atau klik **Help** untuk membuka panduan ini. Kotak pencarian di Help mencari semua halaman.
- Jika jendela sempit, daftar menu pindah ke baris di atas dan bisa digeser.

## Jika masih bermasalah
Catat: langkah yang dilakukan, pesan merah yang muncul, seed, dan pengaturan dunia. Menu **Logs** menyimpan catatan kejadian yang bisa dilampirkan.

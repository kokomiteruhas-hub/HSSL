# Mulai di sini: apa itu HSS?

**HSS (Human Society Simulator)** adalah kota kecil di dalam komputer. Isinya penduduk virtual yang disebut **NPC** (tokoh yang dijalankan komputer). Mereka tidur, bekerja, ngobrol, jatuh cinta, berbohong, dan membuat keputusan sendiri. Kita tinggal mengamati apa yang terjadi.

HSS adalah **laboratorium simulasi**, bukan game. Tapi bagian-bagiannya bisa dipakai untuk membuat game.

Semuanya berjalan di komputer Anda sendiri. Tidak perlu internet, tidak memakai AI online, dan tidak perlu akun.

## Empat istilah yang sering muncul
Bayangkan sebuah pabrik mobil:

| Istilah | Artinya | Analogi |
|---|---|---|
| **Engine mentah** (Raw Engine) | Empat "otak" kecil yang bisa dipakai sendiri: NPC, Love, Moral, dan Random Event | Mesin mobil yang dijual terpisah |
| **Simulation Core** | Bagian yang menggabungkan semua engine menjadi satu dunia yang hidup | Mobil yang sudah dirakit |
| **HSS SDK** | Paket yang Anda masukkan ke game agar game bisa memakai simulasi ini | Paket suku cadang untuk bengkel Anda |
| **HSS Lab** | Aplikasi untuk menjalankan dan mengamati dunia | Ruang uji coba berisi layar pemantau |

## Mana yang perlu saya pakai?
- **Ingin sekadar melihat dan bereksperimen?** Pakai **HSS Lab**. Mulai dari [Tutorial](#13-tutorial).
- **Ingin membuat game dengan masyarakat yang hidup?** Pakai **HSS SDK**. Lihat [Ekspor SDK dan engine mentah](#18-ekspor-sdk-engine) dan [Memakai HSS di game](#12-integrasi).
- **Game Anda sudah punya dunia sendiri dan hanya butuh "otak" NPC, sistem cinta, moral, atau kejadian acak?** Pakai **engine mentah**. Lihat halaman yang sama (bagian B).

## Arti label status
Di panduan ini setiap fitur diberi label supaya Anda tahu seberapa bisa diandalkan:

| Label | Artinya |
|---|---|
| **Implemented & Tested** | Sudah dibuat dan sudah dicoba benar-benar. |
| **Implemented but Untested** | Sudah dibuat, tapi belum pernah dicoba di lingkungan tujuannya. Mungkin masih ada masalah. |
| **Planned** | Baru rencana. Belum ada. |
| **Unsupported** | Tidak didukung. |

"Dibuat" tidak sama dengan "sudah dicoba". Jika sebuah halaman tidak menyebut hasil uji, anggap fitur itu belum diuji.

## Prinsip yang dipegang HSS
- **Tidak ada data palsu.** Setiap angka di layar dihitung dari keadaan dunia.
- **Bisa dijelaskan.** Keputusan NPC, perubahan hubungan, dan kejadian menyimpan alasannya.
- **Hasil yang bisa diulang.** Dengan *seed* (angka awal) dan pengaturan yang sama, dunia yang terbentuk selalu sama.
- **Fitur baru mati secara bawaan.** Kelahiran, kematian, dan pemilu harus dinyalakan sendiri.
- **Bisa dibaca tanpa internet.** Panduan ini tersimpan di dalam aplikasi.

## Daftar halaman
Panduan dibagi dua. **Panduan pengguna** untuk semua orang. **Teknis lanjutan** (API, konfigurasi, detail engine) hanya jika Anda ingin menyelam lebih dalam. Anda tidak perlu membacanya untuk memakai HSS.

Langkah berikutnya: [Pemasangan](#03-instalasi) dan [Tutorial](#13-tutorial).

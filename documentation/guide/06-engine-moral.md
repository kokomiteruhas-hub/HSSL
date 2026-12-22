# Moral Engine: benar atau salah?

## Apa gunanya?
Moral Engine menilai **apakah sebuah tindakan terasa benar atau salah** bagi orang yang melakukannya. Misalnya, apakah mencuri roti saat sangat lapar terasa salah?

## Yang dipertimbangkan
1. **Nilai si pelaku**: seberapa peduli ia pada orang lain (empati), kejujuran, keadilan, kesetiaan, tanggung jawab, dan prinsip.
2. **Tindakannya**: seberapa menyakiti, menipu, tidak adil, mengkhianati, mengabaikan, atau peduli.
3. **Aturan masyarakat** (norma): apa yang dianggap salah oleh lingkungan.
4. **Situasinya**: sedang sangat butuh, dipancing orang lain, dekat dengan korban, atau ada saksi.

## Hasilnya
- **Skor** dari −1 (sangat salah) sampai 1 (sangat baik). Skor menggabungkan 70% penilaian pribadi dan 30% pandangan masyarakat.
- **Pertentangan batin** yang dirasakan, bila ada.
- **Pembenaran** bila pelaku meringankan penilaiannya ("saya terpaksa").
- Sesudah tindakan: **rasa bersalah, rasa bangga, dan reputasi**.

## Di HSS Lab: di mana melihatnya?
| Menu | Yang bisa dilihat |
|---|---|
| **Engine Inspector** | Penilaian moral tiap keputusan, pertentangan, dan pembenaran |
| **Engine Progress** | Jumlah penilaian, skor rata-rata, tindakan dengan nilai terburuk, norma masyarakat |

## Memakainya sendiri di game
Lihat [Ekspor SDK dan engine](#18-ekspor-sdk-engine). Untuk contoh kode C yang dijalankan otomatis, lihat [Detail engine](#20-detail-engine). Semua angka parameter ada di [MODEL](#MODEL).

Status: **Implemented & Tested** (uji unit, evaluasi M1 sampai M4, C ABI; CI Linux dan Windows).

# Moral Engine

## Rujukan
| Studi | Pertanyaan & metode | Hasil | Keterbatasan / relevansi |
|---|---|---|---|
| Gerlach, Teodorescu & Hertwig (2019), *Psychol Bull* 145:1. [10.1037/bul0000174](https://doi.org/10.1037/bul0000174) [H, siaran pers] | Meta-analisis ketidakjujuran, 565 studi, 44.050 orang | ~42% pria, 38% wanita berbohong; turun dengan usia | Tugas eksperimen. Patokan M2 |
| Abeler, Nosenzo & Raymond (2019), *Econometrica*. [10.3982/ECTA14673](https://doi.org/10.3982/ECTA14673) [H] | Meta-analisis 90 studi pelaporan jujur | Orang berbohong jauh lebih sedikit daripada yang menguntungkan | Taruhan kecil |
| FeldmanHall dkk. (2012), *Cognition*. [10.1016/j.cognition.2012.02.001](https://doi.org/10.1016/j.cognition.2012.02.001) [H] | Penilaian hipotetis vs tindakan nyata (uang vs rasa sakit orang lain) | Uang disimpan £12,52 (nyata) vs £1,53 (hipotetis), d=2,05 | Sampel kecil. Menilai dan bertindak harus dipisah |
| Cialdini, Reno & Kallgren (1990), *JPSP* 58:1015. [PDF](https://public.websites.umich.edu/~prestos/Consumption/pdfs/Cialdinietal1990.pdf) [H] | 5 studi lapangan membuang sampah | Norma deskriptif (yang dilakukan orang) dan injungtif (yang disetujui) berpengaruh berbeda bila sedang diperhatikan | Beberapa efek sederhana tidak signifikan |
| Moffitt (1993), *Psychol Rev* 100:674. [PDF](https://www.d.umn.edu/~jmaahs/MA%20Theory%20Articles/Moffitt.pdf) [H] | Taksonomi perilaku antisosial: sebagian kecil sepanjang hidup, sebagian besar terbatas masa remaja | Prevalensi puncak sekitar 17 tahun lalu turun tajam di awal dewasa; "kesenjangan kedewasaan" | Sebagian besar TEORI, kategori disebut hipotetis; data kriminalitas resmi. Dasar pengaruh usia |
| Bandura dkk. (1996), *JPSP* 71:364. [10.1037/0022-3514.71.2.364](https://doi.org/10.1037/0022-3514.71.2.364) [M] | Pelepasan moral | Isi belum diverifikasi | TEORI dasar pembenaran (M1) |

Jangan dipakai: Shu dkk. (2012, PNAS 10.1073/pnas.1209746109) sudah **diretraksi** ([pemberitahuan](https://doi.org/10.1073/pnas.2115397118)).
Belum dicakup: perkembangan moral, empati/keadilan, variasi budaya, rasa bersalah.

## Pemetaan ke kode
| Mekanisme | Status dasar |
|---|---|
| Bobot norma (harm .8, deception .6, ...) | DESAIN |
| Utilitas pribadi dipisah dari penilaian sosial | ARAH (FeldmanHall: nilai dan tindakan berbeda) |
| Hati nurani dari sifat, provokasi, kebutuhan | DESAIN |
| Rasa bersalah ×0,6 bila ada pembenaran | ARAH teori (belum diverifikasi); besaran DESAIN |
| Norma deskriptif (pengaruh apa yang dilakukan sekitar) | Not implemented |
| Pelanggaran lebih menarik bagi yang muda (bonus utilitas 0,3 untuk curi/hina dan 0,15 untuk bertengkar, 1 pada usia 19, 0 pada 50+) | ARAH (Gerlach; Moffitt); besaran DESAIN. Hanya usia 19+ dalam simulasi, jadi puncak remaja tidak dicakup |
| Perkembangan moral anak-remaja | Not implemented |
| Evolusi norma | Not implemented |

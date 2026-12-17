# Random Event Engine

## Rujukan
| Studi | Pertanyaan & metode | Hasil | Keterbatasan / relevansi |
|---|---|---|---|
| Grimm dkk. (2020), *JASSS* 23(2):7. [10.18564/jasss.4259](https://doi.org/10.18564/jasss.4259) [H] | Protokol ODD untuk mendeskripsikan model berbasis agen | 7 elemen: tujuan & pola, entitas/variabel/skala, proses & jadwal, konsep desain, inisialisasi, data masukan, submodel | Kerangka dokumentasi |
| Grimm dkk. (2005), *Science*. [10.1126/science.1116681](https://doi.org/10.1126/science.1116681) [H] | Pattern-oriented modeling | Model diuji terhadap beberapa pola sekaligus | Metodologi |
| ten Broeke, van Voorn & Ligtenberg (2016), *JASSS* 19(1):5. [PDF](https://www.jasss.org/19/1/5/5.pdf) [H] | Metode sensitivitas untuk ABM | OFAT diperluas disarankan sebagai titik awal | Satu kasus uji |
| Vosoughi, Roy & Aral (2018), *Science* 359. [halaman MIT](https://www.media.mit.edu/publications/the-spread-of-true-and-false-news-online/) [H] | Penyebaran berita benar vs palsu di Twitter, ~126 ribu cerita | Berita palsu menyebar lebih jauh dan cepat, terutama oleh manusia | Satu platform |
| Watts (2002), *PNAS* 99:5766. [10.1073/pnas.082090499](https://doi.org/10.1073/pnas.082090499) [H] | Model ambang untuk kaskade global | Kaskade besar jarang namun mungkin; dipengaruhi keragaman ambang | Model teoretis. Patokan E3 |

Belum dicakup: teori probabilitas/hazard, pemodelan kausal, kalibrasi frekuensi bencana dan ekonomi dari data nyata.

## Pemetaan ke kode
| Mekanisme | Status dasar |
|---|---|
| Kondisi → peluang → durasi → efek → cabang, penyebab dicatat | DESAIN |
| Peluang dan pengali 15 peristiwa | DESAIN, tidak dikalibrasi data |
| Rumor kehilangan keyakinan ×0,85 per lompatan | DESAIN |
| Kebenaran rumor tidak memengaruhi daya sebar | Tidak memodelkan temuan Vosoughi dkk. (belum diukur) |
| Deskripsi model mengikuti ODD | Proposed |

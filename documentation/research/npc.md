# NPC Engine

## Rujukan
| Studi | Pertanyaan & metode | Hasil | Keterbatasan / relevansi |
|---|---|---|---|
| Fleeson & Gallagher (2009), *JPSP*. [10.1037/a0016786](https://doi.org/10.1037/a0016786) [H] | Apakah Big Five memprediksi perilaku harian? 15 studi experience sampling, 495 orang, ~21.871 laporan | r sifat vs rata-rata perilaku: ekstraversi .42, keramahan .55, kehati-hatian .48, stabilitas emosi .53, intelek .56 | Laporan diri. Sebagian besar variasi keadaan ada dalam-orang: ekstraversi 78%, keramahan 63%, kehati-hatian 75%, stabilitas emosi 62%, intelek 49%. Patokan N1, N2; dasar variasi keadaan sesaat |
| Rubin & Wenzel (1996), *Psychol Rev* 103:734. [halaman PDF](https://cenl.ucsd.edu/Jclub/Rubin_Wenzel_1996.pdf) [H] | Bentuk fungsi pelupaan; 210 set data, 105 fungsi dua-parameter | Logaritmik, pangkat, eksponensial-akar-waktu, dan hiperbolik-akar-waktu paling cocok dan sulit dibedakan | Data agregat; materi laboratorium; memori otobiografi pengecualian. Dasar bentuk retensi |
| Murre & Dros (2015), *PLoS ONE*. [10.1371/journal.pone.0120644](https://doi.org/10.1371/journal.pone.0120644) [H] | Replikasi kurva lupa Ebbinghaus, metode savings | 20 mnt .47, 1 hari .32, 6 hari .17, 31 hari .04 | 1 subjek, materi suku kata; bukan memori sosial. Patokan N4 |
| Lally dkk. (2010), *Eur J Soc Psychol* 40:998. [10.1002/ejsp.674](https://doi.org/10.1002/ejsp.674) [H] | Berapa lama kebiasaan terbentuk? 96 orang, 12 minggu | Kurva asimtotik; median 66 hari (18-254) | 39 orang cocok dengan model; ekstrapolasi. Patokan N5 |
| Verduyn & Lavrijsen (2015), *Motiv Emot* 39:119. [10.1007/s11031-014-9445-y](https://doi.org/10.1007/s11031-014-9445-y) [H] | Emosi mana paling lama? 233 siswa SMA | Sedih paling lama; durasi terkait pentingnya kejadian dan ruminasi | Retrospektif, remaja. Patokan N3 |
| Hidi & Renninger (2006), *Educ Psychol* 41:111. [10.1207/s15326985ep4102_4](https://doi.org/10.1207/s15326985ep4102_4) [H] | Model teoretis perkembangan minat | 4 fase: minat situasional dipicu, dipertahankan, minat individual muncul, matang | TEORI, konteks belajar. Dasar usul Preference & Interest |
| Wellman, Cross & Watson (2001), *Child Dev* 72:655. [10.1111/1467-8624.00304](https://doi.org/10.1111/1467-8624.00304) [H] | Meta-analisis false belief, 178 studi | Pemahaman keyakinan orang lain tumbuh pada usia prasekolah | Kognisi sosial anak; relevan bila ada NPC anak |

Belum dicakup: teori motivasi (mis. self-determination), model pengambilan keputusan, kognisi sosial dewasa.

## Pemetaan ke kode
| Mekanisme | Status dasar |
|---|---|
| Sifat Big Five memengaruhi utilitas aksi | ARAH (Fleeson); bobot DESAIN |
| Distribusi sifat segitiga (rata-rata 2 uniform) | DESAIN |
| Kebutuhan dan laju peluruhan per jam | DESAIN |
| Retensi hiperbolik dalam akar waktu, 1/(1+√(usia/H)) (sejak 2026-12-18) | BENTUK dari Rubin & Wenzel; konstanta DESAIN |
| Penguatan saat diingat/diulang, konsolidasi ke semantik | DESAIN (belum dicari rujukannya) |
| Sedih pudar paling lambat (sejak 2026-12-18) | ARAH (Verduyn & Lavrijsen); pengali DESAIN |
| Belajar rata-rata bergerak (asimtotik) | ARAH (Lally); laju .08+.12×keterbukaan DESAIN |
| Sifat dipakai sebagai keadaan sesaat: sifat + simpangan ±0,3 yang berganti tiap 4 jam | ARAH (Fleeson & Gallagher); lebar DESAIN |
| Bobot ekstraversi pada obrolan/posting diperkecil, kebutuhan sosial hampir tak bergantung ekstraversi | DESAIN, disetel agar N1 masuk rentang |
| Utilitas = jumlah berbobot + noise (±0,18), argmax | DESAIN |
| Preferensi & minat | Not implemented. Usul: minat per topik dengan intensitas 0-1 dan 4 fase (TEORI Hidi & Renninger), naik oleh paparan positif, turun tanpa paparan |

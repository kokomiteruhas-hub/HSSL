# Parameter perilaku

Semua angka di bawah adalah **keputusan desain**. Dukungan literatur (umumnya hanya arah atau bentuk)
ada di [research/](research/). Kode adalah sumber kebenaran bila berbeda.

## NPC (`core/npc_engine`)
- Sifat Big Five: rata-rata dua bilangan acak seragam.
- Kebutuhan turun per jam: energi 0,040; makan 0,055; sosial 0,012+0,022×E; hiburan 0,012+0,016×O; tujuan 0,006+0,014×C.
- Emosi negatif pudar per jam: dasar = 0,02+0,05×(1−N); sedih ×0,6; marah ×1,5; takut ×1,5; stres ×1.
- Retensi memori: kekuatan × H/(H+usia); dilupakan di bawah 0,08; kapasitas 90.
- Belajar: rata-rata bergerak, laju 0,08+0,12×O.

## Love (`core/love_engine`)
- 9 dimensi berarah. Kenaikan positif melambat mendekati batas.
- Teman: afeksi > 0,4, trust > 0,42, familiarity ≥ 0,5. Turun menjadi kenalan bila afeksi < 0,15.
- Peluruhan per hari: cemburu 12%; dendam 10%; duka 0,3%+6%×(1−N)².
- Selain keluarga/pasangan: afeksi 1,2%×(1−0,7×attachment); familiarity 0,2%.

## Moral (`core/moral_engine`)
- Bobot norma: harm 0,8; deception 0,6; unfairness 0,7; betrayal 0,75; neglect 0,5; care 0,6.
- Skor = 0,7×penilaian pribadi + 0,3×sosial. Pembenaran mengurangi rasa bersalah (×0,6).

## Random Event
Lihat `core/random_event_engine/default_events.json` (syarat, peluang, pengali, durasi, efek, cabang).

## Ekonomi (`core/simulation`)
- Biaya hidup 9/hari; makan 3; upah 3-4/jam kerja; tunjangan 8 bila uang < 30; pajak di atas 300.
- Bagi hasil harian: 20% kelebihan kas usaha, separuh ke pekerja, separuh ke kas negara.
- Kapasitas kerja: `min(employment_rate + 0,1; 1)` × populasi.

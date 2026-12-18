# Parameter perilaku

Semua angka di bawah adalah **keputusan desain**. Dukungan literatur (umumnya hanya arah atau bentuk)
ada di [research/](research/). Kode adalah sumber kebenaran bila berbeda.

## NPC (`core/npc_engine`)
- Sifat Big Five: rata-rata dua bilangan acak seragam.
- Keputusan memakai keadaan sesaat: sifat + simpangan seragam ±0,3 (konstanta `STATE_SPREAD`) yang berganti tiap 4 jam, deterministik dari id NPC dan waktu. Variasi keputusan acak ±0,18.
- Kebutuhan turun per jam: energi 0,040; makan 0,055; sosial 0,022+0,006×E; hiburan 0,012+0,016×O; tujuan 0,006+0,014×C.
- Emosi negatif pudar per jam: dasar = 0,02+0,05×(1−N); sedih ×0,6; marah ×1,5; takut ×1,5; stres ×1.
- Retensi memori: kekuatan/(1+√(usia/H)); dilupakan di bawah 0,08; kapasitas 90.
- Belajar: rata-rata bergerak, laju 0,08+0,12×O.
- Tujuan "friendship" dimiliki semua NPC, prioritas 0,3+0,4×E.
- Bobot ekstraversi pada aksi sosial: obrolan 0,35, gosip 0,3, posting 0,45, gabung kelompok 0,3.

## Love (`core/love_engine`)
- 9 dimensi berarah. Kenaikan positif melambat mendekati batas.
- Teman: afeksi > 0,4, trust > 0,42, familiarity ≥ 0,5. Turun menjadi kenalan bila afeksi < 0,15.
- Kesukaan = 0,7×kimia + 0,3×keramahan; kimia = 0,9×acak-terarah + 0,1×kemiripan. Keuntungan afeksi per obrolan = (kesukaan−0,38)×4 × sisa ruang, dengan sisa ruang = 1−afeksi/(0,85×kesukaan) (afeksi cenderung menuju tingkat kesukaan).
- Peluruhan per hari: cemburu 12%; dendam 10%; duka 0,3%+6%×(1−N)².
- Selain keluarga/pasangan: afeksi 1,2%×(1−0,7×attachment); familiarity 0,2%.

## Moral (`core/moral_engine`)
- Bobot norma: harm 0,8; deception 0,6; unfairness 0,7; betrayal 0,75; neglect 0,5; care 0,6.
- Usia: bonus utilitas pelanggaran 0,3 (curi, hina) dan 0,15 (bertengkar) × (50−usia)/30 terjepit 0..1.
- Skor = 0,7×penilaian pribadi + 0,3×sosial. Pembenaran mengurangi rasa bersalah (×0,6).

## Player (`core/simulation/src/player.rs`)
- Kesan = 0,8×kehangatan + 0,4×(kesan pertama−0,5) + 0,3×(keramahan−0,5) + 0,3×pengetahuan − 0,4×marah − 0,15×stres, ± derau 0,08.
- Ambang terima/tolak: chat 0/−0,2; hadiah 0,05/−0,15 (ditolak bila dendam > 0,3); help dan comfort −0,1/−0,35;
  flirt kesan+0,8×ketertarikan > 0,25 terima, < 0 tolak; date perlu kasih > 0,3 dan ketertarikan > 0,25, terima bila kesan+0,5×kasih > 0,3.
- Pencurian: maksimum 20, ketahuan dengan peluang 0,3+0,2×jumlah saksi (sama dengan NPC).
- Saksi: maksimum 3, hadir, terjaga. Penilaian moral memakai nilai netral 0,5 dan norma dunia.
- Reputasi: lihat [PLAYER.md](PLAYER.md).

## Random Event
Lihat `core/random_event_engine/default_events.json` (syarat, peluang, pengali, durasi, efek, cabang).

## Ekonomi (`core/simulation`)
- Biaya hidup 9/hari; makan 3; upah 3-4/jam kerja; tunjangan 8 bila uang < 30; pajak di atas 300.
- Bagi hasil harian: 20% kelebihan kas usaha, separuh ke pekerja, separuh ke kas negara.
- Kapasitas kerja: `min(employment_rate + 0,1; 1)` × populasi.

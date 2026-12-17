# Hasil evaluasi

100 NPC, 30 hari, Linux x86_64 (`hsl-eval`). "Lulus" berarti memenuhi ambang di KRITERIA.md,
bukan tervalidasi secara ilmiah. Ambang tidak diubah.

## Putaran 2 (2026-12-18), setelah perbaikan

| ID | Kode lama, seed 11-20 | Kode baru, seed 1-10 | Kode baru, seed 11-20 |
|---|---|---|---|
| N1 r ekstraversi-sosial | 0,84 GAGAL | 0,87 GAGAL | 0,85 GAGAL |
| N2 r keramahan-prososial | 0,59 | 0,53 | 0,56 |
| N3 paruh waktu sedih/marah | 16/16 jam GAGAL | 26/10 jam | 26/10 jam |
| N4 bentuk pelupaan | GAGAL | GAGAL | GAGAL |
| N5 pengulangan belajar | 20 | 20 | 20 |
| L1 persahabatan berbalas | 77% GAGAL | 75% GAGAL | 74% GAGAL |
| L2 percakapan hingga teman | 15 GAGAL | 50 | 50 |
| L3 keluarga vs teman | 0,60/0,07 | 0,60/0,07 | 0,60/0,07 |
| L4 berduka lama | 0% GAGAL | 23,8% | 23,8% |
| M1 efek pembenaran | lulus | lulus | lulus |
| M2 r usia-pelanggaran | -0,03 GAGAL | 0,01 GAGAL | 0,01 GAGAL |
| M3 pernah melanggar (info) | 28% | 7% | 10% |
| M4 curi, kerja 0,3 vs 0,9 | 0,060/0,037 | 0,023/0,005 | 0,033/0,004 |
| E1-E4 | lulus (lihat catatan) | lulus | lulus |

Kode baru: **12 lulus, 4 gagal, 1 info** pada kedua kelompok seed. Angka tanpa tanda GAGAL berarti lulus.

Catatan:
- Ukuran L4 di `hsl-eval` semula memanggil peluruhan netral; kini memakai `decay_with` seperti simulasi.
  Diukur dengan watak seragam; pada distribusi watak di simulasi porsinya diperkirakan lebih kecil.
- M4 bergantung seed: dengan kode lama gagal pada seed 1-10 tetapi lulus pada seed 11-20.
  Kesimpulan putaran 1 tentang pencurian terlalu kuat. Temuan uang menumpuk di usaha diukur terpisah
  (seed 1: kas usaha 17.006 pada hari 5 menjadi 26.636 pada hari 30).
- L2 lulus di dekat batas bawah (50, rentang 40-200) dan konstantanya dipilih agar sekitar 50.
  L4 dan N3 juga disetel menuju kriteria. Itu kesesuaian rancangan, bukan bukti independen.

## Putaran 1 (2026-12-17), kode 0.1.0, seed 1-10

100 NPC, seed 1-10, 30 hari. Bobot engine **tidak diubah**. **9 lulus, 7 gagal, 1 informasi.**
"Lulus" berarti memenuhi ambang di KRITERIA.md, bukan tervalidasi secara ilmiah.

| ID | Hasil | Status | Catatan |
|---|---|---|---|
| N1 | r=0,85 (0,79-0,91); rujukan 0,42 | GAGAL | Sifat terlalu menentukan perilaku |
| N2 | r=0,62 (0,54-0,69) | LULUS | |
| N3 | sedih = marah = takut = 16 jam | GAGAL | Satu laju untuk semua emosi negatif |
| N4 | R 0,65 → 0,41 (h1) → 0,15 (h6) | GAGAL | Tipis: turun hari 1 = 0,24, hari 2-6 = 0,26 |
| N5 | 20 pengulangan | LULUS | Dalam rentang, jauh di bawah median 66 |
| L1 | 79% berbalas (72-87%); rujukan 34-53% | GAGAL | Persahabatan terlalu simetris |
| L2 | 15 percakapan (intensitas penuh) | GAGAL | Di simulasi intensitas lebih rendah, jumlahnya tidak diukur langsung |
| L3 | keluarga 0,60; teman 0,07 | LULUS | Uji fungsi engine |
| L4 | 0% berduka lama | GAGAL | Duka tiap orang meluruh dengan laju sama |
| M1 | 0,26 vs 0,43 | LULUS | Memeriksa rumus sendiri, bukan perilaku muncul |
| M2 | r=+0,02 (-0,14 s.d. 0,22) | GAGAL | Usia tidak berperan |
| M3 | 29% NPC pernah curi/hina (8-59% antar seed) | info | Sangat bervariasi antar seed |
| M4 | curi/NPC-hari: kerja 0,3 = 0,091; kerja 0,9 = 0,103 | GAGAL | Lihat diagnosis |
| E1 | 2627/2627 punya penyebab | LULUS | Memeriksa ada catatan syarat, bukan kebenaran kausal |
| E2 | semua definisi muncul di ≥2 seed | LULUS | |
| E3 | maks/median sebaran fakta 15,4 | LULUS | |
| E4 | banjir 1,70 vs 1,30 per seed | LULUS | Selisih kecil, 10 seed, tanpa uji statistik |

## Diagnosis M4
Diagnosis terpisah (seed 1-10): semua pencurian kecuali satu terjadi saat pelaku memegang < 32.
Porsi jam miskin hampir sama: 33,6% (kerja 0,3) dan 30,1% (kerja 0,9). Jadi tingkat kerja hampir tidak
mengubah kemiskinan. Mengapa pencurian justru naik pada kerja 0,9 belum diketahui.

## Belum dikerjakan
N1, L1, M2/norma deskriptif, N4 (selisih tipis), Preference & Interest System; sensitivitas OFAT diperluas;
uji statistik; penilaian kualitatif; 500/1000 NPC; topik bertanda "Belum dicakup"; `hsl-eval` belum dijalankan di Windows.

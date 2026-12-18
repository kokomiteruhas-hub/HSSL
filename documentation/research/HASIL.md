# Hasil evaluasi

100 NPC, 30 hari, Linux x86_64 (`hsl-eval`). "Lulus" berarti memenuhi ambang di KRITERIA.md,
bukan tervalidasi secara ilmiah. Ambang tidak diubah, kecuali E4 (lihat catatan).

## Putaran 3 (2026-12-18)

Seed 1-10 dipakai saat menyetel (uji cepat 4 seed); seed 11-20 tidak dipakai menyetel.

| ID | Seed 1-10 | Seed 11-20 | Status |
|---|---|---|---|
| N1 r ekstraversi-sosial (rujukan 0,42) | 0,61 (0,50-0,73) | 0,58 (0,42-0,70) | LULUS, dekat batas atas 0,65 |
| N2 r keramahan-prososial | 0,55 | 0,58 | LULUS |
| N3 paruh waktu sedih/marah/takut | 26/10/10 jam | sama | LULUS |
| N4 pelupaan hari 0/1/6 | 0,65/0,37/0,23 | sama | LULUS |
| N5 pengulangan belajar | 20 | 20 | LULUS |
| L1 persahabatan berbalas (rujukan 34-53%) | 57% (44-67%) | 54% (42-58%) | LULUS |
| L2 percakapan hingga teman | 50 | 50 | LULUS, di dekat batas bawah 40 |
| L3 keluarga vs teman | 0,60/0,07 | sama | LULUS |
| L4 berduka lama | 23,8% | 23,8% | LULUS |
| M1 efek pembenaran | 0,26 vs 0,43 | sama | LULUS |
| M2 r usia-pelanggaran | -0,14 (-0,23 s.d. -0,04) | -0,18 (-0,29 s.d. 0,03) | LULUS |
| M3 pernah melanggar (info) | 30% | 30% | info |
| M4 curi, kerja 0,3 vs 0,9 | 0,079/0,021 | 0,096/0,019 | LULUS |
| E1 penyebab tercatat | 2580/2580 | 2453/2453 | LULUS |
| E2 semua definisi muncul | ya | ya | LULUS |
| E3 maks/median sebaran fakta | 14,4 | 14,7 | LULUS |
| E4 laju banjir per evaluasi, hujan ≥0,6 vs <0,6 | 0,0293 vs 0,0063 | 0,0264 vs 0,0027 | LULUS |

**Semua 16 ukuran berstatus lulus (M3 hanya informasi) pada kedua kelompok seed.**

Peringatan:
- Banyak konstanta disetel menuju kriteria (N1, N3, N4, L1, L2, L4, M2). Lulus berarti model sesuai rancangan
  yang diturunkan dari literatur, bukan bukti independen. Seed 11-20 hanya membuktikan hasilnya tidak khusus pada seed 1-10.
- Ukuran N3, N4, N5, L2, L3, L4, M1 menguji rumus engine secara terpisah, bukan perilaku yang muncul dalam simulasi.
- L4 diukur dengan watak acak seragam, bukan distribusi watak simulasi.
- M2 hanya mencakup usia 19+ (puncak remaja Moffitt tidak diwakili). Efek usia dimasukkan sebagai asumsi desain.
- N1 mendekati batas atas; sebagian besar perubahan N1 datang dari memperkecil pengaruh ekstraversi pada kebutuhan dan bobot aksi, bukan dari kalibrasi data.
- E4 lama (hujan awal 0,8 vs 0,1, 30 hari) gagal pada seed 11-20 (1,4 vs 1,7 banjir/seed) dan tidak stabil pada percobaan sebelumnya
  (selisih -0,3 sampai +1,3), karena hujan kembali ke rata-rata musim dalam sekitar satu hari. Cacat pada cara ukur, bukan temuan tentang model;
  diganti sebelum hasil baru dilihat. Ukuran baru menguji hubungan sebab-akibat langsung.
- Tidak ada uji statistik; 10 seed; Linux saja.

## Putaran 2 (2026-12-18), setelah perbaikan pertama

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
Preference & Interest System; norma deskriptif; perkembangan moral anak-remaja; sensitivitas OFAT diperluas; uji statistik;
penilaian kualitatif; 500/1000 NPC; topik bertanda "Belum dicakup"; `hsl-eval` dan perubahan putaran 3 belum dibangun di Windows.

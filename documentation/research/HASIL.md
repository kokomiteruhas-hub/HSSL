# Hasil evaluasi (Linux x86_64, `cargo run --release --bin hsl-eval`, ~6 menit)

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

## Rekomendasi (Proposed, belum dikerjakan)
1. Laju peluruhan per emosi, sedih paling lambat (N3).
2. Duka: laju pemulihan per individu, sebagian lambat (L4).
3. Pertemanan mensyaratkan akumulasi jam interaksi (L2); tambah perbedaan persepsi antar pihak (L1).
4. Perbesar noise/situasi atau perkecil bobot sifat, lalu ukur ulang N1 dan N2.
5. Telusuri aliran uang (upah, biaya hidup, tunjangan) sebelum mengubah bobot mencuri (M4).
6. Usia/perkembangan moral dan norma deskriptif (M2).
7. Preference & Interest System.

Ukur ulang seluruh kriteria setelah tiap perubahan, dengan seed tambahan (11-20) yang tidak dipakai saat menyetel.

## Belum dikerjakan
Analisis sensitivitas OFAT diperluas; uji statistik; penilaian kualitatif oleh manusia; evaluasi 500/1000 NPC;
rujukan untuk topik yang ditandai "Belum dicakup"; `hsl-eval` belum pernah dijalankan di Windows (build CI Windows cabang ini lulus, run 50036812597).

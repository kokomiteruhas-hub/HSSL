# Performa (Tahap 8)

Metode: profiling dulu (valgrind/callgrind pada build rilis dengan simbol, populasi kecil), lalu optimasi hanya pada hotspot terukur,
lalu bukti bahwa hasil simulasi tidak berubah. Alat: `hsl-bench` (`--population N --days D --seed S [--save] [--hash]`) dan op `benchmark`
di Lab. Semua angka adalah SATU kali jalan di satu mesin sandbox Linux (kebisingan terukur ±10–15%), bukan rata-rata; bukan angka Windows.

## Hasil (ms per hari-simulasi, simulasi saja)
| Populasi | Awal (inti Tahap 7) | Sekarang | Penurunan |
|---|---|---|---|
| 100 | 100,5 | 46,5 | 54% |
| 300 | 444,3 | 159,8 | 64% |
| 1000 | 1899,9 | 843,5 | 56% |

Pengukuran terpisah sebelumnya (setelah langkah 1–4 saja) pada 1000 NPC: 1117 ms/hari; langkah 5 (kandidat tanpa alokasi) menurunkannya ke ±800–840.
Simpan/muat tidak berubah bermakna (1000 NPC: simpan ±0,8 dtk, muat ±1,1–1,2 dtk, berkas ±35 MB). 1000 NPC masih ±0,84 dtk per hari-simulasi (±35 ms per jam-simulasi):
**belum real-time**, tetapi 24 jam-simulasi untuk 1000 NPC selesai < 1 dtk.

## Temuan profil
- ±40% instruksi di alokasi/pembebasan memori dan perbandingan teks.
- `World::bond` memformat kunci "a>b" (String) per pencarian dan mencari di BTreeMap<String>; dipanggil di dalam pembanding `sort_by` pada `social_targets` (O(n log n) pencarian per aktor per jam).
- `decide` membangun `BTreeMap<String,f64>` komponen untuk setiap kandidat lalu membuang semuanya kecuali 5 teratas.
- Berkas simpanan dunia: 22,7 dari 34,7 MB (1000 NPC, 5 hari) adalah jejak keputusan `traces` (batas tetap per NPC, ±22 KB/NPC), bukan ikatan atau memori.

## Perubahan (semua mempertahankan hasil bit-demi-bit)
1. `decide` (engine NPC, internal saja): komponen skor dihitung sebagai larik tetap dalam urutan abjad (urutan penjumlahan lama), peta `parts` hanya dibuat untuk 5 `ranked`. Format keluaran, ABI, dan trace tidak berubah.
2. `social_targets`: skor target dihitung sekali per calon (urutan dan pemilihan acak sama).
3. `core/simulation/src/bonds.rs`: `Bonds` = urutan kunci teks (iterasi, JSON simpanan, dan perilaku sama) + indeks hash (dari,ke) → pencarian O(1) tanpa alokasi. Skema tidak berubah (tetap versi 5).
5. Kandidat keputusan (persetujuan pengguna untuk menyentuh jalur engine): trait `hsl_npc::Cand` + `decide_with`; `hsl_npc::Candidate` (kontrak JSON/ABI) tidak berubah dan `decide` memanggil `decide_with` dengan hasil identik. Simulasi memakai `Lite` (nama statis, pasangan terurut di tumpukan) sehingga tidak ada String/peta per opsi dan tidak ada salinan daftar kandidat.
6. `Families::spouse` mencocokkan id sebelum jenis relasi; `Careers::vacancy` satu lintasan atas `jobs`.
4. JSON: serializer menulis langsung ke satu String, angka tanpa String sementara, escape jalur cepat; pengurai tidak menguji kata kunci pada setiap angka.

## Bukti tidak ada perubahan perilaku
- SHA-256 seluruh keadaan dunia identik sebelum/sesudah (seed 7: 100 NPC dan 250 NPC, 20 hari); dikunci sebagai tes `state_hash_is_unchanged_by_performance_work`.
- Seluruh `cargo test` hijau; `hsl-eval --quick --seeds 4` identik dengan baseline (N1 0,59; N2 0,52; L1 0,54; M2 −0,15).
- Tes `core/simulation/tests/bonds.rs` (urutan, menimpa, hapus, JSON, kunci tak cocok).

## Belum dilakukan / batas
- Sisa waktu: `decide_with` (±21%; keadaan sesaat per sifat memakai RNG baru per kandidat), `partner_of`/`romantic_ok`/`Families::relation` (pemindaian linear daftar kerabat, ±15% total). Belum dioptimasi.
- Indeks pengetahuan/ingatan (knowledge) tidak dioptimasi: tidak muncul sebagai hotspot pada profil.
- Persistensi (diputuskan tidak diubah): jejak keputusan dibiarkan utuh dan lossless karena dipakai Lab untuk mengamati alasan keputusan, dan tes simpan→muat→lanjut menuntut keadaan identik. Ukuran dan waktu ditentukan jejak keputusan dan serialisasi JSON. Simpan inkremental per berkas memori sudah ada; berkas dunia selalu ditulis ulang. Opsi yang belum dikerjakan (perlu keputusan): memisahkan/membatasi `traces`, format biner, atau pengurai tanpa pohon Value.
- Tidak ada multi-threading (menjaga determinisme).
- Profil dilakukan pada populasi 100–400 dengan 1–3 hari; perilaku pada skala 1000 diukur hanya dengan waktu total.

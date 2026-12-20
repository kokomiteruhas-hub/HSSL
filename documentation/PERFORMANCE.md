# Performa (Tahap 8)

Metode: profiling dulu (valgrind/callgrind pada build rilis dengan simbol, populasi kecil), lalu optimasi hanya pada hotspot terukur,
lalu bukti bahwa hasil simulasi tidak berubah. Alat: `hsl-bench` (`--population N --days D --seed S [--save] [--hash]`) dan op `benchmark`
di Lab. Semua angka adalah SATU kali jalan di satu mesin sandbox Linux (kebisingan terukur ±10–15%), bukan rata-rata; bukan angka Windows.

## Hasil (ms per hari-simulasi; simpan/muat dalam ms)
| Populasi | Sebelum | Sesudah | Simpan sebelum→sesudah | Muat sebelum→sesudah |
|---|---|---|---|---|
| 100 | 83,5 | 54,6 | 100→86 | 92→91 |
| 300 | 411,7 | 244,9 | 331→324 | 325→333 |
| 1000 | 1894,9 | 1117,1 | 770→790 | 1034→1166 |

Angka "sebelum" memakai kode inti Tahap 7 pada mesin yang sama dan sesi yang sama; pengukuran awal terpisah (pop 1000: 2265–2312 ms) searah.
Waktu simulasi turun ±35–42%. Simpan/muat tidak berubah bermakna (dalam kebisingan). 1000 NPC masih ±1,1 detik per hari-simulasi: **belum real-time**
(24 jam-simulasi per ±1,1 dtk berarti ±46 ms per jam-simulasi).

## Temuan profil
- ±40% instruksi di alokasi/pembebasan memori dan perbandingan teks.
- `World::bond` memformat kunci "a>b" (String) per pencarian dan mencari di BTreeMap<String>; dipanggil di dalam pembanding `sort_by` pada `social_targets` (O(n log n) pencarian per aktor per jam).
- `decide` membangun `BTreeMap<String,f64>` komponen untuk setiap kandidat lalu membuang semuanya kecuali 5 teratas.
- Berkas simpanan dunia: 22,7 dari 34,7 MB (1000 NPC, 5 hari) adalah jejak keputusan `traces` (batas tetap per NPC, ±22 KB/NPC), bukan ikatan atau memori.

## Perubahan (semua mempertahankan hasil bit-demi-bit)
1. `decide` (engine NPC, internal saja): komponen skor dihitung sebagai larik tetap dalam urutan abjad (urutan penjumlahan lama), peta `parts` hanya dibuat untuk 5 `ranked`. Format keluaran, ABI, dan trace tidak berubah.
2. `social_targets`: skor target dihitung sekali per calon (urutan dan pemilihan acak sama).
3. `core/simulation/src/bonds.rs`: `Bonds` = urutan kunci teks (iterasi, JSON simpanan, dan perilaku sama) + indeks hash (dari,ke) → pencarian O(1) tanpa alokasi. Skema tidak berubah (tetap versi 5).
4. JSON: serializer menulis langsung ke satu String, angka tanpa String sementara, escape jalur cepat; pengurai tidak menguji kata kunci pada setiap angka.

## Bukti tidak ada perubahan perilaku
- SHA-256 seluruh keadaan dunia identik sebelum/sesudah (seed 7: 100 NPC dan 250 NPC, 20 hari); dikunci sebagai tes `state_hash_is_unchanged_by_performance_work`.
- Seluruh `cargo test` hijau; `hsl-eval --quick --seeds 4` identik dengan baseline (N1 0,59; N2 0,52; L1 0,54; M2 −0,15).
- Tes `core/simulation/tests/bonds.rs` (urutan, menimpa, hapus, JSON, kunci tak cocok).

## Belum dilakukan / batas
- Sisa waktu terbesar: pembuatan `Candidate` (tiga peta String per opsi) dan alokasi di `options`. Memperbaikinya butuh mengubah tipe `Candidate` pada API engine NPC (perubahan arsitektur: butuh persetujuan).
- Indeks pengetahuan/ingatan (knowledge) tidak dioptimasi: tidak muncul sebagai hotspot pada profil.
- Persistensi: ukuran dan waktu ditentukan jejak keputusan dan serialisasi JSON. Simpan inkremental per berkas memori sudah ada; berkas dunia selalu ditulis ulang. Opsi yang belum dikerjakan (perlu keputusan): memisahkan/membatasi `traces`, format biner, atau pengurai tanpa pohon Value.
- Tidak ada multi-threading (menjaga determinisme).
- Profil dilakukan pada populasi 100–400 dengan 1–3 hari; perilaku pada skala 1000 diukur hanya dengan waktu total.

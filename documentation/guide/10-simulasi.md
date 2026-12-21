# Simulation, timestep, contextual simulation, dan optimasi

## Timestep
Satuan waktu adalah **jam simulasi**. `step` memajukan 1..8784 jam; satu hari = 24 jam, satu tahun = `year_days` hari. Pengendali waktu ada di host:
- **Game (C ABI)**: panggil `step` sendiri sesuai jam game. Tidak ada callback; HSS tidak berjalan di latar.
- **HSS Lab / hsl-server / Tauri**: `run` menandai simulasi berjalan dengan kecepatan 1–240 jam per detik; thread jam di host memajukan waktu; `pause` menghentikan.

## Contextual simulation
Tiap jam, tiap NPC hanya mempertimbangkan pilihan dari **yang ada di dekatnya** (lokasi yang sama, terjaga). Yang tidur, tinggal di rumah, atau tidak hadir tidak dihitung sebagai target. Biaya per NPC karenanya bergantung pada kepadatan lokasi, bukan pada ukuran populasi seluruhnya. Pemain hanya berinteraksi dengan yang hadir di lokasinya.

## Optimasi (Tahap 8, hasil bit-demi-bit identik)
Pengukuran pada mesin pengembangan Linux, satu kali jalan (ms per hari-simulasi, simulasi saja):
| Populasi | Sebelum | Sesudah |
|---|---|---|
| 100 NPC | 100,5 | 46,5 |
| 300 NPC | 444 | 160 |
| 1000 NPC | 1900 | 843 (belum real-time) |

Simpan/muat tidak berubah: 1000 NPC ≈ 0,8 s simpan / 1,2 s muat, ±35 MB (22,7 MB di antaranya jejak keputusan). Titik panas tersisa dan batasnya: [PERFORMANCE](#PERFORMANCE). Jalankan sendiri: `target/release/hsl-bench --population 300 --days 5` atau menu **Scenarios & Seeds → benchmark**.

## Batas yang diketahui
- Populasi 2..2000 per dunia. Satu handle = satu mutex: panggilan serial.
- 1000 NPC belum real-time pada mesin pengukuran; jangan merancang game yang butuh itu tanpa mengukur di perangkat sasaran.
- Siklus hidup 15 tahun × 100 NPC: stabil (integritas lolos tiap tahun) tetapi populasi menyusut. Parameter kelahiran/kematian kini dapat diatur (preset termasuk pola Indonesia dari data publik), namun tidak ada preset yang terbukti menahan populasi 25 tahun pada dunia kecil: lihat [DEMOGRAPHY](#DEMOGRAPHY).

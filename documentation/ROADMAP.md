# Rencana (HSS v6.1)

| Tahap | Isi | Status |
|---|---|---|
| 1 | Validasi lintas platform | Windows: Built dan Tested di CI. Linux: Tested. Android, macOS: Not implemented |
| 2 | Riset dan evaluasi ilmiah | Putaran pertama selesai; belum Validated |
| 3 | Player sebagai entitas, reputasi | Implemented dan Tested di Linux (lihat PLAYER.md). Tahap 3b (NPC memulai interaksi, pasangan/nikah/keluarga, event dunia) Implemented dan Tested di Linux. Belum: tampilan di GUI, uji di mesin game, kematian pasangan pemain |
| 4 | SDK dan adapter | Sebagian. C ABI, paket SDK modular, dan cek simbol adapter Tested di Linux. Adapter Unity/Godot .NET/Unreal Written, belum diuji. GDExtension, Android, macOS Not implemented (lihat SDK.md) |
| 5 | Siklus hidup dan institusi | Implemented dan Tested di Linux (lihat SOCIETY.md), opsional dan mati default. Belum Validated: nilai kematian/kelahiran/pemilu adalah rancangan. Belum: adopsi yatim, institusi selain kepala desa, GUI, Windows |
| 6 | Narrative & Dialogue | Implemented dan Tested di Linux (lihat DIALOGUE.md). Belum: GUI Lab, wrapper mesin game diuji |
| 7 | Peningkatan HSS Lab | Sebagian: graf relasi, Player, Society, Narrative Lab, Evaluasi engine, info SDK (Implemented, Tested di Linux); lihat LAB.md untuk yang belum |
| 8 | Performa (1000 NPC) | Diukur sampai 500 pada 0.1.0; belum dioptimasi |
| 9 | Validasi akhir | Belum |

Sisa dari Tahap 2: Preference & Interest System, norma deskriptif, perkembangan moral anak-remaja, analisis sensitivitas (OFAT diperluas), uji statistik, penilaian kualitatif, topik riset yang belum dicakup (kecemburuan, penolakan, motivasi, kausal/hazard). Lulus pada kriteria belum berarti tervalidasi.

Keputusan yang menunggu pemilik proyek: lisensi (repo publik, belum ada berkas LICENSE).

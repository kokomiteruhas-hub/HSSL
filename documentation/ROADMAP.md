# Rencana (HSS v6.1)

| Tahap | Isi | Status |
|---|---|---|
| 1 | Validasi lintas platform | Windows: Built dan Tested di CI. Linux: Tested. Android, macOS: Not implemented |
| 2 | Riset dan evaluasi ilmiah | Putaran pertama selesai; belum Validated |
| 3 | Player sebagai entitas, reputasi | Implemented dan Tested di Linux (lihat PLAYER.md). Tahap 3b (NPC memulai interaksi, pasangan/nikah/keluarga, event dunia) Implemented dan Tested di Linux. Belum: tampilan di GUI, uji di mesin game, kematian pasangan pemain |
| 4 | SDK dan adapter | Sebagian. C ABI, paket SDK modular, dan cek simbol adapter Tested di Linux. Adapter Godot .NET Tested di CI Linux+Windows (Godot 4.4.1). GDExtension (Rust, tanpa kompilasi pengguna) Implemented, diuji dengan Godot palsu; Godot sungguhan menunggu CI. Unity/Unreal ditunda, belum diuji. Android: .so Built, APK Not implemented. macOS di luar cakupan (lihat SDK.md, GODOT.md) |
| 5 | Siklus hidup dan institusi | Implemented dan Tested di Linux (lihat SOCIETY.md), opsional dan mati default. Belum Validated: nilai kematian/kelahiran/pemilu adalah rancangan. Belum: adopsi yatim, institusi selain kepala desa, GUI, Windows |
| 6 | Narrative & Dialogue | Implemented dan Tested di Linux (lihat DIALOGUE.md). Belum: GUI Lab, wrapper mesin game diuji |
| 7 | Peningkatan HSS Lab | Implemented dan Tested di Linux (Chromium); belum diuji di WebView2; lihat LAB.md untuk batas |
| 8 | Performa | Implemented dan Tested di Linux: simulasi ±55–64% lebih cepat; persistensi tidak berubah; 1000 NPC belum real-time; lihat PERFORMANCE.md |
| 9 | Validasi akhir | Sebagian: determinisme Linux↔Windows (Tested), regresi, soak 15 tahun, audit; Not implemented: APK, macOS, uji adapter di mesin game. Lihat AUDIT_FINAL.md |

Sisa dari Tahap 2: Preference & Interest System, norma deskriptif, perkembangan moral anak-remaja, analisis sensitivitas (OFAT diperluas), uji statistik, penilaian kualitatif, topik riset yang belum dicakup (kecemburuan, penolakan, motivasi, kausal/hazard). Lulus pada kriteria belum berarti tervalidasi.

Keputusan yang menunggu pemilik proyek: lisensi (repo publik, belum ada berkas LICENSE).

# Status prototipe (diperbarui 2026-12-20, setelah Tahap 9)

Diverifikasi di Linux x86_64 (Ubuntu 24.04, 2 CPU, Rust 1.97). Windows diverifikasi lewat GitHub Actions: tes, DLL, C ABI MSVC, installer, dan GUI WebView2. Belum diuji di PC pengguna.
Tabel waktu dan memori diukur ulang pada 2026-12-20 (setelah Tahap 8).

## Selesai dan teruji
| Bagian | Bukti |
|---|---|
| Empat engine terpisah, C ABI masing-masing | tiap engine diekspor sendiri lalu dibangun; dipanggil lewat Python ctypes |
| NPC Engine: Big Five, kebutuhan, emosi, memori, pelupaan, konsolidasi, belajar, Utility AI | tes: kepribadian memengaruhi perilaku; memori dilupakan dan jadi semantik |
| Pengetahuan bersumber; saldo rahasia orang lain tidak memengaruhi pilihan | tes `knowledge_is_not_omniscient`, `options_do_not_leak_hidden_money` |
| Love Engine: berarah, multidimensi, riwayat | tes asimetri dan jenis ikatan |
| Moral Engine: konflik, pembenaran, rasa bersalah | tes kontrafaktual: nilai moral berbeda → keputusan berbeda |
| Event Engine: syarat, peluang, rantai, cabang | tes penyebab dan rantai |
| Family, Social Media, Economy, Career, Groups | terpakai dalam simulasi 30 hari; tren dicocokkan dengan posting |
| Integrity Checker | lolos pada dunia sehat; menolak data yang sengaja dirusak |
| Simpan/muat per NPC, atomik, checksum | simpan→muat→lanjut identik dengan jalan tanpa henti |
| GUI 9 menu | diuji di Chromium headless: tanpa error konsol, lebar ponsel pas |
| Contoh host C dan C++ | dikompilasi dan dijalankan |
| Skema JSON | data 100 NPC tervalidasi |
| HSS Lab Tahap 7 | `api/tests/lab.rs` (8 tes, termasuk SHA-256 vs vektor FIPS dan hashlib) + `tools/lab_gui_test.js` di Chromium Linux: graf, Player, Society, Narrative Lab, Evaluasi; belum diuji di WebView2 |

Player dan Reputasi: tes `player_*`, `reputation_*`, `theft_*`, `told_*`, `bystanders_*`, `interaction_*`, migrasi v1→v2 dan v2→v3, simpan/muat; Tahap 3b: pendekatan NPC, pasangan/nikah/putus, validasi keluarga, event pemain, determinisme. Tahap 6: Narrative & Dialogue Runtime (syarat, kekhususan, percabangan, anti-pengulangan, konteks dari simulasi, pustaka contoh, cakupan, determinisme, simpan/muat, migrasi v4→v5). Tahap 5: siklus hidup (usia, kematian, kelahiran, warisan, anak, pewarisan sifat, determinisme, migrasi v3→v4) dan politik (kampanye, pemilu, kebijakan yang dipakai ekonomi, norma, petahana, simpan/muat, API). 52 tes integrasi simulasi + 11 tes runtime dialog + 8 tes integrasi dialog lolos, 0 gagal; `hsl-eval --quick --seeds 4` identik dengan sebelum Tahap 5. Hanya Linux.

| Populasi, 30 hari (hsl-bench, Linux, satu kali ukur) | Simulasi | ms/hari-sim | Memori puncak* | Simpan / muat |
|---|---|---|---|---|
| 10 | 0,11 dtk | 3,5 | 18 MB | 16 / 12 ms |
| 100 | 1,5 dtk | 50 | 161 MB | 186 / 197 ms |
| 500 | 13,1 dtk | 435 | 556 MB | 681 / 1954 ms |

*Puncak proses mencakup simpan dan muat (dua dunia di memori). Angka 0.1.0 lama (123/467 MB) tidak sebanding. 1000 NPC: lihat [PERFORMANCE.md](PERFORMANCE.md).

## Ditulis, BELUM diverifikasi
- Adapter Unity dan Unreal: ditulis, belum dikompilasi/diuji (ditunda). Adapter Godot .NET: Tested di CI Linux dan Windows, Godot 4.4.1. GDExtension native (HslSim dan HslEngine, kini Rust, tanpa kompilasi pengguna): Implemented; Tested hanya dengan Godot palsu di Linux, uji Godot sungguhan menunggu CI `gdext.yml` (GODOT.md). Android: `libhsl_api.so` Built (aarch64, x86_64), belum dijalankan di perangkat.
- DLL memerlukan VCRUNTIME140.dll pada komputer tujuan.

## Belum ada
- Paket Android (APK) dan pengujian di perangkat; macOS di luar cakupan.
- Institusi selain kepala desa (dewan, pengadilan, polisi, partai); pemain tidak ikut pemilu; adopsi yatim. Siklus hidup dan pemilu opsional dan mati secara bawaan (lihat SOCIETY.md).
- Komunikasi bahasa alami: NPC bertukar fakta terstruktur, teks posting dari templat; dialog berbasis aturan (DIALOGUE.md), tidak mengubah hubungan otomatis.
- Pengujian adapter di Unity dan Unreal (ditunda); Godot selain 4.4.1 dan build ekspor game.
- Evaluasi perilaku populasi di GUI (hanya lewat `hsl-eval`).
- Evaluasi ilmiah tingkat "Validated": semua kriteria hanya sampai tahap lulus dengan peringatan.

## Keterbatasan yang perlu diketahui
- Bobot perilaku disetel manual dari keluaran simulasi, belum divalidasi terhadap data manusia nyata.
- Kematian: tanpa siklus hidup hanya dari kesehatan habis; dengan siklus hidup (rancangan, belum dikalibrasi) populasi kecil menyusut perlahan (parameter kini dapat diatur lewat `config.demography`, lihat DEMOGRAPHY.md; soak 100 NPC × 15 tahun dengan standar: 101→86; kelahiran 7, kematian 21).
- NPC menganggap rasa lapar, sedih, dan stres orang di dekatnya terlihat.
- Peristiwa PHK dan banjir bergantung keadaan; tidak muncul di setiap seed.
- Determinisme Linux↔Windows (MSVC) terbukti bit-demi-bit hanya untuk skenario yang dipin pada `api/tests/determinism.rs` dan tes hash Tahap 8 (hasil CI di AUDIT_FINAL.md); macOS/ARM/Android belum diuji. Perhitungan memakai libm platform: skenario lain belum dijamin.
- Riwayat dibatasi: 20.000 aktivitas, 3.000 posting, 5 jejak sosial + 5 jejak rutin per NPC. Log event tidak dibatasi.
- Simpanan berisi satu berkas dunia besar; hanya memori yang dipecah per NPC.
- Kecepatan otomatis maksimum yang tercapai bergantung populasi (lihat tabel).

## Rencana berikutnya
Lihat [ROADMAP.md](ROADMAP.md). Hasil evaluasi perilaku (putaran 3 lulus semua kriteria dengan peringatan): [research/HASIL.md](research/HASIL.md).

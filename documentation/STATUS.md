# Status prototipe 0.1 (diperbarui 2026-12-18)

Diverifikasi di Linux x86_64 (Ubuntu 24.04, 2 CPU, Rust 1.97). Windows diverifikasi lewat GitHub Actions: tes, DLL, C ABI MSVC, installer, dan GUI WebView2. Belum diuji di PC pengguna.
Tabel waktu dan memori di bawah berasal dari 0.1.0 dan belum diukur ulang setelah perubahan perilaku.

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

| Populasi, 30 hari | Waktu | Jam-simulasi/detik | Memori puncak | Simpanan |
|---|---|---|---|---|
| 10 | 0,2 dtk | ~3400 | 13 MB | 0,7 MB |
| 100 | 3,5 dtk | ~200 | 123 MB | 9 MB |
| 500 | 32 dtk | ~23 | 467 MB | 37 MB |

## Ditulis, BELUM diverifikasi
- Adapter Unity, Godot .NET, Unreal: ditulis, belum dikompilasi/diuji (lihat SDK.md).
- DLL memerlukan VCRUNTIME140.dll pada komputer tujuan.

## Belum ada
- GDExtension untuk GDScript.
- Kelahiran, anak, penuaan. Semua NPC dewasa (19+).
- Institusi selain kepala desa (dewan, pengadilan, polisi, partai); pemain tidak ikut pemilu. Pemilu dan siklus hidup opsional (lihat SOCIETY.md); norma bergeser hanya bila `politics` aktif.
- Grafik relasi visual (Relationship Explorer berupa tabel).
- Komunikasi bahasa alami: NPC bertukar fakta terstruktur, teks posting dari templat.
- Entitas pemain.
- Langkah migrasi nyata (baru ada skema v1; mekanismenya diuji dengan migrasi contoh).

## Keterbatasan yang perlu diketahui
- Bobot perilaku disetel manual dari keluaran simulasi, belum divalidasi terhadap data manusia nyata.
- Kematian hanya dari kesehatan habis dan sangat jarang; jalurnya diuji dengan memaksa kesehatan ke nol.
- NPC menganggap rasa lapar, sedih, dan stres orang di dekatnya terlihat.
- Peristiwa PHK dan banjir bergantung keadaan; tidak muncul di setiap seed.
- Determinisme lintas platform dirancang, belum diuji.
- Riwayat dibatasi: 20.000 aktivitas, 3.000 posting, 5 jejak sosial + 5 jejak rutin per NPC. Log event tidak dibatasi.
- Simpanan berisi satu berkas dunia besar; hanya memori yang dipecah per NPC.
- Kecepatan otomatis maksimum yang tercapai bergantung populasi (lihat tabel).

## Rencana berikutnya
Lihat [ROADMAP.md](ROADMAP.md). Hasil evaluasi perilaku (putaran 3 lulus semua kriteria dengan peringatan): [research/HASIL.md](research/HASIL.md).

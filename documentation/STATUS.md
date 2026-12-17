# Status prototipe 0.1

Diverifikasi di Linux x86_64 (Ubuntu 24.04, 2 CPU, Rust 1.97). **Tidak ada yang diverifikasi di Windows.**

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

Total 18 tes lolos.

| Populasi, 30 hari | Waktu | Jam-simulasi/detik | Memori puncak | Simpanan |
|---|---|---|---|---|
| 10 | 0,2 dtk | ~3400 | 13 MB | 0,7 MB |
| 100 | 3,5 dtk | ~200 | 123 MB | 9 MB |
| 500 | 32 dtk | ~23 | 467 MB | 37 MB |

## Ditulis, BELUM diverifikasi
- Aplikasi Tauri (`desktop/src-tauri`): belum pernah dikompilasi. Perlu unduhan crate Tauri dan Windows.
- Workflow `.github/workflows/windows.yml`: belum pernah dijalankan. Belum ada .exe, .dll, atau installer.
- `run-windows.bat`: belum dijalankan.
- Adapter Unity, Godot .NET, Unreal.

## Belum ada
- GDExtension untuk GDScript.
- Kelahiran, anak, penuaan. Semua NPC dewasa (19+).
- Pemilu atau institusi politik; politik baru berupa perdebatan subsidi. Norma masyarakat tidak berubah sendiri.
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
1. Bangun di Windows lewat workflow, perbaiki yang gagal, hasilkan installer dan DLL.
2. Uji adapter di Unity lalu Godot.
3. Siklus hidup (kelahiran, penuaan) dan institusi sosial-politik.
4. Indeks ikatan dan pengetahuan agar 500+ NPC lebih cepat.

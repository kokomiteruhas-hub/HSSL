# HSS Lab (Tahap 7)

Lab adalah klien GUI (TS) di atas API publik; ia tidak menjadi dependensi runtime game dan tidak masuk paket SDK.
Sembilan menu lama dipertahankan tanpa perubahan fungsi; ditambah empat menu.

## Yang ada (Implemented; Tested di Chromium Linux lewat hsl-server)
| Menu | Isi |
|---|---|
| Relationship Explorer | graf SVG berpusat pada satu tokoh (kedalaman 1–2, hingga 24 simpul); warna menurut konteks/dendam, tebal menurut kehangatan; klik simpul memusatkan ulang; tabel dan riwayat perubahan lama tetap ada. Tata letak hanya tampilan; data dari op `graph` (Rust). |
| Player | buat pemain, pindah, 11 tindakan terhadap NPC di lokasi yang sama, kotak masuk + terima/tolak, reputasi dengan bukti, ikatan, kerabat, riwayat |
| Society | demografi, kepala desa, fase/jadwal pemilu, kebijakan berlaku, norma, kandidat, pemilu terakhir dengan alasan pemilih |
| Narrative Lab | muat contoh, validasi, impor, konteks, ucapkan (tanpa mencatat), jelaskan, uji cakupan, riwayat |
| Evaluation & SDK | kriteria tingkat-engine N3, N4, N5, L2, L3, L4, M1 (kode yang sama dengan hsl-eval); info SDK dan perintah paket |
| World Configuration | + siklus hidup, politik, hari per tahun |
| Project | slot simpanan (simpan/muat/hapus, daftar dengan tick, skema, ukuran); ekspor/impor dunia sebagai berkas JSON; ekspor paket SDK (runtime saja) dengan MANIFEST.json berisi SHA-256 |
| NPC Editor | geser kepribadian Big Five dan nilai moral NPC terpilih (divalidasi 0..1, dicatat sebagai aktivitas `lab_edit`); buat warga baru dewasa |
| Scenarios & Seeds | skenario pada dunia baru (populasi, tingkat kerja, hujan, hari, beberapa seed; dunia aktif tidak berubah), perbandingan kerja 0,3 vs 0,9, uji determinisme (dua jalan, SHA-256 keadaan), benchmark sekali jalan |
| Logs | log panggilan API sesi ini (op, status, ms, galat) dan aktivitas simulasi terbaru |

## Yang belum (Not implemented)
- Evaluasi perilaku populasi di GUI (N1, N2, L1, M2–M4, E1–E4 butuh waktu lama; gunakan `hsl-eval`).
- Editor yang menambah ikatan/keluarga/pekerjaan untuk NPC buatan Lab (warga baru hidup sendiri dan membangun ikatan lewat simulasi); penghapusan NPC.
- Skenario dengan intervensi di tengah jalan (hanya parameter awal); grafik hasil skenario.
- Log berkas di disk; log hanya 300 panggilan terakhir di memori.
- Pengujian GUI baru di WebView2/Windows (CI belum menjalankan `lab_gui_test.js`; hanya diuji di Chromium Linux).
- Ekspor SDK menyertakan pustaka hanya bila ada di folder aplikasi; di dev server tanpa DLL hanya header/adapter/dokumen (diberi peringatan).

## Menjalankan uji GUI
`hsl-server --port 8787` lalu (Help Center: `node tools/help_gui_test.js`; panduan: `python3 tools/test_help.py`; bundel: `python3 tools/build_help.py`) `NODE_PATH=<playwright> node tools/lab_gui_test.js http://127.0.0.1:8787 [folder-tangkapan]`.

## Batas
Graf memangkas ke 24 simpul teratas menurut kekuatan ikatan; sisi lemah antar-tetangga disembunyikan agar terbaca. Panggilan `lab_evaluate` kecil (<1 detik). `scenario_run` dibatasi populasi × hari × seed ≤ 400000 dan memblokir API selama berjalan. Benchmark satu kali jalan di mesin ini, bukan rata-rata.

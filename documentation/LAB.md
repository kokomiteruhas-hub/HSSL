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

## Yang belum (Not implemented)
Manajemen proyek, pembuatan/penyuntingan NPC dan editor kepribadian per NPC, manajemen seed (selain isian seed), uji skenario, benchmark di GUI (Tahap 8), panel log/debug, impor/ekspor data dari GUI, ekspor paket SDK dari dalam aplikasi (gunakan `tools/package_sdk.py`), evaluasi perilaku populasi di GUI (N1, N2, L1, M2–M4, E1–E4 butuh waktu lama; gunakan `hsl-eval`), pengujian GUI baru di WebView2/Windows (CI belum memuat `lab_gui_test.js`).

## Menjalankan uji GUI
`hsl-server --port 8787` lalu `NODE_PATH=<playwright> node tools/lab_gui_test.js http://127.0.0.1:8787 [folder-tangkapan]`.

## Batas
Graf memangkas ke 24 simpul teratas menurut kekuatan ikatan; sisi lemah antar-tetangga disembunyikan agar terbaca. Panggilan `lab_evaluate` kecil (<1 detik).

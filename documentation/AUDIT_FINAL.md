# Audit akhir v6.1 (Tahap 9)

Tanggal: 2026-12-20. Cabang `hsl-tahap-2`. Label: Implemented, Built, Tested, Validated, Proposed, Not implemented. Implemented ≠ Tested ≠ Validated.

## 1. Determinisme lintas platform
| Bukti | Hasil |
|---|---|
| Tes `state_hash_is_unchanged_by_performance_work` (hash direkam di Linux, seed 7, 100 NPC, 20 hari) dijalankan di CI Windows (MSVC) pada run 50583199998 dan 50584085781 | LULUS di Windows: hasil identik bit-demi-bit Linux↔Windows |
| `api/tests/determinism.rs`: masyarakat 400 hari (lifecycle+politics), pemain+pendekatan, dialog+editor; hash direkam di Linux, dua kali jalan sama | LULUS di Windows (CI run 50586067342, commit 8a95e78, 3 tes, 22,6 dtk): hash tiga skenario identik dengan Linux |
| Optimasi Tahap 8 | hash sebelum/sesudah identik pada 100 dan 250 NPC, 20 hari |
Batas: Rust memakai libm platform untuk exp/ln/pow; kecocokan hanya dibuktikan untuk skenario di atas. macOS, ARM, Android: Not tested.

## 2. Regresi
`cargo test --release --offline`: 52 + 9 + 8 + 3 + 11 + 2 + lainnya, semua lolos di Linux. `hsl-eval --quick --seeds 4` sama dengan baseline Tahap 2 di setiap tahap (N1 0,59; N2 0,52; L1 0,54; M2 −0,15). Tes C ABI (23 pemeriksaan, 4 thread), paket SDK, cek simbol adapter, skema JSON, Python ctypes: lolos. Windows CI (tes, DLL, MSVC C ABI, installer, smoke GUI WebView2) sukses untuk commit Tahap 3b–9 (run terakhir 50586067342, 20m50s).

## 3. Simulasi jangka panjang (`hsl-soak`, Linux, satu kali jalan)
100 NPC, seed 3, siklus hidup + politik, 15 tahun (510 dtk). Integritas `ok` setiap tahun; tidak ada NaN; pemilu 60 kali; memori NPC stabil 9,0–9,4 ribu, fakta 12,1–12,4 ribu, aktivitas dibatasi 20.000, ikatan tumbuh melambat (6997→9838); ekspor akhir 46,5 MB.
Temuan jujur: populasi menyusut 101→86 (kelahiran 7, kematian 21 selama 15 tahun). Laju kelahiran/kematian kini dapat diatur (`config.demography`, DEMOGRAPHY.md); nilai standar adalah rancangan yang belum dikalibrasi; dunia kecil tidak berkelanjutan. Ini keterbatasan, bukan kegagalan integritas. Satu seed, satu konfigurasi: bukan bukti perilaku umum.

## 4. Evaluasi lintas-engine dan SDK
- Empat engine dipanggil terpisah lewat C ABI (ctypes dan C di Linux; MSVC C di Windows CI): Tested.
- Paket SDK modular (`tools/package_sdk.py`, op `sdk_export`): Tested di Linux; hash tiap berkas diverifikasi. Paket belum diuji di Windows CI.
- Godot .NET: Tested di CI Linux+Windows. GDExtension native (Rust): Implemented, Tested dengan Godot palsu di Linux; uji Godot sungguhan menunggu CI (GODOT.md). Adapter Unity, Unreal: Implemented (ditulis); hanya cek simbol terhadap header. **Tidak dikompilasi, tidak diuji di mesin mana pun** (tidak ada dotnet/Unity/Godot/Unreal di lingkungan ini).
- Paket Android (APK/.so) dan macOS: **Not implemented** (tanpa NDK/macOS di lingkungan ini). Tidak ada klaim.

## 5. Audit kode dan dokumen
- Pencarian TODO/FIXME/dummy/mock/placeholder/unimplemented pada kode: tidak ada sisa (kata "placeholder" hanya fitur templat dialog).
- Aturan "Zero Dummy Simulation": keputusan NPC dilacak ke jejak (`traces`) dan sumber aktivitas; Integrity Checker memeriksa asal-usul pengetahuan, uang, kerabat; hasil acak berasal dari RNG berbenih. Tidak ada keluaran skrip.
- STATUS.md dikoreksi: sebelumnya masih menyebut "tanpa kelahiran/pemain/grafik" dan "determinisme belum diuji". Tabel performa diukur ulang.
- Referensi ilmiah: belum ada yang ditambah di Tahap 3–9 selain yang tercatat di `documentation/research/` (level baca: abstrak/ringkasan halaman). Tidak ada referensi dikarang.

## 6. Daftar status fitur
| Fitur | Status |
|---|---|
| Empat engine, C ABI | Implemented, Tested (Linux, Windows MSVC) |
| Simulation Core, persistensi, migrasi v1→v5 | Implemented, Tested (Linux; Windows lewat cargo test) |
| Player, reputasi, pasangan/nikah, pendekatan NPC | Implemented, Tested (Linux) |
| Siklus hidup, politik desa | Implemented, Tested (Linux); nilai belum Validated |
| Dialog & Narasi (runtime) | Implemented, Tested (Linux) |
| HSS Lab (13 menu), API, server dev | Implemented; Tested di Chromium Linux; aplikasi Tauri Built dan smoke-test WebView2 di CI untuk menu lama |
| Performa (Tahap 8) | Implemented, Tested; 1000 NPC ±0,84 dtk/hari-sim |
| Windows installer | Built dan smoke-tested di CI (belum di PC pengguna) |
| Adapter Godot .NET | Tested (CI Linux dan Windows, Godot 4.4.1) |
| GDExtension Godot (HslSim, HslEngine; Rust) | Implemented; Tested dengan Godot palsu (Linux); Godot sungguhan menunggu CI |
| Adapter Unity/Unreal | Implemented, belum diuji (ditunda) |
| Android `libhsl_api.so` | Built (belum dijalankan di perangkat); APK Not implemented |
| macOS | di luar cakupan |
| Evaluasi ilmiah | Lulus kriteria dengan peringatan; belum Validated |

## 7. Risiko terbuka
Lisensi belum ditetapkan (repo publik tanpa LICENSE). Kalibrasi demografi. Tidak ada uji menu Lab baru di WebView2. Determinisme di platform lain. Jejak keputusan membuat simpanan besar (±35 KB/NPC).

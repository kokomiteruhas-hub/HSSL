# Changelog

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/). Proyek masih prototipe 0.x.

## [Belum dirilis]

Bagian dibedakan: **Engine** (empat engine: NPC, Love, Moral, Random Event), **Simulasi dan modul**
(`core/simulation`, ekonomi, karier, dst.), **Aplikasi** (GUI, desktop Tauri, API, CLI, server, adapter),
dan **Alat dan dokumentasi**. Perubahan perilaku berlaku pada seed yang sama dibanding 0.1.0.

### Perbaikan: User Guide HSS Lab disusun ulang dari UI aktual
- **Dokumentasi:** panduan pengguna kini mengikuti nama menu, tombol, dan pengaturan yang benar-benar ada di HSS Lab. Halaman baru: Mengenal tampilan (14), Dunia dan waktu (22), Mengamati (23), Pemain dan editor (24), Uji dan narasi (25), Mengatasi masalah (27). Tutorial (13) kini murni lewat UI; perintah developer dipindah ke "Contoh perintah" (26). Instalasi, narasi, simulasi, simpan/muat, dan ekspor SDK/engine dirapikan.
- **Koreksi isi:** satu tahun bawaan 360 hari (sebelumnya tertulis 30); kecepatan di UI 1/4/12/48/120 jam per detik (sebelumnya tertulis 1-240).
- **Uji:** `tools/guide_flow_test.js` mengikuti tutorial di UI nyata (Playwright); uji Help diperbarui. Perilaku simulasi dan fitur aplikasi tidak diubah.

### Fitur: Serah-terima engine mentah untuk RPG Creator
- **Aplikasi/alat:** `tools/package_handoff.py` menyusun zip serah-terima dari hasil ekspor engine mentah: keempat engine (npc, love, moral, events), jembatan `hsl_gdext_engines`, `godot_project/`, dokumen, dan panduan. Menolak membuat zip bila ada engine hilang, peringatan di MANIFEST, atau SHA-256 tidak cocok (`--allow-partial` untuk sebagian). Diuji lokal di Linux; belum diuji di dalam RPG Creator.
- **Panduan:** halaman baru "Memakai engine mentah di RPG Creator" (pola `HssBrain.gd`, daftar status yang harus disimpan).
- **Engine/contoh:** contoh Godot engine mentah kini juga menjalankan `moral.evaluate` dan 99 langkah `events.step` (diverifikasi di CI gdext).
- **Uji:** smoke Windows kini memanggil `engine_export` lewat aplikasi terpasang dan memastikan jembatan Godot ikut di `lib/` dan `godot_project/bin/`.

### Perbaikan: pustaka tidak ikut ekspor
**Aplikasi**
- Penyebab: installer Windows tidak menyertakan DLL (inti terhubung statis ke exe), sehingga `sdk_export` dan `engine_export` tidak menemukan pustaka. Perbaikan: installer kini menyertakan `hsl_api`, `hsl_npc`, `hsl_love`, `hsl_moral`, `hsl_events` (`.dll` dan `.dll.lib`) di folder `lib` aplikasi; pencarian pustaka kini memeriksa folder exe, `resources`, dan `lib`. `tools/windows_smoke.ps1` memeriksa pustaka ikut terpasang. Belum terverifikasi sampai CI Windows berjalan.

### Fitur: Dua proyek contoh Godot dari hasil ekspor
**Alat dan dokumentasi**
- `tools/make_godot_examples.py` membuat `godot-contoh-sdk` (dari `package_sdk.py`, kelas `HslSim`) dan `godot-contoh-engine` (dari `export_engine.py all`, empat engine mentah, termasuk alur NPC dan Love). `gdext.yml` menjalankan keduanya di Godot headless (selftest, dan UI demo SDK selama 120 frame) lalu mengunggahnya sebagai artifact `godot-contoh-linux` dan `godot-contoh-windows`. Lolos di Linux dan Windows, Godot 4.4.1 dan 4.8 (run 50941591870).

### Fitur: SDK dan engine mentah langsung bisa dipakai di Godot 4 standar
**Engine / pustaka**
- `hsl_api` kini mengekspor `hsl_gdext_init` (kelas `HslSim`), port Rust dari `hsl_gdext.c`; tanpa crate eksternal, `catch_unwind` di setiap titik masuk. Ekspor `hsl_*` yang ada tidak berubah.
- Crate baru `hsl-gdext-engines` (`hsl_gdext_engines`, kelas `HslEngine`: `npc/love/moral/events`) yang memuat `hsl_<engine>` saat dipakai; engine yang tidak diekspor memberi galat JSON "tidak disertakan dalam paket ini".
- Lem bersama `core/shared/src/gdext.rs` dan anfitrion palsu `gdext_mock.rs` untuk uji.
**Aplikasi**
- `sdk_export` dan `engine_export` menulis `godot_project/` siap pakai (+ `bin/` berisi pustaka yang ditemukan); peringatan bila pustaka tidak ada. `HSL_LIB_DIR` menambah folder pencarian pustaka. Installer Windows menyertakan `hsl_gdext_engines.dll`.
**Alat dan dokumentasi**
- `tools/package_sdk.py` dan `tools/export_engine.py` menyertakan `godot_project/`; template di `adapters/godot/project_template` dan `engine_template`. `.github/workflows/gdext.yml` tidak lagi mengompilasi C dan menjalankan hasil ekspor di Godot headless (`tools/godot_ci.py`); `examples/godot_demo` pindah menjadi template.
- Status: Tested di CI Linux dan Windows, Godot 4.4.1 dan 4.8 (run 50939411078), termasuk menjalankan hasil `package_sdk.py`, `sdk_export`, `engine_export`, dan `export_engine.py` apa adanya. Temuan CI: angka JSON Godot berupa float, id harus di-int-kan (demo diperbaiki).

### Fitur: Proyek contoh Godot
**Alat dan dokumentasi**
- `examples/godot_demo/`: proyek Godot 4 (GDScript + GDExtension) dengan UI, skrip bangun Linux/Windows, mode `--selftest`; langkah uji ditambahkan ke workflow `gdext`.

### Fitur: Ekspor engine mentah dan tutorial ekspor
**Aplikasi**
- Op baru `engine_export` (tanpa dunia): menulis `exports/<nama>` berisi sumber engine terpilih (workspace Cargo mandiri), pustaka terbangun bila ada, header, dokumen, `README.txt`, dan `MANIFEST.json` (SHA-256). Kartu "Ekspor engine mentah" di menu Project HSS Lab. `sdk_export` kini menyertakan lebih banyak berkas adapter Godot dan dokumen.
**Alat dan dokumentasi**
- Halaman panduan baru "Ekspor SDK dan engine mentah" (tutorial, struktur hasil, batasan). Tes `api/tests/engine_export.rs` mengekspor lalu membangun hasilnya secara mandiri (offline).

### Fitur: Demografi yang dapat diatur
**Simulasi dan modul**
- `config.demography`: peluang lahir menurut jumlah anak dan usia ibu, jarak kelahiran, syarat uang, kematian Gompertz, kematian bayi. Preset `standar` (nilai lama, hasil dan hash identik; tidak ditulis ke JSON sehingga tidak ada migrasi skema), `stabil`, `tumbuh`, `menua`, `indonesia` (kurva usia UN WPP 2024, TFR dan kematian bayi BPS SUPAS 2025, harapan hidup World Bank 2024; batasan di DEMOGRAPHY.md).
- `population` melaporkan preset, kelahiran diharapkan, dan TFR proyeksi.

**Aplikasi**
- World Configuration: pilihan preset dan angka kustom.

**Engine**
- Tidak ada perubahan pada empat engine. Op baru `demography_presets`; `create` menerima `demography`.

**Alat dan dokumentasi**
- `hsl-demo` (kalibrasi), `api/tests/demography.rs` (7 tes), `documentation/DEMOGRAPHY.md` (sumber, pengukuran, temuan: tidak ada preset yang menahan populasi 25 tahun).

### Perbaikan UI dan Help Center
**Simulasi dan modul**
- Tidak ada perubahan perilaku simulasi atau engine.

**Aplikasi**
- Pemain otomatis (menu Player): menjawab pendekatan NPC, pindah ke tempat ramai, berinteraksi sesuai keakraban; laporan kegiatan berbahasa biasa. Halaman Player tidak lagi digambar ulang tiap 1,5 detik (formulir tetap utuh); kendali manual dilipat.
- Laporan terbaca: data bersarang tampil sebagai tabel berlabel, bukan JSON mentah (reputasi, demografi, pemilu, Narrative Lab).
- Dashboard: hidup, meninggal, lahir, pasangan menikah, berpasangan, lajang, anak, pernikahan/putus tercatat, kejadian hidup terbaru.
- Menu baru Engine Progress: Love, Moral, Random Event, dan NPC Engine.
- Help Center (menu Help / F1): User Guide dalam aplikasi, daftar isi, pencarian, tautan antartopik, info versi, offline (dibundel).

**Engine**
- API baca-saja baru: `society_stats`, `engines`; op `player_auto` (hanya memakai API pemain yang ada). `hsl-server` menyajikan `/help-data.js`.

**Alat dan dokumentasi**
- `documentation/guide/` (17 halaman), `tools/build_help.py`, `tools/test_help.py` (contoh kode dijalankan/dikompilasi, tautan, op, versi), `tools/help_gui_test.js` (Playwright, offline).
- SDK.md/INTEGRATION.md: status usang dikoreksi.

### Fitur: Adapter Godot
**Aplikasi**
- Adapter Godot .NET dibagi: `HslNode.cs`, `HslSmokeNode.cs`, `hsl_client.gd`; diuji di CI Linux dan Windows (`godot.yml`, Godot 4.4.1 mono).
- GDExtension native dalam C (`adapters/godot/gdextension`), kelas `HslSim`, untuk GDScript murni tanpa .NET; diuji di CI Linux (gcc) dan Windows (MSVC) (`gdext.yml`).
- `portable.yml`: membangun `libhsl_api.so` untuk Android (aarch64, x86_64); belum dijalankan di perangkat.

**Alat dan dokumentasi**
- `tests/godot/`, `tests/godot_native/`; `documentation/GODOT.md` berisi bukti CI.

### Fitur: Validasi akhir (Tahap 9)
Lihat [documentation/AUDIT_FINAL.md](documentation/AUDIT_FINAL.md). Tidak ada perubahan perilaku simulasi.
- Simulasi dan modul: tidak ada perubahan.
- Alat dan dokumentasi: `api/tests/determinism.rs` (3 skenario berhash untuk determinisme lintas-platform); `hsl-soak` (simulasi jangka panjang dengan cek integritas tahunan); STATUS.md dikoreksi dan tabel performa diukur ulang; AUDIT_FINAL.md.

### Fitur: Performa (Tahap 8)
Lihat [documentation/PERFORMANCE.md](documentation/PERFORMANCE.md). Hasil simulasi tidak berubah (hash keadaan identik, baseline hsl-eval identik).
- Engine: `decide` (NPC) tidak lagi membangun peta komponen untuk kandidat di luar 5 teratas; trait `Cand` + `decide_with` memungkinkan host memakai kandidat ringan tanpa alokasi. `Candidate`, keluaran, ABI, dan trace tidak berubah; hasil identik bit-demi-bit.
- Simulasi dan modul: `Bonds` dengan indeks pasangan O(1); skor `social_targets` dihitung sekali; serializer/pengurai JSON lebih cepat. `Lite` menggantikan `Candidate` di dalam simulasi; `Families::spouse` dan `Careers::vacancy` lebih murah. Simulasi ±55–64% lebih cepat (1000 NPC: ±1,9 → ±0,84 dtk per hari-simulasi, sekali ukur).
- Alat dan dokumentasi: `hsl-bench`; tes `bonds.rs` dan penjaga hash keadaan.

### Fitur: HSS Lab (Tahap 7)
Lihat [documentation/LAB.md](documentation/LAB.md). Empat engine dan perilaku simulasi tidak diubah.
- Aplikasi: Relationship Explorer kini punya graf visual (SVG, klik simpul untuk memusatkan); empat menu baru (Player, Society, Narrative Lab, Evaluation & SDK) di samping sembilan menu lama yang dipertahankan; World Configuration memuat opsi siklus hidup/politik/hari per tahun.
- Aplikasi (API): op baru `graph`, `lab_evaluate`, `sdk_info`, `dialogue_example`, `slots`, `slot_delete`, `npc_create`, `npc_edit`, `seed_check`, `scenario_run`, `benchmark`, `api_log`, `sdk_export`. Menu GUI baru: Project, NPC Editor, Scenarios & Seeds, Logs.
- Simulasi dan modul: `core/simulation/src/editor.rs` (buat/sunting NPC, tercatat sebagai aktivitas `lab_edit`); tanpa perubahan perilaku untuk dunia yang tidak disunting.
- Alat dan dokumentasi: `hsl_api::lab::engine_checks` dipakai bersama oleh `hsl-eval` dan Lab (tanpa duplikasi); `tools/lab_gui_test.js`; tes `api/tests/lab.rs`.

### Fitur: Narrative & Dialogue Runtime (Tahap 6)
Lihat [documentation/DIALOGUE.md](documentation/DIALOGUE.md). Modul pendukung baru `hsl-dialogue`; empat engine tidak diubah dan simulasi tidak berubah perilaku (ucapan hanya dicatat sebagai riwayat).

### Fitur: Siklus hidup dan institusi (Tahap 5)
Lihat [documentation/SOCIETY.md](documentation/SOCIETY.md). Opsional dan mati secara default; dunia lama tidak berubah (diukur: N1 0,59, N2 0,52, L1 0,54, M2 −0,15 sama). Empat engine tidak diubah.

### Fitur: Player dan Reputasi (Tahap 3)
Lihat [documentation/PLAYER.md](documentation/PLAYER.md). Perilaku NPC tanpa pemain tidak berubah (diukur: N1, N2, L1, M2 sama).

### Fitur: SDK dan adapter (Tahap 4, sebagian)
Lihat [documentation/SDK.md](documentation/SDK.md). Empat engine dan simulasi tidak diubah; adapter mesin game belum diuji (tidak ada Unity/Godot/Unreal/.NET di lingkungan kerja).

### Fitur: Player 3b — NPC memulai interaksi, pasangan/keluarga, event dunia
Lihat PLAYER.md. Ini lapisan Simulasi (orkestrator `core/simulation`), bukan perubahan empat engine. Dunia tanpa pemain tidak berubah (diukur: N1 0,59, N2 0,52, L1 0,54, M2 −0,15 sama).

### Simulasi dan modul (Tahap 6)
- Ditambahkan: crate `modules/dialogue_runtime` (evaluasi syarat all/any/not, kekhususan, prioritas, percabangan, flag milik game, once/cooldown/jendela anti-pengulangan, undian berbobot deterministik, validasi statis, penjelasan seleksi); `World::dialogue_context` (emosi, kebutuhan, kepribadian, nilai, hubungan, memori, pengetahuan, reputasi, waktu, dunia), `World.dialogue_log`.
- Diubah: `schema_version` 4 → 5 dengan migrasi v4→v5 (riwayat dialog kosong); `Value` kini punya `Default` (Null).
- Integrity Checker: `dialogue_ref`, `dialogue_cap`.
- Temuan selama uji: baris paling spesifik diulang 40 kali berturut-turut; ditambah jendela anti-pengulangan lunak (hingga 3 ucapan, dipersempit ke jumlah kandidat − 1).
- Tes baru: 11 (runtime) + 8 (integrasi: impor/validasi, konteks cocok dengan keadaan nyata, emosi/hubungan/memori/pengetahuan/reputasi, pemain sebagai lawan bicara, anti-pengulangan dan percabangan, determinisme dan tidak mengubah dunia, migrasi, cakupan).

### Simulasi dan modul (Tahap 5)
- Ditambahkan: `config.lifecycle` (usia dari tanggal lahir, kematian Gompertz menurut usia, kelahiran pasangan menikah, anak < 18 tanpa keputusan, pewarisan sifat 50%, warisan harta), `config.politics` (pencalonan, kampanye lewat pertemuan nyata, pemilu kepala desa tiap 90 hari, kebijakan pajak/bantuan yang dipakai ekonomi, norma bergeser mengikuti nilai warga), `config.year_days`.
- Diubah: pajak dan bantuan sosial sekarang hanya untuk dewasa dan membaca kebijakan berlaku (nilai awal sama dengan konstanta lama); norma berjalan disimpan di `World.norms` (awal = `config.norms`); `schema_version` 3 → 4 dengan migrasi v3→v4 (tanggal lahir NPC dari usia, config baru bernilai mati, politik awal).
- Ditambahkan: keinginan berkeluarga pada keputusan NPC (bonus +0,35 `ask_partner`/`propose` untuk pasangan yang dapat beranak, hanya saat `lifecycle`); diukur 150 NPC/10 tahun: 15 lahir vs 12 mati. Tes `family_desire_*`.
- Diperbaiki (selama uji): saudara kandung baru tidak punya ikatan (ditangkap Integrity Checker `desync_kin`); memori pemilih tentang dirinya sendiri; fase politik awal kosong.
- Integrity Checker: `age_born`, `child_state`, `birth_kin`, `birth_count`, `death_count`, `npc_account`, `policy_range`, `politics_off`, `head_ref`, `politics_phase`, `candidate_ref`, `election_tally`, `head_winner`.
- Tes baru (13): siklus hidup mati secara default, usia/kelahiran/anak/kematian konsisten 20 tahun, kemiripan sifat anak-orang tua, warisan ke pasangan, determinisme dan simpan/muat (siklus hidup dan politik), migrasi v3→v4, pemilu dengan kampanye dan suara, pemilu kedua dengan petahana, kebijakan mengubah kas negara, norma menurut generasi, tanpa politik tidak ada pemilu.

### Engine

#### NPC Engine
- Diubah: emosi negatif pudar dengan laju berbeda; sedih paling lambat (pengali 0,6), marah dan takut 1,5.
- Diubah: retensi memori hiperbolik dalam akar waktu, 1/(1+√(usia/H)) (Rubin & Wenzel 1996); kurva lebih curam di awal.
- Diubah: keputusan memakai keadaan sesaat (sifat ± simpangan ±0,3 yang berganti tiap 4 jam; Fleeson & Gallagher 2009); variasi keputusan ±0,18.
- Diubah: kebutuhan sosial hampir tidak bergantung ekstraversi (0,022+0,006×E); tujuan "friendship" dimiliki semua NPC.

#### Love Engine
- Diubah: duka pulih dengan laju yang bergantung neurotisisme pemilik ikatan (`decay_with`).
- Diubah: "teman" mensyaratkan familiarity ≥ 0,5; kenaikan familiarity per interaksi diperkecil (sekitar seperempat), peluruhannya 0,8% → 0,2% per hari.
- Ditambahkan: op API `decay` menerima `temperament` (opsional; tanpa itu perilaku lama dengan neurotisisme 0,5 berlaku).

#### Moral Engine
- Tidak ada perubahan pada engine. Pemain dinilai lewat `evaluate` yang sudah ada dengan nilai netral.

#### Random Event Engine
- Tidak ada perubahan.

### Simulasi dan modul
- Ditambahkan: Player sebagai entitas kelas satu (`World.players`, `player_log`), respons NPC bebas menerima/menolak/netral, saksi dan pengetahuan bersumber `player:N`.
- Ditambahkan: Reputation System (label berbukti, sumber, dan perspektif society/npc/group), berlaku untuk NPC dan pemain.
- Ditambahkan: Integrity Checker baru: sinkronisasi Player/NPC, asal pengetahuan tentang pemain, bukti reputasi; rujukan kini boleh ke pemain.
- Diubah: `schema_version` 1 → 2 dengan migrasi v1→v2 (menambah `players`, `player_log`, `next_player_action`).
- Ditambahkan (3b): Approach (NPC memulai interaksi ke pemain; jenis chat/flirt/ask_help/argue/thank/breakup, kedaluwarsa 12 jam), aksi pemain `propose`, `marry`, `breakup`, kerabat pemain saat pembuatan, event dunia pemain (`player_scandal`, `player_confrontation`, `player_acclaim`).
- Diubah (3b): `schema_version` 2 → 3 dengan migrasi v2→v3 (menambah `approaches`, `next_approach`); Integrity Checker memeriksa pasangan tunggal pemain, rujukan Approach, dan asal pengetahuan (`approach:N`, `event:N`, `init`, `read`).
- Diperbaiki (3b): NPC yang pasangannya pemain tidak lagi memicu cek cemburu pada entitas bukan-NPC.
- Diperbaiki: uang menumpuk di usaha sehingga sebagian besar warga miskin pada hari ke-30. Kini 20% kelebihan kas usaha dibagi tiap hari ke pekerja (separuh) dan kas negara (separuh).
- Diubah: `employment_rate` menentukan kapasitas lapangan kerja, bukan hanya keadaan awal.
- Diubah: bobot ekstraversi pada obrolan, gosip, posting, dan gabung kelompok diperkecil.
- Diubah: pelanggaran lebih menarik bagi NPC muda (Moffitt 1993; Gerlach dkk. 2019), bonus 0,3 untuk curi/hina dan 0,15 untuk bertengkar pada usia 19, nol pada 50+.
- Diubah: afeksi per obrolan bergerak menuju tingkat kesukaan sendiri dan kimia lebih terarah, sehingga persahabatan kurang simetris.
- Diubah: kenaikan afeksi per obrolan menjadi (kesukaan−0,38)×4 × sisa ruang.

### Aplikasi
- Ditambahkan (Tahap 6): op API `dialogue_validate`, `dialogue_import`, `dialogue_libraries`, `dialogue_context`, `dialogue_say`, `dialogue_choose`, `dialogue_explain`, `dialogue_history`, `dialogue_test`; skema `dialogue.schema.json`; contoh `examples/dialogue/village.json`; skema JSON versi 5; wrapper dialog C# (belum dikompilasi).
- Ditambahkan (Tahap 5): op API `population`, `politics`, `elections`; parameter `lifecycle`, `politics`, `year_days` pada `create`; skema JSON versi 4.
- Ditambahkan (3b): op API `player_inbox`, `player_respond`, parameter `kin` pada `player_create`; skema JSON versi 3.
- Ditambahkan: op API `players`, `player_create`, `player_move`, `player_act`, `player`, `reputation`; `hsl-cli --demo-player`; skema JSON versi 2. GUI belum memiliki tampilan pemain (Tahap 7).
- Tidak ada perubahan pada GUI, aplikasi desktop, `hsl-cli`, `hsl-server`, adapter, dan skema. Satu-satunya perubahan antarmuka: op `decay` Love Engine (di atas).
- Kompatibilitas: `schema_version` 5. Simpanan v1 sampai v4 dimigrasi otomatis. Kapasitas kerja tersimpan tidak berubah dan lanjutannya memakai aturan baru.
- Build Windows: belum dijalankan untuk perubahan putaran 3 (ditunda atas permintaan pemilik proyek).

- Ditambahkan (Tahap 4): fungsi C ABI `hsl_abi_version`, op API `version`; adapter C# kini thread-safe, memuat `AbiVersion`, `CallOrThrow`, dan `SmokeTest`; uji asap Unity, Godot .NET, dan Unreal (`SelfTest`); Godot `Call_` diganti `CallJson`.

### Alat dan dokumentasi
- Ditambahkan (Tahap 4): `tools/package_sdk.py` (paket SDK modular), `tools/test_sdk_package.py`, `tools/check_adapters.py`, `tests/cabi/` (uji C ABI 23 pemeriksaan), `documentation/SDK.md`.
- Ditambahkan: alat evaluasi perilaku `hsl-eval` (`--seeds`, `--from`, `--quick`).
- Ditambahkan: riset empat engine, kriteria, dan hasil di `documentation/research/`.
- Ditambahkan: sembilan tes Player/Reputasi/migrasi dan enam tes regresi perilaku. Rincian enam tes perilaku: (urutan pudar emosi, pemulihan duka, syarat waktu berteman, perputaran uang, bentuk pelupaan, variasi keadaan sesaat).
- Ditambahkan: CHANGELOG, MODEL, PENGEMBANGAN, ROADMAP; STATUS, README, ARSITEKTUR, API diperbarui.
- Diubah: ukuran E4 diganti ukuran sebab-akibat langsung (alasan di research/HASIL.md).

### Hasil ukur
`hsl-eval`: 9 lulus / 7 gagal pada 0.1.0; 12 / 4 setelah putaran 2; putaran 3: semua kriteria lulus pada seed 1-10 dan 11-20 dengan peringatan (konstanta disetel menuju kriteria; bukan validasi). Rincian di research/HASIL.md.

## [0.1.0] - 2026-12-17

### Engine
- Empat engine independen (NPC, Love, Moral, Random Event) dalam Rust, masing-masing dengan C ABI.

### Simulasi dan modul
- Modul keluarga, media sosial, ekonomi, karier, kelompok sosial; Integrity Checker; simpan/muat JSON dengan versi skema dan migrasi.

### Aplikasi
- API JSON, `hsl-cli`, `hsl-server`, GUI 9 menu, aplikasi desktop Tauri.
- Adapter generic C/C++, Unity, Godot .NET, Unreal (belum diuji di mesin game).
- Alur build Windows (GitHub Actions): tes, DLL, installer, uji aplikasi.

# Changelog

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/). Proyek masih prototipe 0.x.

## [Belum dirilis]

Bagian dibedakan: **Engine** (empat engine: NPC, Love, Moral, Random Event), **Simulasi dan modul**
(`core/simulation`, ekonomi, karier, dst.), **Aplikasi** (GUI, desktop Tauri, API, CLI, server, adapter),
dan **Alat dan dokumentasi**. Perubahan perilaku berlaku pada seed yang sama dibanding 0.1.0.

### Fitur: Player dan Reputasi (Tahap 3)
Lihat [documentation/PLAYER.md](documentation/PLAYER.md). Perilaku NPC tanpa pemain tidak berubah (diukur: N1, N2, L1, M2 sama).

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
- Diperbaiki: uang menumpuk di usaha sehingga sebagian besar warga miskin pada hari ke-30. Kini 20% kelebihan kas usaha dibagi tiap hari ke pekerja (separuh) dan kas negara (separuh).
- Diubah: `employment_rate` menentukan kapasitas lapangan kerja, bukan hanya keadaan awal.
- Diubah: bobot ekstraversi pada obrolan, gosip, posting, dan gabung kelompok diperkecil.
- Diubah: pelanggaran lebih menarik bagi NPC muda (Moffitt 1993; Gerlach dkk. 2019), bonus 0,3 untuk curi/hina dan 0,15 untuk bertengkar pada usia 19, nol pada 50+.
- Diubah: afeksi per obrolan bergerak menuju tingkat kesukaan sendiri dan kimia lebih terarah, sehingga persahabatan kurang simetris.
- Diubah: kenaikan afeksi per obrolan menjadi (kesukaan−0,38)×4 × sisa ruang.

### Aplikasi
- Ditambahkan: op API `players`, `player_create`, `player_move`, `player_act`, `player`, `reputation`; `hsl-cli --demo-player`; skema JSON versi 2. GUI belum memiliki tampilan pemain (Tahap 7).
- Tidak ada perubahan pada GUI, aplikasi desktop, `hsl-cli`, `hsl-server`, adapter, dan skema. Satu-satunya perubahan antarmuka: op `decay` Love Engine (di atas).
- Kompatibilitas: `schema_version` 2. Simpanan v1 dimigrasi otomatis (tanpa pemain). Kapasitas kerja tersimpan tidak berubah dan lanjutannya memakai aturan baru.
- Build Windows: belum dijalankan untuk perubahan putaran 3 (ditunda atas permintaan pemilik proyek).

### Alat dan dokumentasi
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

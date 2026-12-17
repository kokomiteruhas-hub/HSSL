# Changelog

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/). Proyek masih prototipe 0.x.

## [Belum dirilis]

### Ditambahkan
- Alat evaluasi perilaku `hsl-eval` (opsi `--seeds`, `--from`).
- Riset empat engine, kriteria evaluasi, dan hasil pengukuran di `documentation/research/`.
- Empat tes regresi: urutan pudar emosi, pemulihan duka, syarat waktu berteman, perputaran uang.
- Dokumen: CHANGELOG, PENGEMBANGAN, MODEL, ROADMAP.
- API Love Engine: op `decay` menerima `temperament` (opsional).

### Diubah (perilaku simulasi berbeda dari 0.1.0 pada seed yang sama)
- Emosi negatif pudar dengan laju berbeda: sedih paling lambat; marah dan takut paling cepat.
- Duka pulih dengan laju yang bergantung neurotisisme pemilik ikatan.
- "Teman" kini mensyaratkan familiarity ≥ 0,5. Kenaikan familiarity per interaksi diperkecil (sekitar seperempat),
  peluruhannya dari 0,8% menjadi 0,2% per hari.
- Ekonomi: tiap hari 20% kelebihan kas usaha dibagi ke pekerja (separuh) dan kas negara (separuh).
- `employment_rate` kini menentukan kapasitas lapangan kerja, bukan hanya keadaan awal.

### Diperbaiki
- Uang menumpuk di usaha sehingga sebagian besar warga miskin pada hari ke-30.

### Hasil ukur
`hsl-eval`: dari 9 lulus / 7 gagal menjadi 12 / 4 (N1, N4, L1, M2 masih gagal).

### Kompatibilitas
- `schema_version` tetap 1. Simpanan lama bisa dimuat, tetapi kapasitas kerja tersimpan tidak berubah
  dan hasil lanjutannya memakai aturan baru.

## [0.1.0] - 2026-12-17

### Ditambahkan
- Empat engine independen (NPC, Love, Moral, Random Event) dalam Rust, masing-masing dengan C ABI.
- Modul keluarga, media sosial, ekonomi, karier, kelompok sosial; Integrity Checker.
- Simpan/muat JSON dengan versi skema dan migrasi.
- API JSON, `hsl-cli`, `hsl-server`, GUI 9 menu, aplikasi desktop Tauri.
- Adapter generic C/C++, Unity, Godot .NET, Unreal (belum diuji di mesin game).
- Alur build Windows (GitHub Actions): tes, DLL, installer, uji aplikasi.

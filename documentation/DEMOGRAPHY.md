# Demografi: kelahiran dan kematian yang dapat diatur

Berlaku hanya bila `lifecycle` aktif. Parameter ada di `config.demography` (`core/simulation/src/demography.rs`). Bila tidak ditulis, dipakai preset `standar` = nilai yang sebelumnya tertanam di kode; dunia dan simpanan lama tidak berubah (field tidak ditulis ke JSON bila sama dengan standar, jadi tidak perlu migrasi skema).

## Parameter
| Field | Arti | Rentang |
|---|---|---|
| `preset` | nama preset asal; `kustom` bila ada angka yang diubah | – |
| `birth_rates` | peluang lahir per tahun untuk pasangan dengan 0, 1, 2, 3+ anak (4 angka) | 0..1 |
| `birth_age_curve` | pengali menurut usia ibu: 18-24, 25-29, 30-34, 35-39, 40-42 (5 angka) | 0..5 |
| `birth_gap_years` | jarak minimal antar kelahiran | 0..5 |
| `mortality_base`, `mortality_slope` | risiko kematian tahunan = base · e^(slope · usia), dikali faktor kesehatan (1 sampai 3) | 0..0,01; 0,01..0,3 |
| `infant_mortality` | tambahan risiko kematian tahunan pada usia 0 | 0..0,5 |
| `birth_min_money` | uang gabungan minimal pasangan agar boleh punya anak (bawaan 80; 0 = tanpa syarat ekonomi) | 0..100000 |

Syarat kelahiran yang tetap (tidak diatur parameter): ibu 18-42 tahun, menikah dengan pria dewasa yang hidup, rumah tangga punya uang ≥ `birth_min_money`, maksimal 3 anak per ibu untuk keinginan memiliki anak.

## Memakai
- Nama preset: `"demography":"indonesia"` di `config` op `create`.
- Objek sebagian: `"demography":{"preset":"stabil","birth_gap_years":1.0}`; field yang tidak ditulis diambil dari preset (bawaan `standar`). Field tak dikenal atau angka di luar rentang ditolak.
- `demography_presets` mengembalikan semua preset beserta harapan hidup yang diimplikasikan modelnya.
- GUI: World Configuration → Demografi.
- `population` melaporkan `demography_preset`, `expected_births_per_year`, dan `projected_tfr` (proyeksi dari keadaan sekarang).

## Preset
| Preset | Isi | Asal angka |
|---|---|---|
| `standar` | nilai lama | rancangan Tahap 5, tidak dikalibrasi |
| `stabil`, `tumbuh`, `menua` | peluang lahir standar dikali sekitar 2,5 / 3,5 / 1,5 | **disetel dengan pengukuran simulasi**, bukan data dunia nyata |
| `indonesia` | kurva usia, TFR, kematian bayi, harapan hidup dari sumber di bawah | data publik, dengan batasan di bawah |

### Sumber untuk preset `indonesia`
- Kelahiran per 1.000 perempuan menurut usia ibu, Indonesia (UN World Population Prospects 2024, medium variant, seperti ditampilkan populationpyramid.net; angka yang tersedia untuk saya adalah tabel proyeksi tahun 2057): 15-19 10,1; 20-24 62,4; 25-29 124,8; 30-34 98,9; 35-39 52,5; 40-44 12,5. **Hanya bentuk kurva yang dipakai** (dirata-ratakan ke kelompok model dan dinormalkan), bukan levelnya.
- TFR 2,13 dan angka kematian bayi 14,12 per 1.000: BPS-Statistics Indonesia, Survei Penduduk Antar Sensus (SUPAS) 2025, siaran pers 5 Mei 2026.
- Harapan hidup saat lahir 71,288 tahun (2024): World Bank, World Development Indicators, via FRED (seri SPDYNLE00INIDN).

### Batasan jujur
- Kematian dimodelkan dengan **satu kurva Gompertz** yang `mortality_base`-nya dicari agar harapan hidup model sekitar 71 tahun (pada kesehatan 0,95) ditambah kematian bayi. **Bukan tabel kematian per usia**: kematian anak, remaja, dan lansia tidak dicocokkan satu per satu. Data tabel kematian per usia tidak berhasil saya peroleh dari sumber yang dapat dibuka.
- Kurva kelahiran memakai tabel proyeksi UN untuk tahun 2057, bukan tahun sekarang; bentuknya (puncak usia 25-34) stabil antar tahun, tetapi levelnya tidak dipakai.
- Preset hanya meniru **TFR, bentuk usia kelahiran, kematian bayi, dan harapan hidup**. Struktur umur awal dunia, perkawinan, migrasi, dan ukuran keluarga tidak disamakan dengan Indonesia: populasi awal dunia adalah warga dewasa dengan usia yang dibangkitkan simulasi.
- Dunia 100-400 NPC kecil: kelahiran/kematian per tahun hanya hitungan satuan sehingga hasil satu run fluktuatif. Pakai `projected_tfr` atau beberapa seed.

## Pengukuran (run nyata, alat `hsl-demo`)
Perintah: `target/release/hsl-demo --population 150 --years 25 --year-days 60 --demography <preset>` (seed 1; satu run per preset, jadi fluktuatif).

| Preset | Populasi tahun 1 → 10 → 25 | Catatan |
|---|---|---|
| standar | 152 → 149 → 111 | kelahiran 0-2 per tahun |
| stabil | 152 → 142 → 122 (tahun 24) | |
| tumbuh | 152 → 150 → 110 | |
| menua | 152 → 145 → 121 | |
| indonesia | 151 → 136 → 93 | kematian lebih tinggi (harapan hidup ±72 vs ±80) |

Proyeksi TFR (`projected_tfr`, 200 NPC, `year_days` 360, tahun 1 dan 2): standar 1,12 dan 0,69; stabil 2,85 dan 1,59; indonesia 4,42 dan 1,73; tumbuh 2,60 dan 0,89.

**Temuan jujur: tidak ada preset yang mempertahankan populasi 25 tahun pada dunia 150 NPC.** Preset memang mengubah peluang lahir (TFR proyeksi stabil dan indonesia rata-rata mendekati 2, lebih tinggi dari standar), tetapi jumlah kelahiran dibatasi hal di luar parameter demografi:
1. Penghuni awal adalah orang dewasa dengan usia yang dibangkitkan simulasi; generasi pertama menua dan meninggal sebelum anak-anak yang lahir mencapai usia 18 (tahun ke-19 pada `year_days` 60), sehingga ada lembah populasi.
2. Hanya ibu yang **menikah**, hidup bersama pasangan pria, dan berumah tangga mampu yang bisa melahirkan: sekitar 12 dari 40 perempuan usia subur memenuhi syarat pada tahun pertama dan turun ke 3-7 setelahnya. Pembentukan pasangan berasal dari Love Engine dan modul Family, bukan dari demografi.
3. TFR proyeksi `indonesia` tahun 1 (4,4) melonjak karena perempuan penghuni awal terkonsentrasi di usia puncak kurva; TFR jangka panjang bergantung pada struktur umur yang baru terbentuk.

Pembentukan pasangan dan kondisi ekonomi adalah perilaku engine/modul lain; mengubahnya adalah keputusan terpisah. Pengungkit yang sudah tersedia: `birth_min_money` (0 menghapus syarat ekonomi), `birth_gap_years`, dan `birth_rates`. Tidak ada preset yang saya klaim "stabil" dalam arti populasi tetap: nama itu berarti tingkat kelahiran sasaran sekitar pengganti (TFR ±2,1), bukan hasil populasi yang tervalidasi.

# Siklus hidup dan institusi (Tahap 5)

Dua fitur opsional di lapisan Simulasi (`core/simulation/src/society.rs`). Keempat engine tidak diubah. Keduanya **mati secara default**
(`config.lifecycle=false`, `config.politics=false`), sehingga dunia lama berperilaku seperti sebelum Tahap 5 (diukur: N1 0,59, N2 0,52, L1 0,54, M2 −0,15 sama).
`config.year_days` (30..720, default 360) menetapkan panjang satu tahun simulasi; nilai kecil mempercepat generasi untuk pengujian.

## Siklus hidup (`lifecycle: true`)
| Aspek | Aturan | Status nilai |
|---|---|---|
| Usia | `usia = (hari − born) / year_days`; `born` tersimpan per NPC (penghuni awal bernilai negatif) | aturan |
| Kematian | Peluang harian = 0,00002·e^(0,1·usia) / year_days × (1 + 2·(1 − kesehatan)); bentuk Gompertz | **nilai rancangan, tidak dicocokkan ke tabel kematian**; tanpa kematian bayi khusus |
| Kelahiran | Pasangan **menikah** NPC–NPC, ibu 18–42 tahun, jarak ≥ 0,75 tahun, uang gabungan ≥ 80; laju/tahun menurut jumlah anak dan usia ibu: dapat diatur (`config.demography`, lihat DEMOGRAPHY.md); nilai `standar` 0,15 / 0,12 / 0,07 / 0,02 | **nilai rancangan, tidak dikalibrasi** |
| Keinginan berkeluarga | Hanya bila siklus hidup aktif: untuk pasangan beda jenis dengan perempuan 18–40 tahun beranak < 3, kandidat `ask_partner` dan `propose` mendapat bonus +0,35 pada skor keputusan NPC (tetap lewat `hsl_npc::decide`, bukan paksaan) | nilai rancangan |
| Pewarisan sifat | Kepribadian dan nilai moral anak = 0,5 × rata-rata orang tua + 0,5 × acak | rancangan (studi kembar melaporkan heritabilitas sifat kira-kira separuh; belum diverifikasi ulang di proyek ini) |
| Anak (< 18) | Tidak memutuskan, tidak jadi sasaran interaksi dewasa, tidak bekerja/berkelompok/berpasangan, tinggal di rumah (sesekali ke taman); biaya hidup ditanggung orang tua terkaya, atau kas negara bila yatim piatu; orang tua merawat tiap hari (menjaga ikatan keluarga) | aturan |
| Dewasa (18) | Dapat bekerja (peluang = `employment_rate`) dan punya akun media sosial (peluang `social_media_rate`) | aturan |
| Warisan | Harta ke pasangan, atau anak hidup sama rata, atau kas negara | aturan |

Integrity Checker: `age_born`, `child_state`, `birth_kin` (dua orang tua berbeda gender, usia cukup), `birth_count`, `death_count`, `npc_account`.
Ukuran: `population` (op API) memberi hidup, lahir, mati, sebaran usia, rasio ketergantungan.

## Politik (`politics: true`)
- **Jabatan:** kepala desa, masa jabatan 90 hari; pemilu pertama hari ke-90. Kepala meninggal: pemilu dipercepat.
- **Kebijakan** (`Policy`: tarif pajak atas kelebihan di atas 300, bantuan harian bagi yang uangnya < 30) benar-benar dipakai ekonomi harian. Nilai awal = konstanta lama (12,5%; 8).
- **Pencalonan:** tiga orang dewasa dengan skor tertinggi (ekstraversi, ketelitian, keramahan, jumlah yang menyukai, bonus petahana, sedikit acak). Platform calon dihitung dari kepentingan sendiri (persentil kekayaan) dan nilainya (empati, keadilan).
- **Kampanye** (7 hari): tiap pukul 18 calon ke pasar dan menyampaikan platform ke maksimum 8 warga yang hadir. Mereka mendapat fakta `kampanye:N:calon` (sumber "told", dari calon) dan sedikit keakraban. Tidak ada warga yang tahu tanpa bertemu.
- **Pemilihan:** tiap dewasa memilih dengan peluang 0,3 + 0,45·ketelitian + 0,15·ekstraversi; utilitas = kesesuaian kebijakan + kehangatan ikatan + reputasi dari pengetahuan sendiri + kinerja (khusus petahana: perubahan uang rata-rata dan mood sejak awal jabatan) + noise; golput bila semua calon terlalu jauh. Alasan pilihan dicatat per suara (`kebijakan`, `kenal`, `reputasi`, `kinerja`).
- **Hasil:** pemenang menjadi kepala dan platformnya menjadi kebijakan; pemilih dan calon bereaksi (emosi dan memori).
- **Norma:** tiap 30 hari norma bergerak 20% menuju (norma awal + 0,8 × selisih rata-rata nilai dewasa dari acuan awal). Model konformitas sederhana; tanpa pergantian generasi hampir tidak bergeser.
- Pemain tidak memilih dan tidak mencalonkan diri.

Integrity Checker: `policy_range`, `politics_off`, `head_ref`, `politics_phase`, `candidate_ref`, `election_tally` (jumlah suara, alasan, pemenang, partisipasi), `head_winner`.

## Temuan jujur dari uji
- Satu pemilu uji (seed 2, 60 NPC): partisipasi 29 dari 60 (48%); suara 13/9/7; alasan pilihan `reputasi` 24, `kenal` 3, `kebijakan` 2. Kampanye langsung membentuk reputasi, jadi **kebijakan hampir tidak menentukan pilihan** pada pengaturan sekarang. Bobot ini belum dikalibrasi.
- Pergeseran norma dalam 300 hari dengan pergantian generasi: total 0,0043 (tiga norma utama) vs 0,0000 tanpa generasi. Efek nyata tetapi kecil.
- Populasi awal tidak punya anak dan sedikit perempuan subur (60 NPC: 8). Tanpa keinginan berkeluarga, 60 NPC menghasilkan 2 kelahiran dalam 10 "tahun". Dengan keinginan berkeluarga, 150 NPC (seed 5, year_days=30) dalam 10 tahun: perempuan subur yang menikah 0 → 18, 15 lahir vs 12 mati. Satu seed; populasi kecil tetap menyusut karena sedikit perempuan subur.
- Kebijakan memengaruhi ekonomi: kas negara setelah 30 hari 1596 (standar) vs 2402 (tanpa pajak dan bantuan), pada seed dan dunia yang sama.

## Belum ada
Adopsi anak yatim, perkawinan baru yang menaikkan kelahiran, kematian bayi, institusi selain kepala desa (dewan, pengadilan, polisi), partai, korupsi, pemain sebagai kandidat atau pemilih, integrasi kebijakan dengan Random Event Engine, GUI untuk pemilu, uji di Windows dan mesin game.

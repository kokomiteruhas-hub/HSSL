# Arsitektur

## Player dan Reputasi (v0.2)
`core/simulation/src/player.rs` dan `reputation.rs`: pemain sebagai entitas terpisah dari NPC di dalam orkestrator; engine tetap
tidak saling bergantung. Rincian di [PLAYER.md](PLAYER.md).

## Arah dependensi
    GUI (TS) ── JSON ──> api ──> persistence ──> simulation ──> empat engine + modul
    host C/C++/C#/Python ── C ABI ──┘                              └──> shared

- Keempat engine hanya bergantung pada `shared`, **tidak saling bergantung**.
- Data lintas engine lewat angka/struktur netral: Moral menghasilkan `score`, Love menghasilkan `warmth`;
  `simulation` memasukkannya ke `Candidate` milik NPC Engine. Keputusan akhir selalu di NPC Engine.
- GUI tidak berisi logika simulasi. Tauri hanya meneruskan string JSON.

## Satu jam simulasi
1. Tiap 6 jam: cuaca bergerak, Event Engine mengevaluasi syarat dunia dan tiap NPC.
2. Kebutuhan dan emosi NPC berubah (NPC Engine).
3. Lokasi ditentukan (rumah, kerja, kelompok, taman/pasar/warkop).
4. Urutan diacak dari PRNG; tiap NPC menyusun pilihan hanya dari yang ada di dekatnya.
5. Moral Engine menilai pilihan bermasalah atau peduli; NPC Engine memilih (Utility AI).
6. Akibat diterapkan: ikatan, memori, pengetahuan, uang, rasa bersalah, pembelajaran.
7. Tengah malam: konsolidasi/pelupaan memori, peluruhan ikatan, ekonomi (termasuk bagi hasil usaha), karier, kesehatan.

## Model inti
- **Utilitas** = kebutuhan (kuadrat kekurangan) + Big Five + emosi + tujuan + pembelajaran + ingatan + hubungan + moral + dasar + derau kecil.
- **Retensi memori** = S·H/(H+usia sejak akses). H membesar dengan kepentingan dan pengulangan. Di bawah 0.08 dilupakan; jejaknya diserap ke memori semantik.
- **Pengetahuan** selalu punya `source` (experience/observation/told/read), `from`, `confidence`, `origin`. Keyakinan turun 15% tiap diteruskan.
- **Ikatan** berarah, 9 dimensi, konteks, 16 perubahan terakhir beserta asalnya.
- **Ekonomi** buku besar tertutup: total uang = dicetak − dimusnahkan.
- **Event** wajib punya syarat; menyimpan nilai metrik, peluang, undian, dan induk rantai.

## Determinisme
PRNG SplitMix64 tersimpan bersama dunia, koleksi terurut, tanpa fungsi transendental.
Terbukti: seed sama → dunia identik byte demi byte; simpan→muat→lanjut = jalan tanpa henti (Linux x86_64).

## Stable ID
NPC `u32` tidak pernah dipakai ulang (NPC meninggal tetap terdaftar). Event `uid`, keputusan, aktivitas, dan posting memakai pencacah naik.

## Versi
`schema_version` (data, saat ini 2) dan `api_version` (kontrak, "1.0"). Data lebih baru ditolak.
Migrasi: tambahkan `(versi_lama, fungsi)` ke `persistence::MIGRATIONS` dan naikkan `SCHEMA_VERSION`.
Perubahan API yang merusak kompatibilitas menaikkan angka mayor.

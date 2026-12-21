# Arsitektur dan cara kerja SDK

## Lapisan
```
GUI (TypeScript) ── JSON ──> api ──> persistence ──> simulation ──> empat engine + modul pendukung
Game (C/C++/C#/Python/GDScript) ── C ABI ──┘                         └──> shared (JSON, RNG)
```
- Engine hanya bergantung pada `shared`; **tidak saling bergantung**. Data lintas-engine lewat angka netral: Moral menghasilkan `score`, Love menghasilkan `warmth`; `simulation` memasukkannya ke kandidat aksi milik NPC Engine. Keputusan akhir selalu di NPC Engine.
- Seluruh antarmuka adalah **satu pintu JSON**: permintaan `{"op": "...", ...}`, respons `{"ok":true,"result":...,"api_version":"1.0"}` atau `{"ok":false,"error":"..."}`.
- GUI tidak berisi logika simulasi; Tauri hanya meneruskan string JSON ke pustaka.

## Satu jam simulasi
1. Tiap 6 jam: cuaca bergerak dan Event Engine mengevaluasi syarat dunia dan tiap NPC.
2. Kebutuhan dan emosi NPC berubah.
3. Lokasi ditentukan (rumah, kerja, kelompok, taman, pasar, warkop).
4. Urutan NPC diacak dari PRNG; tiap NPC menyusun pilihan dari yang ada di dekatnya.
5. Moral Engine menilai pilihan bermasalah; NPC Engine memilih (Utility AI).
6. Akibat diterapkan: ikatan, memori, pengetahuan, uang, rasa bersalah, pembelajaran.
7. Tengah malam: pelupaan memori, peluruhan ikatan, ekonomi, karier, kesehatan; bila diaktifkan: penuaan, kematian, kelahiran, pemilu.

## Determinisme
PRNG SplitMix64 disimpan bersama dunia, koleksi terurut, tanpa fungsi transendental. Terbukti: seed dan konfigurasi sama menghasilkan keadaan identik, juga antar-platform (hash keadaan yang direkam di Linux cocok di Windows CI; lihat [Audit final](#AUDIT_FINAL)).

## Versi
`api_version` ("1.0", kontrak), `schema_version` (5, format data), versi ABI C ("1.0"). Data dengan skema lebih baru ditolak; skema lebih lama dimigrasi.

Lihat juga: [ARCHITECTURE](#ARCHITECTURE), [MODEL](#MODEL) (semua parameter perilaku).

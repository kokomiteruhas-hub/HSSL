# Save/load dan pengelolaan data

## Format
Simpanan adalah **folder JSON** (`manifest.json` + berkas per bagian: NPC, ikatan, ekonomi, event, dst.). Berkas yang tidak berubah tidak ditulis ulang. Setiap manifest memuat `schema_version` (sekarang **5**). Data dengan skema lebih lama dimigrasi saat dimuat (`persistence::MIGRATIONS`); lebih baru ditolak.

## Operasi
| Tujuan | op |
|---|---|
| Simpan / muat slot | `save`, `load` dengan `slot` `[A-Za-z0-9_-]{1,40}` (di bawah `save_root` yang diberikan ke `hsl_create`) |
| Satu dokumen JSON | `export`, `import` |
| Daftar / hapus slot | `slots`, `slot_delete` |
| Periksa konsistensi | `integrity` |

Contoh (diverifikasi): simpan → muat → konsisten.
```hss-request
{"op":"create","seed":5,"config":{"population":20}}
{"op":"step","hours":48}
{"op":"save","slot":"contoh-panduan"}
{"op":"load","slot":"contoh-panduan"}
{"op":"slots"}
{"op":"integrity"}
{"op":"slot_delete","slot":"contoh-panduan"}
```

## Aturan
- Simpan → muat → lanjut menghasilkan dunia yang sama dengan berjalan tanpa henti (diuji, Linux).
- Lokasi `save_root` dimiliki host: game menentukannya lewat `hsl_create`.
- Menu **Project** di HSS Lab: slot, ekspor/impor dunia, ekspor paket SDK.
- Ukuran: sekitar 35 MB untuk 1000 NPC setelah 20 hari; jejak keputusan (`traces`) adalah bagian terbesar dan disimpan utuh agar bisa dijelaskan.

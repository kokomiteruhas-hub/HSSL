# Narrative & Dialogue Runtime

HSS tidak menulis cerita dan tidak memakai AI generatif. Penulis menyediakan **pustaka dialog** (JSON); runtime memilih baris yang **memenuhi syarat** menurut keadaan simulasi (hubungan, suasana hati, pengetahuan, pekerjaan, flag), lalu memilih secara deterministik.

## Alur
1. `dialogue_validate` / `dialogue_import`: periksa dan simpan pustaka (kesalahan menolak; peringatan statis dilaporkan).
2. `dialogue_say`: pembicara (NPC hidup) mengucapkan satu baris untuk lawan bicara (NPC atau pemain), per topik.
3. `dialogue_choose`: pemain memilih jawaban; baris berikutnya dievaluasi ulang.
4. `dialogue_explain` dan `dialogue_test`: mengapa baris lolos/gugur; cakupan dan baris yang tak pernah terjangkau.

Ucapan tidak mengubah hubungan; game memakai `suggested_action` bila ingin ada akibat. Format pustaka dan semua op: [DIALOGUE](#DIALOGUE). Contoh: `examples/dialogue/village.json`.

## Contoh (diverifikasi)
```hss-request
{"op":"create","seed":7,"config":{"population":30}}
{"op":"step","hours":72}
{"op":"dialogue_import","library":"@file:examples/dialogue/village.json"}
{"op":"dialogue_say","library":"village","speaker":1,"listener":2}
```
Notasi `"@file:path"` hanya penulisan ringkas di dokumen ini: kirim **isi** berkas JSON itu sebagai nilai `library`.

## Di HSS Lab
Menu **Narrative Lab**: muat contoh, validasi, impor, konteks, ucapkan, jelaskan, uji cakupan, riwayat.

Status: **Implemented & Tested** (Linux: 11 tes unit runtime + 8 tes integrasi; adapter Godot lolos di CI). Belum: pemicu otomatis dialog dari simulasi, dialog NPC–NPC yang mengubah keadaan, lokalisasi.

# Random Event Engine

Menghasilkan peristiwa dari **syarat yang tercatat**, bukan acak buta. Definisi event adalah **data JSON** (`core/random_event_engine/default_events.json`; bisa diganti lewat `config.events`): syarat atas metrik dunia atau NPC, peluang, pengali, durasi, efek, dan cabang berantai. Setiap kejadian menyimpan penyebab: nilai metrik saat itu, peluang, undian, dan induk rantai.

## Engine mandiri (`hsl_events_call`)
`default_defs` dan `step` (defs, state, metrik dunia, subjek, tick, seed) → state baru dan `fired[]`. State awal: `{"next_uid":0,"active":[],"pending":[],"cooldown":{}}`. Catatan seed: masuk sebagai integer, keluar sebagai string u64; lihat [API](#API).

## Di HSS Lab
- **Event History**: setiap event beserta penyebab, syarat terpenuhi, peluang, dan dampak.
- **Engine Progress**: total event, berantai, per kategori, yang sedang berlangsung, 10 terakhir.
- **Dashboard**: peristiwa yang sedang berlangsung.

Status: **Implemented & Tested** (uji unit, `hsl-eval` E1–E4, C ABI, Python; Linux dan Windows CI).

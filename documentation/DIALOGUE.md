# Narrative & Dialogue Runtime (Tahap 6)

Modul pendukung SDK (`modules/dialogue_runtime`, crate `hsl-dialogue`), **bukan engine kelima**. Penghubung dengan dunia: `core/simulation/src/dialogue.rs`; op API: `api/src/dialogue.rs`.

## Pembagian tanggung jawab
| Milik game / penulis | Milik HSS |
|---|---|
| Teks, alur cerita, quest, story flag, kapan percakapan terjadi | Menyusun konteks dari keadaan NPC, mengevaluasi syarat, memilih baris yang cocok, percabangan, anti-pengulangan, riwayat |
| Memutuskan flag (`sets_flags` hanya saran), menjalankan aksi (`suggested_action` hanya saran) | Tidak menulis cerita, tidak memakai LLM/AI generatif, tidak mengubah dunia kecuali mencatat riwayat ucapan |

Pustaka dialog adalah konten game: disimpan di sesi API (impor ulang saat sesi baru), tidak di simpanan dunia. Riwayat ucapan (untuk anti-pengulangan) ikut tersimpan di dunia (`dialogue_log`, maks. 2000).

## Format pustaka
Skema: `schemas/dialogue.schema.json`. Contoh lengkap (38 baris, 9 topik): `examples/dialogue/village.json`.
```json
{"id":"village","version":1,"lines":[
 {"id":"greet_hero","topic":"greeting","text":"Itu dia {listener.name}! Terima kasih.",
  "when":{"all":[{"path":"listener.reputation.society","op":"contains","value":"Hero"},
                 {"path":"relationship.warmth","op":">","value":-0.2}]},
  "priority":4,"weight":1,"cooldown_hours":24,"once":false,"once_per_listener":false,
  "requires_flags":[],"forbids_flags":[],"sets_flags":[],"tags":[],"suggested_action":"",
  "choices":[{"id":"yes","text":"Sama-sama","next":"other_line","when":null}]}]}
```
Hanya `id`, `topic`, `text` wajib. **Syarat**: `all`, `any`, `not`, atau daun `{path, op, value}`; operator `== != < <= > >= in contains exists between`. Jalur yang tidak ada tidak pernah lolos (kecuali dinegasikan dengan `not`).

## Konteks (jalur yang dapat dipakai)
- `speaker.*`: id, name, age, gender, activity, location, health, guilt, money, employed, mood, `emotion.{joy,sadness,anger,fear,stress}`, `need.{energy,food,social,safety,purpose,fun}`, `personality.{openness,conscientiousness,extraversion,agreeableness,neuroticism}`, `values.{empathy,honesty,fairness,loyalty,responsibility,principle}`
- `listener.*`: id, name, is_player, age, gender, `reputation.society` dan `reputation.speaker` (daftar label: Thief, Criminal, Aggressive, Dangerous, Helpful, Hero, Generous)
- `relationship.*`: known, context, affection, trust, attraction, attachment, commitment, resentment, jealousy, grief, familiarity, warmth, love_type, kin, partner, standing
- `memory.*`: keys (jenis memori tentang lawan bicara dalam 14 hari), valence, recent_count, latest
- `knowledge.*`: `about_listener.<topik>.{valence,confidence,source}`, beliefs, known_facts
- `time.*`: hour, day, part (pagi/siang/sore/malam), tick; `world.*`: rainfall, head, tax_rate
- `flags.*`: story flag dari game, dikirim pada tiap permintaan (`"flags":{...}`)
Placeholder teks memakai jalur yang sama: `{listener.name}`.

## Pemilihan
1. Filter topik, flag (`requires_flags`/`forbids_flags`), dan syarat. 2. Buang yang terkena anti-pengulangan keras (`once`, `once_per_listener`, `cooldown_hours`).
3. Tunda baris yang baru diucapkan pembicara itu (jendela hingga 3 ucapan terakhir, dipersempit menjadi jumlah kandidat − 1 agar selalu ada pilihan). 4. Prioritas tertinggi, lalu kekhususan (jumlah daun syarat terpenuhi).
5. Undian berbobot (`weight` × 0,5 per pemakaian dalam 20 ucapan terakhir), deterministik dari seed dunia, tick, pembicara, lawan bicara. Bila semua kandidat terblokir keras, baris yang paling lama tidak dipakai dipilih dan hasil bertanda `repeated: true`.

## Op API
| op | parameter | hasil |
|---|---|---|
| dialogue_validate | library | errors, warnings (tanpa menyimpan) |
| dialogue_import | library | id, lines, warnings; ditolak bila ada error |
| dialogue_libraries | | daftar pustaka |
| dialogue_context | speaker, listener, flags? | konteks (untuk inspeksi) |
| dialogue_say | library, speaker, listener, topic?, flags?, record? (true) | line {id,text,topic,choices,sets_flags,tags,suggested_action}, eligible, repeated, warnings, spoken |
| dialogue_choose | library, speaker, listener, line, choice, flags?, record? | baris berikutnya (syarat dievaluasi ulang) |
| dialogue_explain | library, speaker, listener, topic?, flags? | alasan lolos/gugur tiap baris |
| dialogue_history | npc?, limit? | riwayat ucapan |
| dialogue_test | library, topic?, samples? (150), listener?, flags? | cakupan: tersedia/terpilih per baris, baris tak terjangkau, `no_line_rate` per topik |
Pembicara harus NPC hidup; lawan bicara boleh NPC atau pemain. `record:false` dan semua op baca tidak mengubah dunia (diuji).

## Pengujian narasi (alat Lab)
`dialogue_import` memberi peringatan statis (topik tanpa baris cadangan). `dialogue_test` menjalankan pustaka pada dunia hidup dan melaporkan baris yang tidak pernah terjangkau serta topik yang sering tanpa ucapan. `dialogue_explain` menjelaskan satu konteks.

## Status dan batas
Implemented dan Tested di Linux (11 tes unit runtime + 8 tes integrasi). Belum: tampilan di GUI Lab (Tahap 7), adapter mesin game yang diuji (wrapper C# hanya ditulis), pemicu otomatis dialog dari simulasi (game yang memutuskan kapan), NPC–NPC dialog yang mengubah keadaan (ucapan tidak mengubah hubungan; game memakai `suggested_action` bila mau), dan lokalisasi.

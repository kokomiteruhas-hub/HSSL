# Kontrak API v1.0 (ditambah op Player dan reputasi, kompatibel mundur; `schema_version` data 5)

Permintaan: `{"op": "...", ...}`. Respons: `{"ok":true,"result":…,"api_version":"1.0"}` atau `{"ok":false,"error":"…","api_version":"1.0"}`.
Tipe tiap struktur didefinisikan oleh makro `record!` di sumber; skema data utama ada di `schemas/`.

## Simulasi penuh: `hsl_create` / `hsl_call` / `hsl_free_string` / `hsl_destroy`
(juga `POST /api` pada hsl-server dan perintah Tauri `hsl_call`)

| op | argumen | hasil |
|---|---|---|
| status | | loaded, running, speed, tick, day, hour, population, seed |
| create | seed?, config? (boleh sebagian; field tak dikenal ditolak; config baru: `lifecycle`, `politics`, `year_days`) | status |
| reset | | status (dunia baru dari konfigurasi yang sama) |
| step | hours (maks 8784) | status |
| run / pause | speed? 1–240 jam/detik | status |
| save / load | slot `[A-Za-z0-9_-]{1,40}` | statistik tulis / status |
| export / import | – / world | dokumen dunia / status |
| integrity | | ok, checked, issues[] |
| config / default_config | | Config |
| dashboard, npcs, names | | ringkasan |
| npc, relationships, inspector | id | rincian NPC |
| feed | viewer (id atau null), limit? | posting |
| trending, events, activities | limit? (1–1000) | daftar |
| dialogue_* | lihat [DIALOGUE.md](DIALOGUE.md) | validate, import, libraries, context, say, choose, explain, history, test |
| population | | hidup, lahir, mati, sebaran usia, rasio ketergantungan |
| politics | | kepala, fase, kebijakan, norma berjalan, calon, pemilu terakhir |
| elections | | riwayat pemilu (suara, alasan, partisipasi) |
| version | | api_version, schema_version, package |
| players | | daftar pemain |
| player_create | name, gender `L\|P`, attracted_to `L\|P\|LP`, age? 14–100 (25), location? ("taman"), money? 0–100000 (50), kin? `[{npc, relation: parent\|child\|sibling}]` | pemain |
| player_move | id, location | pemain (game yang memindahkan; HSS tidak) |
| player_act | id, action, target (NPC), value? 1–200 (10, nilai uang untuk gift/help), untuk `tell`: domain, topic, about?, valence? (0), confidence? (0,7) | PlayerAction: response `accepted\|neutral\|rejected\|received`, reason, witnesses, moral, changes |
| player_inbox | id, limit? | pendekatan NPC ke pemain (Approach: kind, status, reason, source) |
| player_respond | id, approach, response `accept\|decline\|apologize`, value? | Approach terselesaikan |
| player | id, limit? | pemain, partner, kin, pending_approaches, known_by, bonds (NPC→pemain), recent, reputation |
| reputation | id (NPC atau pemain), perspective? `society` (bawaan) `\|npc:ID\|group:ID` | label dengan bukti, sumber, pemegang |

Tindakan pemain: chat, gift, help, comfort, insult, steal, flirt, date, tell. Lihat [PLAYER.md](PLAYER.md).

`run` hanya menandai keadaan. Jam bergerak bila host memanggil `Api::advance` (hsl-server dan Tauri memakai `start_host`).
Host C ABI memajukan waktu sendiri dengan `step`, sehingga game mengendalikan jamnya.

## Engine mandiri (stateless: kirim state, terima state baru)

### `hsl_npc_call` / `hsl_npc_free`
| op | argumen |
|---|---|
| new_mind | id, seed |
| tick | mind, hours |
| experience | mind, tick, kind, about (id/null), valence, intensity, origin |
| retrieve | mind, tick, about, kind (boleh null), limit |
| consolidate | mind, tick |
| learn | mind, action, reward |
| learn_fact | mind, fact, trust |
| decide | mind, tick, candidates[], seed |

`Candidate`: action, target, gains{}, traits{}, moods{}, goal, affinity, moral, base (semua wajib).

### `hsl_love_call` / `hsl_love_free`
new_bond (from, to, context, tick) · apply (bond, stimulus, intensity, temperament, tick, origin) · decay (bond, days, temperament opsional) · describe (bond).
Stimulus: chat, gossip, help_received, help_given, gift_received, comfort_received, flirt_received, flirt_given, date, partnered, married,
rejected, breakup, argue, insulted, betrayed, rival_seen, apology_received, lost.
Ikatan dua arah = dua panggilan terpisah.

### `hsl_moral_call` / `hsl_moral_free`
evaluate (values, act, norms, situation) → score, personal, social, situational, conflicts[], justification ·
aftermath (values, verdict, witnesses) → guilt, pride, reputation · standard_norms.

### `hsl_events_call` / `hsl_events_free`
default_defs · step (defs, state, world{metrik}, subjects[{id,metrics}], tick, seed) → state, fired[], seed.
State awal: `{"next_uid":0,"active":[],"pending":[],"cooldown":{}}`.
`seed` masuk sebagai integer i64; keluar sebagai string u64. Kurangi modulo 2^63 sebelum mengirim lagi (lihat examples/python).
Metrik yang tidak dikirim dianggap tidak memenuhi syarat.

## Aturan memori C
Setiap string hasil `*_call` wajib dibebaskan dengan `*_free` dari library yang sama. Masukan harus UTF-8 ber-terminator NUL.

## Op Lab (Tahap 7)
| op | parameter | hasil |
|---|---|---|
| graph | id, depth? (1–2), limit? (2–80, 24) | {center, nodes[{id,name,player,center,age}], edges[{a,b,context,warmth_ab,warmth_ba,resentment,kin,type_ab}]}; satu sisi per pasangan, baca-saja |
| lab_evaluate | | kriteria tingkat-engine N3,N4,N5,L2,L3,L4,M1: checks[{id,value,pass}], passed, failed |
| sdk_info | | versi ABI/API/skema, pustaka hsl_* di folder aplikasi, perintah paket |
| dialogue_example | | pustaka contoh examples/dialogue/village.json (tertanam) |
| slots | | daftar slot: slot, tick, schema_version, bytes, modified_unix |
| slot_delete | slot | hapus slot (hanya yang berisi manifest.json) |
| npc_create | name, age (18–100), gender, attracted_to, money?, personality?, values? | {id}; warga dewasa baru, rumah tangga sendiri |
| npc_edit | id, personality?, values?, health? | {id}; nilai 0..1, ditolak seluruhnya bila ada yang tidak sah |
| seed_check | hours? (240), seed? | dua jalan dari konfigurasi sama: hash_a, hash_b (SHA-256), identical |
| scenario_run | config?, days? (30), seeds? (3), from_seed? | rows per seed + mean; dunia aktif tidak berubah |
| benchmark | population? (100, maks 2000), days? (5), seed? | create_ms, step_ms, ms_per_sim_day, save_ms, save_bytes, load_ms |
| api_log | limit? | panggilan terakhir (n, op, ok, ms, error); op status/api_log tidak dicatat |
| sdk_export | name | tulis save_root/exports/name: header, adapter, dokumen, pustaka hsl_api bila ada, MANIFEST.json (SHA-256) |

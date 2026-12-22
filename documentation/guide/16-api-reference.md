# API Reference

> **Halaman teknis lanjutan untuk developer.** Anda tidak perlu membacanya untuk memakai HSS Lab. Jika baru mulai, buka [Mulai di sini](#01-pengantar) atau [Tutorial](#13-tutorial).

Semua operasi lewat satu pintu: `hsl_call(handle, '{"op":"...", ...}')` (C ABI), `POST /api` (hsl-server), atau perintah Tauri `hsl_call`. Respons: `{"ok":true,"result":...,"api_version":"1.0"}` atau `{"ok":false,"error":"...","api_version":"1.0"}`. Daftar ini diperiksa otomatis terhadap implementasi oleh `tools/test_help.py` (tiap op harus dikenali). Kontrak rinci dan skema: [API](#API).

## C ABI
| Fungsi | Fungsi |
|---|---|
| `HslHandle *hsl_create(const char *save_root)` | membuat sesi (NULL = `saves`) |
| `char *hsl_call(HslHandle *h, const char *request)` | satu operasi; hasil dibebaskan dengan `hsl_free_string` |
| `void hsl_free_string(char *p)` | membebaskan string hasil |
| `void hsl_destroy(HslHandle *h)` | menutup sesi |
| `const char *hsl_abi_version(void)` | "1.0" (string statis) |
| `hsl_npc_call`/`_free`, `hsl_love_call`/`_free`, `hsl_moral_call`/`_free`, `hsl_events_call`/`_free` | engine mandiri |

## Dunia dan waktu
| op | argumen | hasil |
|---|---|---|
| version | | api_version, schema_version, package |
| status | | loaded, running, speed, tick, day, hour, population, seed |
| default_config, config | | Config (`demography` ditulis bila bukan standar) |
| demography_presets | | semua preset demografi + harapan hidup model |
| create | seed?, config? | status |
| reset | | status |
| step | hours (≤ 8784) | status |
| run, pause | speed? 1–240 | status |
| save, load | slot | statistik / status |
| export, import | – / world | dokumen / status |
| integrity | | ok, checked, issues[] |

## Pengamatan (baca-saja)
| op | argumen | hasil |
|---|---|---|
| dashboard | | metrik, emosi, tren, event aktif, riwayat harian |
| society_stats | | hidup, meninggal, lahir, anak, dewasa, married_couples, dating_couples, singles, marriages_recorded, breakups_recorded, couples[], recent[] |
| engines | | ringkasan npc, love, moral, event (lihat Engine Progress) |
| names, npcs | | nama / baris NPC |
| npc, relationships, inspector | id | rincian NPC |
| graph | id, depth?, limit? | graf relasi |
| feed, trending | viewer / limit? | media sosial |
| events, activities | limit? | event dan aktivitas |
| population, politics, elections | | demografi, politik |
| reputation | id, perspective? | reputasi dengan bukti |

## Pemain
| op | argumen | hasil |
|---|---|---|
| players | | daftar pemain |
| player_create | name, gender `L\|P`, attracted_to `L\|P\|LP`, age?, location?, money?, kin? | pemain |
| player_move | id, location | pemain |
| player_act | id, action, target, value? (+ domain/topic untuk `tell`) | respons, alasan, saksi, moral |
| player_inbox | id, limit? | pendekatan NPC |
| player_respond | id, approach, response `accept\|decline\|apologize` | pendekatan |
| player | id, limit? | rincian pemain |
| player_auto | id, steps? (1–20, 1) | `lines[]` laporan kegiatan: tick, kind, text |

## Dialog
`dialogue_validate`, `dialogue_import`, `dialogue_libraries`, `dialogue_context`, `dialogue_say`, `dialogue_choose`, `dialogue_explain`, `dialogue_history`, `dialogue_test`: lihat [DIALOGUE](#DIALOGUE).

## Lab
| op | argumen |
|---|---|
| lab_evaluate, sdk_info, dialogue_example | – |
| slots, slot_delete | – / slot |
| npc_create, npc_edit | name/age/gender/attracted_to/money / id, personality?, values?, health? |
| seed_check | hours?, seed? |
| scenario_run | config?, days?, seeds?, from_seed? |
| benchmark | population?, days?, seed? |
| api_log | limit? |
| sdk_export | name (tidak perlu dunia; menulis ke `exports/<name>`) |
| engine_export | name, engines? (`all` atau daftar npc/love/moral/events), source? (true), libraries? (true) |

## Engine mandiri
| Fungsi | op |
|---|---|
| `hsl_npc_call` | new_mind, tick, experience, retrieve, consolidate, learn, learn_fact, decide |
| `hsl_love_call` | new_bond, apply, decay, describe |
| `hsl_moral_call` | evaluate, aftermath, standard_norms |
| `hsl_events_call` | default_defs, step |

Aturan memori: setiap string hasil `*_call` wajib dibebaskan dengan `*_free` dari pustaka yang sama; masukan UTF-8 berakhir NUL.

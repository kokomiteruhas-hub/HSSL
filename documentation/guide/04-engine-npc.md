# NPC Engine

Engine pengambil keputusan (Utility AI). Memiliki **Mind**: kepribadian Big Five, kebutuhan (energi, makan, sosial, hiburan, tujuan), emosi (joy, sadness, anger, fear, stress), ingatan episodik dengan pelupaan, pengetahuan bersumber (`experience`/`observation`/`told`/`read`), tujuan, dan nilai aksi yang dipelajari.

## Cara memilih aksi
`utilitas = kebutuhan + Big Five + emosi + tujuan + pembelajaran + ingatan + hubungan + moral + dasar + derau kecil`. Aksi dengan utilitas tertinggi dipilih; kelima komponen teratas disimpan sebagai jejak yang bisa dibaca di menu **Engine Inspector**. Parameter lengkap: [MODEL](#MODEL).

## Engine mandiri (`hsl_npc_call`)
Operasi: `new_mind`, `tick`, `experience`, `retrieve`, `consolidate`, `learn`, `learn_fact`, `decide`. Host memegang state (mind) dan menyusun daftar **kandidat aksi** (`Candidate`: action, target, gains, traits, moods, goal, affinity, moral, base). Contoh lengkap penyusunan kandidat: `core/simulation/src/actions.rs`. Kontrak: [API](#API).

## Di HSS Lab
- **Life Monitor**: kebutuhan, emosi, memori terkuat, pengetahuan, tujuan satu NPC.
- **Engine Inspector**: skor utilitas per aksi beserta komponen, memori yang diingat, penilaian moral.
- **Engine Progress**: ringkasan aksi yang dipilih seluruh populasi.

Status: **Implemented & Tested** (uji unit, `hsl-eval` kriteria N1–N5, C ABI, Python `examples/python/engines.py`; Linux dan Windows CI).

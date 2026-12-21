# Love Engine

Memodelkan hubungan **berarah** antara dua orang (A→B berbeda dengan B→A) dalam sembilan dimensi: `affection`, `trust`, `attraction`, `attachment`, `commitment`, `jealousy`, `resentment`, `grief`, `familiarity`. Setiap ikatan punya konteks: `acquaintance`, `friend`, `family`, `partner`, `spouse`, `ex`, dan 16 perubahan terakhir beserta **asalnya** (tidak ada perubahan tanpa asal).

## Jenis cinta (turunan dimensi)
berduka/patah hati → kasih keluarga → permusuhan → cinta romantis → persahabatan → kenalan (urutan pemeriksaan di `Bond::love_type`).

## Engine mandiri (`hsl_love_call`)
`new_bond`, `apply` (stimulus: chat, gossip, help_received, gift_received, flirt_*, date, partnered, married, rejected, breakup, argue, insulted, betrayed, lost, dst.), `decay`, `describe`. Ikatan dua arah = dua panggilan terpisah. Hasil `warmth` dipakai orkestrator sebagai masukan NPC Engine.

## Di HSS Lab
- **Relationship Explorer**: graf relasi (SVG), tabel ikatan dua arah, riwayat perubahan dimensi.
- **Engine Progress**: distribusi jenis cinta, konteks hubungan, rata-rata dimensi, pasangan terkuat.
- **Dashboard**: jumlah pasangan menikah, berpasangan, dan lajang.

Status: **Implemented & Tested** (uji unit, `hsl-eval` L1–L4, C ABI, Python; Linux dan Windows CI).

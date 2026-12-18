# Player dan Reputasi (Tahap 3)

Status: **Implemented** dan **Tested** di Linux (tes otomatis, Integrity Checker). Tidak diuji di mesin game,
Windows (kode baru), maupun oleh pemain manusia. Semua angka perilaku adalah keputusan desain.

## Prinsip
- Pemain adalah entitas kelas satu di registri dunia (`World.players`), bukan NPC. Tidak punya `Mind`, tidak
  memakai `decide()`, tidak digerakkan simulasi. Game memilih tindakan dan memberi lokasi (`player_move`).
- Id pemain dimulai di 1.000.001 agar tidak bentrok dengan id NPC; ikatan, memori, dan pengetahuan memakai ruang id yang sama.
- Interaksi hanya dengan NPC yang hadir di lokasi yang sama dan tidak tidur. Selainnya ditolak dengan galat.
- Uang pemain ada di ekonomi dunia (akun `npc:ID`), sehingga hukum kekekalan uang tetap berlaku.

## Respons NPC
Respons dihitung dari **kesan** NPC terhadap pemain, bukan dari kebijakan tetap:

    kesan = 0,8×kehangatan ikatan + 0,4×(kesan pertama − 0,5) + 0,3×(keramahan − 0,5)
            + 0,3×(jumlah valence×keyakinan fakta tentang pemain) − 0,4×marah − 0,15×stres   (+ derau ±0,08)

Tiap tindakan punya ambang terima/tolak sendiri (di `core/simulation/src/player.rs`). NPC bebas menerima, menolak,
atau netral; hadiah juga ditolak bila dendam > 0,3. Menerima membawa efek lewat Love Engine (watak NPC yang menentukan
besarnya), memori, dan fakta. Pengalaman insult dan steal tidak dapat ditolak oleh target.
Ajakan kencan (`date`) ditolak bila belum cukup dekat; flirt/date juga ditolak bila tidak ada ketertarikan yang mungkin
atau NPC sudah berpasangan.

## Peran pemain
| Peran | Status |
|---|---|
| Actor (melakukan tindakan) | Implemented |
| Target tindakan pemain | Implemented |
| Witness (pemain melihat kejadian) | Not implemented; game dapat membaca `activities` di lokasi yang sama |
| Family member | Not implemented |
| Friend / enemy | Implemented lewat ikatan NPC→pemain (tanpa status pasangan/nikah; ditolak Integrity Checker) |
| Partner | Not implemented (butuh sisi ikatan pemain) |
| Information source / rumor source | Implemented: `tell` menyimpan fakta `told` dengan `from`=pemain; NPC meneruskannya lewat gosip biasa |
| Event trigger | Sebagian: tiap tindakan jadi Activity bersumber `player:N`; event dunia (Random Event Engine) belum memakai pemain |
| Subject reputasi | Implemented |
| Subject penilaian moral | Sebagian: tiap tindakan yang dapat dinilai membawa `moral` (norma dunia, nilai netral). Rasa bersalah pemain tidak disimulasikan; kebenaran isi `tell` tidak dinilai |
| NPC memulai interaksi ke pemain (NPC sebagai pelaku, pemain sebagai target) | Not implemented |

## Pengetahuan dan saksi
NPC hanya mengetahui tindakan pemain bila (a) ia targetnya, (b) ia saksi (hadir, terjaga, maksimum 3, tidak termasuk target),
atau (c) diberi tahu (`tell` oleh pemain, atau gosip NPC lain). Kabar `tell` disampaikan empat mata. Pencurian yang tidak
ketahuan hanya meninggalkan memori "uang hilang" tanpa pelaku. Setiap catatan membawa asal `player:N`.
Integrity Checker memastikan fakta tentang pemain berasal dari tindakan di mana NPC tersebut benar-benar hadir.

## Reputasi
Diturunkan, tidak disimpan: tiap label dihitung dari fakta yang diketahui pemegang (NPC), sehingga selalu berbukti.
Berlaku untuk NPC maupun pemain.

| Label | Topik fakta | Syarat |
|---|---|---|
| Thief | pencurian (negatif) | ≥ 1 pemegang |
| Criminal | pencurian (negatif) | ≥ 3 pemegang berbeda |
| Aggressive | pertengkaran (negatif) | ≥ 1 |
| Dangerous | pertengkaran (negatif) | ≥ 3 |
| Helpful | tolong-menolong (positif) | ≥ 1 |
| Hero | tolong-menolong (positif) | ≥ 3 |
| Generous | kedermawanan (positif) | ≥ 1 |

Bukti dengan keyakinan < 0,3 tidak dihitung. Skor = jumlah keyakinan × |valence|. Label yang bertentangan boleh ada bersamaan.
Setiap label memuat bukti: pemegang, kunci fakta, sumber (experience/observation/told), `from`, tick, asal, valence, keyakinan.
Perspektif: `society` (semua NPC), `npc:ID` (satu NPC), `group:ID` (anggota kelompok). Label Traitor dan Leader belum ada
(tidak ada topik pengkhianatan atau kepemimpinan di simulasi); ambang dan daftar label adalah keputusan desain.

## Keterbatasan
- Tidak ada validasi empiris untuk respons NPC maupun ambang reputasi; riset khusus belum dilakukan.
- Kesan pertama berasal dari hash tetap, bukan sifat pemain (pemain tidak punya kepribadian).
- Reputasi tidak meluruh: hanya mengikuti fakta (yang dapat terlupakan lewat mekanisme pengetahuan).
- Log tindakan dibatasi 2000 catatan; asal "player:N" lama tetap sah meski catatannya sudah terbuang.

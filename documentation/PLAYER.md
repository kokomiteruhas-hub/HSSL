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
| Family member | Implemented (kerabat ditetapkan saat `player_create`: orang tua, anak, saudara; divalidasi usia) |
| Friend / enemy | Implemented lewat ikatan NPC→pemain |
| Partner / suami-istri | Implemented sepihak: ikatan NPC→pemain berkonteks `partner`/`spouse`; tidak ada ikatan sisi pemain. Satu pasangan per pemain (aturan HSS) |
| Information source / rumor source | Implemented: `tell` menyimpan fakta `told` dengan `from`=pemain; NPC meneruskannya lewat gosip biasa |
| Event trigger | Implemented: tindakan jadi Activity `player:N`; pemain juga menjadi subjek event dunia (lihat bawah) |
| Subject reputasi | Implemented |
| Subject penilaian moral | Sebagian: tiap tindakan yang dapat dinilai membawa `moral` (norma dunia, nilai netral). Rasa bersalah pemain tidak disimulasikan; kebenaran isi `tell` tidak dinilai |
| NPC memulai interaksi ke pemain | Implemented (lihat bawah) |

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

## NPC memulai interaksi (Tahap 3b)
Tiap jam, bila ada pemain, NPC terjaga di lokasi yang sama dengan pemain (maks. 3 pendekatan baru per jam per pemain,
jeda 12 jam per NPC) dapat mengajukan *Approach* lewat `hsl_npc::decide` atas dua kandidat (pendekatan atau diam).
Jenis: `chat`, `flirt` (ada ketertarikan, kesan > 0,1), `ask_help` (uang < 20, percaya > 0,3), `argue` (dendam > 0,4
dan marah > 0,3), `thank` (ada fakta tolong/hadiah positif), `breakup` (pasangan NPC dengan kehangatan < 0,2 atau dendam > 0,45;
hubungan berakhir seketika dan pemain menerima pemberitahuan). Approach berstatus `pending` sampai pemain menjawab
(`player_respond`: `accept`, `decline`, `apologize`) atau kedaluwarsa 12 jam (`ignored`). Efek jawaban lewat Love Engine,
memori, dan fakta; `ask_help` yang diterima memindahkan uang. Pemain tidak pernah digerakkan oleh HSS.
NPC yang menyerang (`argue`) dinilai Moral Engine dan dapat merasa bersalah.

## Pasangan, nikah, keluarga
- `propose`: syarat ikatan afeksi > 0,45, ketertarikan > 0,35, percaya > 0,4, dan skor kesan + 0,5×afeksi + 0,4×ketertarikan > **0,6**
  (nilai rancangan, tidak dikalibrasi; setara kelonggaran aturan NPC–NPC).
- `marry`: konteks `partner` sejak ≥ 72 jam, komitmen > 0,5, keterikatan > 0,5, kesan + 0,5×komitmen > 0,7. Dicatat di Family sebagai pasangan.
- `breakup`: konteks menjadi `ex`; bercerai bila menikah.
- Keluarga: `player_create` menerima `kin: [{npc, relation}]` (`parent`, `child`, `sibling`); divalidasi (orang tua ≥ 15 tahun
  lebih tua, maks. 2 orang tua, saudara selisih ≤ 25 tahun) dan gagal tanpa efek samping. Tiap kerabat mendapat ikatan konteks `family`.

## Event dunia yang melibatkan pemain
Pemain menjadi subjek Random Event Engine dengan metrik `notoriety`, `renown`, `money` (engine tidak diubah; definisi event
ada di `player.rs`): `player_scandal` (bila notoriety), `player_confrontation` (cabang skandal, memicu `argue`), `player_acclaim`
(bila renown, memicu `thank`). Efek hanya mengenai NPC yang **sudah** memegang bukti tentang pemain; tidak ada NPC yang tahu
karena event. Event hanya ditambahkan ke dunia bila ada pemain, sehingga dunia tanpa pemain identik dengan sebelumnya.

## Batas (3b)
Kematian/pindah rumah NPC yang menikahi pemain tidak dimodelkan untuk pemain (pemain tidak masuk rumah tangga); pemberitahuan
kematian ke pemain belum ada; tidak ada poligami; ambang pendekatan dan pasangan adalah konstanta rancangan yang belum
dikalibrasi; label Traitor/Leader belum ada; GUI belum punya tampilan pemain; belum diuji di Windows atau mesin game.

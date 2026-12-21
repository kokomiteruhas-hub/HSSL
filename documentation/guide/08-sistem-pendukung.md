# Supporting Systems, World State, Player, Events, Interactions, Perception

## Modul pendukung (`modules/*`)
| Modul | Fungsi |
|---|---|
| Family | rumah tangga, orang tua/anak/saudara/pasangan, pernikahan dan perceraian |
| Economy | buku besar tertutup (total uang = dicetak − dimusnahkan), harga, pajak, tunjangan, bagi hasil usaha |
| Career | pemberi kerja, lowongan, upah, promosi |
| Social Groups | kelompok dan keanggotaan |
| Social Media | akun, posting, komentar, like, repost, tren; konten bersumber dari pengetahuan NPC |
| Relationship Graph | graf relasi untuk tampilan (op `graph`) |

## World State
Seluruh keadaan dunia (NPC, ikatan, memori, ekonomi, event, pemain, politik) ada di satu struktur `World`, dapat diekspor sebagai satu dokumen JSON (op `export`) dan diperiksa oleh **Integrity Checker** (op `integrity`, menu Simulation Control).

## Interaksi dan Perception
NPC hanya berinteraksi dengan yang **hadir di lokasi yang sama**. Apa yang diketahui NPC datang dari pengalaman, pengamatan (saksi), kabar orang lain, atau bacaan, dengan tingkat keyakinan yang menurun saat diteruskan. Tidak ada pengetahuan tanpa sumber.

## Player
Pemain adalah entitas kelas satu (id ≥ 1.000.000) yang **dikendalikan game**: HSS tidak pernah menggerakkannya sendiri. Tindakan: `chat`, `gift`, `help`, `comfort`, `insult`, `steal`, `flirt`, `date`, `tell`, `propose`, `marry`, `breakup`. Respons NPC: `accepted`, `neutral`, `rejected`, `received`, lengkap dengan alasan, saksi, dan penilaian moral. NPC juga dapat **mendekati pemain** (kotak masuk; dijawab dengan `accept`/`decline`/`apologize`). Reputasi pemain dihitung dari bukti. Rincian: [PLAYER](#PLAYER).

Di HSS Lab, menu **Player** punya **pemain otomatis**: dengan satu klik pemain menjawab pendekatan NPC, pindah ke tempat yang ramai, lalu berinteraksi sesuai tingkat keakraban, dengan laporan kegiatan berbahasa biasa (op `player_auto`; hanya memakai API pemain yang sudah ada). Kendali manual tetap tersedia.

## Events dunia
Event dunia dapat melibatkan pemain (definisi di `player.rs`); lihat bagian *Event dunia yang melibatkan pemain* di [PLAYER](#PLAYER).

## Siklus hidup dan politik (opsional)
Kelahiran, kematian, pewarisan, pemilu, kebijakan, perubahan norma. Mati secara bawaan; parameter kelahiran dan kematian **dapat diatur** per dunia (`config.demography`, preset standar/stabil/tumbuh/menua/indonesia; lihat [DEMOGRAPHY](#DEMOGRAPHY)). Nilai bawaan adalah **rancangan yang belum dikalibrasi** ke data demografi nyata. Rincian dan temuan jujur: [SOCIETY](#SOCIETY).

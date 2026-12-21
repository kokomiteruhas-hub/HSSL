# Tutorial langkah demi langkah

Semua blok `hss-request` di bawah dijalankan otomatis oleh `tools/test_help.py` terhadap build nyata. Kirim tiap baris sebagai permintaan `hsl_call` (atau POST `/api` ke hsl-server dengan `Content-Type: application/json`).

## 1. Dunia pertama, 30 hari
```hss-request
{"op":"create","seed":1,"config":{"population":50}}
{"op":"step","hours":720}
{"op":"society_stats"}
{"op":"integrity"}
```
`society_stats` memberi hidup, meninggal, lahir, pasangan menikah, pasangan belum menikah, lajang dewasa, dan kejadian hidup terbaru. Di HSS Lab angka yang sama tampil di **Dashboard**.

## 2. Mengamati satu NPC dan hubungannya
```hss-request
{"op":"npc","id":1}
{"op":"relationships","id":1}
{"op":"graph","id":1,"depth":1,"limit":12}
{"op":"inspector","id":1}
```

## 3. Progres tiga engine lain
```hss-request
{"op":"engines"}
{"op":"events","limit":5}
```
Di HSS Lab: menu **Engine Progress**.

## 4. Menambah pemain dan bermain manual
Pemain hanya bisa berinteraksi dengan NPC yang **terjaga dan berada di lokasi yang sama**.
```hss-request
{"op":"player_create","name":"Uji","gender":"L","attracted_to":"P","age":25,"location":"$LOC"}
{"op":"player_act","id":"$PLAYER","action":"chat","target":"$TARGET"}
{"op":"player","id":"$PLAYER","limit":5}
{"op":"player_inbox","id":"$PLAYER","limit":5}
```
(`$LOC`, `$PLAYER`, `$TARGET` hanya penanda di dokumen: lokasi tempat ada NPC terjaga, id pemain yang dibuat, dan id NPC itu.)

## 5. Pemain otomatis
```hss-request
{"op":"player_auto","id":"$PLAYER","steps":5}
```
Hasil: `lines[]` berisi kalimat laporan ("Pemain mengobrol dengan … → diterima"). Di HSS Lab: menu **Player → Nyalakan pemain otomatis**.

## 6. Siklus hidup dan pemilu (opsional)
```hss-request
{"op":"create","seed":2,"config":{"population":60,"lifecycle":true,"politics":true,"year_days":60}}
{"op":"step","hours":2880}
{"op":"population"}
{"op":"politics"}
{"op":"society_stats"}
```

## 7. Uji determinisme
```hss-request
{"op":"seed_check","seed":3,"hours":48}
```
`identical` harus `true`: dua jalan dari seed yang sama menghasilkan SHA-256 keadaan yang sama.

## 8. Menyimpan dan melanjutkan
Lihat [Simpan/muat](#11-simpan-muat). Untuk game: panggil `save` saat keluar dan `load` saat masuk.

Berikutnya: [Integrasi](#12-integrasi), [API Reference](#16-api-reference).

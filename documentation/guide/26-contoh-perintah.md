# Contoh perintah untuk tutorial (untuk developer)

Halaman ini **bukan panduan pemakaian aplikasi**. Isinya perintah setara dengan langkah-langkah di [Tutorial](#13-tutorial) dan [Menyimpan dan memuat](#11-simpan-muat), untuk developer yang ingin memanggil HSS lewat kode. Kirim tiap baris sebagai satu permintaan `hsl_call`, atau POST ke `/api` pada hsl-server dengan `Content-Type: application/json`. Kotak-kotak ini dijalankan otomatis oleh pengujian panduan terhadap build nyata.

Satuan waktu adalah jam simulasi. Perintah `step` memajukan waktu 1 sampai 8784 jam sekaligus. Daftar perintah lengkap: [API Reference](#16-api-reference).

## 1. Buat dunia pertama dan jalankan 30 hari
```hss-request
{"op":"create","seed":1,"config":{"population":50}}
{"op":"step","hours":720}
{"op":"society_stats"}
{"op":"integrity"}
```
Yang terjadi: dunia dibuat, 720 jam (30 hari) berlalu, lalu HSS menghitung ringkasan masyarakat (yang hidup, meninggal, lahir, pasangan menikah, dan lajang) dan memeriksa konsistensi dunia. Di HSS Lab angka itu tampil di **Dashboard**.

## 2. Lihat satu NPC dan hubungannya
```hss-request
{"op":"npc","id":1}
{"op":"relationships","id":1}
{"op":"graph","id":1,"depth":1,"limit":12}
{"op":"inspector","id":1}
```
Yang terjadi: Anda melihat kebutuhan dan perasaan NPC, siapa yang ia kenal, peta hubungannya, dan alasan keputusan terakhirnya.

## 3. Lihat kemajuan tiga engine lain
```hss-request
{"op":"engines"}
{"op":"events","limit":5}
```
Yang terjadi: ringkasan Love (hubungan), Moral (penilaian), dan Random Event (kejadian), tidak hanya NPC.

## 4. Tambah pemain dan bermain manual
Pemain hanya bisa berinteraksi dengan NPC yang **terjaga dan berada di tempat yang sama**. Karena itu pemain dibuat di tempat yang ada NPC-nya.
```hss-request
{"op":"player_create","name":"Uji","gender":"L","attracted_to":"P","age":25,"location":"$LOC"}
{"op":"player_act","id":"$PLAYER","action":"chat","target":"$TARGET"}
{"op":"player","id":"$PLAYER","limit":5}
{"op":"player_inbox","id":"$PLAYER","limit":5}
```
(`$LOC`, `$PLAYER`, `$TARGET` hanya penanda di dokumen: tempat yang ada NPC terjaga, id pemain yang baru dibuat, dan id NPC itu. Pengujian panduan mengisinya sendiri.)

## 5. Biarkan pemain bergerak otomatis
```hss-request
{"op":"player_auto","id":"$PLAYER","steps":5}
```
Yang terjadi: pemain bertindak sendiri dan hasilnya berupa kalimat laporan, misalnya "Pemain mengobrol dengan … → diterima".

## 6. Coba kelahiran, kematian, dan pemilu (opsional)
```hss-request
{"op":"create","seed":2,"config":{"population":60,"lifecycle":true,"politics":true,"year_days":60}}
{"op":"step","hours":2880}
{"op":"population"}
{"op":"politics"}
{"op":"society_stats"}
```
Yang terjadi: dunia berjalan selama 2 tahun simulasi (2880 jam, 1 tahun = 60 hari). Anda bisa melihat siapa lahir, meninggal, dan hasil pemilu.

## 7. Buktikan bahwa hasilnya bisa diulang
```hss-request
{"op":"seed_check","seed":3,"hours":48}
```
Yang terjadi: HSS menjalankan dunia dua kali dari seed yang sama. Hasil `identical` harus `true`, artinya kedua dunia identik sampai ke detail terkecil.

## Simpan, muat, dan cek konsistensi
Folder tempat menyimpan ditentukan oleh game atau aplikasi (parameter `save_root`), bukan oleh HSS. Perintah terkait: `save`, `load` (dengan `slot`), `export`, `import`, `slots`, `slot_delete`, `integrity`.
```hss-request
{"op":"create","seed":5,"config":{"population":20}}
{"op":"step","hours":48}
{"op":"save","slot":"contoh-panduan"}
{"op":"load","slot":"contoh-panduan"}
{"op":"slots"}
{"op":"integrity"}
{"op":"slot_delete","slot":"contoh-panduan"}
```


## Dialog: impor pustaka dan ucapkan
Catatan: tulisan `"@file:path"` hanya singkatan di dokumen ini. Dalam praktik, kirim **isi** berkas JSON itu sebagai nilai `library`.
```hss-request
{"op":"create","seed":7,"config":{"population":30}}
{"op":"step","hours":72}
{"op":"dialogue_import","library":"@file:examples/dialogue/village.json"}
{"op":"dialogue_say","library":"village","speaker":1,"listener":2}
```

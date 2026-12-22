# Sistem pendukung: keluarga, uang, pekerjaan, dan pemain

Selain empat engine, HSS punya beberapa bagian pendukung yang membuat dunia terasa hidup. Halaman ini menjelaskan masing-masing dengan singkat.

## Bagian-bagian dunia
| Bagian | Gunanya |
|---|---|
| **Keluarga** | Rumah tangga: orang tua, anak, saudara, pasangan. Termasuk menikah dan bercerai |
| **Ekonomi** | Uang, harga, pajak, tunjangan, dan hasil usaha. Uang tidak muncul dari kekosongan: total uang = yang dicetak dikurangi yang dimusnahkan |
| **Pekerjaan** | Pemberi kerja, lowongan, gaji, dan promosi |
| **Kelompok sosial** | Kelompok dan siapa anggotanya |
| **Media sosial** | Akun, postingan, komentar, like, dan tren. Isi postingan berasal dari apa yang diketahui NPC |
| **Peta hubungan** | Gambar jaringan hubungan antar NPC (menu Relationship Explorer) |

## Keadaan dunia dan pemeriksa konsistensi
Seluruh isi dunia (NPC, hubungan, ingatan, uang, kejadian, pemain, politik) disimpan dalam satu "keadaan dunia". Anda bisa mengambilnya sebagai satu dokumen JSON (perintah `export`).

**Integrity Checker** memeriksa apakah dunia masih konsisten, misalnya uang tidak bocor dan tidak ada hubungan yang menggantung. Jalankan dari menu **Simulation Control**.

## Siapa bertemu siapa
NPC hanya berinteraksi dengan orang yang **ada di tempat yang sama**. Apa yang diketahui NPC selalu ada sumbernya: mengalami sendiri, melihat, diberi tahu orang lain, atau membaca. Makin sering diteruskan dari mulut ke mulut, makin berkurang keyakinannya. Tidak ada pengetahuan tanpa sumber.

## Pemain
Pemain adalah tokoh khusus yang **dikendalikan game atau Anda**. HSS tidak pernah menggerakkannya sendiri kecuali Anda menyalakan pemain otomatis.

Hal yang bisa dilakukan pemain: mengobrol, memberi hadiah, menolong, menghibur, menghina, mencuri, merayu, kencan, bercerita, melamar, menikah, dan putus. NPC menjawab: menerima, biasa saja, atau menolak, lengkap dengan alasannya. NPC juga bisa **mendatangi pemain**; Anda menjawab dengan terima, tolak, atau minta maaf. Reputasi pemain dihitung dari kejadian nyata. Rincian: [PLAYER](#PLAYER).

### Pemain otomatis (di HSS Lab)
Pemain yang harus digerakkan manual itu melelahkan. Karena itu menu **Player** punya tombol **pemain otomatis**. Satu klik, lalu pemain akan:
1. menjawab pendekatan dari NPC,
2. pergi ke tempat yang ramai,
3. berinteraksi sesuai seberapa akrab ia dengan orang di sana.

Kegiatannya ditulis sebagai laporan berbahasa biasa. Kendali manual tetap tersedia di bagian yang bisa dibuka.

## Kejadian dunia yang melibatkan pemain
Kejadian dunia bisa mengenai pemain juga. Penjelasannya ada di [PLAYER](#PLAYER).

## Siklus hidup dan politik (opsional, mati secara bawaan)
Ini mencakup penuaan, kematian, kelahiran, warisan, pemilu, kebijakan, dan perubahan norma. Nyalakan lewat **World Configuration** (`lifecycle` dan `politics`).

Pola kelahiran dan kematian bisa diatur (`demography`): preset standar, stabil, tumbuh, menua, atau indonesia. Penting diketahui: nilai bawaan adalah rancangan, bukan hasil kalibrasi dengan data nyata. Preset `indonesia` memakai angka dari data publik, tetapi belum ada preset yang terbukti menjaga jumlah penduduk tetap stabil dalam jangka panjang di dunia kecil. Penjelasan jujur: [DEMOGRAPHY](#DEMOGRAPHY) dan [SOCIETY](#SOCIETY).

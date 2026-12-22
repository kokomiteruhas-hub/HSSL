# Menjalankan simulasi: waktu, kecepatan, dan batasan

## Waktu di dunia HSS
Satuan waktu adalah **jam simulasi**. Satu hari = 24 jam. Satu tahun = `year_days` hari (bawaan 30, bisa diubah).

Perintah `step` memajukan waktu 1 sampai 8784 jam sekaligus.

## Siapa yang menggerakkan waktu?
| Cara pakai | Cara waktu berjalan |
|---|---|
| **HSS Lab** | Tekan *Jalankan*. Waktu maju dengan kecepatan 1 sampai 240 jam per detik. *Jeda* menghentikan. Tombol *+1 jam* dan *+1 hari* maju sekali |
| **Game Anda** | Game memanggil `step` sendiri, sesuai jam di game. HSS tidak berjalan di latar belakang dan tidak punya jam sendiri |

## Siapa yang dipertimbangkan NPC?
Setiap jam, NPC hanya melihat pilihan dari **yang ada di dekatnya**: orang di tempat yang sama dan sedang terjaga. NPC yang tidur atau di rumah tidak dihitung sebagai lawan interaksi. Akibatnya, beban hitung lebih ditentukan oleh keramaian satu tempat daripada jumlah seluruh penduduk.

## Seberapa cepat?
Ukuran dari mesin pengembangan Linux (milidetik untuk satu hari simulasi, simulasi saja):

| Penduduk | Sebelum dioptimalkan | Sesudah |
|---|---|---|
| 100 NPC | 100,5 | 46,5 |
| 300 NPC | 444 | 160 |
| 1000 NPC | 1900 | 843 (belum real-time) |

Optimasi tidak mengubah hasil sedikit pun (identik bit demi bit). Simpan dan muat 1000 NPC sekitar 0,8 detik dan 1,2 detik, dengan ukuran sekitar 35 MB. Rincian: [PERFORMANCE](#PERFORMANCE).

Mengukur sendiri: `target/release/hsl-bench --population 300 --days 5`, atau menu **Scenarios & Seeds**, lalu *benchmark*.

## Batasan yang perlu Anda tahu
- Jumlah penduduk: 2 sampai 2000 per dunia.
- Satu dunia melayani satu perintah pada satu waktu (perintah diantre).
- 1000 NPC belum berjalan real-time di mesin pengukuran. Jangan merancang game yang menuntutnya tanpa mengukur di perangkat tujuan.
- Dengan siklus hidup, dunia tetap konsisten (pemeriksaan lolos tiap tahun), tetapi **jumlah penduduk cenderung menyusut**. Pola kelahiran dan kematian bisa diatur, tetapi belum ada pengaturan yang terbukti menjaga penduduk stabil 25 tahun di dunia kecil. Lihat [DEMOGRAPHY](#DEMOGRAPHY).

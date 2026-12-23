# Waktu, kecepatan, dan batasan simulasi

## Waktu di dunia HSS
Satuan waktu adalah **jam simulasi**. Satu hari = 24 jam. Satu tahun = **Hari per tahun** (bawaan **360** hari, bisa diubah di **World Configuration** antara 30 dan 720). Jam di bagian atas layar menulis waktu sebagai `H30 14:00`: hari ke-30, jam 14:00.

## Siapa yang menggerakkan waktu?
Waktu hanya berjalan saat Anda menyuruhnya. HSS tidak berjalan di latar belakang.

| Tombol di **Simulation Control** | Efeknya |
|---|---|
| **Jalankan** | Waktu berjalan terus dengan kecepatan yang dipilih (1, 4, 12, 48, atau 120 jam per detik). Bawaan 12 jam per detik, jadi satu hari berlalu dalam sekitar 2 detik |
| **Jeda** | Waktu berhenti |
| **+1 jam**, **+1 hari**, **+30 hari** | Waktu maju sekali sebesar itu, lalu berhenti sendiri |

Untuk game Anda sendiri, game yang memutuskan kapan waktu maju. Lihat [Memakai HSS di game](#12-integrasi).

## Siapa yang dipertimbangkan NPC?
Setiap jam, NPC hanya melihat pilihan dari **yang ada di dekatnya**: orang di tempat yang sama dan sedang terjaga. NPC yang tidur tidak bisa diajak berinteraksi. Akibatnya, beban hitung lebih ditentukan oleh keramaian satu tempat daripada jumlah seluruh penduduk.

## Seberapa cepat?
Ukuran dari mesin pengembangan Linux (milidetik untuk **satu hari simulasi**, simulasi saja). Komputer Anda bisa berbeda:

| Penduduk | Waktu per hari simulasi |
|---|---|
| 100 NPC | sekitar 47 ms |
| 300 NPC | sekitar 160 ms |
| 1000 NPC | sekitar 843 ms (belum real-time) |

Simpan dan muat 1000 NPC memakan sekitar 0,8 detik dan 1,2 detik, dengan ukuran sekitar 35 MB.

Untuk mengukur komputer Anda sendiri: buka **Scenarios & Seeds**, lalu pakai kartu **Benchmark** ([panduannya](#25-menu-uji)).

## Batasan yang perlu Anda tahu
- Jumlah penduduk: 2 sampai 2000 per dunia.
- Satu dunia melayani satu perintah pada satu waktu. Tombol yang ditekan bersamaan akan diantre.
- Dunia besar (ribuan NPC) berjalan lambat. Pilih kecepatan rendah atau gunakan **+1 hari**.
- Dengan **Siklus hidup**, dunia tetap konsisten (pemeriksaan integritas lolos), tetapi **jumlah penduduk cenderung menyusut** dalam jangka panjang di dunia kecil. Pola kelahiran dan kematian bisa diatur lewat **Preset** di **World Configuration**, tetapi belum ada pengaturan yang terbukti menjaga penduduk stabil selama 25 tahun di dunia kecil. Lihat [DEMOGRAPHY](#DEMOGRAPHY).

Catatan untuk developer: perintah `step` menerima 1 sampai 8784 jam sekaligus. Alat ukur baris perintah `hsl-bench` dijelaskan di [Contoh perintah](#26-contoh-perintah).

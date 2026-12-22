# Cara kerja HSS (gambaran besar)

Halaman ini menjelaskan, dengan bahasa sederhana, apa yang terjadi di dalam dunia HSS. Tidak perlu paham kode.

## Susunannya
Bayangkan sebuah kantor:
- **Empat spesialis** (engine) masing-masing ahli satu hal: NPC (mengambil keputusan), Love (hubungan), Moral (benar-salah), Random Event (kejadian).
- **Seorang manajer** (Simulation Core) mengumpulkan pendapat mereka dan menjalankan dunia.
- **Layar atau game** Anda hanya bicara kepada manajer lewat satu pintu pesan.

Para spesialis tidak saling bicara. Manajerlah yang menyampaikan hasil satu spesialis ke spesialis lain, dalam bentuk angka. Misalnya Moral memberi nilai "seberapa salah", Love memberi nilai "seberapa hangat". Keputusan akhir tetap di tangan NPC Engine.

## Satu pintu pesan
Semua perintah dikirim sebagai pesan teks dalam format **JSON** (cara menulis data yang mudah dibaca komputer). Contoh: "majukan waktu 24 jam" ditulis `{"op":"step","hours":24}`. Balasannya selalu menyatakan berhasil (`ok: true`) atau gagal (`ok: false`) disertai alasan yang bisa dibaca.

## Apa yang terjadi dalam satu jam di dunia?
1. Cuaca bergerak. Setiap 6 jam, Random Event memeriksa apakah ada kejadian yang syaratnya terpenuhi.
2. Kebutuhan (lapar, lelah, butuh teman) dan perasaan NPC berubah.
3. Setiap NPC pergi ke tempatnya: rumah, tempat kerja, taman, pasar, atau warkop.
4. NPC bergiliran dengan urutan acak. Tiap NPC melihat pilihan yang ada di sekitarnya.
5. Jika ada pilihan yang bermasalah (mencuri, berbohong), Moral Engine menilainya. Lalu NPC Engine memilih yang paling cocok.
6. Akibatnya dicatat: hubungan berubah, ingatan baru terbentuk, uang berpindah, rasa bersalah muncul.
7. Tengah malam: ingatan memudar, hubungan meluruh, gaji dan harga diperbarui. Jika fitur siklus hidup dinyalakan: penuaan, kematian, dan kelahiran.

## Mengapa hasilnya bisa diulang?
Dunia HSS memakai "undian" yang sebenarnya dihitung dengan rumus. Selama *seed* dan pengaturan sama, undiannya sama, sehingga dunia yang terbentuk sama persis. Ini sudah diuji, termasuk membandingkan hasil di Linux dan Windows. Jadi Anda bisa mengulang percobaan dan membandingkan.

## Nomor versi
Ada tiga nomor versi yang tidak perlu Anda hafal: versi API ("1.0"), versi format simpanan (5), dan versi antarmuka C ("1.0"). Simpanan dari versi lama dibaca dan disesuaikan otomatis. Simpanan dari versi yang lebih baru ditolak, supaya data tidak rusak.

## Ingin lebih dalam?
Lihat bagian **Teknis lanjutan**: [Detail engine untuk developer](#20-detail-engine), [Konfigurasi lanjutan](#19-konfigurasi-lanjutan), dan dokumen [ARCHITECTURE](#ARCHITECTURE).

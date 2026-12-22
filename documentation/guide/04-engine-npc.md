# NPC Engine: otak penduduk

## Apa gunanya?
NPC Engine memutuskan **apa yang dilakukan seorang NPC sekarang**: tidur, makan, bekerja, ngobrol, atau pergi ke tempat lain. Keputusannya tidak acak. Ia dipengaruhi oleh kepribadian, kebutuhan, perasaan, ingatan, dan hubungan NPC itu.

## Seperti apa isi kepala seorang NPC?
Setiap NPC punya **Mind** (pikiran) yang berisi:
- **Kepribadian** (lima sifat, disebut Big Five): misalnya pemalu atau mudah bergaul.
- **Kebutuhan**: energi, lapar, ingin bersosialisasi, hiburan, dan tujuan.
- **Perasaan**: senang, sedih, marah, takut, stres.
- **Ingatan**: kejadian yang dialami. Ingatan lama bisa memudar.
- **Pengetahuan**: apa yang ia tahu, dan dari mana (mengalami sendiri, melihat, diceritakan, atau membaca).
- **Tujuan** dan kebiasaan yang dipelajari.

## Bagaimana ia memilih?
Bayangkan setiap pilihan diberi nilai. Nilai itu dari menjumlahkan: seberapa butuh, cocok dengan kepribadian, cocok dengan perasaan, mendukung tujuan, pernah berhasil atau tidak, ingatan terkait, hubungan dengan orang lain, dan penilaian moral. Ditambah sedikit "keacakan". Pilihan dengan nilai tertinggi menang.

Lima faktor terbesar dari tiap keputusan disimpan, jadi Anda selalu bisa melihat **kenapa** NPC memilih sesuatu.

## Di HSS Lab: di mana melihatnya?
| Menu | Yang bisa dilihat |
|---|---|
| **Life Monitor** | Kebutuhan, perasaan, ingatan terkuat, pengetahuan, dan tujuan satu NPC |
| **Engine Inspector** | Nilai tiap pilihan dan alasannya, ingatan yang dipakai, penilaian moral |
| **Engine Progress** | Ringkasan pilihan yang diambil seluruh penduduk |

Langkah: pilih NPC di menu, lalu buka **Engine Inspector** untuk melihat alasan keputusan terakhirnya.

## Memakainya sendiri di game
NPC Engine bisa dipakai tanpa dunia HSS. Lihat [Ekspor SDK dan engine](#18-ekspor-sdk-engine) dan, untuk developer, [Detail engine](#20-detail-engine).

Status: **Implemented & Tested** (uji unit, kriteria evaluasi N1 sampai N5, C ABI, Python; CI Linux dan Windows).

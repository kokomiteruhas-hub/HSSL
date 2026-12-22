# Random Event Engine: kejadian di dunia

## Apa gunanya?
Random Event Engine memunculkan **kejadian** seperti hujan lebat, wabah, panen, atau keributan. Kejadiannya bukan "acak buta": ia hanya muncul bila syaratnya terpenuhi, dan setiap kejadian mencatat sebabnya.

## Cara kerjanya
Daftar kejadian ditulis sebagai data (berkas JSON), jadi Anda bisa menggantinya. Setiap kejadian punya:
- **Syarat**: misalnya "curah hujan di atas sekian" atau "banyak orang sakit".
- **Peluang**: seberapa mungkin terjadi bila syarat terpenuhi.
- **Durasi dan dampak**: berapa lama dan apa pengaruhnya.
- **Kejadian lanjutan**: satu kejadian bisa memicu kejadian berikutnya.

Catatan sebabnya berisi: nilai yang membuat syarat terpenuhi, peluang, hasil undian, dan kejadian induknya.

## Di HSS Lab: di mana melihatnya?
| Menu | Yang bisa dilihat |
|---|---|
| **Event History** | Setiap kejadian beserta sebab, syarat, peluang, dan dampaknya |
| **Engine Progress** | Jumlah kejadian, yang berantai, per kategori, yang sedang berlangsung |
| **Dashboard** | Kejadian yang sedang berlangsung |

## Memakainya sendiri di game
Lihat [Ekspor SDK dan engine](#18-ekspor-sdk-engine) dan [Detail engine](#20-detail-engine) (termasuk bentuk state awal).

Status: **Implemented & Tested** (uji unit, evaluasi E1 sampai E4, C ABI, Python; CI Linux dan Windows).

# BACA DULU: petunjuk untuk AI/developer yang membangun aplikasi di atas paket ini

Dokumen ini ditulis untuk AI atau developer yang menerima paket serah-terima HSS (Human Society Simulator) dan harus memakainya untuk membangun **aplikasi pembuat game RPG yang berjalan di atas Godot** (RPG Creator). Baca seluruhnya sebelum menulis kode. Jangan mengarang fitur yang tidak tertulis di sini atau di `docs/`.

## 1. Apa yang Anda pegang
Paket ini berisi **empat engine mentah** yang berdiri sendiri, bukan simulator dunia penuh:

| Engine | Tugasnya | Keluaran yang berguna |
|---|---|---|
| NPC | ingatan, emosi, kebutuhan, kepribadian, keputusan satu NPC | `mind` (status NPC), `memories`, `decision.ranked` |
| Love | ikatan antara dua orang | `bond` (affection, trust, attraction, attachment, commitment, resentment, jealousy, grief, familiarity), `warmth`, `love_type` |
| Moral | menilai tindakan benar atau salah | `score`, `conflicts`, `justification` |
| Random Event | kejadian acak berdasarkan syarat dunia | `fired` (kejadian yang terpicu), `state` |

Yang **tidak ada** di paket ini: dunia, peta, jam, daftar penduduk, kelahiran, keluarga, ekonomi, reputasi, dan **pustaka dialog/narasi**. Semua itu milik aplikasi Anda. Modul dialog HSS hanya ada di paket SDK penuh dan bukan engine kelima. Cara membuat narasi dari engine mentah dijelaskan di `NARASI_DENGAN_ENGINE.md`.

## 2. Peta isi paket
```
BACA_DULU_UNTUK_AI.md        dokumen ini
NARASI_DENGAN_ENGINE.md      cara membuat dialog/narasi dari keluaran engine
PANDUAN_RPG_CREATOR.md       pola pembungkus HssBrain.gd, apa yang harus disimpan
MANIFEST.json                daftar berkas + SHA-256 (verifikasi sebelum dipakai)
godot_project/
  bin/                       jembatan hsl_gdext_engines + pustaka engine (.dll Windows atau .so Linux)
  hsl_engines.gdextension    pendaftaran GDExtension (Godot 4.4+ standar, tanpa .NET)
  main.gd                    contoh pemanggilan keempat engine (dijalankan di CI)
  hss_narrative.gd           contoh pemilih dialog (aplikasi Anda yang memiliki, bukan engine)
  data/narasi_contoh.json    contoh pustaka dialog
docs/                        dokumen tiap engine (op, parameter, hasil)
```

## 3. Cara memanggil engine dari GDScript
Kelas `HslEngine` (RefCounted) punya empat metode: `npc`, `love`, `moral`, `events`. Masing-masing menerima satu String JSON dan mengembalikan satu String JSON. (`eng.call("npc", json)` sama dengan `eng.npc(json)`; contoh di `main.gd` memakai bentuk pertama.)
```gdscript
var eng = ClassDB.instantiate("HslEngine")
var res = JSON.parse_string(eng.npc(JSON.stringify({"op": "new_mind", "id": 1, "seed": 5})))
# res = {"ok": true, "result": {...}, "api_version": "1.0"}  atau  {"ok": false, "error": "..."}
```
Selalu periksa `ok`. Engine yang tidak ikut paket mengembalikan `{"ok":false,"error":"engine <nama> tidak disertakan dalam paket ini"}`.

## 4. Empat aturan yang paling sering membuat kode gagal
1. **Engine tidak punya ingatan.** Setiap panggilan berdiri sendiri. Anda menyimpan `mind`, `bond`, dan `state` event, lalu mengirimnya lagi pada panggilan berikutnya, dan memasukkannya ke data simpanan game.
2. **Angka JSON Godot selalu float.** `JSON.parse_string` mengubah `1` menjadi `1.0`, sedangkan engine menolak `1.0` untuk id, tick, dan hitungan ("diharapkan integer"). Sebelum mengirim ulang status, ubah setiap float yang bulat menjadi int. Contoh fungsinya: `fix_ints` di `main.gd`. Engine menerima int juga untuk field desimal, jadi aturan itu aman dipakai menyeluruh.
3. **Seed dan tick milik Anda.** Hasil deterministik hanya jika Anda memberi `seed` dan `tick` yang konsisten. Buat seed dari penghitung game (misalnya `base_seed * 1000 + tick`), bilangan bulat kecil, bukan dari seed yang dikembalikan engine.
4. **Teks tidak dibuat engine.** Tidak ada LLM atau AI pembuat teks di sini. Kalimat berasal dari pustaka yang ditulis manusia; HSS hanya memberi angka yang dipakai untuk memilih kalimat.

## 5. Op yang sudah dipakai dan diuji (Godot 4.4.1 dan 4.8, CI)
| Engine | Op | Masukan penting | Hasil penting |
|---|---|---|---|
| npc | `new_mind` | `id`, `seed` | `mind` |
| npc | `experience` | `mind`, `tick`, `kind`, `about`, `valence` (-1..1), `intensity`, `origin` | `mind` baru, `memory_id` |
| npc | `retrieve` | `mind`, `tick`, `about`, `limit` | `memories[{kind,valence,score,about,id}]`, `mind` |
| npc | `tick` | `mind`, `hours` (dan `tick`) | `mind` baru |
| love | `new_bond` | `from`, `to`, `context` (mis. `acquaintance`), `tick` | `bond` |
| love | `apply` | `bond`, `stimulus` (mis. `chat`, `insulted`, `help_received`, `gift_received`, `flirt_received`, `date`, `breakup`, `argue`, `betrayed`), `intensity`, `temperament`, `tick`, `origin` | `bond` baru, `warmth`, `love_type` |
| moral | `standard_norms` | (tidak ada) | norma bawaan |
| moral | `evaluate` | `values`, `act`, `norms`, `situation` | `score`, `conflicts`, `justification` |
| events | `default_defs` | (tidak ada) | definisi event bawaan |
| events | `step` | `defs`, `state`, `seed`, `tick`, `subjects`, `world` | `state` baru, `fired[{def,title,start,end,effects,cause}]`, `seed` |

Op lain (mis. `npc.decide`, `npc.consolidate`, `love.decay`, `love.describe`, `moral.aftermath`) ada di `docs/`. Op yang ada di dokumen tetapi tidak dipakai contoh di sini **belum diuji di Godot** oleh paket ini; jalankan sendiri sebelum bergantung padanya. Stimulus yang tidak dikenal ditolak dengan `stimulus tidak dikenal`.

## 6. Apa yang harus Anda bangun (garis besar)
1. Satu skrip pembungkus (`HssBrain.gd`, polanya di `PANDUAN_RPG_CREATOR.md`) sebagai satu-satunya pintu ke `HslEngine`.
2. Penyimpanan status per NPC (`mind`), per pasangan (`bond`), dan event, ikut data simpanan game.
3. Penghubung antara kejadian di game dan engine: tiap kejadian relevan (ngobrol, memberi hadiah, menghina, menolong, hujan lebat) diubah menjadi panggilan `npc.experience`, `love.apply`, atau `moral.evaluate`.
4. Lapisan narasi: bangun konteks dari keluaran engine, pilih kalimat dari pustaka (`NARASI_DENGAN_ENGINE.md`).
5. Antarmuka editor yang membuat pengguna aplikasi Anda mengatur kepribadian, nilai moral, dan pustaka dialog tanpa menyentuh JSON engine.

## 7. Status yang jujur
| Hal | Status |
|---|---|
| Keempat engine dipanggil dari GDScript (Windows dan Linux x64, Godot 4.4.1 dan 4.8, tanpa tampilan) | Tested (CI) |
| `hss_narrative.gd` dan `narasi_contoh.json` | lihat bagian status di `NARASI_DENGAN_ENGINE.md` |
| Dipakai di dalam RPG Creator | Not tested |
| Game hasil ekspor (export template Godot) membawa pustaka | Not tested |
| Android, macOS, web | Not supported (tidak ada pustakanya) |
| Lisensi | belum ditetapkan oleh pemilik proyek; tanyakan sebelum menyebarkan |

Jangan menyatakan fitur "berhasil" tanpa menjalankannya. Jika ada yang tidak jelas, tulis asumsi Anda secara eksplisit dan uji.

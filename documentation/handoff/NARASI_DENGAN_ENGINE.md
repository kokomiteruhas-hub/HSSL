# Membuat narasi dan dialog dari engine mentah HSS

Untuk AI/developer yang membangun aplikasi di atas paket serah-terima HSS. Dokumen ini menjelaskan **bagaimana keluaran keempat engine dipakai untuk menghasilkan dialog dan narasi** di aplikasi Anda. Narasi **bukan engine kelima** dan tidak ikut di dalam pustaka engine.

## 1. Gagasan inti
Engine HSS tidak menulis kalimat. Mereka menghasilkan **angka yang bisa dijelaskan**: seberapa marah NPC, seberapa hangat hubungannya, apa yang ia ingat, kejadian apa yang sedang berlangsung. Narasi dibuat dalam tiga lapisan, dan **hanya lapisan pertama yang disediakan HSS**:

```
1. Engine (disediakan)        angka: mind, bond, memories, fired events, moral score
        |
2. Konteks (Anda bangun)      kamus bersarang: speaker.emotion.anger, relationship.warmth, memory.keys, flags.heavy_rain ...
        |
3. Pustaka + pemilih (Anda)   penulis menulis kalimat + syarat; pemilih memilih kalimat yang cocok dengan konteks
```
Analoginya kotak kartu percakapan. Penulis menulis kartunya. Engine memberi tahu keadaan. Pemilih mengambil kartu yang pas. Tidak ada AI pembuat teks; hasil pilihan deterministik.

## 2. Dari keluaran engine ke jalur konteks
Nama jalur di bawah mengikuti pustaka dialog HSS (`docs/DIALOGUE.md` di paket SDK), supaya pustaka yang ditulis untuk satu sisi mudah dipindah ke sisi lain.

| Jalur konteks | Diambil dari | Catatan |
|---|---|---|
| `speaker.emotion.joy / sadness / anger / fear / stress` | `mind.emotions` (npc) | 0 sampai 1 |
| `speaker.need.energy / food / social / safety / purpose / fun` | `mind.needs` (npc) | 0 sampai 1 |
| `speaker.personality.openness / conscientiousness / extraversion / agreeableness / neuroticism` | `mind.personality` (npc) | 0 sampai 1 |
| `speaker.values.empathy / honesty / fairness / loyalty / responsibility / principle` | nilai moral NPC yang Anda simpan sendiri (masukan `values` untuk `moral.evaluate`) | milik game |
| `speaker.name`, `listener.name`, `speaker.id`, `listener.id` | data game | milik game |
| `relationship.affection / trust / attraction / attachment / commitment / resentment / jealousy / grief / familiarity` | `bond` dari `love.apply` | 0 sampai 1 |
| `relationship.warmth`, `relationship.love_type` | `warmth` dan `love_type` dari hasil `love.apply` | warmth bisa negatif |
| `relationship.context` | `bond.context` (mis. `acquaintance`, `spouse`) | |
| `memory.keys` | daftar `kind` dari `npc.retrieve` (mis. `insult_received`, `help_received`) | pakai `about` = lawan bicara |
| `memory.valence`, `memory.recent_count` | rata-rata `valence` dan jumlah hasil `npc.retrieve` | |
| `flags.<nama>` | kejadian dari `events.step`: simpan `fired[]` (punya `def`, `start`, `end`) lalu setel `flags.<def>` = true selama tick berada di antara `start` dan `end` | contoh `flags.heavy_rain` |
| `time.hour / day / part / tick` | jam game Anda | `part` (pagi/siang/sore/malam) pembagiannya milik Anda |
| `moral.score`, `moral.conflicts` | hasil `moral.evaluate` untuk tindakan yang baru terjadi | jalur tambahan buatan game, bukan bagian HSS |
| `flags.<cerita>` | story flag milik game (quest) | |

Yang **tidak** disediakan engine mentah dan harus dari game Anda: siapa berada di mana, jam, reputasi, hubungan keluarga, pasangan, kabar yang beredar dari mulut ke mulut, dan isi dunia. Jalur yang tidak Anda isi sebaiknya dibiarkan tidak ada: syarat yang memakai jalur yang tidak ada **tidak pernah lolos**.

## 3. Format pustaka
Satu berkas JSON. Hanya `id`, `topic`, dan `text` wajib.
```json
{"id":"desa","version":1,"lines":[
 {"id":"sapa_dendam","topic":"greeting","text":"Jangan ajak saya bicara sekarang, {listener.name}.",
  "when":{"all":[{"path":"relationship.resentment","op":">","value":0.1},
                 {"path":"relationship.trust","op":"<","value":0.5}]},
  "priority":5,"weight":1,"cooldown_hours":24,
  "requires_flags":[],"forbids_flags":[],"sets_flags":[],"suggested_action":""},
 {"id":"sapa_biasa","topic":"greeting","text":"Halo, {listener.name}. Selamat {time.part}.","priority":0}
]}
```
- **Syarat `when`:** `all` (semua), `any` (salah satu), `not`, atau daun `{path, op, value}`. Operator: `==  !=  <  <=  >  >=  in  contains  exists  between`.
- **Teks:** `{jalur}` diganti nilai dari konteks (`{listener.name}`).
- **`priority`:** makin tinggi makin diutamakan. **`weight`:** bobot undian di antara kandidat yang sama kuat.
- **`cooldown_hours`, `once`, `once_per_listener`:** anti-pengulangan.
- **`requires_flags` / `forbids_flags`:** baris hanya muncul bila flag cerita ada (atau tidak ada).
- **`sets_flags` dan `suggested_action`:** hanya **saran**. Game yang memutuskan apakah dijalankan.

Aturan menulis yang baik: setiap topik **wajib punya satu baris cadangan** (tanpa `when`, `priority` 0) supaya NPC tidak pernah diam. Baris yang lebih spesifik diberi `priority` lebih tinggi daripada baris umum.

## 4. Cara pemilih bekerja (contoh di `godot_project/hss_narrative.gd`)
1. Ambil baris dengan `topic` yang diminta.
2. Buang baris yang flag-nya tidak cocok atau `when`-nya tidak terpenuhi.
3. Buang baris yang diblokir anti-pengulangan (cooldown, `once`, `once_per_listener`) berdasarkan riwayat ucapan.
4. Ambil `priority` tertinggi, lalu yang syaratnya paling spesifik (paling banyak syarat daun).
5. Pilih satu dengan undian berbobot yang deterministik dari `seed`, `tick`, pembicara, dan lawan bicara.
6. Ganti `{jalur}` di teks dan catat ke riwayat.

Contoh ini **disederhanakan**. Modul dialog di paket SDK (`hsl_api`, op `dialogue_*`) punya tambahan yang tidak ada di sini: penundaan baris yang baru diucapkan, bobot yang menurun menurut pemakaian, percabangan `choices`, `dialogue_explain`, dan `dialogue_test`. Hasil pilihan keduanya tidak dijamin sama. Bila aplikasi Anda butuh fitur itu, tambahkan sendiri atau pakai paket SDK untuk bagian dialog.

## 5. Alur satu percakapan
Misal NPC A (id 1) menyapa B (id 2) di tick 120.
1. **Ambil status** `mind` A, `bond` A ke B, dan flag aktif dari penyimpanan game.
2. **`npc.retrieve`** dengan `mind` A, `tick` 120, `about` 2, `limit` 3. Hasilnya `memories` (dan `mind` baru yang harus Anda simpan).
3. **Bangun konteks** (bagian 2). `warmth` dan `love_type` diambil dari hasil `love.apply` terakhir yang Anda simpan.
4. **Pilih kalimat:** `say("greeting", ctx, tick, seed)`.
5. **Tampilkan** teksnya. Bila baris punya `choices`, tampilkan pilihan, lalu pilih baris berikutnya dengan syarat yang dievaluasi ulang.
6. **Umpan balik ke engine.** Mengucapkan kalimat **tidak** mengubah apa pun di engine. Game yang memutuskan akibatnya: pemain memilih jawaban kasar, maka panggil `love.apply` (stimulus `insulted`), `npc.experience` untuk B (kind `insult_received`, `about` = 1), dan bila perlu `moral.evaluate`. Simpan semua status baru.
7. **Simpan riwayat ucapan** bersama data simpanan game supaya anti-pengulangan berlanjut setelah game dimuat ulang.

## 6. Pola cerita yang bisa dibangun dari ini
| Keinginan | Caranya |
|---|---|
| NPC menyapa sesuai hubungan | topik `greeting`, syarat pada `relationship.*` |
| NPC mengingat kejadian lama | syarat `memory.keys contains help_received` (isi dari `npc.retrieve`) |
| NPC bereaksi pada cuaca/kejadian dunia | `flags.<def>` dari `events.step`, `requires_flags` |
| NPC marah sampai tidak mau bicara | syarat `speaker.emotion.anger > 0.5` dengan `priority` tinggi |
| NPC memulai percakapan | aturan pemicu milik game (mis. saat `relationship.warmth` melewati batas atau kebutuhan `social` rendah), lalu `say(topic, ...)` |
| Quest | story flag milik game lewat `requires_flags`, `sets_flags` sebagai saran |
| NPC menilai tindakan pemain | `moral.evaluate`, lalu topik `reaction` dengan syarat pada `moral.score` |

## 6b. Hal yang tidak dilakukan HSS
HSS tidak menulis cerita, tidak mengarang dialog baru, dan tidak menjalankan quest. Dialog antar-NPC yang mengubah keadaan, lokalisasi, dan pemicu otomatis dari simulasi juga tidak ada; semuanya urusan aplikasi Anda.

## 7. Berkas contoh dan status
- `godot_project/hss_narrative.gd`: pemilih dialog (`load_library`, `build_context`, `evaluate`, `say`).
- `godot_project/data/narasi_contoh.json`: enam baris contoh (topik `greeting` dan `weather`).
- `godot_project/main.gd`: blok "Narasi" menjalankan alur: NPC mengalami hinaan, ikatan menerima `insulted`, konteks dibangun dari keluaran engine nyata, lalu `say` dipanggil.

| Bagian | Status |
|---|---|
| Alur engine → konteks → kalimat dijalankan di Godot headless (Windows dan Linux, Godot 4.4.1 dan 4.8) | Tested (CI) |
| Dipakai di dalam RPG Creator | Not tested |
| Kecocokan hasil dengan modul dialog SDK | Not tested, tidak dijamin sama |

Bukti: run gdext 51202105681, empat job hijau (Linux dan Windows, Godot 4.4.1 dan 4.8). Enam pemeriksaan `narasi.say` lolos: ingatan dihina memilih "saya belum lupa kata-katamu", baris yang sama ditahan cooldown lalu baris dendam terpilih, tanpa ikatan jatuh ke baris bawaan, flag `heavy_rain` memilih baris hujan, tanpa flag jatuh ke baris cadangan, dan topik tanpa baris memberi galat yang jelas. Uji ini hanya memeriksa contoh kecil (enam baris), bukan pustaka sungguhan.

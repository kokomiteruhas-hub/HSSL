# Memakai engine mentah di RPG Creator (atau aplikasi lain di atas Godot)

Halaman ini untuk Anda yang membuat **aplikasi pembuat game** di atas Godot, seperti RPG Creator. Aplikasi Anda memakai engine mentah HSS supaya para pembuat game (pemain aplikasi Anda) bisa memakai "otak" NPC, cinta, moral, dan kejadian acak tanpa perlu mengerti engine-nya.

> **Status jujur.** Yang sudah diuji: engine mentah dipanggil dari GDScript di Godot 4.4.1 dan 4.8 (Windows dan Linux, tanpa tampilan, lewat CI). Yang **belum** diuji: dipakai di dalam RPG Creator itu sendiri, dan game yang sudah diekspor dengan export template Godot. Uji dua hal itu sebelum Anda menjanjikannya kepada pengguna.

## Gambaran besar

```
Pemain aplikasi  →  editor RPG Creator  →  HssBrain.gd  →  HslEngine  →  hsl_npc / hsl_love / hsl_moral / hsl_events
 (pembuat game)       (dialog, peta)        (satu pintu)    (jembatan)      (engine mentah, tanpa ingatan)
```

Tiga hal yang perlu dipahami:

1. **Engine tidak punya ingatan.** Setiap panggilan berdiri sendiri. Data NPC (`mind`), ikatan (`bond`), dan state event harus disimpan oleh aplikasi Anda, lalu dikirim lagi di panggilan berikutnya. Analoginya kalkulator: ia menghitung, tetapi tidak mengingat angka kemarin.
2. **Satu pintu.** Buat satu skrip (di sini `HssBrain.gd`) yang menjadi satu-satunya tempat memanggil `HslEngine`. Bagian lain aplikasi cukup memanggil `HssBrain`.
3. **Angka dari JSON Godot selalu desimal.** `1` kembali sebagai `1.0`, dan engine menolak `1.0` untuk id atau tick. Fungsi `fix_ints` di bawah mengubahnya kembali. Pasang di satu tempat saja: di `HssBrain`.

## Langkah 1: Pasang berkasnya

1. Di HSS Lab buka menu ekspor engine mentah, pilih engine yang diperlukan, centang **Pustaka**, lalu ekspor.
2. Buka `MANIFEST.json` di hasil ekspor. Daftar `warnings` harus kosong. Jika ada isi, pustaka belum lengkap: jangan lanjut.
3. Salin ke proyek Godot aplikasi Anda:
   - isi `godot_project/bin/` ke folder `bin/` (berisi `hsl_gdext_engines` dan pustaka engine yang dipilih),
   - `godot_project/hsl_engines.gdextension` ke akar proyek.
4. Buka proyek di Godot 4.4 atau lebih baru (edisi standar). Kelas `HslEngine` sekarang tersedia.

Untuk dua langkah terakhir ada skrip bantu: `python tools/package_handoff.py <folder-ekspor>` menyusun zip serah-terima yang berisi hanya berkas yang perlu (lihat bagian akhir).

## Langkah 2: Tulis `HssBrain.gd`

Salin lalu sesuaikan. Skrip ini dibangun dari contoh yang sudah dijalankan di CI (`godot_project/main.gd` pada hasil ekspor).

```gdscript
# HssBrain.gd - satu-satunya pintu ke engine HSS. Daftarkan sebagai Autoload bila perlu.
extends Node

var _eng
var _norms: Dictionary = {}      # norma moral standar (disimpan sekali)
var _event_defs: Array = []      # definisi event (disimpan sekali)

func _ready() -> void:
	assert(ClassDB.class_exists("HslEngine"), "GDExtension HSS tidak termuat: periksa bin/ dan hsl_engines.gdextension")
	_eng = ClassDB.instantiate("HslEngine")

# --- bagian teknis: panggil engine dan rapikan angka ---
func _call(engine: String, req: Dictionary) -> Dictionary:
	var parsed = JSON.parse_string(_eng.call(engine, JSON.stringify(_fix(req))))
	return parsed if parsed is Dictionary else {"ok": false, "error": "respons bukan JSON"}

func _fix(v):
	if v is Dictionary:
		var out := {}
		for k in v: out[k] = _fix(v[k])
		return out
	if v is Array: return v.map(func(x): return _fix(x))
	if v is float and v == floor(v) and abs(v) < 9.0e15: return int(v)
	return v

func available(engine: String) -> bool:
	return not str(_call(engine, {"op": "tidak_ada"}).get("error", "")).contains("tidak disertakan")

# --- NPC: data NPC (mind) disimpan oleh pemanggil, dikirim lagi tiap panggilan ---
func npc_new(id: int, seed: int) -> Dictionary:
	return _call("npc", {"op": "new_mind", "id": id, "seed": seed}).get("result", {})

func npc_experience(mind: Dictionary, tick: int, kind: String, about: int, valence: float, intensity: float, origin: String) -> Dictionary:
	var r := _call("npc", {"op": "experience", "mind": mind, "tick": tick, "kind": kind, "about": about,
		"valence": valence, "intensity": intensity, "origin": origin})
	return r.get("result", {}).get("mind", mind)   # mind baru: simpan menggantikan yang lama

func npc_tick(mind: Dictionary, tick: int, hours: int) -> Dictionary:
	return _call("npc", {"op": "tick", "mind": mind, "hours": hours, "tick": tick}).get("result", {}).get("mind", mind)

# --- Love: ikatan (bond) antara dua NPC ---
func bond_new(from_id: int, to_id: int, context: String, tick: int) -> Dictionary:
	return _call("love", {"op": "new_bond", "from": from_id, "to": to_id, "context": context, "tick": tick}).get("result", {})

func bond_apply(bond: Dictionary, stimulus: String, intensity: float, temperament: Dictionary, tick: int) -> Dictionary:
	var r := _call("love", {"op": "apply", "bond": bond, "stimulus": stimulus, "intensity": intensity,
		"temperament": temperament, "tick": tick, "origin": "game"})
	return r.get("result", {})                      # berisi "bond" (baru), "warmth", "love_type"

# --- Moral: menilai satu tindakan ---
func moral_judge(values: Dictionary, act: Dictionary, situation: Dictionary) -> Dictionary:
	if _norms.is_empty(): _norms = _call("moral", {"op": "standard_norms"}).get("result", {})
	return _call("moral", {"op": "evaluate", "values": values, "act": act, "norms": _norms, "situation": situation}).get("result", {})

# --- Event: satu langkah kejadian acak; state disimpan oleh pemanggil ---
func events_new_state() -> Dictionary:
	return {"next_uid": 0, "active": [], "pending": [], "cooldown": {}}

# Seed dibuat dari penghitung game (bukan seed keluaran engine): selalu bilangan bulat kecil dan hasilnya bisa diulang.
func events_step(state: Dictionary, world: Dictionary, subjects: Array, tick: int, base_seed: int) -> Dictionary:
	if _event_defs.is_empty(): _event_defs = _call("events", {"op": "default_defs"}).get("result", [])
	var r := _call("events", {"op": "step", "defs": _event_defs, "state": state, "seed": base_seed * 1000 + tick,
		"tick": tick, "subjects": subjects, "world": world})
	return r.get("result", {"state": state, "fired": []})   # "state" baru dan daftar "fired"
```

Contoh pemakaian dari bagian lain aplikasi:

```gdscript
var mind := HssBrain.npc_new(1, 5)
mind = HssBrain.npc_experience(mind, 1, "greet", 2, 0.5, 0.4, "game:1")
mind = HssBrain.npc_tick(mind, 2, 1)

var bond := HssBrain.bond_new(1, 2, "acquaintance", 0)
var r := HssBrain.bond_apply(bond, "chat", 0.6, {"extraversion": 0.5, "agreeableness": 0.5, "neuroticism": 0.5, "openness": 0.5}, 3)
bond = r.get("bond", bond)
```

Catatan: pemanggilan `npc_experience`, `bond_apply` (`chat`), `moral_judge`, dan `events_step` di atas sama dengan yang dijalankan oleh contoh proyek di CI. Pembungkus `HssBrain` itu sendiri adalah susunan baru dari panggilan-panggilan itu. Belum dijalankan sebagai skrip terpisah; uji sebelum dipakai.

## Langkah 3: Simpan statusnya di data game

Engine tidak menyimpan apa pun, jadi ini tanggung jawab aplikasi Anda. Masukkan ke berkas simpanan game:

| Yang disimpan | Dari mana | Dikirim lagi ke |
|---|---|---|
| `mind` setiap NPC | hasil `new_mind`, `experience`, `tick` | `npc` |
| `bond` setiap pasangan NPC | hasil `new_bond`, `apply` | `love` |
| `state` event | hasil `step` | `events` |
| penghitung `tick` dan `base_seed` | milik game | semua engine |

Saat game dimuat, baca data itu lalu jalankan lewat `JSON.parse_string` dan `_fix` (sudah ditangani `HssBrain`). Jika tick atau seed tidak konsisten, hasilnya tidak bisa diulang.

## Langkah 4: Ikut ke game hasil ekspor

Game yang dibuat pengguna aplikasi Anda juga harus membawa pustaka HSS. Artinya hasil ekspor game harus menyertakan `bin/*.dll` (atau `.so`) dan `.gdextension`. **Ini belum diuji.** Uji: ekspor satu game contoh dari aplikasi Anda, jalankan di komputer bersih, lalu pastikan `ClassDB.class_exists("HslEngine")` bernilai benar.

## Dialog dan narasi dari engine mentah
Engine mentah tidak menulis kalimat, dan modul dialog HSS tidak ikut di dalamnya. Tetapi keluaran engine (perasaan, ikatan, ingatan, kejadian) bisa dipakai untuk memilih kalimat dari pustaka yang ditulis penulis game. Caranya: ubah keluaran engine menjadi "konteks", lalu pilih kalimat yang syaratnya cocok. Penjelasan lengkap, tabel jalur konteks, format pustaka, dan alur satu percakapan ada di dokumen `NARASI_DENGAN_ENGINE.md` di zip serah-terima. Contoh kodenya: `godot_project/hss_narrative.gd` dan `godot_project/data/narasi_contoh.json`.

Zip serah-terima juga memuat `BACA_DULU_UNTUK_AI.md`, petunjuk singkat untuk AI atau developer yang akan membangun aplikasinya: apa isi paket, aturan yang sering membuat kode gagal, dan status uji yang jujur.

## Batasan yang harus Anda ketahui

- Pustaka tersedia untuk **Windows 64-bit dan Linux 64-bit** saja. Android, macOS, dan web belum didukung.
- Versi Godot yang diuji: 4.4.1 dan 4.8.
- Engine yang tidak dipilih saat ekspor mengembalikan `{"ok": false, "error": "engine <nama> tidak disertakan dalam paket ini"}`. Gunakan `available()` untuk memeriksa.
- Lisensi pustaka belum ditetapkan. Tetapkan sebelum menyebarkannya ke pengguna aplikasi Anda.

## Zip serah-terima

`tools/package_handoff.py` membuat satu zip berisi **keempat engine** (NPC, Love, Moral, Event), jembatan Godot, proyek contoh, dokumen, panduan ini, `BACA_DULU_UNTUK_AI.md`, dan `NARASI_DENGAN_ENGINE.md`. Tanpa sumber dan tanpa berkas yang tidak dipakai:

```
python tools/package_handoff.py <folder-ekspor> -o hss-engine-handoff.zip
```

Skrip menolak membuat zip jika salah satu engine tidak ada, `MANIFEST.json` punya peringatan, SHA-256 berkas tidak cocok, atau jembatan `hsl_gdext_engines` tidak ada. Gunakan `--with-source` untuk menyertakan folder `source/`, dan `--allow-partial` bila sengaja hanya sebagian engine.

Untuk serah-terima ke RPG Creator: ekspor engine mentah dengan keempat engine dan **Pustaka** dicentang, lalu jalankan skrip di atas pada folder hasilnya.

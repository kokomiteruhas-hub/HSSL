# Contoh engine mentah HSS di Godot 4 standar (GDScript murni). Kelas HslEngine tidak punya status:
# status (mind, ikatan, state event) disimpan dan dikirim ulang oleh skrip ini.
# Engine yang tidak ikut dalam paket mengembalikan {"ok": false, "error": "engine <nama> tidak disertakan dalam paket ini"}.
# Uji tanpa tampilan:  godot --headless --path . -- --selftest
extends Node

var eng
var failures := 0

func call_engine(name: String, req: Dictionary) -> Dictionary:
	var text: String = eng.call(name, JSON.stringify(req))
	var parsed = JSON.parse_string(text)
	return parsed if parsed is Dictionary else {"ok": false, "error": "respons bukan JSON"}

# PENTING: JSON.parse_string di Godot menghasilkan SEMUA angka sebagai float (1 menjadi 1.0), sedangkan engine meminta
# bilangan bulat untuk id, tick, dan hitungan. Sebelum mengirim ulang status yang pernah diterima, ubah setiap float yang
# bulat (1.0, 0.0) kembali menjadi int. Engine menerima int juga untuk field desimal, jadi aturan ini aman dipakai menyeluruh.
func fix_ints(v):
	if v is Dictionary:
		var out := {}
		for k in v:
			out[k] = fix_ints(v[k])
		return out
	if v is Array:
		return v.map(func(x): return fix_ints(x))
	if v is float and v == floor(v) and abs(v) < 9.0e15:
		return int(v)
	return v

func available(name: String) -> bool:
	var probe := {"op": "tidak_ada"}
	var r := call_engine(name, probe)
	return not str(r.get("error", "")).contains("tidak disertakan")

func check(ok: bool, text: String) -> void:
	print(("ok: " if ok else "GAGAL: ") + text)
	if not ok: failures += 1

func _ready() -> void:
	if not ClassDB.class_exists("HslEngine"):
		push_error("GDExtension HslEngine tidak termuat. Pastikan bin/ berisi hsl_gdext_engines (.dll/.so) dan engine yang dipilih.")
		get_tree().quit(1)
		return
	eng = ClassDB.instantiate("HslEngine")
	var selftest: bool = "--selftest" in OS.get_cmdline_user_args()
	var present := []
	for n in ["npc", "love", "moral", "events"]:
		var yes := available(n)
		print("ENGINE %s: %s" % [n, "tersedia" if yes else "tidak disertakan"])
		if yes: present.append(n)

	if "moral" in present:
		var norms := call_engine("moral", {"op": "standard_norms"})
		check(norms.get("ok") == true, "moral.standard_norms")
		print("[HSS] norma standar: ", norms.get("result"))
		# Nilai moral NPC + tindakan + norma + situasi -> putusan. Semua masukan dikirim sendiri oleh game.
		var values := {"empathy": 0.8, "honesty": 0.7, "fairness": 0.7, "loyalty": 0.6, "responsibility": 0.6, "principle": 0.7}
		var act := {"name": "insult", "harm": 0.7, "deception": 0, "unfairness": 0.2, "betrayal": 0.1, "neglect": 0, "care": 0}
		var ev := call_engine("moral", {"op": "evaluate", "values": values, "act": act, "norms": fix_ints(norms.get("result")),
			"situation": {"need": 0.0, "provocation": 0.8, "closeness": -0.2, "witnesses": 2}})
		check(ev.get("ok") == true and ev.get("result", {}).has("score"), "moral.evaluate %s" % str(ev.get("error", "")))
		print("[HSS] putusan moral: skor ", ev.get("result", {}).get("score"))
	if "events" in present:
		var defs := call_engine("events", {"op": "default_defs"})
		check(defs.get("ok") == true, "events.default_defs")
		var result = defs.get("result")
		print("[HSS] definisi event: ", (result.size() if result is Array or result is Dictionary else 0))
		# Satu langkah event: state (event aktif, tertunda, cooldown) disimpan game. Seed dibuat game dari penghitungnya sendiri
		# (bukan memakai seed keluaran engine) supaya selalu bilangan bulat kecil dan hasilnya bisa diulang.
		var ev_state := {"next_uid": 0, "active": [], "pending": [], "cooldown": {}}
		var fired_total := 0
		for tick in range(6, 600, 6):
			var st := call_engine("events", {"op": "step", "defs": fix_ints(result), "state": fix_ints(ev_state), "seed": 99 * 1000 + tick,
				"tick": tick, "subjects": [], "world": {"day": tick / 24, "rainfall": 0.8, "avg_mood": 0.3, "avg_trust": 0.5, "unemployment": 0.1, "price_index": 1.0, "business_cash": 1.0}})
			if st.get("ok") != true:
				check(false, "events.step tick %d: %s" % [tick, str(st.get("error", ""))])
				break
			ev_state = st.get("result", {}).get("state", ev_state)
			fired_total += st.get("result", {}).get("fired", []).size()
		check(failures == 0, "events.step 99 langkah, event terpicu: %d" % fired_total)
	if "npc" in present:
		# Alur NPC: new_mind -> experience -> retrieve -> tick. "mind" (status NPC) disimpan oleh kita dan dikirim ulang.
		var nm := call_engine("npc", {"op": "new_mind", "id": 1, "seed": 5})
		check(nm.get("ok") == true, "npc.new_mind")
		var mind = fix_ints(nm.get("result"))
		var ex := call_engine("npc", {"op": "experience", "mind": mind, "tick": 1, "kind": "greet", "about": 2,
			"valence": 0.5, "intensity": 0.4, "origin": "game:1"})
		check(ex.get("ok") == true, "npc.experience %s" % str(ex.get("error", "")))
		mind = fix_ints(ex.get("result", {}).get("mind", mind))
		var rt := call_engine("npc", {"op": "retrieve", "mind": mind, "tick": 2, "about": 2, "limit": 3})
		check(rt.get("ok") == true and rt.get("result", {}).get("memories", []).size() == 1, "npc.retrieve menemukan 1 ingatan %s" % str(rt.get("error", "")))
		mind = fix_ints(rt.get("result", {}).get("mind", mind))
		var tk := call_engine("npc", {"op": "tick", "mind": mind, "hours": 1, "tick": 2})
		check(tk.get("ok") == true, "npc.tick %s" % str(tk.get("error", "")))
		print("[HSS] emosi NPC setelah 1 jam: ", tk.get("result", {}).get("mind", {}).get("emotions"))
	if "love" in present:
		# Alur ikatan: new_bond -> apply. Ikatan (state) dikirim ulang oleh kita pada tiap panggilan.
		var nb := call_engine("love", {"op": "new_bond", "from": 1, "to": 2, "context": "acquaintance", "tick": 0})
		check(nb.get("ok") == true, "love.new_bond")
		var bond = nb.get("result")
		var temperament := {"extraversion": 0.5, "agreeableness": 0.5, "neuroticism": 0.5, "openness": 0.5}
		for tick in [1, 2, 3]:
			var ap := call_engine("love", {"op": "apply", "bond": fix_ints(bond), "stimulus": "chat", "intensity": 0.6,
				"temperament": temperament, "tick": tick, "origin": "contoh"})
			check(ap.get("ok") == true, "love.apply #%d %s" % [tick, str(ap.get("error", ""))])
			bond = ap.get("result", {}).get("bond", bond)
			print("[HSS] kehangatan: ", ap.get("result", {}).get("warmth"))
	if "npc" in present and "love" in present:
		# Narasi: keluaran engine -> konteks -> kalimat dari pustaka. hss_narrative.gd milik game, bukan engine (lihat NARASI_DENGAN_ENGINE.md).
		var Narr = load("res://hss_narrative.gd")
		var nar = Narr.new()
		var lib = JSON.parse_string(FileAccess.get_file_as_string("res://data/narasi_contoh.json"))
		check(lib is Dictionary and nar.load_library(lib).is_empty(), "narasi: pustaka contoh valid")
		var m0 = fix_ints(call_engine("npc", {"op": "new_mind", "id": 1, "seed": 7}).get("result"))
		m0 = fix_ints(call_engine("npc", {"op": "experience", "mind": m0, "tick": 1, "kind": "insult_received", "about": 2, "valence": -0.9, "intensity": 0.8, "origin": "game:narasi"}).get("result", {}).get("mind", m0))
		var rr := call_engine("npc", {"op": "retrieve", "mind": m0, "tick": 2, "about": 2, "limit": 3})
		var mems: Array = rr.get("result", {}).get("memories", [])
		var b0 = call_engine("love", {"op": "new_bond", "from": 1, "to": 2, "context": "acquaintance", "tick": 0}).get("result")
		var lo := call_engine("love", {"op": "apply", "bond": fix_ints(b0), "stimulus": "insulted", "intensity": 1.0,
			"temperament": {"extraversion": 0.5, "agreeableness": 0.6, "neuroticism": 0.7, "openness": 0.5}, "tick": 2, "origin": "game:narasi"})
		var lr: Dictionary = lo.get("result", {})
		var ctx: Dictionary = nar.build_context({"id": 1, "name": "Sari"}, {"id": 2, "name": "Budi"}, m0, lr.get("bond", {}), float(lr.get("warmth", 0.0)), str(lr.get("love_type", "")), mems, {}, 2)
		var s1: Dictionary = nar.say("greeting", ctx, 2, 5)
		check(s1.get("ok") == true and s1["line"]["id"] == "greet_remember_insult", "narasi.say 1: ingatan dihina terpilih (%s)" % str(s1.get("line", s1)))
		print("[HSS] narasi: ", s1.get("line", {}).get("text"))
		var s2: Dictionary = nar.say("greeting", ctx, 3, 5)
		check(s2.get("ok") == true and s2["line"]["id"] == "greet_resentful", "narasi.say 2: baris yang sama ditahan cooldown, baris berikutnya terpilih (%s)" % str(s2.get("line", s2)))
		var ctx2: Dictionary = nar.build_context({"id": 3, "name": "Dewi"}, {"id": 4, "name": "Tono"}, m0, {}, 0.0, "", [], {"heavy_rain": true}, 30)
		var s3: Dictionary = nar.say("greeting", ctx2, 30, 5)
		check(s3.get("ok") == true and s3["line"]["id"] == "greet_default" and str(s3["line"]["text"]).contains("Tono") and str(s3["line"]["text"]).contains("pagi"), "narasi.say 3: tanpa ikatan, baris bawaan (%s)" % str(s3.get("line", s3)))
		var s4: Dictionary = nar.say("weather", ctx2, 30, 5)
		check(s4.get("ok") == true and s4["line"]["id"] == "weather_rain", "narasi.say 4: flag heavy_rain memilih baris hujan (%s)" % str(s4.get("line", s4)))
		var ctx3: Dictionary = nar.build_context({"id": 3, "name": "Dewi"}, {"id": 4, "name": "Tono"}, m0, {}, 0.0, "", [], {}, 30)
		check(nar.say("weather", ctx3, 30, 5).get("line", {}).get("id") == "weather_default", "narasi.say 5: tanpa flag, baris cadangan")
		check(nar.say("tidak_ada", ctx3, 30, 5).get("ok") == false, "narasi.say 6: topik tanpa baris memberi galat jelas")
	# Engine yang tidak dipilih harus memberi galat yang jelas, bukan crash.
	for n in ["npc", "love", "moral", "events"]:
		if not (n in present):
			var r := call_engine(n, {"op": "tidak_ada"})
			check(r.get("ok") == false and str(r.get("error")).contains("tidak disertakan dalam paket ini"), "%s: galat 'tidak disertakan'" % n)
	check(call_engine("moral" if "moral" in present else "npc", {"op": "tidak_ada_é世"}).get("ok") == false, "UTF-8 non-ASCII aman")
	print("[HSS] ENGINE GODOT: ", "LOLOS" if failures == 0 else "GAGAL (%d)" % failures)
	if selftest:
		get_tree().quit(1 if failures > 0 else 0)

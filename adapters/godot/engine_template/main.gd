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
# bilangan bulat untuk id dan tick. Sebelum mengirim ulang status yang pernah diterima, ubah kembali field bilangan bulat.
const INT_KEYS := ["from", "to", "since", "tick", "id", "uid", "seed", "next_uid", "about", "limit", "next_memory_id", "forgotten_total", "memory_id", "target"]

func fix_ints(v):
	if v is Dictionary:
		var out := {}
		for k in v:
			out[k] = int(v[k]) if (INT_KEYS.has(k) and v[k] is float) else fix_ints(v[k])
		return out
	if v is Array:
		return v.map(func(x): return fix_ints(x))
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
	if "events" in present:
		var defs := call_engine("events", {"op": "default_defs"})
		check(defs.get("ok") == true, "events.default_defs")
		var result = defs.get("result")
		print("[HSS] definisi event: ", (result.size() if result is Array or result is Dictionary else 0))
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
	# Engine yang tidak dipilih harus memberi galat yang jelas, bukan crash.
	for n in ["npc", "love", "moral", "events"]:
		if not (n in present):
			var r := call_engine(n, {"op": "tidak_ada"})
			check(r.get("ok") == false and str(r.get("error")).contains("tidak disertakan dalam paket ini"), "%s: galat 'tidak disertakan'" % n)
	check(call_engine("moral" if "moral" in present else "npc", {"op": "tidak_ada_é世"}).get("ok") == false, "UTF-8 non-ASCII aman")
	print("[HSS] ENGINE GODOT: ", "LOLOS" if failures == 0 else "GAGAL (%d)" % failures)
	if selftest:
		get_tree().quit(1 if failures > 0 else 0)

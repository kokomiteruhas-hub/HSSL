# Uji GDExtension native HSS Lab: GDScript murni, TANPA C#/.NET (Godot standar).
extends Node

var failures := 0

func check(ok: bool, name: String) -> void:
	print(("ok: " if ok else "GAGAL: ") + name)
	if not ok:
		failures += 1

func call_op(sim, req: Dictionary) -> Dictionary:
	var parsed = JSON.parse_string(sim.call_json(JSON.stringify(req)))
	return parsed if parsed is Dictionary else {"ok": false, "error": "respons bukan JSON"}

func _ready() -> void:
	check(ClassDB.class_exists("HslSim"), "kelas HslSim terdaftar oleh GDExtension")
	if not ClassDB.class_exists("HslSim"):
		get_tree().quit(1)
		return
	var a = ClassDB.instantiate("HslSim")
	var b = ClassDB.instantiate("HslSim")
	a.set_save_root("saves_a")
	b.set_save_root("saves_b")
	check(a.abi_version() == "1.0", "versi ABI 1.0")
	var cfg := {"op": "create", "seed": 7, "config": {"population": 30}}
	check(call_op(a, cfg).get("ok") == true, "create (A)")
	check(call_op(b, cfg).get("ok") == true, "create (B), handle terpisah")
	check(call_op(a, {"op": "step", "hours": 72}).get("ok") == true, "step A 72 jam")
	check(call_op(b, {"op": "step", "hours": 72}).get("ok") == true, "step B 72 jam")
	var ea = call_op(a, {"op": "export"})
	var eb = call_op(b, {"op": "export"})
	check(ea.get("ok") == true and str(ea) == str(eb), "dua sesi, seed sama -> keadaan identik")
	var npcs = call_op(a, {"op": "npcs"}).get("result")
	check(npcs is Array and npcs.size() == 30, "30 NPC terbaca sebagai Array")
	check(call_op(a, {"op": "tidak_ada"}).get("ok") == false, "op tak dikenal -> ok=false (tanpa crash)")
	var lib = JSON.parse_string(FileAccess.get_file_as_string("res://village.json"))
	check(call_op(a, {"op": "dialogue_import", "library": lib}).get("ok") == true, "dialogue_import")
	var say = call_op(a, {"op": "dialogue_say", "library": lib.get("id"), "speaker": 1, "listener": 2})
	check(say.get("ok") == true, "dialogue_say")
	print("[HSL] ucapan: ", say.get("result"))
	var pl = call_op(a, {"op": "player_create", "name": "Uji", "gender": "L", "attracted_to": "P", "age": 25, "location": "taman"})
	check(pl.get("ok") == true, "player_create")
	check(call_op(a, {"op": "integrity"}).get("ok") == true, "integrity")
	# UTF-8 bolak-balik
	check(call_op(a, {"op": "tidak_ada_é世"}).get("ok") == false, "string UTF-8 non-ASCII aman")
	a = null
	b = null
	print("[HSL] GDEXTENSION NATIVE: ", "LOLOS" if failures == 0 else "GAGAL (%d)" % failures)
	get_tree().quit(1 if failures > 0 else 0)

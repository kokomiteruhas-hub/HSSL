# Uji integrasi adapter Godot: dijalankan headless di CI. Keluar dengan kode 0 bila semua lolos.
extends Node

# preload (bukan class_name) agar jalan tanpa cache kelas global dari editor/--import
const HslClientScript = preload("res://hsl_client.gd")

var failures := 0

func check(ok: bool, name: String) -> void:
	print(("ok: " if ok else "GAGAL: ") + name)
	if not ok:
		failures += 1

func _ready() -> void:
	# 1. Uji asap C# bawaan adapter
	var smoke = load("res://HslSmokeNode.cs").new()
	add_child(smoke)
	check(smoke.get("Passed") == true, "HslSmokeNode lolos")

	# 2. Lewat GDScript (HslClient -> HslNode C# -> C ABI Rust)
	var a = HslClientScript.new()
	var b = HslClientScript.new()
	add_child(a)
	add_child(b)
	check(a.abi_version() == "1.0", "versi ABI 1.0 dari GDScript")
	var cfg := {"op": "create", "seed": 7, "config": {"population": 30}}
	check(a.call_op(cfg).get("ok") == true, "create (A)")
	check(b.call_op(cfg).get("ok") == true, "create (B), handle terpisah")
	check(a.call_op({"op": "step", "hours": 72}).get("ok") == true, "step A 72 jam")
	check(b.call_op({"op": "step", "hours": 72}).get("ok") == true, "step B 72 jam")
	var ea = a.call_op({"op": "export"})
	var eb = b.call_op({"op": "export"})
	check(ea.get("ok") == true and str(ea) == str(eb), "dua sesi, seed sama -> keadaan identik")
	var npcs = a.call_op({"op": "npcs"}).get("result")
	check(npcs is Array and npcs.size() == 30, "30 NPC terbaca sebagai Array")
	check(a.call_op({"op": "tidak_ada"}).get("ok") == false, "op tak dikenal -> ok=false (tanpa crash)")

	# 3. Dialog: impor pustaka dari berkas proyek lalu ucapkan
	var lib = JSON.parse_string(FileAccess.get_file_as_string("res://village.json"))
	check(a.call_op({"op": "dialogue_import", "library": lib}).get("ok") == true, "dialogue_import")
	var say = a.call_op({"op": "dialogue_say", "library": lib.get("id"), "speaker": 1, "listener": 2})
	check(say.get("ok") == true, "dialogue_say")
	print("[HSL] ucapan: ", say.get("result"))

	# 4. Pemain: buat, ambil
	var pl = a.call_op({"op": "player_create", "name": "Uji", "gender": "L", "attracted_to": "P", "age": 25, "location": "taman"})
	check(pl.get("ok") == true, "player_create")
	check(a.call_op({"op": "integrity"}).get("ok") == true, "integrity")

	print("[HSL] GODOT ADAPTER: ", "LOLOS" if failures == 0 else "GAGAL (%d)" % failures)
	get_tree().quit(1 if failures > 0 else 0)

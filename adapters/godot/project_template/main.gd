# Contoh proyek Godot 4 memakai SDK HSS (GDExtension, GDScript murni, tanpa C#).
# Menunjukkan: membuat dunia, memajukan waktu, membaca statistik masyarakat, daftar NPC,
# dialog, pemain otomatis, dan simpan/muat. Semua lewat satu fungsi: sim.call_json(JSON).
# Mode uji tanpa tampilan:  godot --headless --path . -- --selftest
extends Control

var sim                      # objek HslSim dari GDExtension
var running := false
var info: Label
var stats: Label
var npc_list: ItemList
var log_box: RichTextLabel
var lib_id := ""
var player_id := -1
var failures := 0

# ---- Pembungkus: kirim permintaan (Dictionary), terima Dictionary {ok, result|error} ----
func call_op(req: Dictionary) -> Dictionary:
	var parsed = JSON.parse_string(sim.call_json(JSON.stringify(req)))
	return parsed if parsed is Dictionary else {"ok": false, "error": "respons bukan JSON"}

func result_of(req: Dictionary):
	var r := call_op(req)
	if r.get("ok") != true:
		say("GALAT %s: %s" % [req.get("op"), r.get("error")])
		return null
	return r.get("result")

func say(text: String) -> void:
	print("[HSS] ", text)
	if log_box:
		log_box.append_text(text + "\n")

# ---- Alur contoh ----
func new_world(seed_value: int, population: int) -> void:
	# lifecycle=true mengaktifkan kelahiran dan kematian; demography memilih pola demografi.
	var r = result_of({"op": "create", "seed": seed_value,
		"config": {"population": population, "lifecycle": true, "demography": "standar"}})
	if r == null: return
	var lib = JSON.parse_string(FileAccess.get_file_as_string("res://data/village.json"))
	result_of({"op": "dialogue_import", "library": lib})
	lib_id = str(lib.get("id"))
	var pl = result_of({"op": "player_create", "name": "Pemain", "gender": "L",
		"attracted_to": "P", "age": 25, "location": "taman"})
	player_id = int(pl.get("id")) if pl is Dictionary else -1
	say("Dunia dibuat: seed %d, %d NPC, pemain id %d" % [seed_value, population, player_id])
	refresh()

func advance(hours: int) -> void:
	result_of({"op": "step", "hours": hours})
	if player_id >= 0:
		var auto = result_of({"op": "player_auto", "id": player_id})
		if auto is Dictionary:
			for l in auto.get("lines", []).slice(-3):
				say("Pemain: %s" % str(l.get("text")))
	refresh()

func refresh() -> void:
	var st = result_of({"op": "status"})
	var s = result_of({"op": "society_stats"})
	if st is Dictionary and info:
		info.text = "Hari %d, jam %d | populasi %d | tick %d" % [st.get("day"), st.get("hour"), st.get("population"), st.get("tick")]
	if s is Dictionary and stats:
		stats.text = "Hidup %d | Meninggal %d | Lahir %d | Pasangan menikah %d | Lajang dewasa %d" % [
			s.get("alive"), s.get("dead"), s.get("births"), s.get("married_couples"), s.get("singles")]
	if npc_list:
		npc_list.clear()
		var npcs = result_of({"op": "npcs"})
		if npcs is Array:
			for n in npcs:
				if n.get("alive"):
					npc_list.add_item("%s (%d) - %s di %s" % [n.get("name"), n.get("age"), n.get("activity"), n.get("location")])
					npc_list.set_item_metadata(npc_list.item_count - 1, n.get("id"))

func do_dialogue() -> void:
	var sel: PackedInt32Array = PackedInt32Array()
	if npc_list:
		sel = npc_list.get_selected_items()
	if sel.is_empty():
		say("Pilih NPC di daftar dulu.")
		return
	var id = npc_list.get_item_metadata(sel[0])
	var other = 1 if int(id) != 1 else 2
	var d = result_of({"op": "dialogue_say", "library": lib_id, "speaker": id, "listener": other})
	say("Dialog: %s" % str(d))

func do_save_load() -> void:
	result_of({"op": "save", "slot": "demo"})
	say("Disimpan ke slot 'demo'.")
	result_of({"op": "load", "slot": "demo"})
	say("Dimuat kembali dari slot 'demo'.")
	refresh()

# ---- Antarmuka (dibangun lewat kode agar proyek ini hanya 2 berkas) ----
func _ready() -> void:
	if not ClassDB.class_exists("HslSim"):
		push_error("GDExtension HSS tidak termuat. Pastikan folder bin/ berisi hsl_api.dll (Windows) atau libhsl_api.so (Linux) dan buka proyek di Godot 4.4+ standar.")
		get_tree().quit(1)
		return
	sim = ClassDB.instantiate("HslSim")
	sim.set_save_root(OS.get_user_data_dir() + "/hss_saves")
	if "--selftest" in OS.get_cmdline_user_args():
		selftest()
		return
	build_ui()
	new_world(1, 40)

func build_ui() -> void:
	var box := VBoxContainer.new()
	box.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(box)
	info = Label.new(); box.add_child(info)
	stats = Label.new(); box.add_child(stats)
	var row := HBoxContainer.new(); box.add_child(row)
	for spec in [["Dunia baru", func(): new_world(randi() % 100000, 40)],
			["+1 jam", func(): advance(1)], ["+1 hari", func(): advance(24)],
			["+30 hari", func(): advance(720)], ["Mulai/Jeda otomatis", func(): running = not running],
			["Dialog", do_dialogue], ["Simpan+Muat", do_save_load]]:
		var b := Button.new(); b.text = spec[0]; b.pressed.connect(spec[1]); row.add_child(b)
	npc_list = ItemList.new(); npc_list.size_flags_vertical = Control.SIZE_EXPAND_FILL; box.add_child(npc_list)
	log_box = RichTextLabel.new(); log_box.custom_minimum_size = Vector2(0, 140); log_box.scroll_following = true; box.add_child(log_box)
	var t := Timer.new(); t.wait_time = 1.0; t.autostart = true
	t.timeout.connect(func(): if running: advance(6))
	add_child(t)

# ---- Uji mandiri (dipakai CI) ----
func check(ok: bool, name: String) -> void:
	print(("ok: " if ok else "GAGAL: ") + name)
	if not ok: failures += 1

func selftest() -> void:
	new_world(3, 30)
	check(player_id >= 0, "pemain dibuat")
	advance(72)
	var s = result_of({"op": "society_stats"})
	check(s is Dictionary and s.get("alive") >= 1, "society_stats terbaca")
	var npcs = result_of({"op": "npcs"})
	check(npcs is Array and npcs.size() >= 30, "daftar NPC terbaca")
	var d = result_of({"op": "dialogue_say", "library": lib_id, "speaker": 1, "listener": 2})
	check(d != null, "dialogue_say")
	do_save_load()
	check(result_of({"op": "integrity"}) != null, "integrity")
	check(call_op({"op": "tidak_ada"}).get("ok") == false, "op tak dikenal -> ok=false")
	print("[HSS] DEMO GODOT: ", "LOLOS" if failures == 0 else "GAGAL (%d)" % failures)
	get_tree().quit(1 if failures > 0 else 0)

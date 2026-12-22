# Contoh pemilih dialog yang memakai keluaran engine mentah HSS. BUKAN engine: ini skrip GDScript milik game.
# Engine memberi angka (perasaan, ikatan, ingatan, kejadian); skrip ini mengubahnya menjadi konteks, lalu memilih
# kalimat dari pustaka yang ditulis penulis game. Tidak ada AI pembuat teks. Hasil pilihan deterministik.
# Format pustaka sama dengan pustaka dialog HSS (lihat NARASI_DENGAN_ENGINE.md), tetapi ini penerapan yang disederhanakan
# dan BUKAN modul dialog milik SDK: hasil pilihannya tidak dijamin sama dengan dialogue_say milik hsl_api.
extends RefCounted

var lines: Array = []
var history: Array = []   # [{line, speaker, listener, tick}] disimpan game bersama data simpanan

const MISSING := "__hilang__"

func load_library(lib: Dictionary) -> Array:
	var errors: Array = []
	lines = lib.get("lines", [])
	for l in lines:
		for k in ["id", "topic", "text"]:
			if not l.has(k) or str(l[k]) == "":
				errors.append("baris %s: %s wajib" % [str(l.get("id", "?")), k])
	return errors

# Bangun konteks dari keluaran engine. Semua argumen opsional; jalur yang tidak ada tidak pernah lolos syarat.
func build_context(speaker: Dictionary, listener: Dictionary, mind: Dictionary, bond: Dictionary, warmth: float, love_type: String, memories: Array, flags: Dictionary, tick: int) -> Dictionary:
	var keys: Array = []
	var valence := 0.0
	for m in memories:
		keys.append(m.get("kind", ""))
		valence += float(m.get("valence", 0.0))
	var rel := bond.duplicate()
	rel["warmth"] = warmth
	rel["love_type"] = love_type
	var hour := tick % 24
	var part := "malam"
	if hour >= 5 and hour < 11: part = "pagi"
	elif hour >= 11 and hour < 15: part = "siang"
	elif hour >= 15 and hour < 18: part = "sore"
	return {
		"speaker": {"id": speaker.get("id", 0), "name": speaker.get("name", ""), "emotion": mind.get("emotions", {}), "need": mind.get("needs", {}), "personality": mind.get("personality", {})},
		"listener": {"id": listener.get("id", 0), "name": listener.get("name", "")},
		"relationship": rel,
		"memory": {"keys": keys, "valence": valence / max(1, memories.size()), "recent_count": memories.size()},
		"time": {"hour": hour, "day": tick / 24, "part": part, "tick": tick},
		"flags": flags,
	}

func _get(ctx, path: String):
	var cur = ctx
	for part in path.split("."):
		if cur is Dictionary and cur.has(part):
			cur = cur[part]
		else:
			return MISSING
	return cur

func _leaf(c: Dictionary, ctx: Dictionary) -> bool:
	var v = _get(ctx, str(c.get("path", "")))
	var op := str(c.get("op", "=="))
	if op == "exists":
		return not (v is String and v == MISSING)
	if v is String and v == MISSING:
		return false
	var want = c.get("value")
	match op:
		"==": return v == want
		"!=": return v != want
		"<": return float(v) < float(want)
		"<=": return float(v) <= float(want)
		">": return float(v) > float(want)
		">=": return float(v) >= float(want)
		"in": return want is Array and want.has(v)
		"contains":
			if v is String:
				return str(want) != "" and v.contains(str(want))
			return v is Array and v.has(want)
		"between": return want is Array and want.size() == 2 and float(v) >= float(want[0]) and float(v) <= float(want[1])
	return false

func evaluate(cond, ctx: Dictionary) -> bool:
	if cond == null or (cond is Dictionary and cond.is_empty()):
		return true
	if cond.has("all"):
		for x in cond["all"]:
			if not evaluate(x, ctx): return false
		return true
	if cond.has("any"):
		for x in cond["any"]:
			if evaluate(x, ctx): return true
		return false
	if cond.has("not"):
		return not evaluate(cond["not"], ctx)
	return _leaf(cond, ctx)

func _leaves(cond) -> int:
	if cond == null or not (cond is Dictionary) or cond.is_empty(): return 0
	var n := 0
	for k in ["all", "any"]:
		if cond.has(k):
			for x in cond[k]: n += _leaves(x)
			return n
	if cond.has("not"): return _leaves(cond["not"])
	return 1

func _flag(ctx: Dictionary, name: String) -> bool:
	return bool(ctx.get("flags", {}).get(name, false))

func _text(t: String, ctx: Dictionary) -> String:
	var out := t
	var re := RegEx.new()
	re.compile("\\{([a-zA-Z0-9_.]+)\\}")
	for m in re.search_all(t):
		var v = _get(ctx, m.get_string(1))
		out = out.replace(m.get_string(0), "" if (v is String and v == MISSING) else str(v))
	return out

# Pilih satu kalimat untuk topik tertentu. seed dan tick dari game membuat pilihan deterministik.
func say(topic: String, ctx: Dictionary, tick: int, seed: int, record: bool = true) -> Dictionary:
	var spk := int(ctx["speaker"]["id"])
	var lst := int(ctx["listener"]["id"])
	var ok: Array = []
	for l in lines:
		if str(l["topic"]) != topic: continue
		var blocked := false
		for f in l.get("requires_flags", []):
			if not _flag(ctx, f): blocked = true
		for f in l.get("forbids_flags", []):
			if _flag(ctx, f): blocked = true
		if blocked or not evaluate(l.get("when"), ctx): continue
		for h in history:
			if h["line"] != l["id"] or int(h["speaker"]) != spk: continue
			if l.get("once", false): blocked = true
			if l.get("once_per_listener", false) and int(h["listener"]) == lst: blocked = true
			if float(l.get("cooldown_hours", 0)) > 0 and tick - int(h["tick"]) < float(l["cooldown_hours"]): blocked = true
		if not blocked: ok.append(l)
	if ok.is_empty():
		return {"ok": false, "error": "tidak ada baris yang cocok untuk topik %s" % topic}
	var best_p := -1.0e9
	for l in ok: best_p = max(best_p, float(l.get("priority", 0)))
	var top: Array = ok.filter(func(l): return float(l.get("priority", 0)) == best_p)
	var best_s := -1
	for l in top: best_s = max(best_s, _leaves(l.get("when")))
	top = top.filter(func(l): return _leaves(l.get("when")) == best_s)
	var total := 0.0
	for l in top: total += float(l.get("weight", 1.0))
	var r := float((seed * 1000003 + tick * 7919 + spk * 104729 + lst) % 100000) / 100000.0 * total
	var pick: Dictionary = top[0]
	for l in top:
		r -= float(l.get("weight", 1.0))
		if r < 0.0:
			pick = l
			break
	if record: history.append({"line": pick["id"], "speaker": spk, "listener": lst, "tick": tick})
	return {"ok": true, "line": {"id": pick["id"], "text": _text(str(pick["text"]), ctx), "topic": topic, "suggested_action": pick.get("suggested_action", ""), "sets_flags": pick.get("sets_flags", [])}, "eligible": ok.size()}

# Pembungkus GDScript untuk HslNode (adapter C#). Butuh Godot 4 build .NET; GDScript saja tanpa C# tidak bisa memuat pustaka (GDExtension: Not implemented).
# Pakai:  var hsl := HslClient.new(); add_child(hsl); var r := hsl.call_op({"op": "status"})
class_name HslClient
extends Node

var _node: Node

func _ready() -> void:
	_node = load("res://HslNode.cs").new()
	add_child(_node)

func abi_version() -> String:
	return _node.call("AbiVersion")

## Kirim satu operasi (Dictionary) dan terima Dictionary hasil penguraian. Galat API: {"ok": false, "error": "..."}.
func call_op(request: Dictionary) -> Dictionary:
	var parsed = JSON.parse_string(_node.call("CallJson", JSON.stringify(request)))
	return parsed if parsed is Dictionary else {"ok": false, "error": "respons bukan JSON"}

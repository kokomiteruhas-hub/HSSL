"""Validasi data nyata dari simulator terhadap schemas/. Butuh paket `jsonschema`.
Pakai: python tools/validate_schemas.py <folder-kerja-kosong>   (setelah cargo build --release)"""
import json, pathlib, subprocess, sys
from jsonschema import Draft202012Validator as V

ROOT = pathlib.Path(__file__).resolve().parent.parent
work = pathlib.Path(sys.argv[1]).resolve()
work.mkdir(parents=True, exist_ok=True)
cli = ROOT / "target/release" / ("hsl-cli.exe" if sys.platform == "win32" else "hsl-cli")
subprocess.run([str(cli), "--npcs", "100", "--days", "30", "--seed", "5", "--demo-player", "--save", str(work)], check=True, stdout=subprocess.DEVNULL)

def load(p): return json.loads(p.read_text(encoding="utf-8"))
def check(schema, data, label):
    s = load(ROOT / "schemas" / f"{schema}.schema.json")
    V.check_schema(s)
    errors = list(V(s).iter_errors(data))
    if errors:
        sys.exit(f"{label}: {errors[0].json_path}: {errors[0].message[:200]}")

manifest = load(work / "manifest.json")
check("manifest", manifest, "manifest")
world = load(work / manifest["world"])
for npc, file in manifest["memories"].items():
    memory = load(work / file)
    check("memory", memory, file)
    world["npcs"][npc]["mind"]["memories"] = memory["memories"]
check("world", world, "world")
assert world["players"] and world["player_log"], "dunia uji harus berisi pemain"
check("config", world["config"], "config")
check("events", load(ROOT / "core/random_event_engine/src/default_events.json"), "default_events")
check("dialogue", load(ROOT / "examples/dialogue/village.json"), "pustaka dialog contoh")
bad = {"id": "x", "lines": [{"id": "a", "topic": "t", "text": "x", "when": {"path": "zzz.q", "op": "~"}}]}
assert list(V(load(ROOT / "schemas/dialogue.schema.json")).iter_errors(bad)), "skema dialog harus menolak syarat tidak sah"
print(f"skema VALID: manifest, {len(manifest['memories'])} berkas memori, dunia ({len(world['bonds'])} ikatan), config, event")

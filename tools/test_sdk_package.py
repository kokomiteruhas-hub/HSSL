#!/usr/bin/env python3
"""Menguji paket SDK: isi, checksum, tidak ada alat Lab, dan dapat dikompilasi/dijalankan dari paket saja (Linux)."""
import hashlib, json, pathlib, subprocess, sys, tempfile, os

ROOT = pathlib.Path(__file__).resolve().parent.parent
FORBIDDEN = ("desktop", "research", "tools", "gui", "saves", "hsl-eval", "hsl-cli", "hsl-server")
fails = 0

def check(c, m):
    global fails
    print(("ok: " if c else "GAGAL: ") + m)
    fails += 0 if c else 1

def pack(out, mods, ads):
    subprocess.run([sys.executable, str(ROOT / "tools/package_sdk.py"), "--out", str(out), "--modules", mods, "--adapters", ads], check=True)
    return json.loads((out / "SDK_MANIFEST.json").read_text())

with tempfile.TemporaryDirectory() as t:
    t = pathlib.Path(t)
    # 1. paket penuh
    full = t / "full"; m = pack(full, "api", "generic,unity,godot,unreal")
    names = [str(p.relative_to(full)) for p in full.rglob("*") if p.is_file()]
    check(all(hashlib.sha256((full / f).read_bytes()).hexdigest() == h for f, h in m["files"].items()), "checksum manifest cocok")
    check(not [n for n in names if any(f in n.lower().split("/") or n.lower().endswith(f) for f in FORBIDDEN)], "tidak ada GUI/alat/riset/data di paket")
    check(not any(n.endswith(".json") and n.startswith("saves") for n in names), "tidak ada data NPC")
    check(m["abi_version"] == "1.0" and m["schema_version"] >= 3, "manifest memuat versi ABI dan skema")
    # 1b. proyek Godot standar siap pakai (tanpa skrip build/instal, tanpa kompilasi)
    for f in ["project.godot", "hsl.gdextension", "main.gd", "main.tscn", "README.md", "data/village.json", ".godot/extension_list.cfg"]:
        check((full / "godot_project" / f).is_file() and f"godot_project/{f}" in m["files"], f"godot_project/{f} ada dan tercatat di manifest")
    ext = (full / "godot_project/hsl.gdextension").read_text()
    check("hsl_gdext_init" in ext and "res://bin/libhsl_api.so" in ext and "res://bin/hsl_api.dll" in ext, "hsl.gdextension menunjuk ke hsl_api")
    check((full / "godot_project/bin/libhsl_api.so").is_file() and "godot_project/bin/libhsl_api.so" in m["files"], "godot_project/bin berisi pustaka hsl_api")
    check("C#" not in (full / "godot_project/project.godot").read_text(), "project.godot tanpa fitur C#")
    check(not [n for n in names if n.endswith((".sh", ".ps1", ".bat", ".cmd")) and n.startswith("godot_project")], "godot_project tanpa skrip build/instal")
    check(not any(n.startswith("adapters/godot/project_template") or n.startswith("adapters/godot/engine_template") for n in names), "template tidak digandakan di adapters/")
    check(subprocess.run(["nm", "-D", str(full / "godot_project/bin/libhsl_api.so")], capture_output=True, text=True).stdout.count(" T hsl_gdext_init") == 1, "hsl_gdext_init terlihat sebagai ekspor pustaka")
    # 2. kompilasi dari paket saja
    exe = t / "cabi"
    subprocess.run(["gcc", "-I", str(full / "include"), str(ROOT / "tests/cabi/cabi_test.c"), "-L", str(full / "lib"), "-lhsl_api", "-lpthread", "-o", str(exe)], check=True)
    env = dict(os.environ, LD_LIBRARY_PATH=str(full / "lib"))
    r = subprocess.run([str(exe)], cwd=t, env=env, capture_output=True, text=True)
    check(r.returncode == 0 and "SEMUA LOLOS" in r.stdout, "uji C ABI berjalan terhadap paket penuh")
    # 3. paket modular: hanya NPC Engine
    npc = t / "npc"; m2 = pack(npc, "npc", "generic")
    libs = sorted(p.name for p in (npc / "lib").iterdir())
    check(libs == ["libhsl_npc.so"], f"paket modul npc hanya berisi libhsl_npc ({libs})")
    src = t / "npc.c"
    src.write_text('#include <stdio.h>\n#include <string.h>\n#include "hsl.h"\nint main(void){char*r=hsl_npc_call("{\\"op\\":\\"default_config\\"}");int ok=r&&strstr(r,"\\"api_version\\"");puts(r?r:"(null)");hsl_npc_free(r);return ok?0:1;}\n')
    subprocess.run(["gcc", "-I", str(npc / "include"), str(src), "-L", str(npc / "lib"), "-lhsl_npc", "-o", str(t / "npc_exe")], check=True)
    r = subprocess.run([str(t / "npc_exe")], env=dict(os.environ, LD_LIBRARY_PATH=str(npc / "lib")), capture_output=True, text=True)
    check(r.returncode == 0, f"NPC Engine mandiri berjalan dari paket kecil: {r.stdout.strip()[:80]}")
    check(full.joinpath("lib/libhsl_api.so").stat().st_size > npc.joinpath("lib/libhsl_npc.so").stat().st_size, "paket modul npc lebih kecil dari paket penuh")
    # 4. menolak modul tidak dikenal
    r = subprocess.run([sys.executable, str(ROOT / "tools/package_sdk.py"), "--out", str(t / "x"), "--modules", "foo"], capture_output=True, text=True)
    check(r.returncode != 0, "modul tidak dikenal ditolak")
print("PAKET SDK: SEMUA LOLOS" if not fails else f"PAKET SDK: {fails} GAGAL")
sys.exit(1 if fails else 0)

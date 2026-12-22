#!/usr/bin/env python3
"""Membuat paket HSS SDK (hanya runtime) dari hasil `cargo build --release`.

Pemakaian: python3 tools/package_sdk.py --out DIR [--lib-dir target/release] [--modules api,npc,love,moral,events]
Paket TIDAK memuat GUI, aplikasi desktop, alat riset/evaluasi, dokumen riset, atau data NPC.
"""
import argparse, hashlib, json, pathlib, platform, shutil, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = {"api": "hsl_api", "npc": "hsl_npc", "love": "hsl_love", "moral": "hsl_moral", "events": "hsl_events"}
ADAPTERS = {"generic": "adapters/generic", "unity": "adapters/unity", "godot": "adapters/godot", "unreal": "adapters/unreal"}
DOCS = ["documentation/API.md", "documentation/SDK.md", "documentation/PLAYER.md", "documentation/DIALOGUE.md", "documentation/SOCIETY.md"]


def libnames(base, system):
    if system == "Windows": return [f"{base}.dll", f"{base}.dll.lib"]
    if system == "Darwin": return [f"lib{base}.dylib"]
    return [f"lib{base}.so"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--lib-dir", default=str(ROOT / "target" / "release"))
    ap.add_argument("--modules", default="api")
    ap.add_argument("--adapters", default="generic")
    ap.add_argument("--static", action="store_true", help="sertakan pustaka statis bila ada")
    a = ap.parse_args()
    mods = [m.strip() for m in a.modules.split(",") if m.strip()]
    ads = [m.strip() for m in a.adapters.split(",") if m.strip()]
    for m in mods:
        if m not in MODULES: sys.exit(f"modul tidak dikenal: {m} (pilihan: {', '.join(MODULES)})")
    for m in ads:
        if m not in ADAPTERS: sys.exit(f"adapter tidak dikenal: {m}")
    system = platform.system()
    out = pathlib.Path(a.out)
    if out.exists() and any(out.iterdir()): sys.exit(f"{out} tidak kosong")
    (out / "lib").mkdir(parents=True, exist_ok=True)
    files = []

    def put(src, dst):
        d = out / dst; d.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(src, d); files.append(dst)

    lib_dir = pathlib.Path(a.lib_dir)
    for m in mods:
        names = libnames(MODULES[m], system)
        if a.static: names.append(f"lib{MODULES[m]}.a" if system != "Windows" else f"{MODULES[m]}.lib")
        for n in names:
            p = lib_dir / n
            if not p.exists():
                if n.endswith(".lib") or n.endswith(".a"): continue
                sys.exit(f"berkas tidak ada: {p} (jalankan cargo build --release dulu)")
            put(p, f"lib/{n}")
    put(ROOT / "adapters/generic/hsl.h", "include/hsl.h")
    TEMPLATES = ("project_template/", "engine_template/")  # template proyek Godot disalin terpisah ke godot_project/
    for ad in ads:
        for f in sorted((ROOT / ADAPTERS[ad]).rglob("*")):
            rel = f.relative_to(ROOT / ADAPTERS[ad]).as_posix()
            if f.is_file() and not rel.startswith(TEMPLATES): put(f, f"adapters/{ad}/{rel}")
    if "godot" in ads:
        # Proyek Godot 4 standar siap pakai: kelas HslSim dari hsl_api itu sendiri (tanpa kompilasi oleh pengguna).
        tmpl = ROOT / "adapters/godot/project_template"
        for f in sorted(tmpl.rglob("*")):
            if f.is_file(): put(f, f"godot_project/{f.relative_to(tmpl).as_posix()}")
        if "api" in mods:
            for n in libnames("hsl_api", system):
                if not n.endswith(".lib") and (out / "lib" / n).exists(): put(out / "lib" / n, f"godot_project/bin/{n}")
        else:
            print("PERINGATAN: modul api tidak dipilih; godot_project/bin/ kosong dan proyek Godot belum bisa dijalankan", file=sys.stderr)
    for d in DOCS:
        if (ROOT / d).exists(): put(ROOT / d, f"docs/{pathlib.Path(d).name}")
    for f in sorted((ROOT / "schemas").glob("*.json")): put(f, f"schemas/{f.name}")
    for f in sorted((ROOT / "examples/c").glob("*")): put(f, f"examples/c/{f.name}")
    for f in sorted((ROOT / "examples/dialogue").glob("*")): put(f, f"examples/dialogue/{f.name}")

    ver = next(l.split('"')[1] for l in (ROOT / "api/Cargo.toml").read_text().splitlines() if l.startswith("version"))
    schema = next(l for l in (ROOT / "core/shared/src/lib.rs").read_text().splitlines() if "SCHEMA_VERSION" in l and "const" in l)
    manifest = {
        "name": "HSS SDK", "package_version": ver, "abi_version": "1.0",
        "schema_version": int(schema.split("=")[1].strip(" ;")),
        "platform": system, "modules": mods, "adapters": ads,
        "files": {f: hashlib.sha256((out / f).read_bytes()).hexdigest() for f in sorted(files)},
        "status": "Dibuat dari build lokal; adapter mesin game belum diuji kecuali dinyatakan lain di documentation/SDK.md",
    }
    (out / "SDK_MANIFEST.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False))
    print(f"paket SDK: {len(files)} berkas, modul {mods}, platform {system} -> {out}")


main()

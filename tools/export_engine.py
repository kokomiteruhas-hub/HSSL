#!/usr/bin/env python3
"""Ekspor engine mentah (npc|love|moral|events|all) menjadi paket mandiri: sumber Rust, pustaka siap pakai, dan proyek Godot 4 standar.
Pakai: python tools/export_engine.py npc|love|moral|events|all <folder-tujuan> [--lib-dir target/release]
Hasil: source/ (workspace Cargo mandiri), include/hsl.h, docs/, lib/ dan godot_project/bin/ (pustaka engine terpilih + jembatan
hsl_gdext_engines, bila ditemukan di --lib-dir), godot_project/ (proyek Godot siap pakai, tanpa kompilasi), MANIFEST.json (SHA-256).
Engine yang tidak dipilih tidak ikut (sumber, pustaka, maupun dokumen). Folder tujuan harus kosong."""
import argparse, hashlib, json, pathlib, platform, shutil, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ENGINES = {"npc": "npc_engine", "love": "love_engine", "moral": "moral_engine", "events": "random_event_engine"}
LIBS = {"npc": "hsl_npc", "love": "hsl_love", "moral": "hsl_moral", "events": "hsl_events"}
DOCS = {"npc": "04-engine-npc.md", "love": "05-engine-love.md", "moral": "06-engine-moral.md", "events": "07-engine-event.md"}
BRIDGE = "hsl_gdext_engines"


def runtime_names(base):
    system = platform.system()
    if system == "Windows": return [f"{base}.dll"]
    if system == "Darwin": return [f"lib{base}.dylib"]
    return [f"lib{base}.so"]


def main():
    ap = argparse.ArgumentParser(usage=__doc__)
    ap.add_argument("engines", choices=[*ENGINES, "all"])
    ap.add_argument("dest")
    ap.add_argument("--lib-dir", default=str(ROOT / "target" / "release"))
    a = ap.parse_args()
    names = list(ENGINES) if a.engines == "all" else [a.engines]
    out = pathlib.Path(a.dest).resolve()
    if out.exists() and any(out.iterdir()):
        sys.exit(f"folder tujuan tidak kosong: {out}")
    files, warnings = [], []

    def copy_tree(src, dst):
        shutil.copytree(src, out / dst)
        for f in (out / dst).rglob("*"):
            if f.is_file(): files.append(f.relative_to(out).as_posix())

    def put(src, dst):
        d = out / dst; d.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(src, d); files.append(dst)

    for d in ["shared", *[ENGINES[n] for n in names], "gdext_engines"]:
        copy_tree(ROOT / "core" / d, f"source/{d}")
    members = ", ".join(f'"{d}"' for d in ["shared", *[ENGINES[n] for n in names], "gdext_engines"])
    (out / "source").mkdir(exist_ok=True)
    (out / "source/Cargo.toml").write_text(f'[workspace]\nresolver = "2"\nmembers = [{members}]\n\n[profile.release]\nopt-level = 3\n')
    files.append("source/Cargo.toml")
    put(ROOT / "adapters/generic/hsl.h", "include/hsl.h")
    put(ROOT / "documentation/INTEGRATION.md", "docs/INTEGRATION.md")
    put(ROOT / "documentation/MODEL.md", "docs/MODEL.md")
    for n in names: put(ROOT / "documentation/guide" / DOCS[n], f"docs/{DOCS[n]}")
    tmpl = ROOT / "adapters/godot/engine_template"
    for f in sorted(tmpl.rglob("*")):
        if f.is_file(): put(f, f"godot_project/{f.relative_to(tmpl).as_posix()}")
    lib_dir = pathlib.Path(a.lib_dir)
    for base in [*[LIBS[n] for n in names], BRIDGE]:
        found = False
        for fn in runtime_names(base):
            p = lib_dir / fn
            if p.exists():
                put(p, f"lib/{fn}"); put(p, f"godot_project/bin/{fn}"); found = True
        if not found:
            warnings.append(f"{base} tidak ditemukan di {lib_dir}: jalankan cargo build --release lalu ekspor ulang, atau taruh pustakanya di godot_project/bin/")
    manifest = {"kind": "raw-engines", "engines": names, "abi_version": "1.0", "contains_simulation": False, "contains_gui": False,
                "warnings": warnings,
                "files": [{"path": f, "bytes": (out / f).stat().st_size, "sha256": hashlib.sha256((out / f).read_bytes()).hexdigest()} for f in sorted(set(files))]}
    (out / "MANIFEST.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False))
    for w in warnings: print("PERINGATAN:", w, file=sys.stderr)
    print(f"diekspor ke {out}: {len(set(files))} berkas; bangun sumber dengan: cd source && cargo build --release --offline")


if __name__ == "__main__":
    main()

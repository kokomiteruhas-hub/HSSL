#!/usr/bin/env python3
"""Menyusun zip serah-terima dari hasil ekspor engine mentah (op engine_export atau tools/export_engine.py).

Isi zip: godot_project/ (termasuk bin/ dan .gdextension), docs/, README.txt, MANIFEST.json, serta tiga dokumen untuk AI/developer
penerima (documentation/handoff/BACA_DULU_UNTUK_AI.md, NARASI_DENGAN_ENGINE.md dan guide 21 sebagai PANDUAN_RPG_CREATOR.md).
Secara bawaan keempat engine (npc, love, moral, events) WAJIB ada; --allow-partial membolehkan sebagian.
Folder source/ hanya bila --with-source. Skrip menolak bila MANIFEST.json punya peringatan, bila SHA-256
berkas tidak cocok, atau bila jembatan hsl_gdext_engines / pustaka engine terpilih tidak ada di godot_project/bin/.
Pemakaian: python3 tools/package_handoff.py <folder-ekspor> [-o hasil.zip] [--with-source]
"""
import argparse, hashlib, json, sys, zipfile
from pathlib import Path

LIBS = {"npc": "hsl_npc", "love": "hsl_love", "moral": "hsl_moral", "events": "hsl_events"}
BRIDGE = "hsl_gdext_engines"


def sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("folder", type=Path)
    ap.add_argument("-o", "--output", type=Path)
    ap.add_argument("--with-source", action="store_true")
    ap.add_argument("--allow-partial", action="store_true", help="izinkan zip dengan sebagian engine saja")
    a = ap.parse_args()
    root = a.folder
    mf = root / "MANIFEST.json"
    if not mf.is_file():
        print(f"GAGAL: {mf} tidak ada. Berikan folder hasil ekspor engine mentah.", file=sys.stderr)
        return 2
    m = json.loads(mf.read_text(encoding="utf-8"))
    errors = []
    if m.get("kind") != "raw-engines":
        errors.append(f"MANIFEST kind={m.get('kind')!r}, diharapkan 'raw-engines'")
    for w in m.get("warnings", []):
        errors.append(f"peringatan ekspor: {w}")
    # SHA-256 semua berkas yang tercatat harus cocok
    for f in m.get("files", []):
        p = root / f["path"]
        if not p.is_file():
            errors.append(f"berkas hilang: {f['path']}")
        elif sha256(p) != f["sha256"]:
            errors.append(f"SHA-256 tidak cocok: {f['path']}")
    if not a.allow_partial:
        for e in LIBS:
            if e not in m.get("engines", []):
                errors.append(f"engine {e} tidak ada di ekspor ini. Ekspor ulang dengan keempat engine, atau pakai --allow-partial")
    bin_names = [p.name.lower() for p in (root / "godot_project" / "bin").glob("*")] if (root / "godot_project" / "bin").is_dir() else []
    def has(base): return any(n in (f"{base}.dll", f"lib{base}.so") for n in bin_names)
    if not has(BRIDGE):
        errors.append(f"jembatan {BRIDGE} tidak ada di godot_project/bin/")
    for e in m.get("engines", []):
        if e in LIBS and not has(LIBS[e]):
            errors.append(f"pustaka engine {e} ({LIBS[e]}) tidak ada di godot_project/bin/")
    if not (root / "godot_project" / "hsl_engines.gdextension").is_file():
        errors.append("godot_project/hsl_engines.gdextension tidak ada")
    if errors:
        print("GAGAL: zip serah-terima tidak dibuat.", file=sys.stderr)
        for e in errors: print(" -", e, file=sys.stderr)
        return 1
    out = a.output or root.parent / f"{root.name}-handoff.zip"
    prefixes = ["godot_project/", "docs/"] + (["source/"] if a.with_source else [])
    names = {"MANIFEST.json", "README.txt"}
    n = 0
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for p in sorted(root.rglob("*")):
            rel = p.relative_to(root).as_posix()
            if p.is_file() and (rel in names or any(rel.startswith(x) for x in prefixes)) and "/.godot/imported" not in rel:
                z.write(p, f"{root.name}/{rel}"); n += 1
        repo = Path(__file__).resolve().parent.parent
        extra = {"BACA_DULU_UNTUK_AI.md": repo / "documentation/handoff/BACA_DULU_UNTUK_AI.md",
                 "NARASI_DENGAN_ENGINE.md": repo / "documentation/handoff/NARASI_DENGAN_ENGINE.md",
                 "PANDUAN_RPG_CREATOR.md": repo / "documentation/guide/21-integrasi-rpg-creator.md"}
        for name, src in extra.items():
            if not src.is_file():
                print(f"GAGAL: dokumen serah-terima tidak ditemukan: {src}", file=sys.stderr)
                return 1
            z.write(src, f"{root.name}/{name}"); n += 1
    print(f"ZIP SERAH-TERIMA: {out} ({n} berkas, engine: {', '.join(m.get('engines', []))}; bin/: {', '.join(sorted(bin_names))})")
    print("Belum diuji di dalam aplikasi tujuan (RPG Creator) dan belum diuji pada game hasil ekspor.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

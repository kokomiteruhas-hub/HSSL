"""Ekspor satu engine (plus `shared`) menjadi proyek Rust mandiri.
Pakai: python tools/export_engine.py npc|love|moral|events|all <folder-tujuan>"""
import pathlib, shutil, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ENGINES = {"npc": "npc_engine", "love": "love_engine", "moral": "moral_engine", "events": "random_event_engine"}

def main():
    if len(sys.argv) != 3 or sys.argv[1] not in [*ENGINES, "all"]:
        sys.exit(__doc__)
    names = list(ENGINES) if sys.argv[1] == "all" else [sys.argv[1]]
    out = pathlib.Path(sys.argv[2]).resolve()
    if out.exists() and any(out.iterdir()):
        sys.exit(f"folder tujuan tidak kosong: {out}")
    for d in ["shared", *[ENGINES[n] for n in names]]:
        shutil.copytree(ROOT / "core" / d, out / d)
    members = ", ".join(f'"{d}"' for d in ["shared", *[ENGINES[n] for n in names]])
    (out / "Cargo.toml").write_text(f'[workspace]\nresolver = "2"\nmembers = [{members}]\n')
    shutil.copy(ROOT / "adapters/generic/hsl.h", out / "hsl.h")
    shutil.copy(ROOT / "documentation/INTEGRATION.md", out / "INTEGRATION.md")
    print(f"diekspor ke {out}; bangun dengan: cargo build --release")

if __name__ == "__main__":
    main()

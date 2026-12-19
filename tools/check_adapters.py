#!/usr/bin/env python3
"""Lintas-periksa adapter: setiap fungsi hsl_* yang dipanggil adapter harus diekspor library dan dideklarasikan di hsl.h.
BUKAN uji kompilasi Unity/Godot/Unreal; hanya menangkap nama/jumlah parameter yang tidak cocok dengan ABI."""
import pathlib, re, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
lib = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/release")
exported = set()
for so in lib.glob("libhsl_*.so"):
    out = subprocess.run(["nm", "-D", "--defined-only", str(so)], capture_output=True, text=True, check=True).stdout
    exported |= {l.split()[-1] for l in out.splitlines() if l.split()[-1].startswith("hsl_")}
header = (ROOT / "adapters/generic/hsl.h").read_text()
declared = {}
for m in re.finditer(r"\b(?:char|void|const char|HslHandle)\s*\*?\s*\b(hsl_\w+)\s*\(([^)]*)\)", header):
    args = m.group(2).strip()
    declared[m.group(1)] = 0 if args in ("", "void") else args.count(",") + 1
fails = 0
for name, n in sorted(declared.items()):
    if name not in exported: print(f"GAGAL: {name} dideklarasikan di hsl.h tetapi tidak diekspor"); fails += 1
for f in sorted((ROOT / "adapters").rglob("*")):
    if f.suffix not in (".cs", ".h", ".hpp") or f.name == "hsl.h": continue
    text = f.read_text()
    for name in sorted(set(re.findall(r"\b(hsl_\w+)\s*\(", text))):
        if name not in declared: print(f"GAGAL: {f.relative_to(ROOT)} memakai {name} yang tidak ada di hsl.h"); fails += 1
    # jumlah parameter DllImport C# harus sama dengan deklarasi C
    for m in re.finditer(r"static extern \w+ (hsl_\w+)\(([^)]*)\)", text):
        args = m.group(2).strip(); n = 0 if not args else args.count(",") + 1
        if declared.get(m.group(1)) != n: print(f"GAGAL: {f.name}: {m.group(1)} punya {n} parameter, hsl.h {declared.get(m.group(1))}"); fails += 1
print(f"{len(declared)} fungsi di hsl.h, {len(exported)} simbol hsl_* diekspor")
print("ADAPTER (lintas-periksa simbol): LOLOS" if not fails else f"ADAPTER: {fails} GAGAL")
sys.exit(1 if fails else 0)

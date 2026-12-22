#!/usr/bin/env python3
"""Membuat dua proyek contoh Godot 4 standar dari HASIL EKSPOR nyata, siap dibuka (F5) tanpa kompilasi:
  godot-contoh-sdk/     dari tools/package_sdk.py (simulasi penuh, kelas HslSim)
  godot-contoh-engine/  dari tools/export_engine.py all (empat engine mentah, kelas HslEngine)
Pakai: python tools/make_godot_examples.py <folder-keluaran>   (prasyarat: cargo build --release)
Dipakai juga oleh tools/godot_ci.py, yang menjalankan keduanya di Godot headless sebelum diunggah."""
import pathlib, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main():
    if len(sys.argv) != 2: sys.exit(__doc__)
    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    work = pathlib.Path(tempfile.mkdtemp(prefix="contoh-"))
    subprocess.run([sys.executable, str(ROOT / "tools/package_sdk.py"), "--out", str(work / "sdk"), "--modules", "api", "--adapters", "generic,godot"], check=True)
    subprocess.run([sys.executable, str(ROOT / "tools/export_engine.py"), "all", str(work / "eng")], check=True)
    for src, name in [(work / "sdk/godot_project", "godot-contoh-sdk"), (work / "eng/godot_project", "godot-contoh-engine")]:
        dst = out / name
        if dst.exists(): shutil.rmtree(dst)
        shutil.copytree(src, dst)
        print("contoh:", dst)
    # zip serah-terima (mis. untuk RPG Creator) dari ekspor engine mentah yang sama; menolak bila ada engine/jembatan hilang
    subprocess.run([sys.executable, str(ROOT / "tools/package_handoff.py"), str(work / "eng"), "-o", str(out / "hss-engine-handoff.zip")], check=True)


if __name__ == "__main__":
    main()

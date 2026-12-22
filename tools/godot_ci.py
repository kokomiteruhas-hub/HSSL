#!/usr/bin/env python3
"""Uji Godot standar (tanpa .NET, tanpa kompilasi oleh pengguna) terhadap hasil ekspor SDK dan engine mentah.
Dipakai oleh .github/workflows/gdext.yml (Linux dan Windows). Prasyarat: `cargo build --release` sudah dijalankan.
Pakai: python tools/godot_ci.py <jalur-godot> [--keep DIR]
Tiap langkah menjalankan Godot headless pada proyek hasil ekspor APA ADANYA dan mensyaratkan penanda keluaran."""
import json, os, pathlib, shutil, subprocess, sys, tempfile, time, urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
REL = ROOT / "target" / "release"
WIN = sys.platform == "win32"
EXE = ".exe" if WIN else ""
fails = []


def check(ok, name, extra=""):
    print(("ok: " if ok else "GAGAL: ") + name + (f"  {extra}" if extra and not ok else ""), flush=True)
    if not ok: fails.append(name)


def run_godot(godot, project, markers, absent=(), timeout=240, ui=False):
    """Jalankan `godot --headless --path project -- --selftest`; kembalikan teks log."""
    log = pathlib.Path(tempfile.mkdtemp()) / "godot.log"
    # ui=True: jalankan antarmuka demo (bukan --selftest) selama beberapa frame untuk memastikan UI terbangun tanpa galat skrip
    tail = ["--quit-after", "120"] if ui else ["--", "--selftest"]
    cmd = [str(godot), "--headless", "--path", str(project), "--log-file", str(log), *tail]
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        code = r.returncode
        text = (r.stdout or "") + (r.stderr or "")
    except subprocess.TimeoutExpired:
        code, text = -1, "WAKTU HABIS"
    if log.exists(): text += "\n" + log.read_text(errors="replace")
    print("\n".join("    | " + l for l in text.splitlines()[-40:]), flush=True)
    for m in markers: check(m in text, f"{pathlib.Path(project).parent.name}/{pathlib.Path(project).name}: '{m}'")
    for m in absent: check(m not in text, f"{pathlib.Path(project).name}: tidak ada '{m}'")
    check(code == 0, f"{pathlib.Path(project).name}: kode keluar 0", f"kode {code}")
    return text


def post(port, req):
    r = urllib.request.Request(f"http://127.0.0.1:{port}/api", data=json.dumps(req).encode(), headers={"Content-Type": "application/json"})
    return json.loads(urllib.request.urlopen(r, timeout=120).read())


def main():
    if len(sys.argv) < 2: sys.exit(__doc__)
    godot = pathlib.Path(sys.argv[1])
    work = pathlib.Path(tempfile.mkdtemp(prefix="godotci-"))
    api_lib = "hsl_api.dll" if WIN else "libhsl_api.so"
    ext_cfg = lambda p, name: ((p / ".godot").mkdir(exist_ok=True), (p / ".godot/extension_list.cfg").write_text(f"res://{name}\n"))

    # 1. proyek uji native lama (HslSim) memakai hsl_api langsung: TANPA kompilasi C
    native = ROOT / "tests/godot_native"
    (native / "bin").mkdir(exist_ok=True)
    shutil.copy2(REL / api_lib, native / "bin" / api_lib)
    shutil.copy2(ROOT / "adapters/godot/gdextension/hsl.gdextension", native / "hsl.gdextension")
    shutil.copy2(ROOT / "examples/dialogue/village.json", native / "village.json")
    ext_cfg(native, "hsl.gdextension")
    run_godot(godot, native, ["GDEXTENSION NATIVE: LOLOS"])

    # 2. paket dari tools/package_sdk.py, dijalankan apa adanya
    pk = work / "sdk-py"
    subprocess.run([sys.executable, str(ROOT / "tools/package_sdk.py"), "--out", str(pk), "--modules", "api", "--adapters", "generic,godot"], check=True)
    run_godot(godot, pk / "godot_project", ["DEMO GODOT: LOLOS"])

    # 3 dan 4. ekspor dari API aplikasi (server lokal = pustaka yang sama dengan HSS Lab)
    port = 8795
    saves = work / "saves"
    srv = subprocess.Popen([str(REL / f"hsl-server{EXE}"), "--port", str(port), "--saves", str(saves)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        for _ in range(60):
            try: post(port, {"op": "version"}); break
            except Exception: time.sleep(0.5)
        r = post(port, {"op": "sdk_export", "name": "sdk-app"})
        check(r.get("ok") is True and not r["result"]["warnings"], "sdk_export tanpa peringatan", str(r))
        run_godot(godot, saves / "exports/sdk-app/godot_project", ["DEMO GODOT: LOLOS"])
        r = post(port, {"op": "engine_export", "name": "eng-app", "engines": ["moral", "events"], "source": False})
        check(r.get("ok") is True and not r["result"]["warnings"], "engine_export tanpa peringatan", str(r))
        proj = saves / "exports/eng-app/godot_project"
        bin_names = sorted(p.name for p in (proj / "bin").iterdir())
        check(not any("hsl_npc" in n or "hsl_love" in n for n in bin_names), "engine tak dipilih tidak ada di bin/", str(bin_names))
        check(any("hsl_moral" in n for n in bin_names) and any("hsl_events" in n for n in bin_names) and any("hsl_gdext_engines" in n for n in bin_names), "bin/ berisi moral, events, jembatan", str(bin_names))
        run_godot(godot, proj, ["ENGINE GODOT: LOLOS", "ENGINE moral: tersedia", "ENGINE events: tersedia", "ENGINE npc: tidak disertakan", "ENGINE love: tidak disertakan"])
    finally:
        srv.terminate()

    # 5. engine mentah lewat tools/export_engine.py (love dan moral)
    ee = work / "eng-py"
    subprocess.run([sys.executable, str(ROOT / "tools/export_engine.py"), "love", str(ee)], check=True)
    run_godot(godot, ee / "godot_project", ["ENGINE GODOT: LOLOS", "ENGINE love: tersedia", "ENGINE moral: tidak disertakan", "love.apply #3"])
    # 6. dua proyek contoh (SDK penuh dan empat engine mentah) dibuat dari hasil ekspor, dijalankan apa adanya, lalu disimpan
    ex = pathlib.Path(os.environ.get("CONTOH_OUT", str(work / "contoh")))
    subprocess.run([sys.executable, str(ROOT / "tools/make_godot_examples.py"), str(ex)], check=True)
    run_godot(godot, ex / "godot-contoh-sdk", ["DEMO GODOT: LOLOS"])
    run_godot(godot, ex / "godot-contoh-sdk", ["Dunia dibuat"], absent=["SCRIPT ERROR", "Parse Error", "GALAT"], ui=True)
    run_godot(godot, ex / "godot-contoh-engine", ["ENGINE GODOT: LOLOS", "ENGINE npc: tersedia", "ENGINE love: tersedia", "ENGINE moral: tersedia", "ENGINE events: tersedia", "npc.retrieve menemukan 1 ingatan", "love.apply #3", "moral.evaluate", "events.step", "narasi.say 1", "narasi.say 4"], absent=["tidak disertakan dalam paket ini"])
    # zip serah-terima: dibuka dari nol lalu proyek di dalamnya dijalankan apa adanya
    import zipfile
    hz = work / "handoff"
    with zipfile.ZipFile(ex / "hss-engine-handoff.zip") as z: z.extractall(hz)
    root = next(hz.iterdir())
    check((root / "PANDUAN_RPG_CREATOR.md").is_file(), "zip serah-terima berisi panduan", str(list(root.iterdir())))
    run_godot(godot, root / "godot_project", ["ENGINE GODOT: LOLOS", "ENGINE npc: tersedia", "ENGINE love: tersedia", "ENGINE moral: tersedia", "ENGINE events: tersedia", "moral.evaluate", "events.step", "narasi.say 1", "narasi.say 4"], absent=["tidak disertakan dalam paket ini"])
    print("PENGUJIAN GODOT PAKET: " + ("LOLOS" if not fails else f"GAGAL ({len(fails)})"))
    sys.exit(1 if fails else 0)


main()

#!/usr/bin/env python3
"""Memverifikasi panduan: (1) blok hss-request dijalankan ke hsl-server nyata, (2) blok `c verify` dikompilasi dan dijalankan,
(3) semua tautan internal valid, (4) tiap op di API Reference dikenali, (5) bundel help-data.js mutakhir, (6) versi cocok runtime.
Pemakaian: python3 tools/test_help.py [target/release]"""
import json, pathlib, re, subprocess, sys, tempfile, time, urllib.request, os

ROOT = pathlib.Path(__file__).resolve().parent.parent
REL = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/release")
PORT = 8791
fails = []

def check(ok, name, extra=""):
    print(("ok: " if ok else "GAGAL: ") + name + (f"  {extra}" if extra and not ok else ""))
    if not ok: fails.append(name)

def post(req):
    r = urllib.request.Request(f"http://127.0.0.1:{PORT}/api", data=json.dumps(req).encode(), headers={"Content-Type": "application/json"})
    return json.loads(urllib.request.urlopen(r, timeout=120).read())

pages = {}
for p in sorted((ROOT / "documentation/guide").glob("*.md")): pages[p.stem] = p.read_text()
tech = {p.stem: p.read_text() for p in (ROOT / "documentation").glob("*.md")}
ids = set(pages) | set(tech)

# 5. bundel mutakhir
r = subprocess.run([sys.executable, str(ROOT / "tools/build_help.py"), "--check"], capture_output=True, text=True)
check(r.returncode == 0, "help-data.js mutakhir", r.stdout + r.stderr)

# 3. tautan internal
bad = []
for name, md in {**pages, **tech}.items():
    for m in re.finditer(r"\]\(#([^)]+)\)", md):
        if m.group(1) not in ids: bad.append(f"{name} -> #{m.group(1)}")
check(not bad, "semua tautan internal valid", str(bad))

# server
tmp = tempfile.mkdtemp()
srv = subprocess.Popen([str(REL / "hsl-server"), "--port", str(PORT), "--saves", tmp, "--ui", str(ROOT / "desktop/ui")], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    for _ in range(40):
        try: post({"op": "version"}); break
        except Exception: time.sleep(0.25)
    # 6. versi
    v = post({"op": "version"})["result"]
    ver = json.loads(re.search(r"window.HSL_HELP = (.*);\n$", (ROOT / "desktop/ui/help-data.js").read_text(), re.S).group(1))["version"]
    check(v["api_version"] == ver["api"] and v["schema_version"] == ver["schema"], "versi dokumentasi = versi runtime", f"{v} vs {ver}")

    # 1. blok hss-request
    n = 0
    for name, md in pages.items():
        ctx = {}
        for blk in re.finditer(r"```hss-request\n(.*?)```", md, re.S):
            for line in blk.group(1).strip().splitlines():
                req = json.loads(line)
                s = json.dumps(req)
                if "$LOC" in s or "$TARGET" in s:
                    npcs = post({"op": "npcs"})["result"]
                    awake = [x for x in npcs if x["alive"] and x["activity"] != "sleep" and x["age"] >= 12]
                    ctx["TARGET"], ctx["LOC"] = awake[0]["id"], awake[0]["location"]
                for k, val in ctx.items():
                    s = s.replace(f'"${k}"', json.dumps(val))
                req = json.loads(s)
                for key, val in list(req.items()):
                    if isinstance(val, str) and val.startswith("@file:"): req[key] = json.loads((ROOT / val[6:]).read_text())
                res = post(req)
                n += 1
                check(res.get("ok") is True, f"{name}: {req['op']}", str(res)[:200])
                if req["op"] == "player_create" and res.get("ok"): ctx["PLAYER"] = res["result"]["id"]
                if req["op"] == "seed_check" and res.get("ok"): check(res["result"]["identical"], "seed_check identik")
    check(n >= 20, f"{n} permintaan contoh dijalankan")

    # 4. op di API reference dikenali
    ref = pages["16-api-reference"]
    ops = set()
    for line in ref.splitlines():
        m = re.match(r"\| ([a-z_, ]+) \|", line)
        if m and not line.startswith("| op") :
            ops.update(o.strip() for o in m.group(1).split(",") if o.strip() and "_" in o or o.strip() in {"version","status","create","reset","step","run","pause","save","load","export","import","integrity","config","names","npcs","npc","feed","trending","events","activities","population","politics","elections","reputation","players","player","dashboard","engines","graph","inspector","relationships","slots","benchmark","api_log","sdk_export","engine_export","demography_presets"})
    ops |= {"dialogue_validate","dialogue_import","dialogue_libraries","dialogue_context","dialogue_say","dialogue_choose","dialogue_explain","dialogue_history","dialogue_test"}
    unknown = []
    for op in sorted(ops):
        res = post({"op": op})
        if "tidak dikenal" in str(res.get("error", "")) or "unknown" in str(res.get("error", "")).lower(): unknown.append(op)
    check(not unknown, f"{len(ops)} op di API Reference dikenali", str(unknown))
finally:
    srv.terminate()

# 2. blok C
for name, md in pages.items():
    for k, blk in enumerate(re.finditer(r"```c verify\n(.*?)```", md, re.S)):
        d = tempfile.mkdtemp(); src = pathlib.Path(d) / "t.c"; src.write_text(blk.group(1))
        ext = ".dll" if os.name == "nt" else ""
        c = subprocess.run(["gcc", "-Wall", "-I", str(ROOT / "adapters/generic"), str(src), "-L", str(REL), "-lhsl_api", "-lhsl_moral", "-o", str(pathlib.Path(d) / "t")], capture_output=True, text=True)
        check(c.returncode == 0, f"{name}: blok C #{k} dikompilasi", c.stderr[:300])
        if c.returncode == 0:
            env = dict(os.environ, LD_LIBRARY_PATH=str(REL)); r = subprocess.run([str(pathlib.Path(d) / "t")], capture_output=True, text=True, cwd=d, env=env)
            check(r.returncode == 0, f"{name}: blok C #{k} dijalankan", r.stdout[-200:] + r.stderr[-200:])

print("PANDUAN: " + ("LOLOS" if not fails else f"GAGAL ({len(fails)})"))
sys.exit(1 if fails else 0)

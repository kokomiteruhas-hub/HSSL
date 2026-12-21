#!/usr/bin/env python3
"""Membangun bundel Help Center offline: desktop/ui/help-data.js dari documentation/guide dan dokumen teknis.

Pemakaian: python3 tools/build_help.py          (tulis berkas)
           python3 tools/build_help.py --check  (gagal bila berkas di repositori usang)
Versi dibaca dari sumber (tauri.conf.json, core/shared), bukan ditulis tangan.
"""
import json, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
GUIDE = ROOT / "documentation" / "guide"
OUT = ROOT / "desktop" / "ui" / "help-data.js"


def title_of(md, fallback):
    m = re.search(r"^# (.+)$", md, re.M)
    return m.group(1).strip() if m else fallback


def versions():
    app = json.loads((ROOT / "desktop/src-tauri/tauri.conf.json").read_text())["version"]
    shared = (ROOT / "core/shared/src/lib.rs").read_text() + "".join(p.read_text() for p in (ROOT / "core/shared/src").glob("*.rs"))
    api = re.search(r'API_VERSION: &str = "([^"]+)"', shared).group(1)
    schema = re.search(r"SCHEMA_VERSION: i64 = (\d+)", shared).group(1)
    abi = re.search(r'concat!\("([0-9.]+)", "\\0"\)', (ROOT / "api/src/lib.rs").read_text()).group(1)
    return {"app": app, "docs": app, "api": api, "schema": int(schema), "abi": abi}


def build():
    index = json.loads((GUIDE / "index.json").read_text())
    cats = []
    for c in index["categories"]:
        pages = []
        for pid in c["pages"]:
            md = (GUIDE / f"{pid}.md").read_text()
            pages.append({"id": pid, "title": title_of(md, pid), "md": md})
        cats.append({"title": c["title"], "pages": pages})
    tech = []
    for pid in index["technical"]:
        md = (ROOT / "documentation" / f"{pid}.md").read_text()
        tech.append({"id": pid, "title": title_of(md, pid), "md": md})
    cats.append({"title": "Referensi teknis (dokumen repositori)", "pages": tech})
    return {"title": index["title"], "version": versions(), "categories": cats}


def main():
    data = build()
    text = "// Dibuat oleh tools/build_help.py dari documentation/. Jangan diedit tangan.\nwindow.HSL_HELP = " + json.dumps(data, ensure_ascii=False, indent=1) + ";\n"
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            print("help-data.js usang: jalankan python3 tools/build_help.py"); sys.exit(1)
        print("help-data.js mutakhir"); return
    OUT.write_text(text)
    n = sum(len(c["pages"]) for c in data["categories"])
    print(f"{OUT.relative_to(ROOT)}: {n} halaman, {len(text)//1024} KB, versi {data['version']}")


main()

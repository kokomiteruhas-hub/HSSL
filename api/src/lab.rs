//! Antarmuka Lab: graf relasi, pemeriksaan ilmiah engine, info SDK, contoh dialog.
use crate::Api;
use hsl_shared::{Json, NpcId, Result, Value};
use hsl_sim::World;
use std::collections::{BTreeMap, BTreeSet};

fn s(x: &str) -> Value { Value::Str(x.to_string()) }

/// Satu kriteria dari documentation/research/KRITERIA.md yang dihitung langsung pada engine (tanpa dunia).
pub struct Check { pub id: String, pub value: String, pub pass: Option<bool> }

pub fn engine_checks() -> Vec<Check> {
    let mut out: Vec<Check> = vec![];
    let mut row = |id: &str, value: String, pass: Option<bool>| out.push(Check { id: id.into(), value, pass });
    use hsl_love::{Bond, Temperament};
    use hsl_moral::{aftermath, Values, Verdict};
    use hsl_npc::{memory, Mind};
    let mut rng = hsl_shared::Rng::new(1);

    let mut mind = Mind::new(1, &mut rng);
    mind.personality.neuroticism = 0.5;
    for k in ["sadness", "anger", "fear"] { mind.emotions.add(k, 1.0); }
    let start = mind.emotions.clone();
    let mut half = BTreeMap::new();
    for h in 1..=500 {
        mind.tick(1.0);
        mind.needs.food = 1.0;
        mind.needs.energy = 1.0;
        for k in ["sadness", "anger", "fear"] { if mind.emotions.get(k) <= start.get(k) / 2.0 { half.entry(k).or_insert(h); } }
    }
    row("N3", format!("{half:?} jam"), Some(half["sadness"] > half["anger"] && half["sadness"] > half["fear"]));

    let mut m = Mind::new(2, &mut rng);
    memory::remember(&mut m, 0, "x", None, 0.5, 0.5, "init");
    let r: Vec<f64> = (0..=6).map(|d| memory::retention(&m.memories[0], d * 24)).collect();
    let mono = r.windows(2).all(|w| w[1] < w[0]);
    row("N4", format!("R hari0={:.2} hari1={:.2} hari6={:.2}", r[0], r[1], r[6]), Some(mono && r[0] - r[1] > r[1] - r[6]));

    let mut m = Mind::new(3, &mut rng);
    m.personality.openness = 0.5;
    let mut reps = 0;
    while m.learned.get("a").copied().unwrap_or(0.0) < 0.95 { m.learn("a", 1.0); reps += 1; }
    row("N5", format!("{reps} pengulangan"), Some((18..=254).contains(&reps)));

    let t = Temperament { extraversion: 0.5, agreeableness: 0.5, neuroticism: 0.5, openness: 0.5 };
    let mut b = Bond::new(1, 2, "acquaintance", 0);
    let mut n = 0;
    while b.context != "friend" && n < 5000 { n += 1; b.apply("chat", 1.0, &t, n, "init").unwrap(); }
    row("L2", format!("{n} percakapan (intensitas penuh)"), Some((40..=200).contains(&n)));

    let keep = |ctx: &str| { let mut b = Bond::new(1, 2, ctx, 0); b.affection = 0.6; for _ in 0..180 { b.decay(1.0); } b.affection };
    let (fam, fr) = (keep("family"), keep("friend"));
    row("L3", format!("keluarga {fam:.2}, teman {fr:.2}"), Some(fam > fr));

    let mut chronic = 0;
    for _ in 0..1000 {
        let t = Temperament { extraversion: rng.f(), agreeableness: rng.f(), neuroticism: rng.f(), openness: rng.f() };
        let mut b = Bond::new(1, 2, "spouse", 0);
        b.apply("lost", 1.0, &t, 0, "init").unwrap();
        let g0 = b.grief;
        for _ in 0..180 { b.decay_with(1.0, t.neuroticism); }
        if b.grief >= 0.3 * g0 { chronic += 1; }
    }
    let share = chronic as f64 / 1000.0;
    row("L4", format!("{:.1}% berduka lama", share * 100.0), Some((0.05..=0.30).contains(&share)));

    let v = Values { empathy: 0.6, honesty: 0.6, fairness: 0.6, loyalty: 0.6, responsibility: 0.6, principle: 0.6 };
    let plain = Verdict { score: -0.6, ..Default::default() };
    let excused = Verdict { justification: Some("x".into()), ..plain.clone() };
    let (a, b) = (aftermath(&v, &plain, 0).guilt, aftermath(&v, &excused, 0).guilt);
    row("M1", format!("{b:.2} vs {a:.2}"), Some(b < a));
    drop(row);
    out
}

const EXAMPLE_DIALOGUE: &str = include_str!("../../examples/dialogue/village.json");

/// Graf relasi yang berpusat pada satu tokoh. Node = tokoh; sisi = satu pasangan (kedua arah digabung).
fn graph(w: &World, v: &Value) -> Result<Value> {
    let id: NpcId = v.req("id")?;
    if !w.npcs.contains_key(&id) { return Err(format!("tokoh {id} tidak terdaftar")); }
    let depth = v.int_of("depth").unwrap_or(1).clamp(1, 2);
    let limit = v.int_of("limit").unwrap_or(24).clamp(2, 80) as usize;
    // kekuatan sisi = bobot keterikatan terbesar kedua arah (|warmth|, atau dendam)
    let strength = |a: NpcId, b: NpcId| -> f64 {
        [(a, b), (b, a)].iter().filter_map(|(x, y)| w.bonds.get(&format!("{x}>{y}"))).map(|k| k.warmth().abs().max(k.resentment)).fold(0.0, f64::max)
    };
    let mut nodes: Vec<NpcId> = vec![id];
    let mut frontier = vec![id];
    for _ in 0..depth {
        let mut cand: BTreeMap<NpcId, f64> = BTreeMap::new();
        for b in w.bonds.values() {
            for (a, o) in [(b.from, b.to), (b.to, b.from)] {
                if frontier.contains(&a) && !nodes.contains(&o) && (w.npcs.contains_key(&o) || w.players.contains_key(&o)) {
                    let e = cand.entry(o).or_insert(0.0);
                    *e = e.max(strength(a, o));
                }
            }
        }
        let mut c: Vec<_> = cand.into_iter().collect();
        c.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let room = limit - nodes.len();
        frontier = c.into_iter().take(room).map(|x| x.0).collect();
        nodes.extend(frontier.iter().copied());
        if nodes.len() >= limit { break; }
    }
    let set: BTreeSet<NpcId> = nodes.iter().copied().collect();
    let mut seen = BTreeSet::new();
    let mut edges = vec![];
    for b in w.bonds.values() {
        if !set.contains(&b.from) || !set.contains(&b.to) { continue; }
        let key = (b.from.min(b.to), b.from.max(b.to));
        if !seen.insert(key) { continue; }
        let (a, c) = key;
        let ab = w.bonds.get(&format!("{a}>{c}"));
        let ba = w.bonds.get(&format!("{c}>{a}"));
        let ctx = ab.or(ba).map_or("", |k| k.context.as_str());
        edges.push(Value::obj([
            ("a", a.to_json()), ("b", c.to_json()), ("context", s(ctx)),
            ("warmth_ab", ab.map(|k| k.warmth()).to_json()), ("warmth_ba", ba.map(|k| k.warmth()).to_json()),
            ("resentment", ab.map_or(0.0, |k| k.resentment).max(ba.map_or(0.0, |k| k.resentment)).to_json()),
            ("kin", w.families.relation(a, c).map(str::to_string).to_json()),
            ("type_ab", ab.map(|k| k.love_type().to_string()).to_json()),
        ]));
    }
    let nodes: Vec<Value> = nodes.iter().map(|&n| Value::obj([
        ("id", n.to_json()), ("name", s(w.name(n))), ("player", Value::Bool(w.players.contains_key(&n))),
        ("center", Value::Bool(n == id)), ("age", w.npcs.get(&n).map(|x| x.age).or_else(|| w.players.get(&n).map(|p| p.age)).to_json()),
    ])).collect();
    Ok(Value::obj([("center", id.to_json()), ("nodes", Value::Arr(nodes)), ("edges", Value::Arr(edges))]))
}

/// Folder tempat pustaka HSS dicari: folder exe, lalu `resources` dan `lib` di sebelahnya (tempat installer/bundle menaruhnya).
fn lib_search_dirs() -> Vec<std::path::PathBuf> {
    let mut v = vec![];
    // HSL_LIB_DIR (opsional) menambah folder pencarian, mis. target/release saat pengembangan.
    if let Some(d) = std::env::var_os("HSL_LIB_DIR").map(std::path::PathBuf::from) { if d.is_dir() { v.push(d); } }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        for sub in ["", "resources", "lib"] { let p = if sub.is_empty() { d.clone() } else { d.join(sub) }; if p.is_dir() { v.push(p); } }
    }
    v
}

fn sdk_info() -> Value {
    let exe = std::env::current_exe().ok();
    let dir = exe.as_ref().and_then(|e| e.parent().map(|p| p.to_path_buf()));
    let mut libs = vec![];
    for d in &lib_search_dirs() {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                let l = n.to_ascii_lowercase();
                if (l.starts_with("hsl_") || l.starts_with("libhsl_")) && (l.ends_with(".dll") || l.ends_with(".so") || l.ends_with(".dylib") || l.ends_with(".lib") || l.ends_with(".a")) {
                    libs.push(Value::obj([("file", s(&n)), ("bytes", e.metadata().map(|m| m.len()).unwrap_or(0).to_json())]));
                }
            }
        }
    }
    Value::obj([
        ("abi_version", s("1.0")), ("api_version", s(hsl_shared::API_VERSION)), ("schema_version", hsl_shared::SCHEMA_VERSION.to_json()),
        ("package", s(env!("CARGO_PKG_VERSION"))),
        ("exe_dir", dir.map(|d| d.display().to_string()).to_json()),
        ("libraries_found", Value::Arr(libs)),
        ("adapters", Value::Arr(["generic", "unity", "godot", "unreal"].iter().map(|a| s(a)).collect())),
        ("package_command", s("python3 tools/package_sdk.py --out DIR --lib-dir target/release --modules api --adapters generic,unity,godot,unreal")),
        ("verify_command", s("python3 tools/test_sdk_package.py")),
        ("note", s("Paket SDK dibuat oleh tools/package_sdk.py (runtime saja, tanpa GUI). Lab hanya melaporkan pustaka yang ditemukan; ekspor dari dalam aplikasi belum diimplementasikan.")),
    ])
}

impl Api {
    pub(crate) fn lab(&mut self, op: &str, v: &Value) -> Result<Value> {
        match op {
            "graph" => graph(self.world()?, v),
            "lab_evaluate" => {
                let checks = engine_checks();
                let passed = checks.iter().filter(|c| c.pass == Some(true)).count();
                let failed = checks.iter().filter(|c| c.pass == Some(false)).count();
                Ok(Value::obj([
                    ("checks", Value::Arr(checks.iter().map(|c| Value::obj([("id", s(&c.id)), ("value", s(&c.value)), ("pass", c.pass.map(|p| Value::Bool(p)).unwrap_or(Value::Null))])).collect())),
                    ("passed", passed.to_json()), ("failed", failed.to_json()),
                    ("scope", s("Kriteria tingkat-engine (N3, N4, N5, L2, L3, L4, M1). Kriteria perilaku populasi (N1, N2, L1, M2–M4, E1–E4) butuh puluhan hari simulasi dan seed ganda: jalankan hsl-eval.")),
                ]))
            }
            "sdk_info" => Ok(sdk_info()),
            "dialogue_example" => Value::parse(EXAMPLE_DIALOGUE).map_err(|e| format!("contoh dialog rusak: {e}")),
            "engine_export" => {
                let name: String = v.req("name")?;
                if !valid_name(&name) { return Err("nama paket hanya huruf, angka, - dan _".into()); }
                let wanted: Vec<String> = match v.get("engines") {
                    None => ENGINE_DIRS.iter().map(|e| e.0.to_string()).collect(),
                    Some(Value::Str(x)) if x == "all" => ENGINE_DIRS.iter().map(|e| e.0.to_string()).collect(),
                    Some(x) => Vec::<String>::from_json(x).map_err(|_| "engines harus \"all\" atau daftar nama: npc, love, moral, events".to_string())?,
                };
                if wanted.is_empty() { return Err("pilih minimal satu engine".into()); }
                for e in &wanted { if !ENGINE_DIRS.iter().any(|d| d.0 == e) { return Err(format!("engine tidak dikenal: {e} (pilih: npc, love, moral, events)")); } }
                let with_source = v.get("source").map_or(true, |x| x == &Value::Bool(true));
                let with_libs = v.get("libraries").map_or(true, |x| x == &Value::Bool(true));
                if !with_source && !with_libs { return Err("pilih source dan/atau libraries".into()); }
                let out = self.save_root.join("exports").join(&name);
                if out.exists() { return Err(format!("paket '{name}' sudah ada; hapus atau pilih nama lain")); }
                let mut files: Vec<(String, Vec<u8>)> = vec![("include/hsl.h".into(), include_str!("../../adapters/generic/hsl.h").as_bytes().to_vec()), ("include/hsl.hpp".into(), include_str!("../../adapters/generic/hsl.hpp").as_bytes().to_vec())];
                for (k, path, c) in ENGINE_DOCS { if k == "all" || wanted.iter().any(|w| w == k) { files.push((path.to_string(), c.as_bytes().to_vec())); } }
                let mut warnings = vec![];
                let mut sources = 0usize;
                if with_source {
                    let dirs: Vec<&str> = ENGINE_DIRS.iter().filter(|d| wanted.iter().any(|w| w == d.0)).map(|d| d.1).collect();
                    let members = std::iter::once("shared").chain(dirs.iter().copied()).chain(std::iter::once("gdext_engines")).map(|m| format!("\"{m}\"")).collect::<Vec<_>>().join(", ");
                    files.push(("source/Cargo.toml".into(), format!("[workspace]\nresolver = \"2\"\nmembers = [{members}]\n\n[profile.release]\nopt-level = 3\n").into_bytes()));
                    for (k, path, c) in ENGINE_SOURCES {
                        if k == "shared" || k == "gdext" || wanted.iter().any(|w| w == k) { files.push((format!("source/{path}"), c.as_bytes().to_vec())); sources += 1; }
                        else if k == "docs" { files.push((path.to_string(), c.as_bytes().to_vec())); }
                    }
                }
                let mut libs = 0usize;
                if with_libs {
                    for d in lib_search_dirs() {
                        for e in std::fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
                            let n = e.file_name().to_string_lossy().to_string();
                            let l = n.to_ascii_lowercase();
                            let bases: Vec<&str> = ENGINE_DIRS.iter().filter(|d| wanted.iter().any(|w| w == d.0)).map(|d| d.2).chain(std::iter::once("hsl_gdext_engines")).collect();
                            for base in bases {
                                if [format!("{base}.dll"), format!("{base}.dll.lib"), format!("{base}.lib"), format!("lib{base}.so"), format!("lib{base}.dylib")].contains(&l) {
                                    if !files.iter().any(|f| f.0 == format!("lib/{n}")) { if let Ok(b) = std::fs::read(e.path()) { files.push((format!("lib/{n}"), b)); libs += 1; } }
                                }
                            }
                        }
                    }
                    if libs == 0 { warnings.push("pustaka engine (hsl_npc, hsl_love, hsl_moral, hsl_events) tidak ditemukan di folder aplikasi. Bangun dari folder source/ dengan `cargo build --release` (butuh Rust), atau jalankan `cargo build --release` di repositori.".to_string()); }
                    let bin: Vec<(String, Vec<u8>)> = files.iter().filter(|f| f.0.starts_with("lib/") && is_runtime_lib(&f.0.to_ascii_lowercase())).map(|f| (f.0.replace("lib/", "godot_project/bin/"), f.1.clone())).collect();
                    files.extend(bin);
                    let expected: Vec<&str> = ENGINE_DIRS.iter().filter(|d| wanted.iter().any(|w| w == d.0)).map(|d| d.2).chain(std::iter::once("hsl_gdext_engines")).collect();
                    for base in expected {
                        if !files.iter().any(|f| f.0.starts_with("lib/") && f.0.contains(base) && is_runtime_lib(&f.0.to_ascii_lowercase())) {
                            warnings.push(format!("{base} tidak ditemukan di folder aplikasi: godot_project/ belum bisa memakainya. Letakkan {base}.dll atau lib{base}.so di godot_project/bin/ (bangun dengan cargo build --release)."));
                        }
                    }
                }
                for (p, c) in GODOT_ENGINES { files.push((format!("godot_project/{p}"), c.as_bytes().to_vec())); }
                let readme = engine_readme(&name, &wanted, with_source, libs);
                files.push(("README.txt".into(), readme.into_bytes()));
                let mut manifest = vec![];
                for (p, b) in &files {
                    let path = out.join(p);
                    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
                    std::fs::write(&path, b).map_err(|e| e.to_string())?;
                    manifest.push(Value::obj([("path", s(p)), ("bytes", b.len().to_json()), ("sha256", s(&sha256_hex(b)))]));
                }
                let m = Value::obj([("name", s(&name)), ("kind", s("raw-engines")), ("engines", wanted.to_json()), ("abi_version", s("1.0")), ("api_version", s(hsl_shared::API_VERSION)),
                    ("contains_simulation", Value::Bool(false)), ("contains_gui", Value::Bool(false)), ("files", Value::Arr(manifest)), ("warnings", warnings.to_json())]);
                std::fs::write(out.join("MANIFEST.json"), m.to_string()).map_err(|e| e.to_string())?;
                Ok(Value::obj([("dir", s(&out.display().to_string())), ("engines", wanted.to_json()), ("files", files.len().to_json()), ("source_files", sources.to_json()), ("libraries", libs.to_json()), ("warnings", warnings.to_json())]))
            }
            _ => Err(format!("op tidak dikenal: {op}")),
        }
    }
}

// ---- SHA-256 (tanpa crate eksternal; diuji terhadap vektor FIPS 180-4) ----
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]); }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 { h[i] = h[i].wrapping_add(v[i]); }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

fn valid_name(n: &str) -> bool { !n.is_empty() && n.len() <= 40 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') }

/// Berkas SDK yang ditanam di binari (runtime saja; tanpa GUI, alat riset, atau data NPC).
const EMBEDDED: [(&str, &str); 15] = [
    ("include/hsl.h", include_str!("../../adapters/generic/hsl.h")),
    ("include/hsl.hpp", include_str!("../../adapters/generic/hsl.hpp")),
    ("adapters/unity/HslSimulation.cs", include_str!("../../adapters/unity/HslSimulation.cs")),
    ("adapters/unity/HslSmokeBehaviour.cs", include_str!("../../adapters/unity/HslSmokeBehaviour.cs")),
    ("adapters/godot/HslNode.cs", include_str!("../../adapters/godot/HslNode.cs")),
    ("adapters/godot/HslSmokeNode.cs", include_str!("../../adapters/godot/HslSmokeNode.cs")),
    ("adapters/godot/hsl_client.gd", include_str!("../../adapters/godot/hsl_client.gd")),
    ("adapters/godot/gdextension/hsl_gdext.c", include_str!("../../adapters/godot/gdextension/hsl_gdext.c")),
    ("adapters/godot/gdextension/hsl.gdextension", include_str!("../../adapters/godot/gdextension/hsl.gdextension")),
    ("adapters/unreal/HslSubsystem.h", include_str!("../../adapters/unreal/HslSubsystem.h")),
    ("docs/API.md", include_str!("../../documentation/API.md")),
    ("docs/SDK.md", include_str!("../../documentation/SDK.md")),
    ("docs/DIALOGUE.md", include_str!("../../documentation/DIALOGUE.md")),
    ("docs/GODOT.md", include_str!("../../documentation/GODOT.md")),
    ("docs/DEMOGRAPHY.md", include_str!("../../documentation/DEMOGRAPHY.md")),
];

/// Sumber engine mentah yang ditanam di binari untuk "Ekspor engine mentah" (engine, jalur relatif di proyek hasil ekspor, isi).
const ENGINE_SOURCES: [(&str, &str, &str); 22] = [
    ("shared", "shared/Cargo.toml", include_str!("../../core/shared/Cargo.toml")),
    ("shared", "shared/src/lib.rs", include_str!("../../core/shared/src/lib.rs")),
    ("shared", "shared/src/json.rs", include_str!("../../core/shared/src/json.rs")),
    ("shared", "shared/src/rng.rs", include_str!("../../core/shared/src/rng.rs")),
    ("shared", "shared/src/ffi.rs", include_str!("../../core/shared/src/ffi.rs")),
    ("shared", "shared/src/gdext.rs", include_str!("../../core/shared/src/gdext.rs")),
    ("shared", "shared/src/gdext_mock.rs", include_str!("../../core/shared/src/gdext_mock.rs")),
    ("gdext", "gdext_engines/Cargo.toml", include_str!("../../core/gdext_engines/Cargo.toml")),
    ("gdext", "gdext_engines/src/lib.rs", include_str!("../../core/gdext_engines/src/lib.rs")),
    ("gdext", "gdext_engines/src/loader.rs", include_str!("../../core/gdext_engines/src/loader.rs")),
    ("npc", "npc_engine/Cargo.toml", include_str!("../../core/npc_engine/Cargo.toml")),
    ("npc", "npc_engine/src/lib.rs", include_str!("../../core/npc_engine/src/lib.rs")),
    ("npc", "npc_engine/src/api.rs", include_str!("../../core/npc_engine/src/api.rs")),
    ("npc", "npc_engine/src/memory.rs", include_str!("../../core/npc_engine/src/memory.rs")),
    ("love", "love_engine/Cargo.toml", include_str!("../../core/love_engine/Cargo.toml")),
    ("love", "love_engine/src/lib.rs", include_str!("../../core/love_engine/src/lib.rs")),
    ("moral", "moral_engine/Cargo.toml", include_str!("../../core/moral_engine/Cargo.toml")),
    ("moral", "moral_engine/src/lib.rs", include_str!("../../core/moral_engine/src/lib.rs")),
    ("events", "random_event_engine/Cargo.toml", include_str!("../../core/random_event_engine/Cargo.toml")),
    ("events", "random_event_engine/src/lib.rs", include_str!("../../core/random_event_engine/src/lib.rs")),
    ("events", "random_event_engine/src/default_events.json", include_str!("../../core/random_event_engine/src/default_events.json")),
    ("docs", "docs/MODEL.md", include_str!("../../documentation/MODEL.md")),
];

/// Dokumen penjelasan per engine (ikut diekspor bersama engine yang dipilih).
const ENGINE_DOCS: [(&str, &str, &str); 5] = [
    ("npc", "docs/NPC_ENGINE.md", include_str!("../../documentation/guide/04-engine-npc.md")),
    ("love", "docs/LOVE_ENGINE.md", include_str!("../../documentation/guide/05-engine-love.md")),
    ("moral", "docs/MORAL_ENGINE.md", include_str!("../../documentation/guide/06-engine-moral.md")),
    ("events", "docs/RANDOM_EVENT_ENGINE.md", include_str!("../../documentation/guide/07-engine-event.md")),
    ("all", "docs/INTEGRATION.md", include_str!("../../documentation/INTEGRATION.md")),
];

const ENGINE_DIRS: [(&str, &str, &str, &str); 4] = [
    ("npc", "npc_engine", "hsl_npc", "NPC Engine: keputusan (Utility AI), memori, pengetahuan, pembelajaran"),
    ("love", "love_engine", "hsl_love", "Love Engine: ikatan berarah 9 dimensi dan jenis cinta"),
    ("moral", "moral_engine", "hsl_moral", "Moral Engine: penilaian moral, rasa bersalah, reputasi"),
    ("events", "random_event_engine", "hsl_events", "Random Event Engine: event bersyarat dan berantai dari definisi JSON"),
];

/// Proyek Godot standar siap pakai untuk paket SDK penuh (kelas `HslSim`); ditulis ke `godot_project/`.
const GODOT_SDK: [(&str, &str); 7] = [
    ("project.godot", include_str!("../../adapters/godot/project_template/project.godot")),
    ("hsl.gdextension", include_str!("../../adapters/godot/project_template/hsl.gdextension")),
    ("main.tscn", include_str!("../../adapters/godot/project_template/main.tscn")),
    ("main.gd", include_str!("../../adapters/godot/project_template/main.gd")),
    ("README.md", include_str!("../../adapters/godot/project_template/README.md")),
    ("data/village.json", include_str!("../../adapters/godot/project_template/data/village.json")),
    (".godot/extension_list.cfg", include_str!("../../adapters/godot/project_template/.godot/extension_list.cfg")),
];

/// Proyek Godot standar siap pakai untuk engine mentah (kelas `HslEngine`); ditulis ke `godot_project/`.
const GODOT_ENGINES: [(&str, &str); 8] = [
    ("project.godot", include_str!("../../adapters/godot/engine_template/project.godot")),
    ("hsl_engines.gdextension", include_str!("../../adapters/godot/engine_template/hsl_engines.gdextension")),
    ("main.tscn", include_str!("../../adapters/godot/engine_template/main.tscn")),
    ("main.gd", include_str!("../../adapters/godot/engine_template/main.gd")),
    ("README.md", include_str!("../../adapters/godot/engine_template/README.md")),
    ("hss_narrative.gd", include_str!("../../adapters/godot/engine_template/hss_narrative.gd")),
    ("data/narasi_contoh.json", include_str!("../../adapters/godot/engine_template/data/narasi_contoh.json")),
    (".godot/extension_list.cfg", include_str!("../../adapters/godot/engine_template/.godot/extension_list.cfg")),
];

/// Nama berkas pustaka dinamis (bukan import-lib) yang boleh disalin ke `godot_project/bin/`.
fn is_runtime_lib(lower: &str) -> bool { lower.ends_with(".dll") && !lower.ends_with(".dll.lib") || lower.ends_with(".so") }

fn metrics_row(w: &World, seed: u64, ms: u128) -> Value {
    let m = w.metrics();
    let alive = w.npcs.values().filter(|n| n.alive).count();
    Value::obj([
        ("seed", seed.to_json()), ("alive", alive.to_json()), ("avg_mood", m["avg_mood"].to_json()), ("avg_trust", m["avg_trust"].to_json()),
        ("unemployment", m["unemployment"].to_json()), ("price_index", m["price_index"].to_json()),
        ("bonds", w.bonds.len().to_json()), ("events", w.event_log.len().to_json()),
        ("steals", w.action_counts.get("steal").copied().unwrap_or(0).to_json()), ("ms", (ms as u64).to_json()),
    ])
}

impl Api {
    fn config_from(&self, v: &Value, seed: u64) -> Result<hsl_sim::Config> {
        let mut cfg = hsl_sim::Config::standard(seed, 100);
        if let Some(Value::Obj(given)) = v.get("config") {
            let mut base = cfg.to_json();
            for (k, x) in given {
                if k == "seed" { continue; }
                if base.get(k).is_none() { return Err(format!("field konfigurasi tidak dikenal: {k}")); }
                base.set(k, x.clone());
            }
            cfg = hsl_sim::Config::from_json(&base)?;
            cfg.seed = seed;
        }
        Ok(cfg)
    }

    pub(crate) fn lab2(&mut self, op: &str, v: &Value) -> Result<Value> {
        match op {
            "slots" => {
                let mut rows = vec![];
                if let Ok(rd) = std::fs::read_dir(&self.save_root) {
                    for e in rd.flatten() {
                        let name = e.file_name().to_string_lossy().to_string();
                        let Ok(text) = std::fs::read_to_string(e.path().join("manifest.json")) else { continue };
                        let Ok(m) = Value::parse(&text) else { continue };
                        let bytes: u64 = std::fs::read_dir(e.path()).map(|d| d.flatten().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum()).unwrap_or(0);
                        let modified = e.path().join("manifest.json").metadata().and_then(|m| m.modified()).ok()
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
                        rows.push(Value::obj([("slot", s(&name)), ("tick", m.get("tick").cloned().unwrap_or(Value::Null)), ("schema_version", m.get("schema_version").cloned().unwrap_or(Value::Null)), ("bytes", bytes.to_json()), ("modified_unix", modified.to_json())]));
                    }
                }
                rows.sort_by_key(|r| r.str_of("slot").unwrap_or("").to_string());
                Ok(Value::Arr(rows))
            }
            "slot_delete" => {
                let dir = self.slot(v)?;
                if !dir.join("manifest.json").exists() { return Err("slot tidak ditemukan".into()); }
                std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
                Ok(Value::obj([("deleted", Value::Bool(true))]))
            }
            "npc_create" => {
                let id = self.world()?.create_npc(&v.req::<String>("name")?, v.int_of("age").unwrap_or(30) as u32, &v.req::<String>("gender")?, &v.req::<String>("attracted_to")?,
                    v.int_of("money").unwrap_or(100), v.get("personality"), v.get("values"))?;
                Ok(Value::obj([("id", id.to_json())]))
            }
            "npc_edit" => {
                let id: NpcId = v.req("id")?;
                let health = match v.get("health") { Some(Value::Num(n)) => Some(*n), Some(Value::Int(i)) => Some(*i as f64), _ => None };
                self.world()?.edit_npc(id, v.get("personality"), v.get("values"), health)?;
                Ok(Value::obj([("id", id.to_json())]))
            }
            "seed_check" => {
                let hours = v.int_of("hours").unwrap_or(240).clamp(1, 24 * 60) as u64;
                let mut cfg = match &self.world { Some(w) => w.config.clone(), None => hsl_sim::Config::standard(v.int_of("seed").unwrap_or(1) as u64, 100) };
                cfg.population = cfg.population.min(200);
                let t = std::time::Instant::now();
                let run = |c: &hsl_sim::Config| -> Result<String> { let mut w = World::new(c.clone())?; w.step(hours); Ok(sha256_hex(hsl_persistence::export(&w).to_string().as_bytes())) };
                let (a, b) = (run(&cfg)?, run(&cfg)?);
                Ok(Value::obj([("seed", cfg.seed.to_json()), ("population", cfg.population.to_json()), ("hours", hours.to_json()), ("hash_a", s(&a)), ("hash_b", s(&b)), ("identical", Value::Bool(a == b)), ("ms", (t.elapsed().as_millis() as u64).to_json())]))
            }
            "scenario_run" => {
                let days = v.int_of("days").unwrap_or(30).clamp(1, 180) as u64;
                let seeds = v.int_of("seeds").unwrap_or(3).clamp(1, 8) as u64;
                let from = v.int_of("from_seed").unwrap_or(1) as u64;
                let mut rows = vec![];
                for seed in from..from + seeds {
                    let cfg = self.config_from(v, seed)?;
                    if cfg.population as u64 * days * seeds > 400_000 { return Err("skenario terlalu besar (populasi × hari × seed ≤ 400000)".into()); }
                    let t = std::time::Instant::now();
                    let mut w = World::new(cfg)?;
                    w.step(days * 24);
                    rows.push(metrics_row(&w, seed, t.elapsed().as_millis()));
                }
                let mean = |k: &str| rows.iter().filter_map(|r| match r.get(k) { Some(Value::Num(n)) => Some(*n), Some(Value::Int(i)) => Some(*i as f64), _ => None }).sum::<f64>() / rows.len() as f64;
                let summary = Value::obj([("avg_mood", mean("avg_mood").to_json()), ("avg_trust", mean("avg_trust").to_json()), ("unemployment", mean("unemployment").to_json()), ("price_index", mean("price_index").to_json()), ("alive", mean("alive").to_json()), ("events", mean("events").to_json()), ("steals", mean("steals").to_json())]);
                Ok(Value::obj([("days", days.to_json()), ("rows", Value::Arr(rows)), ("mean", summary)]))
            }
            "benchmark" => {
                let pop = v.int_of("population").unwrap_or(100).clamp(10, 2000) as u32;
                let days = v.int_of("days").unwrap_or(5).clamp(1, 30) as u64;
                let mut cfg = hsl_sim::Config::standard(v.int_of("seed").unwrap_or(1) as u64, 100);
                cfg.population = pop;
                let t = std::time::Instant::now();
                let mut w = World::new(cfg)?;
                let create_ms = t.elapsed().as_millis() as u64;
                let t = std::time::Instant::now();
                w.step(days * 24);
                let step_ms = t.elapsed().as_millis() as u64;
                let dir = std::env::temp_dir().join(format!("hsl-bench-{}-{pop}", std::process::id()));
                let t = std::time::Instant::now();
                let _ = hsl_persistence::save(&w, &dir)?;
                let save_ms = t.elapsed().as_millis() as u64;
                let bytes: u64 = std::fs::read_dir(&dir).map(|d| d.flatten().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum()).unwrap_or(0);
                let t = std::time::Instant::now();
                let _ = hsl_persistence::load(&dir)?;
                let load_ms = t.elapsed().as_millis() as u64;
                let _ = std::fs::remove_dir_all(&dir);
                Ok(Value::obj([("population", pop.to_json()), ("days", days.to_json()), ("create_ms", create_ms.to_json()), ("step_ms", step_ms.to_json()),
                    ("ms_per_sim_day", (step_ms as f64 / days as f64).to_json()), ("save_ms", save_ms.to_json()), ("save_bytes", bytes.to_json()), ("load_ms", load_ms.to_json())]))
            }
            "api_log" => {
                let n = v.int_of("limit").unwrap_or(100).clamp(1, 300) as usize;
                Ok(Value::Arr(self.log.iter().rev().take(n).cloned().collect()))
            }
            "sdk_export" => {
                let name: String = v.req("name")?;
                if !valid_name(&name) { return Err("nama paket hanya huruf, angka, - dan _".into()); }
                let out = self.save_root.join("exports").join(&name);
                if out.exists() { return Err(format!("paket '{name}' sudah ada; hapus atau pilih nama lain")); }
                let mut files: Vec<(String, Vec<u8>)> = EMBEDDED.iter().map(|(p, c)| (p.to_string(), c.as_bytes().to_vec())).collect();
                let mut warnings = vec![];
                let mut libs = 0usize;
                for d in lib_search_dirs() {
                    for e in std::fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
                        let n = e.file_name().to_string_lossy().to_string();
                        let l = n.to_ascii_lowercase();
                        let is_api = l == "hsl_api.dll" || l == "hsl_api.dll.lib" || l == "hsl_api.lib" || l == "libhsl_api.so" || l == "libhsl_api.dylib";
                        if is_api && !files.iter().any(|f| f.0 == format!("lib/{n}")) { if let Ok(b) = std::fs::read(e.path()) { files.push((format!("lib/{n}"), b)); libs += 1; } }
                    }
                }
                for (p, c) in GODOT_SDK { files.push((format!("godot_project/{p}"), c.as_bytes().to_vec())); }
                let api_libs: Vec<(String, Vec<u8>)> = files.iter().filter(|f| f.0.starts_with("lib/") && is_runtime_lib(&f.0.to_ascii_lowercase())).map(|f| (f.0.replace("lib/", "godot_project/bin/"), f.1.clone())).collect();
                files.extend(api_libs);
                if libs == 0 { warnings.push("pustaka hsl_api tidak ditemukan di folder aplikasi; paket hanya berisi header, adapter, dan dokumen, sehingga godot_project/ belum bisa dijalankan. Bangun dengan cargo build --release lalu jalankan tools/package_sdk.py, atau taruh hsl_api.dll/libhsl_api.so di godot_project/bin/.".to_string()); }
                let mut manifest = vec![];
                for (p, b) in &files {
                    let path = out.join(p);
                    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
                    std::fs::write(&path, b).map_err(|e| e.to_string())?;
                    manifest.push(Value::obj([("path", s(p)), ("bytes", b.len().to_json()), ("sha256", s(&sha256_hex(b)))]));
                }
                let m = Value::obj([("name", s(&name)), ("abi_version", s("1.0")), ("api_version", s(hsl_shared::API_VERSION)), ("schema_version", hsl_shared::SCHEMA_VERSION.to_json()),
                    ("contains_gui", Value::Bool(false)), ("files", Value::Arr(manifest)), ("warnings", warnings.to_json())]);
                std::fs::write(out.join("MANIFEST.json"), m.to_string()).map_err(|e| e.to_string())?;
                Ok(Value::obj([("dir", s(&out.display().to_string())), ("files", files.len().to_json()), ("libraries", libs.to_json()), ("warnings", warnings.to_json())]))
            }
            _ => Err(format!("op tidak dikenal: {op}")),
        }
    }
}

fn engine_readme(name: &str, engines: &[String], source: bool, libs: usize) -> String {
    let mut t = format!("HSS raw engine: {name}\n=====================\n\n");
    t += "Paket ini berisi engine mentah HSS yang dipilih. TIDAK berisi Simulation Core (dunia, keluarga, ekonomi, dsb.), GUI, atau data NPC.\n";
    t += "Tiap engine stateless: Anda memegang state (JSON), mengirim permintaan, dan menerima state baru. Engine tidak saling bergantung.\n\nIsi:\n";
    for (k, dir, base, desc) in ENGINE_DIRS.iter().filter(|d| engines.iter().any(|w| w == d.0)) {
        t += &format!("  - {desc}\n      fungsi C: {base}_call / {base}_free; sumber: source/{dir}; dokumen: docs/*.md ({k})\n");
    }
    t += "\n  include/hsl.h, include/hsl.hpp : header C/C++ (fungsi hsl_<engine>_call dan hsl_<engine>_free)\n  docs/ : penjelasan engine, MODEL.md (semua parameter), INTEGRATION.md\n  MANIFEST.json : daftar berkas dan SHA-256\n";
    if source { t += "\nMembangun dari sumber (butuh Rust 1.97 atau lebih baru; tanpa dependensi eksternal):\n  cd source\n  cargo build --release --offline\nHasil di source/target/release: pustaka dinamis (.dll/.so), statis (.lib/.a).\n"; }
    if libs > 0 { t += "\nlib/ berisi pustaka siap pakai dari build aplikasi ini.\n"; }
    t += "\nGodot 4 standar (tanpa .NET, tanpa kompilasi): buka godot_project/ di Godot 4.4+ dan tekan F5. Kelas HslEngine memuat engine terpilih dari godot_project/bin/ (jembatan hsl_gdext_engines + hsl_<engine>); engine yang tidak dipilih mengembalikan galat JSON \"tidak disertakan dalam paket ini\". Engine tidak punya ingatan: simpan dan kirim ulang status (mind, bond, state event) dari game Anda.\n";
    t += "\nPemakaian singkat (C): char *r = hsl_moral_call(\"{\\\"op\\\":\\\"standard_norms\\\"}\"); ... hsl_moral_free(r);\nSetiap string hasil wajib dibebaskan dengan fungsi *_free dari pustaka yang sama. Kontrak: docs/INTEGRATION.md.\n";
    t
}

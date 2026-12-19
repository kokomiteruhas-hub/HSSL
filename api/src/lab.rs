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

fn sdk_info() -> Value {
    let exe = std::env::current_exe().ok();
    let dir = exe.as_ref().and_then(|e| e.parent().map(|p| p.to_path_buf()));
    let mut libs = vec![];
    if let Some(d) = &dir {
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
            _ => Err(format!("op tidak dikenal: {op}")),
        }
    }
}

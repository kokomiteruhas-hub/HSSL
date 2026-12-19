//! Narrative & Dialogue Runtime terhubung ke dunia simulasi. Jalankan: cargo test --release --offline --test dialogue
use hsl_api::Api;
use hsl_shared::{Json, Value};

const VILLAGE: &str = include_str!("../../examples/dialogue/village.json");

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("hsl-dlg-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn call(api: &mut Api, req: &str) -> Value { Value::parse(&api.call(req)).unwrap() }
fn ok(api: &mut Api, req: &str) -> Value {
    let r = call(api, req);
    assert_eq!(r.get("ok"), Some(&Value::Bool(true)), "{req} -> {}", r.to_string());
    r.get("result").cloned().unwrap()
}
fn said(r: &Value) -> String { r.get("line").and_then(|l| l.str_of("id")).unwrap_or("").to_string() }

fn setup(name: &str, seed: u64, pop: u32) -> Api {
    let mut api = Api::new(tmp(name));
    ok(&mut api, &format!(r#"{{"op":"create","seed":{seed},"config":{{"population":{pop}}}}}"#));
    ok(&mut api, r#"{"op":"step","hours":60}"#);
    let lib = Value::parse(VILLAGE).unwrap();
    let mut req = Value::obj([("op", Value::Str("dialogue_import".into()))]);
    req.set("library", lib);
    ok(&mut api, &req.to_string());
    api
}

/// Dua NPC dewasa hidup yang berbeda; bidang `known` dipastikan lewat ikatan.
fn pair(api: &Api) -> (u32, u32) {
    let w = api.world.as_ref().unwrap();
    let a: Vec<u32> = w.npcs.values().filter(|n| n.alive && n.age >= 18).map(|n| n.id).collect();
    (a[0], a[1])
}

fn say(api: &mut Api, s: u32, l: u32, topic: &str, extra: &str) -> Value {
    ok(api, &format!(r#"{{"op":"dialogue_say","library":"village","speaker":{s},"listener":{l},"topic":"{topic}","record":false{extra}}}"#))
}

fn set_bond(api: &mut Api, s: u32, l: u32, f: impl Fn(&mut hsl_love::Bond)) {
    let w = api.world.as_mut().unwrap();
    let tick = w.tick;
    let b = w.bonds.entry(hsl_sim::world::bond_key(s, l)).or_insert_with(|| hsl_love::Bond::new(s, l, "acquaintance", tick));
    f(b);
}

#[test]
fn library_import_validates_and_rejects_broken_content() {
    let mut api = setup("import", 3, 30);
    let libs = ok(&mut api, r#"{"op":"dialogue_libraries"}"#);
    assert!(matches!(&libs, Value::Arr(a) if a.len() == 1));
    let bad = r#"{"op":"dialogue_import","library":{"id":"rusak","lines":[{"id":"a","topic":"t","text":"x","when":{"path":"zzz.q","op":"==","value":1}},{"id":"a","topic":"t","text":"y"}]}}"#;
    let r = call(&mut api, bad);
    assert_eq!(r.get("ok"), Some(&Value::Bool(false)));
    let msg = r.to_string();
    assert!(msg.contains("id ganda") && msg.contains("akar jalur tidak dikenal"), "{msg}");
    let v = ok(&mut api, &format!(r#"{{"op":"dialogue_validate","library":{VILLAGE}}}"#));
    assert_eq!(v.get("ok"), Some(&Value::Bool(true)), "{}", v.to_string());
    // pustaka yang belum diimpor atau pembicara tidak sah
    assert_eq!(call(&mut api, r#"{"op":"dialogue_say","library":"tidak_ada","speaker":1,"listener":2}"#).get("ok"), Some(&Value::Bool(false)));
    assert_eq!(call(&mut api, r#"{"op":"dialogue_say","library":"village","speaker":999999,"listener":2}"#).get("ok"), Some(&Value::Bool(false)));
}

#[test]
fn context_reflects_real_simulation_state() {
    let mut api = setup("ctx", 5, 40);
    let (s, l) = pair(&api);
    set_bond(&mut api, s, l, |b| { b.affection = 0.6; b.trust = 0.7; });
    {
        let w = api.world.as_mut().unwrap();
        let tick = w.tick;
        hsl_npc::memory::remember(&mut w.npcs.get_mut(&s).unwrap().mind, tick, "help_received", Some(l), 0.8, 0.9, "init");
    }
    let c = ok(&mut api, &format!(r#"{{"op":"dialogue_context","speaker":{s},"listener":{l}}}"#));
    let w = api.world.as_ref().unwrap();
    let n = &w.npcs[&s];
    let near = |v: Option<&Value>, x: f64| matches!(v, Some(Value::Num(y)) if (y - x).abs() < 1e-9);
    let path = |p: &str| hsl_dialogue::resolve(&c, p);
    assert!(near(path("speaker.emotion.joy"), n.mind.emotions.joy));
    assert!(near(path("speaker.need.food"), n.mind.needs.food));
    assert!(near(path("speaker.personality.agreeableness"), n.mind.personality.agreeableness));
    assert!(near(path("relationship.warmth"), w.bonds[&hsl_sim::world::bond_key(s, l)].warmth()));
    assert!(matches!(path("memory.keys"), Some(Value::Arr(a)) if a.contains(&Value::Str("help_received".into()))));
    assert_eq!(path("listener.name").and_then(|v| if let Value::Str(s) = v { Some(s.as_str()) } else { None }), Some(w.npcs[&l].name.as_str()));
    assert_eq!(path("listener.is_player"), Some(&Value::Bool(false)));
    assert!(path("time.part").is_some() && path("world.rainfall").is_some());
}

#[test]
fn dialogue_depends_on_emotion_relationship_memory_knowledge_and_reputation() {
    let mut api = setup("cond", 7, 40);
    let (s, l) = pair(&api);
    // netral: salam bawaan/waktu
    set_bond(&mut api, s, l, |b| { b.affection = 0.0; b.trust = 0.3; b.resentment = 0.0; });
    let base = said(&say(&mut api, s, l, "greeting", ""));
    assert!(["greet_default", "greet_default_2", "greet_morning", "greet_night"].contains(&base.as_str()), "{base}");
    // emosi + dendam → marah
    api.world.as_mut().unwrap().npcs.get_mut(&s).unwrap().mind.emotions.anger = 0.8;
    set_bond(&mut api, s, l, |b| b.resentment = 0.6);
    assert_eq!(said(&say(&mut api, s, l, "greeting", "")), "greet_angry");
    api.world.as_mut().unwrap().npcs.get_mut(&s).unwrap().mind.emotions.anger = 0.0;
    set_bond(&mut api, s, l, |b| b.resentment = 0.0);
    // memori: dibantu → ingat
    set_bond(&mut api, s, l, |b| { b.affection = 0.5; b.trust = 0.5; });
    let tick = api.world.as_ref().unwrap().tick;
    hsl_npc::memory::remember(&mut api.world.as_mut().unwrap().npcs.get_mut(&s).unwrap().mind, tick, "help_received", Some(l), 0.8, 0.9, "init");
    assert_eq!(said(&say(&mut api, s, l, "greeting", "")), "greet_remember_help");
    // hubungan: pasangan menikah menang atas memori
    set_bond(&mut api, s, l, |b| { b.context = "spouse".into(); b.affection = 0.8; b.trust = 0.8; b.attachment = 0.8; });
    assert_eq!(said(&say(&mut api, s, l, "greeting", "")), "greet_spouse");
    // pengetahuan: tahu pencurian → gosip
    set_bond(&mut api, s, l, |b| { b.context = "acquaintance".into(); b.affection = 0.1; b.trust = 0.2; b.attachment = 0.0; });
    let tick = api.world.as_ref().unwrap().tick;
    api.world.as_mut().unwrap().npcs.get_mut(&s).unwrap().mind.learn_fact(hsl_npc::Fact {
        key: format!("pencurian:{l}:test"), domain: "sosial".into(), topic: "pencurian".into(), about: Some(l), valence: -1.0, confidence: 0.9,
        source: "observation".into(), from: None, tick, origin: "init".into() }, 1.0).unwrap();
    assert_eq!(said(&say(&mut api, s, l, "gossip", "")), "gossip_theft");
    // reputasi: pelaku dikenal sebagai Thief → salam curiga (memori help dikosongkan)
    api.world.as_mut().unwrap().npcs.get_mut(&s).unwrap().mind.memories.clear();
    assert_eq!(said(&say(&mut api, s, l, "greeting", "")), "greet_thief");
    // flag milik game dikirim sebagai input
    let r = say(&mut api, s, l, "greeting", r#","flags":{"anything":true}"#);
    assert!(r.get("line").is_some());
    // pilihan hanya muncul bila syaratnya terpenuhi, penjelasan memberi alasan per baris
    let ex = ok(&mut api, &format!(r#"{{"op":"dialogue_explain","library":"village","speaker":{s},"listener":{l},"topic":"greeting"}}"#));
    assert!(matches!(&ex, Value::Arr(a) if a.iter().any(|x| x.str_of("line") == Some("greet_angry") && x.str_of("reason") == Some("syarat tidak terpenuhi"))));
}

#[test]
fn player_can_be_the_listener_and_reputation_comes_from_what_npcs_know() {
    let mut api = setup("player", 9, 40);
    let (s, _) = pair(&api);
    let p = ok(&mut api, r#"{"op":"player_create","name":"Uji","gender":"L","attracted_to":"P","age":25,"location":"taman"}"#);
    let pid = p.int_of("id").unwrap();
    let tick = api.world.as_ref().unwrap().tick;
    for i in 0..3 {
        let h = api.world.as_ref().unwrap().npcs.keys().copied().nth(i + 2).unwrap();
        api.world.as_mut().unwrap().npcs.get_mut(&h).unwrap().mind.learn_fact(hsl_npc::Fact {
            key: format!("tolong-menolong:{pid}"), domain: "sosial".into(), topic: "tolong-menolong".into(), about: Some(pid as u32), valence: 1.0, confidence: 0.9,
            source: "observation".into(), from: None, tick, origin: "init".into() }, 1.0).unwrap();
    }
    let c = ok(&mut api, &format!(r#"{{"op":"dialogue_context","speaker":{s},"listener":{pid}}}"#));
    assert_eq!(hsl_dialogue::resolve(&c, "listener.is_player"), Some(&Value::Bool(true)));
    assert!(matches!(hsl_dialogue::resolve(&c, "listener.reputation.society"), Some(Value::Arr(a)) if a.contains(&Value::Str("Hero".into()))));
    set_bond(&mut api, s, pid as u32, |b| { b.affection = 0.1; b.trust = 0.4; });
    assert_eq!(said(&say(&mut api, s, pid as u32, "greeting", "")), "greet_hero");
}

#[test]
fn anti_repetition_uses_recorded_history_and_branching_follows_choices() {
    let mut api = setup("rep", 11, 40);
    let (s, l) = pair(&api);
    set_bond(&mut api, s, l, |b| { b.affection = 0.0; b.trust = 0.35; });
    let mut seen = std::collections::BTreeMap::<String, u32>::new();
    let mut prev = String::new();
    let mut back_to_back = 0;
    for _ in 0..40 {
        let r = ok(&mut api, &format!(r#"{{"op":"dialogue_say","library":"village","speaker":{s},"listener":{l},"topic":"smalltalk"}}"#));
        let id = said(&r);
        if id == prev { back_to_back += 1; }
        *seen.entry(id.clone()).or_default() += 1;
        prev = id;
        api.world.as_mut().unwrap().step(1);
    }
    println!("obrolan 40 kali: {seen:?}, berulang langsung {back_to_back}");
    assert!(seen.len() >= 2, "harus bervariasi: {seen:?}");
    assert!(back_to_back <= 8, "terlalu sering mengulang langsung: {back_to_back}");
    // once_per_listener: perkenalan hanya sekali
    // pilih lawan bicara tanpa label reputasi agar perkenalan tidak kalah oleh baris reputasi
    let l = { let ids: Vec<u32> = api.world.as_ref().unwrap().npcs.values().filter(|n| n.alive && n.age >= 18 && n.id != s).map(|n| n.id).collect();
        ids.into_iter().find(|&i| { let c = ok(&mut api, &format!(r#"{{"op":"dialogue_context","speaker":{s},"listener":{i}}}"#)); matches!(hsl_dialogue::resolve(&c, "listener.reputation.society"), Some(Value::Arr(a)) if a.is_empty()) }).expect("ada NPC tanpa label") };
    api.world.as_mut().unwrap().bonds.remove(&hsl_sim::world::bond_key(s, l));
    let first = said(&ok(&mut api, &format!(r#"{{"op":"dialogue_say","library":"village","speaker":{s},"listener":{l},"topic":"greeting"}}"#)));
    let second = said(&ok(&mut api, &format!(r#"{{"op":"dialogue_say","library":"village","speaker":{s},"listener":{l},"topic":"greeting"}}"#)));
    assert_eq!(first, "greet_stranger");
    assert_ne!(second, "greet_stranger");
    // percabangan
    set_bond(&mut api, s, l, |b| { b.trust = 0.6; });
    api.world.as_mut().unwrap().npcs.get_mut(&s).unwrap().mind.emotions.anger = 0.0;
    let ask = ok(&mut api, &format!(r#"{{"op":"dialogue_say","library":"village","speaker":{s},"listener":{l},"topic":"ask_help"}}"#));
    let line = said(&ask);
    assert!(line == "help_ask" || line == "help_ask_generic", "{line}");
    let next = ok(&mut api, &format!(r#"{{"op":"dialogue_choose","library":"village","speaker":{s},"listener":{l},"line":"{line}","choice":"yes"}}"#));
    assert_eq!(said(&next), "help_thanks");
    assert_eq!(next.get("line").and_then(|x| x.get("suggested_action")), Some(&Value::Str("thank".into())));
    let hist = ok(&mut api, &format!(r#"{{"op":"dialogue_history","npc":{s},"limit":5}}"#));
    assert!(matches!(&hist, Value::Arr(a) if a.len() == 5));
    assert_eq!(ok(&mut api, r#"{"op":"integrity"}"#).get("ok"), Some(&Value::Bool(true)));
}

#[test]
fn dialogue_is_read_only_unless_recorded_and_is_deterministic() {
    let build = || setup("det", 13, 30);
    let (mut a, mut b, mut c) = (build(), build(), build());
    let (s, l) = pair(&a);
    let before = a.world.as_ref().unwrap().to_json().to_string();
    for t in ["greeting", "smalltalk", "gossip", "romance", "politics", "farewell"] { say(&mut a, s, l, t, ""); }
    ok(&mut a, &format!(r#"{{"op":"dialogue_context","speaker":{s},"listener":{l}}}"#));
    ok(&mut a, r#"{"op":"dialogue_test","library":"village","samples":40}"#);
    assert_eq!(before, a.world.as_ref().unwrap().to_json().to_string(), "record=false dan op baca tidak boleh mengubah dunia");
    // dua sesi identik menghasilkan ucapan yang sama; sesi ketiga hanya mencatat riwayat, simulasi tetap jalan sama
    let run = |api: &mut Api| -> Vec<String> { (0..12).map(|i| { let r = ok(api, &format!(r#"{{"op":"dialogue_say","library":"village","speaker":{s},"listener":{l},"topic":"smalltalk"}}"#)); api.world.as_mut().unwrap().step(1 + i % 3); said(&r) }).collect() };
    assert_eq!(run(&mut b), run(&mut c));
    // riwayat tersimpan bersama dunia
    let dir = tmp("det-save");
    hsl_persistence::save(b.world.as_ref().unwrap(), &dir).unwrap();
    let loaded = hsl_persistence::load(&dir).unwrap();
    assert_eq!(loaded.dialogue_log.len(), 12);
    assert!(hsl_sim::integrity::check(&loaded).ok);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn old_v4_save_migrates_to_v5_with_empty_dialogue_history() {
    let mut w = hsl_sim::World::new(hsl_sim::Config::standard(2, 20)).unwrap();
    w.step(30);
    let mut doc = hsl_persistence::export(&w);
    if let Value::Obj(m) = &mut doc { m.remove("dialogue_log"); }
    doc.set("schema_version", Value::Int(4));
    let loaded = hsl_persistence::import(doc).unwrap();
    assert_eq!(loaded.schema_version, hsl_shared::SCHEMA_VERSION);
    assert!(loaded.dialogue_log.is_empty());
    assert!(hsl_sim::integrity::check(&loaded).ok);
}

#[test]
fn coverage_testing_finds_reachable_and_unreachable_lines_in_a_running_world() {
    let mut api = setup("cov", 4, 60);
    let r = ok(&mut api, r#"{"op":"dialogue_test","library":"village","samples":200}"#);
    println!("cakupan: konteks {:?}, tidak tersedia {:?}, tersedia tapi tak terpilih {:?}", r.get("contexts"), r.get("unreachable"), r.get("available_but_never_chosen"));
    let topics = r.get("topics").unwrap();
    for t in ["greeting", "smalltalk", "gossip", "romance", "politics", "farewell", "ask_help"] {
        let x = topics.get(t).unwrap_or_else(|| panic!("topik {t}"));
        assert!(matches!(x.get("no_line_rate"), Some(Value::Num(n)) if *n == 0.0), "{t} punya baris cadangan sehingga selalu ada ucapan: {}", x.to_string());
    }
    // topik yang butuh baris tanpa cadangan dilaporkan sebagai peringatan impor
    let lib = r#"{"op":"dialogue_import","library":{"id":"tipis","lines":[{"id":"x","topic":"t","text":"x","when":{"path":"relationship.warmth","op":">","value":0.99}}]}}"#;
    let imp = ok(&mut api, lib);
    assert!(imp.to_string().contains("tidak ada baris cadangan"));
    let thin = ok(&mut api, r#"{"op":"dialogue_test","library":"tipis","samples":50}"#);
    assert_eq!(thin.get("unreachable"), Some(&Value::Arr(vec![Value::Str("x".into())])));
    assert!(matches!(thin.get("topics").and_then(|t| t.get("t")).and_then(|t| t.get("no_line_rate")), Some(Value::Num(n)) if *n == 1.0));
    let _ = Json::to_json(&1u32);
}

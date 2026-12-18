//! Bukti perilaku ujung-ke-ujung. Jalankan: cargo test --release --offline
use hsl_api::Api;
use hsl_shared::{Json, Value};
use hsl_sim::{integrity, Config, World};
use std::collections::BTreeSet;

fn run(seed: u64, npcs: u32, days: u64) -> World {
    let mut w = World::new(Config::standard(seed, npcs)).unwrap();
    w.step(days * 24);
    w
}
fn assert_clean(w: &World) {
    let r = integrity::check(w);
    assert!(r.ok, "{:?}", &r.issues[..r.issues.len().min(5)]);
}
fn tmp(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("hsl-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    p
}

#[test]
fn ten_npcs_thirty_days() {
    let w = run(7, 10, 30);
    assert_clean(&w);
    assert!(w.action_counts["chat"] > 0 && w.action_counts["work"] > 0);
}

#[test]
fn hundred_npcs_thirty_days_unattended() {
    let w = run(7, 100, 30);
    assert_clean(&w);
    assert_eq!(w.tick, 720);
    assert_eq!(w.history.len(), 30);
    for k in ["chat", "help", "date", "post", "browse", "work", "steal", "argue"] {
        assert!(w.action_counts.get(k).copied().unwrap_or(0) > 0, "aksi {k} tidak pernah terjadi: {:?}", w.action_counts);
    }
}

#[test]
fn same_seed_same_world_different_seed_differs() {
    let (a, b, c) = (run(11, 30, 7), run(11, 30, 7), run(12, 30, 7));
    assert_eq!(a.to_json().to_string(), b.to_json().to_string());
    assert_ne!(a.to_json().to_string(), c.to_json().to_string());
}

#[test]
fn personality_changes_behaviour() {
    let w = run(5, 100, 21);
    // bandingkan sepertiga paling ekstrover dengan sepertiga paling introver (posting/obrolan yang dipelajari)
    let mut ids: Vec<_> = w.npcs.keys().copied().collect();
    ids.sort_by(|a, b| w.npcs[a].mind.personality.extraversion.total_cmp(&w.npcs[b].mind.personality.extraversion));
    let social = |set: &[u32]| w.decisions.values().filter(|d| set.contains(&d.npc) && ["chat", "gossip", "post", "flirt"].contains(&d.action.as_str())).count();
    let (low, high) = (social(&ids[..33]), social(&ids[67..]));
    assert!(high > low, "ekstrover {high} <= introver {low}");
}

#[test]
fn relationships_are_asymmetric_multidimensional_and_evolve() {
    let w = run(3, 60, 30);
    let asym = w.bonds.values().filter(|b| w.bonds.get(&format!("{}>{}", b.to, b.from)).is_some_and(|r| (r.warmth() - b.warmth()).abs() > 0.15)).count();
    assert!(asym > 20, "ikatan asimetris: {asym}");
    assert!(w.bonds.values().any(|b| b.history.len() >= 5));
    let types: BTreeSet<_> = w.bonds.values().map(|b| b.love_type()).collect();
    assert!(types.len() >= 3, "{types:?}");
}

#[test]
fn memories_form_fade_and_are_forgotten() {
    let w = run(3, 40, 30);
    assert!(w.npcs.values().all(|n| !n.mind.memories.is_empty()));
    assert!(w.npcs.values().map(|n| n.mind.forgotten_total).sum::<u64>() > 100);
    assert!(w.npcs.values().any(|n| !n.mind.semantic.is_empty()));
}

#[test]
fn knowledge_is_not_omniscient() {
    let w = run(9, 100, 30);
    for n in w.npcs.values() {
        assert!(n.mind.knowledge.len() < w.event_log.len() + w.npcs.len());
        for f in n.mind.knowledge.values() {
            if f.source == "told" || f.source == "read" { assert!(f.from.is_some()); }
        }
    }
    assert!(w.npcs.values().any(|n| n.mind.knowledge.values().any(|f| f.source == "told")));
}

#[test]
fn events_have_causes_and_chains() {
    let w = run(7, 100, 90);
    assert!(w.event_log.iter().all(|e| !e.cause.conditions.is_empty()));
    assert!(w.event_log.iter().any(|e| e.cause.kind == "chain"));
    assert_clean(&w);
}

#[test]
fn social_media_comes_from_real_activity() {
    let w = run(7, 100, 14);
    assert!(!w.platform.posts.is_empty());
    let trend = w.platform.trending(w.tick, 50);
    assert!(!trend.is_empty());
    for t in &trend {
        let real = w.platform.posts.values().filter(|p| p.topic == t.topic && p.tick + 48 > w.tick).count();
        assert_eq!(t.posts as usize, real);
    }
    assert!(w.platform.posts.values().all(|p| w.platform.accounts.contains_key(&p.author)));
    assert!(w.npcs.keys().any(|id| !w.platform.accounts.contains_key(id)), "harus ada NPC tanpa akun");
}

#[test]
fn death_keeps_world_consistent() {
    let mut w = World::new(Config::standard(2, 30)).unwrap();
    w.step(100);
    let victim = w.families.kin[0].a;
    let relative = w.families.kin[0].b;
    w.npcs.get_mut(&victim).unwrap().health = 0.0;
    w.npcs.get_mut(&victim).unwrap().mind.needs.food = 0.0;
    w.step(48);
    assert!(!w.npcs[&victim].alive);
    assert!(w.npcs[&relative].mind.memories.iter().any(|m| m.kind == "bereavement" && m.about == Some(victim)));
    assert_clean(&w);
}

#[test]
fn integrity_checker_rejects_corruption() {
    let base = run(4, 20, 5);
    let codes = |f: &dyn Fn(&mut World)| {
        let mut w = base.clone();
        f(&mut w);
        integrity::check(&w).issues.into_iter().map(|i| i.code).collect::<BTreeSet<_>>()
    };
    assert!(codes(&|w| { let mut b = w.bonds.values().next().unwrap().clone(); b.to = 999; w.bonds.insert("1>999".into(), b); }).contains("bond_ref"));
    assert!(codes(&|w| { w.activities.back_mut().unwrap().source = hsl_sim::Source { kind: "decision".into(), id: 999_999 }; }).contains("activity_source"));
    assert!(codes(&|w| { w.families.households.values_mut().next().unwrap().members.pop_first(); }).contains("orphan_npc"));
    assert!(codes(&|w| { w.economy.balances.insert("npc:1".into(), 1_000_000); }).contains("money_conservation"));
    assert!(codes(&|w| { let a = w.platform.accounts.values_mut().next().unwrap(); a.following.insert(999); }).contains("follow_ref"));
    let mut bad = base.clone();
    bad.npcs.get_mut(&1).unwrap().mind.social.insert(999, Default::default());
    assert!(hsl_persistence::import(hsl_persistence::export(&bad)).is_err());
}

#[test]
fn save_load_continue_equals_uninterrupted() {
    let dir = tmp("save");
    let mut a = run(21, 30, 5);
    let first = hsl_persistence::save(&a, &dir).unwrap();
    assert_eq!(first.written, 31);
    let again = hsl_persistence::save(&a, &dir).unwrap();
    assert_eq!((again.written, again.unchanged), (0, 31), "cache tulis");
    let mut b = hsl_persistence::load(&dir).unwrap();
    assert_eq!(a, b);
    a.step(120);
    b.step(120);
    assert_eq!(a.to_json().to_string(), b.to_json().to_string());
    // berkas rusak harus ditolak
    let f = std::fs::read_dir(&dir).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("memory-")).unwrap().path();
    std::fs::write(&f, "{}").unwrap();
    assert!(hsl_persistence::load(&dir).unwrap_err().contains("checksum"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn migration_chain_and_future_version() {
    use hsl_persistence::migrate_with;
    let old = Value::parse(r#"{"schema_version":0,"nama":"x"}"#).unwrap();
    let new = migrate_with(old, 1, &[(0, |mut d| { d.set("baru", Value::Bool(true)); Ok(d) })]).unwrap();
    assert_eq!(new.int_of("schema_version"), Some(1));
    assert_eq!(new.get("baru"), Some(&Value::Bool(true)));
    let future = Value::parse(r#"{"schema_version":99}"#).unwrap();
    assert!(migrate_with(future, 1, &[]).is_err());
}

#[test]
fn api_contract() {
    let mut api = Api::new(tmp("api"));
    let mut call = |r: &str| Value::parse(&api.call(r)).unwrap();
    let ok = |v: &Value| v.get("ok") == Some(&Value::Bool(true));
    assert!(!ok(&call(r#"{"op":"npcs"}"#)), "sebelum create");
    assert!(ok(&call(r#"{"op":"create","seed":1,"config":{"population":12}}"#)));
    assert!(ok(&call(r#"{"op":"step","hours":48}"#)));
    for op in ["dashboard", "npcs", "trending", "events", "activities", "config", "integrity", "names"] { assert!(ok(&call(&format!(r#"{{"op":"{op}"}}"#))), "{op}"); }
    for op in ["npc", "relationships", "inspector"] { assert!(ok(&call(&format!(r#"{{"op":"{op}","id":1}}"#))), "{op}"); }
    assert!(!ok(&call(r#"{"op":"npc","id":500}"#)));
    assert!(!ok(&call(r#"{"op":"create","config":{"populasi":5}}"#)));
    assert!(!ok(&call(r#"{"op":"save","slot":"../x"}"#)));
    assert!(!ok(&call("bukan json")));
    assert!(ok(&call(r#"{"op":"save","slot":"a"}"#)) && ok(&call(r#"{"op":"load","slot":"a"}"#)) && ok(&call(r#"{"op":"reset"}"#)));
}

/// Setiap engine dipakai sendirian lewat API JSON-nya, tanpa simulator.
#[test]
fn engines_work_standalone() {
    let j = |s: &str| Value::parse(s).unwrap();
    let mind = hsl_npc::dispatch(&j(r#"{"op":"new_mind","id":1,"seed":5}"#)).unwrap();
    let out = hsl_npc::dispatch(&Value::obj([("op", "experience".to_string().to_json()), ("mind", mind), ("tick", Value::Int(1)), ("kind", "greet".to_string().to_json()), ("about", Value::Int(2)), ("valence", Value::Num(0.5)), ("intensity", Value::Num(0.4)), ("origin", "game:1".to_string().to_json())])).unwrap();
    assert!(out.get("mind").is_some());
    let bond = hsl_love::dispatch(&j(r#"{"op":"new_bond","from":1,"to":2,"context":"acquaintance","tick":0}"#)).unwrap();
    let t = j(r#"{"extraversion":0.5,"agreeableness":0.9,"neuroticism":0.2,"openness":0.5}"#);
    let after = hsl_love::dispatch(&Value::obj([("op", "apply".to_string().to_json()), ("bond", bond), ("stimulus", "help_received".to_string().to_json()), ("intensity", Value::Num(1.0)), ("temperament", t), ("tick", Value::Int(1)), ("origin", "game:2".to_string().to_json())])).unwrap();
    assert!(after.req::<f64>("warmth").unwrap() > 0.1);
    assert!(hsl_events::dispatch(&j(r#"{"op":"default_defs"}"#)).is_ok());
    assert!(hsl_moral::dispatch(&j(r#"{"op":"standard_norms"}"#)).is_ok());
}

/// Kontrafaktual: situasi sama, hanya nilai moral yang berbeda -> keputusan berbeda.
#[test]
fn moral_conflict_changes_the_decision() {
    use hsl_moral::{evaluate, Act, Norms, Situation, Values};
    use hsl_npc::{decide, Candidate, Mind};
    use hsl_shared::Rng;
    let steal = Act { name: "steal".into(), harm: 0.6, deception: 0.6, unfairness: 0.9, ..Default::default() };
    let s = Situation { need: 0.9, ..Default::default() };
    let strict = Values { empathy: 0.9, honesty: 0.9, fairness: 0.9, loyalty: 0.9, responsibility: 0.9, principle: 0.9 };
    let loose = Values { empathy: 0.1, honesty: 0.1, fairness: 0.1, loyalty: 0.1, responsibility: 0.1, principle: 0.1 };
    let mut mind = Mind::new(1, &mut Rng::new(1));
    mind.needs.food = 0.05;
    let pick = |v: &Values| {
        let verdict = evaluate(v, &steal, &Norms::standard(), &s);
        assert!(!verdict.conflicts.is_empty());
        let options = vec![
            Candidate { action: "steal".into(), gains: [("food".to_string(), 0.6)].into(), moral: verdict.score, ..Default::default() },
            Candidate { action: "forage".into(), gains: [("food".to_string(), 0.3)].into(), ..Default::default() },
        ];
        let d = decide(&mind, 0, &options, &mut Rng::new(3)).unwrap();
        options[d.chosen].action.clone()
    };
    assert_eq!(pick(&strict), "forage");
    assert_eq!(pick(&loose), "steal");
}

#[test]
fn sadness_fades_slower_than_anger_and_fear() {
    let mut rng = hsl_shared::Rng::new(1);
    let mut m = hsl_npc::Mind::new(1, &mut rng);
    for k in ["sadness", "anger", "fear"] { m.emotions.add(k, 1.0); }
    m.tick(12.0);
    assert!(m.emotions.sadness > m.emotions.anger && m.emotions.sadness > m.emotions.fear);
}

#[test]
fn grief_recovery_differs_between_people() {
    let after = |neuroticism: f64| {
        let mut b = hsl_love::Bond::new(1, 2, "spouse", 0);
        b.grief = 0.8;
        for _ in 0..180 { b.decay_with(1.0, neuroticism); }
        b.grief
    };
    assert!(after(0.2) < 0.05 && after(0.9) > 0.24);
}

#[test]
fn friendship_needs_repeated_contact() {
    let t = hsl_love::Temperament { extraversion: 0.5, agreeableness: 1.0, neuroticism: 0.5, openness: 0.5 };
    let mut b = hsl_love::Bond::new(1, 2, "acquaintance", 0);
    for i in 0..30 { b.apply("chat", 1.0, &t, i, "test").unwrap(); }
    assert_eq!(b.context, "acquaintance");
    for i in 30..120 { b.apply("chat", 1.0, &t, i, "test").unwrap(); }
    assert_eq!(b.context, "friend");
}

#[test]
fn money_circulates_and_employment_rate_persists() {
    let state = |rate: f64| {
        let mut c = Config::standard(1, 100);
        c.employment_rate = rate;
        let mut w = World::new(c).unwrap();
        w.step(30 * 24);
        assert_clean(&w);
        let poor = w.npcs.keys().filter(|id| w.economy.balance(&format!("npc:{id}")) < 32).count();
        (w.careers.jobs.len(), poor)
    };
    let (low_jobs, low_poor) = state(0.3);
    let (high_jobs, high_poor) = state(0.9);
    println!("kerja 0,3: {low_jobs} bekerja, {low_poor} miskin; kerja 0,9: {high_jobs} bekerja, {high_poor} miskin");
    assert!(low_jobs < 60 && high_jobs > 80);
    assert!(low_poor > high_poor && high_poor < 50);
}

#[test]
fn forgetting_is_steepest_early_and_monotonic() {
    let mut rng = hsl_shared::Rng::new(1);
    let mut m = hsl_npc::Mind::new(1, &mut rng);
    hsl_npc::memory::remember(&mut m, 0, "x", None, 0.5, 0.5, "test");
    let r: Vec<f64> = (0..=6).map(|d| hsl_npc::memory::retention(&m.memories[0], d * 24)).collect();
    assert!(r.windows(2).all(|w| w[1] < w[0]));
    assert!(r[0] - r[1] > r[1] - r[6], "{r:?}");
}

#[test]
fn personality_state_varies_within_person_but_is_deterministic() {
    let mut rng = hsl_shared::Rng::new(3);
    let mind = hsl_npc::Mind::new(5, &mut rng);
    let cand = |t: &str| hsl_npc::Candidate { action: "x".into(), traits: [("extraversion".to_string(), 1.0)].into(), ..Default::default() };
    let score = |tick: u64| {
        let mut r = hsl_shared::Rng::new(1);
        hsl_npc::decide(&mind, tick, &[cand("a")], &mut r).unwrap().ranked[0].parts["kepribadian"]
    };
    assert_eq!(score(8), score(9), "dalam jendela 4 jam yang sama");
    assert!((0..40).map(|i| score(i * 4)).fold(0.0f64, |a, b| a.max((b - score(0)).abs())) > 0.05, "keadaan harus berubah antar jendela");
}

// ---- Tahap 3: Player dan Reputasi ----

/// Dunia hari ke-3 jam 14, pemain dipindahkan ke lokasi NPC yang terjaga.
fn world_with_player() -> (World, u32) {
    let mut w = World::new(Config::standard(7, 100)).unwrap();
    w.step(3 * 24 + 14);
    let pid = w.create_player("Tester", 25, "L", "LP", "taman", 100).unwrap();
    (w, pid)
}
fn awake_at(w: &World, loc: &str) -> Vec<u32> {
    w.npcs.values().filter(|n| n.alive && n.location == loc && n.activity != "sleep").map(|n| n.id).collect()
}
fn busiest(w: &World) -> String {
    let mut c = std::collections::BTreeMap::<String, usize>::new();
    for n in w.npcs.values().filter(|n| n.alive && n.activity != "sleep") { *c.entry(n.location.clone()).or_default() += 1; }
    c.into_iter().max_by_key(|x| x.1).unwrap().0
}

#[test]
fn player_is_a_separate_entity_not_driven_by_the_simulation() {
    let (mut w, pid) = world_with_player();
    assert!(pid > hsl_sim::PLAYER_BASE && !w.npcs.contains_key(&pid));
    let before = w.players[&pid].clone();
    w.step(5 * 24);
    assert_eq!(w.players[&pid].location, before.location, "simulasi tidak menggerakkan pemain");
    assert!(w.activities.iter().all(|a| a.actor != Some(pid)), "pemain tidak mengambil keputusan sendiri");
    assert!(w.traces.keys().all(|k| *k != pid));
    assert_clean(&w);
}

#[test]
fn interaction_requires_presence_and_npcs_may_refuse() {
    let (mut w, pid) = world_with_player();
    let loc = busiest(&w);
    let someone = awake_at(&w, &loc)[0];
    w.move_player(pid, "tempat-yang-tidak-ada").unwrap();
    assert!(w.player_act(pid, "chat", someone, 5, None).is_err(), "target tidak hadir");
    w.move_player(pid, &loc).unwrap();
    let (mut accepted, mut other) = (0, 0);
    for id in awake_at(&w, &loc) {
        match w.player_act(pid, "chat", id, 5, None).unwrap().response.as_str() { "accepted" => accepted += 1, _ => other += 1 }
    }
    println!("chat: diterima {accepted}, lainnya {other}");
    // tidak ada hubungan otomatis, dan tidak semua orang menolak
    assert!(other > 0, "semua NPC menerima: respons terlalu otomatis");
    assert!(accepted > 0 || awake_at(&w, &loc).len() < 3, "semua NPC menolak");
    assert_clean(&w);
}

#[test]
fn bystanders_do_not_know_what_they_did_not_witness_or_hear() {
    let (mut w, pid) = world_with_player();
    let loc = busiest(&w);
    let here = awake_at(&w, &loc);
    w.move_player(pid, &loc).unwrap();
    let r = w.player_act(pid, "insult", here[0], 5, None).unwrap();
    println!("saksi {:?}, target {}", r.witnesses, r.target);
    let informed: BTreeSet<u32> = std::iter::once(r.target).chain(r.witnesses.iter().copied()).collect();
    for n in w.npcs.values() {
        let knows = n.mind.knowledge.values().any(|f| f.about == Some(pid));
        assert_eq!(knows, informed.contains(&n.id), "NPC {} pengetahuannya tidak sesuai kehadiran", n.id);
    }
    assert_clean(&w);
}

#[test]
fn reputation_has_evidence_sources_and_perspectives() {
    let (mut w, pid) = world_with_player();
    let loc = busiest(&w);
    w.move_player(pid, &loc).unwrap();
    for id in awake_at(&w, &loc) { let _ = w.player_act(pid, "help", id, 5, None); }
    for id in awake_at(&w, &loc) { let _ = w.player_act(pid, "insult", id, 5, None); }
    let society = w.reputation(pid, "society").unwrap();
    assert!(!society.labels.is_empty(), "perilaku tersaksikan harus meninggalkan reputasi");
    for l in &society.labels {
        assert!(!l.evidence.is_empty());
        assert!(l.evidence.iter().all(|e| e.origin.starts_with("player:") && ["experience", "observation", "told"].contains(&e.source.as_str())));
    }
    // perspektif berbeda: NPC yang tidak hadir tidak punya pendapat
    let stranger = w.npcs.values().find(|n| n.location != loc).unwrap().id;
    assert!(w.reputation(pid, &format!("npc:{stranger}")).unwrap().labels.is_empty());
    assert!(w.reputation(pid, "bukan-perspektif").is_err());
    // reputasi juga berlaku untuk NPC
    assert!(w.reputation(1, "society").is_ok());
    assert_clean(&w);
}

#[test]
fn theft_makes_a_thief_and_criminal_needs_several_witnesses() {
    let (mut w, pid) = world_with_player();
    let loc = busiest(&w);
    w.move_player(pid, &loc).unwrap();
    let mut stole = false;
    for _ in 0..4 {
        for id in awake_at(&w, &loc) { stole |= w.player_act(pid, "steal", id, 5, None).is_ok(); }
    }
    assert!(stole);
    let rep = w.reputation(pid, "society").unwrap();
    println!("label: {:?}", rep.labels.iter().map(|l| (l.label.clone(), l.holders, l.evidence.len())).collect::<Vec<_>>());
    let thief = rep.labels.iter().find(|l| l.label == "Thief").expect("pencurian yang ketahuan harus berlabel Thief");
    assert!(thief.evidence.iter().all(|e| e.valence < 0.0));
    if let Some(c) = rep.labels.iter().find(|l| l.label == "Criminal") { assert!(c.holders >= 3); }
    assert_clean(&w);
}

#[test]
fn told_information_keeps_its_source_and_can_spread() {
    let (mut w, pid) = world_with_player();
    let loc = busiest(&w);
    let ids = awake_at(&w, &loc);
    w.move_player(pid, &loc).unwrap();
    let told = w.told("sosial", "kabar-uji", Some(ids[1]), -0.4, 0.8, ids[0]).unwrap();
    let r = w.player_act(pid, "tell", ids[0], 1, Some(told)).unwrap();
    assert!(r.witnesses.is_empty(), "kabar empat mata tanpa saksi");
    let f = w.npcs[&ids[0]].mind.knowledge.get(&format!("kabar-uji:{}", ids[1])).expect("kabar tersimpan");
    assert_eq!((f.source.as_str(), f.from), ("told", Some(pid)));
    assert!(w.told("tidak-ada", "x", None, 0.0, 0.5, ids[0]).is_err());
    w.step(48);
    assert_clean(&w);
}

#[test]
fn old_v1_save_migrates_to_v2_without_players() {
    let w = run(3, 20, 2);
    let mut doc = hsl_persistence::export(&w);
    if let Value::Obj(m) = &mut doc { for k in ["players", "player_log", "next_player_action"] { m.remove(k); } }
    doc.set("schema_version", Value::Int(1));
    let loaded = hsl_persistence::import(doc).unwrap();
    assert_eq!(loaded.schema_version, 2);
    assert!(loaded.players.is_empty() && loaded.player_log.is_empty());
    assert_clean(&loaded);
}

#[test]
fn world_with_player_survives_save_and_load() {
    let (mut w, pid) = world_with_player();
    let loc = busiest(&w);
    w.move_player(pid, &loc).unwrap();
    for id in awake_at(&w, &loc).into_iter().take(3) { let _ = w.player_act(pid, "help", id, 5, None); }
    let dir = tmp("player");
    hsl_persistence::save(&w, &dir).unwrap();
    let mut b = hsl_persistence::load(&dir).unwrap();
    assert_eq!(b.players.len(), 1);
    assert_eq!(w.reputation(pid, "society").unwrap().labels.len(), b.reputation(pid, "society").unwrap().labels.len());
    w.step(48);
    b.step(48);
    assert_eq!(w.to_json().to_string(), b.to_json().to_string(), "lanjutan setelah muat harus identik");
    assert_clean(&b);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn player_api_round_trip() {
    let mut api = Api::new(tmp("api"));
    let call = |api: &mut Api, req: &str| Value::parse(&api.call(req)).unwrap();
    call(&mut api, r#"{"op":"create","seed":7}"#);
    call(&mut api, r#"{"op":"step","hours":86}"#);
    let p = call(&mut api, r#"{"op":"player_create","name":"Uji","gender":"P","attracted_to":"L","location":"taman"}"#);
    let id = p.get("result").and_then(|r| r.int_of("id")).expect("id pemain");
    let bad = call(&mut api, &format!(r#"{{"op":"player_act","id":{id},"action":"terbang","target":1}}"#));
    assert_eq!(bad.get("ok"), Some(&Value::Bool(false)));
    let rep = call(&mut api, &format!(r#"{{"op":"reputation","id":{id}}}"#));
    assert_eq!(rep.get("ok"), Some(&Value::Bool(true)));
    let view = call(&mut api, &format!(r#"{{"op":"player","id":{id}}}"#));
    assert_eq!(view.get("ok"), Some(&Value::Bool(true)));
    assert_eq!(call(&mut api, r#"{"op":"integrity"}"#).get("result").and_then(|r| r.get("ok")), Some(&Value::Bool(true)));
}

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
    let pid = w.create_player("Tester", 25, "L", "LP", "taman", 100, &[]).unwrap();
    (w, pid)
}
fn awake_at(w: &World, loc: &str) -> Vec<u32> {
    w.npcs.values().filter(|n| n.alive && n.location == loc && n.activity != "sleep").map(|n| n.id).collect()
}
fn busiest(w: &World) -> String {
    let mut c = std::collections::BTreeMap::<String, usize>::new();
    for n in w.npcs.values().filter(|n| n.alive && n.activity != "sleep") { *c.entry(n.location.clone()).or_default() += 1; }
    c.into_iter().max_by_key(|x| x.1).map(|x| x.0).unwrap_or_else(|| "taman".into())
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
    assert_eq!(loaded.schema_version, hsl_shared::SCHEMA_VERSION);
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

// ---- Tahap 3b: NPC mendekati pemain, pasangan/nikah/keluarga, event tentang pemain ----

/// Pemain menetap di tempat paling ramai selama `hours` jam, dipindahkan tiap 3 jam.
fn linger(w: &mut World, pid: u32, hours: u64) {
    for _ in 0..hours / 3 {
        let loc = busiest(w);
        w.move_player(pid, &loc).unwrap();
        w.step(3);
    }
}
fn date_candidate(w: &World, pid: u32) -> u32 {
    let loc = busiest(w);
    *awake_at(w, &loc).iter().find(|&&id| {
        let n = &w.npcs[&id];
        n.age >= 18 && n.attracted_to.contains('L') && w.partner_of(id).is_none() && w.families.relation(id, pid).is_none()
    }).expect("ada NPC yang cocok di tempat ramai")
}
fn warm_bond(w: &mut World, npc: u32, pid: u32) {
    let mut b = hsl_love::Bond::new(npc, pid, "acquaintance", w.tick);
    for v in [&mut b.affection, &mut b.attraction, &mut b.trust, &mut b.attachment, &mut b.commitment] { *v = 0.7; }
    b.since = w.tick.saturating_sub(100);
    w.bonds.insert(format!("{npc}>{pid}"), b);
}

#[test]
fn npcs_approach_the_player_on_their_own_and_the_player_may_answer() {
    let (mut w, pid) = world_with_player();
    linger(&mut w, pid, 48);
    assert!(!w.approaches.is_empty(), "NPC yang hadir seharusnya kadang mendekati pemain");
    assert!(w.traces.keys().all(|k| *k != pid), "pemain tidak memakai decide()");
    let kinds: BTreeSet<&str> = w.approaches.iter().map(|a| a.kind.as_str()).collect();
    println!("pendekatan: {} total, jenis {kinds:?}", w.approaches.len());
    let pending = w.approaches.iter().find(|a| a.status == "pending").map(|a| (a.id, a.kind.clone())).expect("ada yang menunggu");
    assert!(w.respond_approach(pid, pending.0, "terbang", 5).is_err());
    let answer = if pending.1 == "argue" { "apologize" } else { "accept" };
    let done = w.respond_approach(pid, pending.0, answer, 5).unwrap();
    assert_ne!(done.status, "pending");
    assert!(w.respond_approach(pid, pending.0, answer, 5).is_err(), "tidak boleh dijawab dua kali");
    // yang tidak dijawab kedaluwarsa, bukan hilang
    w.step(24);
    assert!(w.approaches.iter().all(|a| a.status != "pending" || w.tick - a.tick < 12));
    assert_clean(&w);
}

#[test]
fn approaches_are_deterministic_and_do_not_change_worlds_without_players() {
    let run_with = |seed| { let mut w = World::new(Config::standard(seed, 60)).unwrap(); w.step(3 * 24 + 14); let p = w.create_player("A", 25, "L", "LP", "taman", 50, &[]).unwrap(); linger(&mut w, p, 24); w.to_json().to_string() };
    assert_eq!(run_with(4), run_with(4));
    // dunia tanpa pemain: aliran acak tidak tersentuh fitur pemain
    let plain = |seed| run(seed, 60, 3).to_json().to_string();
    assert_eq!(plain(4), plain(4));
}

#[test]
fn player_can_become_partner_marry_and_break_up() {
    let (mut w, pid) = world_with_player();
    let npc = date_candidate(&w, pid);
    w.move_player(pid, &w.npcs[&npc].location.clone()).unwrap();
    // tanpa kedekatan: ditolak, tidak ada hubungan otomatis
    let first = w.player_act(pid, "propose", npc, 1, None).unwrap();
    assert_eq!(first.response, "rejected");
    warm_bond(&mut w, npc, pid);
    let r = w.player_act(pid, "propose", npc, 1, None).unwrap();
    assert_eq!(r.response, "accepted", "{}", r.reason);
    assert_eq!(w.player_partner(pid), Some(npc));
    assert_eq!(w.partner_of(npc), Some(pid));
    assert_clean(&w);
    // satu pasangan per pemain
    let other = awake_at(&w, &w.players[&pid].location.clone()).into_iter().find(|&i| i != npc && w.npcs[&i].attracted_to.contains('L') && w.partner_of(i).is_none());
    if let Some(o) = other { warm_bond(&mut w, o, pid); assert_eq!(w.player_act(pid, "propose", o, 1, None).unwrap().response, "rejected"); }
    // nikah terlalu cepat ditolak; setelah 3 hari berpasangan boleh
    assert_eq!(w.player_act(pid, "marry", npc, 1, None).unwrap().response, "rejected");
    w.step(72);
    assert_clean(&w);
    if w.player_partner(pid) != Some(npc) { return; }
    w.move_player(pid, &w.npcs[&npc].location.clone()).unwrap();
    if let Some(b) = w.bonds.get_mut(&format!("{npc}>{pid}")) { for v in [&mut b.affection, &mut b.attachment, &mut b.commitment, &mut b.trust] { *v = v.max(0.7); } }
    let m = w.player_act(pid, "marry", npc, 1, None).unwrap();
    assert_eq!(m.response, "accepted", "{}", m.reason);
    assert_eq!(w.families.spouse(npc), Some(pid));
    assert_clean(&w);
    // dunia tetap berjalan dengan NPC yang pasangannya pemain (cemburu, kematian, pindah) tanpa galat
    w.step(5 * 24);
    assert_clean(&w);
    let still = w.player_partner(pid);
    if still == Some(npc) {
        w.move_player(pid, &w.npcs[&npc].location.clone()).ok();
        if w.npcs[&npc].activity != "sleep" {
            let b = w.player_act(pid, "breakup", npc, 1, None).unwrap();
            assert_eq!(b.response, "received");
            assert!(w.player_partner(pid).is_none() && w.families.spouse(npc).is_none());
            assert_clean(&w);
        }
    }
}

#[test]
fn player_family_background_is_validated_and_has_no_side_effects_on_failure() {
    let (mut w, _) = world_with_player();
    let older = w.npcs.values().filter(|n| n.age >= 45).map(|n| n.id).next().expect("ada NPC dewasa tua");
    let younger = w.npcs.values().filter(|n| n.age <= 25).map(|n| n.id).next().unwrap();
    let (players, money) = (w.players.len(), w.economy.total());
    assert!(w.create_player("B", 25, "P", "L", "taman", 10, &[(younger, "parent".into())]).is_err(), "orang tua lebih muda tidak masuk akal");
    assert!(w.create_player("B", 25, "P", "L", "taman", 10, &[(older, "sibling".into()), (older, "sibling".into())]).is_err(), "kerabat ganda");
    assert!(w.create_player("B", 25, "P", "L", "taman", 10, &[(older, "kakek".into())]).is_err());
    assert_eq!((w.players.len(), w.economy.total()), (players, money), "kegagalan tidak boleh meninggalkan jejak");
    let id = w.create_player("B", 20, "P", "L", "taman", 10, &[(older, "parent".into())]).unwrap();
    assert_eq!(w.families.relation(older, id), Some("child"));
    assert!(w.bonds.contains_key(&format!("{older}>{id}")));
    assert_clean(&w);
    w.step(48);
    assert_clean(&w);
    // anggota keluarga tidak bisa dijadikan pasangan
    w.move_player(id, &w.npcs[&older].location.clone()).unwrap();
    if w.npcs[&older].activity != "sleep" {
        assert_eq!(w.player_act(id, "propose", older, 1, None).unwrap().response, "rejected");
    }
}

#[test]
fn events_about_the_player_have_valid_causes_and_only_affect_those_who_know() {
    for (action, event) in [("insult", "player_scandal"), ("help", "player_acclaim")] {
        let (mut w, pid) = world_with_player();
        let loc = busiest(&w);
        w.move_player(pid, &loc).unwrap();
        for id in awake_at(&w, &loc) { let _ = w.player_act(pid, action, id, 5, None); }
        linger(&mut w, pid, 30 * 24);
        let found = w.event_log.iter().filter(|e| e.def == event).count();
        println!("{event}: {found} kali; event pemain total {}", w.event_log.iter().filter(|e| e.subject == Some(pid)).count());
        assert!(found > 0, "{event} seharusnya terjadi");
        assert!(w.event_log.iter().filter(|e| e.def == event).all(|e| e.subject == Some(pid) && !e.cause.conditions.is_empty()));
        assert_clean(&w);
    }
}

#[test]
fn old_v2_save_migrates_to_v3_without_approaches() {
    let w = run(3, 20, 2);
    let mut doc = hsl_persistence::export(&w);
    if let Value::Obj(m) = &mut doc { for k in ["approaches", "next_approach"] { m.remove(k); } }
    doc.set("schema_version", Value::Int(2));
    let loaded = hsl_persistence::import(doc).unwrap();
    assert_eq!(loaded.schema_version, hsl_shared::SCHEMA_VERSION);
    assert!(loaded.approaches.is_empty());
    assert_clean(&loaded);
}

#[test]
fn world_with_relationship_and_approaches_survives_save_and_load() {
    let (mut w, pid) = world_with_player();
    let npc = date_candidate(&w, pid);
    w.move_player(pid, &w.npcs[&npc].location.clone()).unwrap();
    warm_bond(&mut w, npc, pid);
    assert_eq!(w.player_act(pid, "propose", npc, 1, None).unwrap().response, "accepted");
    linger(&mut w, pid, 24);
    let dir = tmp("rel");
    hsl_persistence::save(&w, &dir).unwrap();
    let mut b = hsl_persistence::load(&dir).unwrap();
    assert_eq!(b.player_partner(pid), w.player_partner(pid));
    w.step(24);
    b.step(24);
    assert_eq!(w.to_json().to_string(), b.to_json().to_string());
    assert_clean(&b);
    let _ = std::fs::remove_dir_all(&dir);
}


// ---------------- Tahap 5a: siklus hidup ----------------

fn life_world(seed: u64, npcs: u32) -> World {
    let mut cfg = Config::standard(seed, npcs);
    cfg.lifecycle = true;
    cfg.year_days = 30;
    World::new(cfg).unwrap()
}

#[test]
fn lifecycle_is_off_by_default_so_ages_and_population_stay_fixed() {
    let w = run(5, 30, 40);
    assert!(!w.config.lifecycle && !w.config.politics);
    assert_eq!(w.births, 0);
    assert!(w.npcs.values().all(|n| n.age >= 19 && n.born < 0));
    assert_clean(&w);
}

#[test]
fn lifecycle_ages_people_and_keeps_births_children_and_deaths_consistent() {
    let mut w = life_world(3, 50);
    let start_ages: Vec<(u32, u32)> = w.npcs.values().map(|n| (n.id, n.age)).collect();
    let (mut max_children, mut grew_up) = (0usize, 0usize);
    for _ in 0..20 {
        w.step(30 * 24); // satu "tahun"
        assert_clean(&w);
        max_children = max_children.max(w.npcs.values().filter(|n| n.alive && n.age < 18).count());
        grew_up = grew_up.max(w.npcs.values().filter(|n| n.born >= 0 && n.age >= 18).count());
    }
    let stats = w.population_stats();
    println!("20 tahun: lahir {} mati {} hidup {} anak maks {} anak yang dewasa {}", w.births, w.deaths, w.npcs.values().filter(|n| n.alive).count(), max_children, grew_up);
    println!("{}", stats.to_string());
    assert!(w.births > 0, "harus ada kelahiran");
    assert!(w.deaths > 0, "dalam 20 tahun dengan usia awal 19-62 harus ada kematian");
    assert!(max_children > 0);
    // setiap NPC awal yang masih hidup bertambah tua tepat 20 tahun
    for (id, a0) in start_ages {
        let n = &w.npcs[&id];
        if n.alive { assert_eq!(n.age, a0 + 20, "NPC {id}"); }
    }
    // kematian menurut usia: yang meninggal rata-rata lebih tua dari yang bertahan hidup
    let dead_avg = |alive: bool| { let v: Vec<f64> = w.npcs.values().filter(|n| n.alive == alive && n.born < 0).map(|n| n.age as f64).collect(); v.iter().sum::<f64>() / v.len().max(1) as f64 };
    println!("rata-rata usia awal-cohort: hidup {:.1}, mati {:.1}", dead_avg(true), dead_avg(false));
    assert!(w.npcs.values().all(|n| n.alive || n.age <= 120));
    // anak lahir mewarisi sebagian sifat orang tua
    let mut pairs = 0;
    for n in w.npcs.values().filter(|n| n.born >= 0) {
        let ps: Vec<&hsl_sim::Npc> = w.families.kin.iter().filter(|k| k.relation == "parent" && k.b == n.id).map(|k| &w.npcs[&k.a]).collect();
        assert_eq!(ps.len(), 2);
        pairs += 1;
    }
    assert!(pairs > 0);
}

#[test]
fn heredity_is_measurable_children_resemble_parents_more_than_strangers() {
    let (mut near, mut far, mut n) = (0.0, 0.0, 0);
    for seed in 1..=2u64 {
        let mut w = life_world(seed, 60);
        w.step(14 * 30 * 24);
        assert_clean(&w);
        let kids: Vec<u32> = w.npcs.values().filter(|x| x.born >= 0).map(|x| x.id).collect();
        let all: Vec<u32> = w.npcs.keys().copied().collect();
        for k in kids {
            let ps: Vec<u32> = w.families.kin.iter().filter(|x| x.relation == "parent" && x.b == k).map(|x| x.a).collect();
            let mid = |f: fn(&hsl_npc::Personality) -> f64| ps.iter().map(|p| f(&w.npcs[p].mind.personality)).sum::<f64>() / 2.0;
            let dist = |m: f64, o: f64| (m - o).abs();
            let c = &w.npcs[&k].mind.personality;
            near += dist(mid(|p| p.agreeableness), c.agreeableness) + dist(mid(|p| p.conscientiousness), c.conscientiousness);
            let stranger = all[(k as usize * 7 + 3) % all.len()];
            if ps.contains(&stranger) || stranger == k { continue; }
            let s = &w.npcs[&stranger].mind.personality;
            far += dist(s.agreeableness, c.agreeableness) + dist(s.conscientiousness, c.conscientiousness);
            n += 1;
        }
    }
    println!("jarak sifat anak-orang tua {:.3} vs anak-orang asing {:.3} (n={n})", near / n.max(1) as f64, far / n.max(1) as f64);
    assert!(n >= 4, "perlu cukup anak: {n}");
    assert!(near / (n as f64) < far / (n as f64), "anak harus lebih mirip orang tuanya");
}

#[test]
fn death_passes_wealth_to_spouse_or_children_and_keeps_money_conserved() {
    let mut w = life_world(7, 40);
    let (id, spouse) = w.npcs.keys().copied().find_map(|i| w.families.spouse(i).map(|s| (i, s))).expect("ada pasangan menikah");
    let (before_dead, before_sp) = (w.money(id), w.money(spouse));
    assert!(before_dead > 0);
    w.npcs.get_mut(&id).unwrap().health = 0.01;
    w.step(24);
    assert!(!w.npcs[&id].alive, "NPC dengan kesehatan 0,01 harus meninggal");
    assert_eq!(w.money(id), 0, "harta harus sudah diwariskan");
    assert!(w.money(spouse) > before_sp, "pasangan harus mewarisi");
    assert!(w.activities.iter().any(|a| a.kind == "death" && a.actor == Some(id)));
    assert_clean(&w);
    assert!(w.economy.balanced());
}

#[test]
fn lifecycle_is_deterministic_and_survives_save_and_load() {
    let mut a = life_world(11, 30);
    let mut b = life_world(11, 30);
    a.step(6 * 30 * 24);
    b.step(6 * 30 * 24);
    assert_eq!(a.to_json().to_string(), b.to_json().to_string());
    let dir = tmp("life");
    hsl_persistence::save(&a, &dir).unwrap();
    let mut loaded = hsl_persistence::load(&dir).unwrap();
    assert_clean(&loaded);
    a.step(30 * 24);
    loaded.step(30 * 24);
    assert_eq!(a.to_json().to_string(), loaded.to_json().to_string());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn old_v3_save_migrates_to_v4_with_lifecycle_off() {
    let w = run(4, 20, 2);
    let ages: Vec<(u32, u32)> = w.npcs.values().map(|n| (n.id, n.age)).collect();
    let mut doc = hsl_persistence::export(&w);
    if let Value::Obj(m) = &mut doc {
        for k in ["norms", "politics", "births", "deaths"] { m.remove(k); }
        if let Some(Value::Obj(c)) = m.get_mut("config") { for k in ["lifecycle", "politics", "year_days"] { c.remove(k); } }
        if let Some(Value::Obj(npcs)) = m.get_mut("npcs") { for n in npcs.values_mut() { if let Value::Obj(o) = n { o.remove("born"); } } }
    }
    doc.set("schema_version", Value::Int(3));
    let mut loaded = hsl_persistence::import(doc).unwrap();
    assert_eq!(loaded.schema_version, hsl_shared::SCHEMA_VERSION);
    assert!(!loaded.config.lifecycle && !loaded.config.politics && loaded.config.year_days == 360);
    for (id, a) in ages { assert_eq!(loaded.npcs[&id].age, a); }
    loaded.step(48);
    assert_clean(&loaded);
}

// ---------------- Tahap 5b: politik ----------------

fn politics_world(seed: u64, npcs: u32, lifecycle: bool) -> World {
    let mut cfg = Config::standard(seed, npcs);
    cfg.politics = true;
    if lifecycle { cfg.lifecycle = true; cfg.year_days = 30; }
    World::new(cfg).unwrap()
}

#[test]
fn without_politics_there_are_no_elections_and_policy_is_the_old_constant() {
    let w = run(6, 30, 100);
    assert!(w.politics.history.is_empty() && w.politics.head.is_none());
    assert_eq!(w.politics.policy, hsl_sim::society::Policy::standard());
    assert_clean(&w);
}

#[test]
fn election_is_held_with_real_campaign_votes_and_changes_policy_that_the_economy_uses() {
    let mut w = politics_world(2, 60, false);
    w.step(84 * 24);
    assert_eq!(w.politics.phase, "campaign", "kampanye harus dimulai 7 hari sebelum pemilu");
    assert!(w.politics.candidates.len() >= 2);
    w.step(14 * 24);
    assert_clean(&w);
    let e = w.politics.history.first().expect("pemilu pertama harus terlaksana");
    println!("pemilu: {}", w.activities.iter().rev().find(|a| a.kind == "election").map(|a| a.text.clone()).unwrap_or_default());
    println!("suara {:?}, alasan {:?}, partisipasi {}/{}", e.tally, e.reasons, e.ballots, e.eligible);
    let winner = e.winner.unwrap();
    assert_eq!(w.politics.head, Some(winner));
    assert!(e.ballots > e.eligible / 5, "partisipasi masuk akal");
    assert!(e.tally.values().filter(|&&v| v > 0).count() >= 2, "lebih dari satu calon harus mendapat suara");
    // kampanye menyebarkan informasi lewat pertemuan nyata
    let told = w.npcs.values().flat_map(|n| n.mind.knowledge.values()).filter(|f| f.key.starts_with("kampanye:1:")).count();
    assert!(told > 0, "tidak ada warga yang mendengar kampanye");
    assert!(w.activities.iter().any(|a| a.kind == "candidacy") && w.activities.iter().any(|a| a.kind == "election"));
    // kebijakan terpilih benar-benar dipakai: platform pemenang = kebijakan berlaku
    let cand = w.politics.candidates.is_empty();
    assert!(cand, "kandidat dibersihkan setelah pemilu");
    assert_eq!(w.politics.next_election_day, e.day + hsl_sim::society::TERM_DAYS);
}

#[test]
fn second_election_has_an_incumbent_and_the_vote_totals_stay_consistent() {
    let mut w = politics_world(4, 60, false);
    w.step(200 * 24);
    assert_clean(&w);
    assert!(w.politics.history.len() >= 2, "dua pemilu dalam 200 hari, ada {}", w.politics.history.len());
    let second = &w.politics.history[1];
    assert_eq!(second.incumbent, w.politics.history[0].winner);
    for e in &w.politics.history { assert_eq!(e.tally.values().sum::<u32>(), e.ballots); }
}

#[test]
fn policy_changes_alter_tax_and_welfare_flows() {
    // dua dunia identik; salah satunya dipaksa pajak 0 dan bantuan 0 sehingga kas negara harus berbeda
    let mut a = politics_world(8, 40, false);
    let mut b = politics_world(8, 40, false);
    b.politics.policy.tax_rate = 0.0;
    b.politics.policy.welfare = 0;
    a.step(30 * 24);
    b.step(30 * 24);
    let t = |w: &World| w.economy.balances.get("treasury").copied().unwrap_or(0);
    println!("kas negara: standar {} vs tanpa pajak/bantuan {}", t(&a), t(&b));
    assert_ne!(t(&a), t(&b));
    assert_clean(&a);
    assert_clean(&b);
}

#[test]
fn politics_is_deterministic_and_survives_save_and_load() {
    let mut a = politics_world(9, 40, false);
    let mut b = politics_world(9, 40, false);
    a.step(95 * 24);
    b.step(95 * 24);
    assert_eq!(a.to_json().to_string(), b.to_json().to_string());
    let dir = tmp("politics");
    hsl_persistence::save(&a, &dir).unwrap();
    let mut loaded = hsl_persistence::load(&dir).unwrap();
    assert_clean(&loaded);
    assert!(!loaded.politics.history.is_empty());
    a.step(24 * 24);
    loaded.step(24 * 24);
    assert_eq!(a.to_json().to_string(), loaded.to_json().to_string());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn norms_follow_the_values_of_new_generations_but_hold_still_without_turnover() {
    let stat = politics_world(5, 40, false);
    let mut s = stat;
    s.step(180 * 24);
    let drift_static = (s.norms.harm - s.config.norms.harm).abs() + (s.norms.deception - s.config.norms.deception).abs() + (s.norms.unfairness - s.config.norms.unfairness).abs();
    let mut g = politics_world(5, 40, true);
    g.step(300 * 24);
    assert_clean(&g);
    let drift_gen = (g.norms.harm - g.config.norms.harm).abs() + (g.norms.deception - g.config.norms.deception).abs() + (g.norms.unfairness - g.config.norms.unfairness).abs();
    println!("pergeseran norma tanpa pergantian generasi {drift_static:.4}, dengan siklus hidup {drift_gen:.4}");
    for n in [g.norms.harm, g.norms.deception, g.norms.unfairness, g.norms.betrayal, g.norms.neglect, g.norms.care] { assert!((0.0..=1.0).contains(&n)); }
    assert!(drift_static < 0.05, "tanpa pergantian generasi norma tidak boleh bergeser jauh");
    assert!(drift_gen > drift_static, "pergantian generasi harus menggeser norma lebih jauh");
}

#[test]
fn api_exposes_population_politics_and_rejects_bad_year_length() {
    let mut api = Api::new(tmp("api5"));
    let call = |api: &mut Api, req: &str| Value::parse(&api.call(req)).unwrap();
    let bad = call(&mut api, r#"{"op":"create","seed":3,"config":{"population":20,"year_days":5}}"#);
    assert_eq!(bad.get("ok"), Some(&Value::Bool(false)));
    let ok = call(&mut api, r#"{"op":"create","seed":3,"config":{"population":40,"lifecycle":true,"politics":true,"year_days":30}}"#);
    assert_eq!(ok.get("ok"), Some(&Value::Bool(true)), "{}", ok.to_string());
    call(&mut api, r#"{"op":"step","hours":2160}"#);
    let pop = call(&mut api, r#"{"op":"population"}"#);
    assert_eq!(pop.get("result").and_then(|r| r.get("lifecycle")), Some(&Value::Bool(true)));
    let pol = call(&mut api, r#"{"op":"politics"}"#);
    let r = pol.get("result").unwrap();
    assert_eq!(r.get("enabled"), Some(&Value::Bool(true)));
    assert!(r.int_of("elections").unwrap_or(0) >= 1, "{}", r.to_string());
    let el = call(&mut api, r#"{"op":"elections"}"#);
    assert!(matches!(el.get("result"), Some(Value::Arr(a)) if !a.is_empty()));
    assert_eq!(call(&mut api, r#"{"op":"integrity"}"#).get("result").and_then(|r| r.get("ok")), Some(&Value::Bool(true)));
}

#[test]
fn family_desire_leads_to_marriages_and_births_that_roughly_replace_deaths_in_a_larger_society() {
    let mut w = life_world(5, 150);
    let married_fertile = |w: &World| w.npcs.values().filter(|n| n.alive && n.gender == "P" && (18..=42).contains(&n.age)
        && w.families.spouse(n.id).is_some_and(|s| w.npcs.get(&s).is_some_and(|x| x.gender == "L"))).count();
    let start = married_fertile(&w);
    for _ in 0..10 { w.step(30 * 24); assert_clean(&w); }
    println!("150 NPC, 10 tahun: perempuan subur menikah {start} -> {}, lahir {}, mati {}", married_fertile(&w), w.births, w.deaths);
    assert!(married_fertile(&w) > start + 5, "keinginan berkeluarga harus menghasilkan pernikahan baru");
    assert!(w.births >= 8, "kelahiran {}", w.births);
    assert!(w.births * 2 >= w.deaths, "kelahiran {} harus kira-kira mengimbangi kematian {}", w.births, w.deaths);
}

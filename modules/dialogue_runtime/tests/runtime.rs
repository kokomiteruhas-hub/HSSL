use hsl_dialogue::*;
use hsl_shared::Value;

fn v(s: &str) -> Value { Value::parse(s).unwrap() }
fn lib(s: &str) -> Library { Library::parse(&v(s)).unwrap() }
fn ctx() -> Value {
    v(r#"{"speaker":{"name":"Sari","emotion":{"joy":0.7,"anger":0.1},"personality":{"agreeableness":0.8}},
          "listener":{"name":"Budi","reputation":{"society":["Helpful","Hero"]}},
          "relationship":{"warmth":0.6,"context":"friend","known":true},
          "memory":{"keys":["help_received","chat"]},"knowledge":{"about_listener":{"pencurian":{"valence":-0.8}}},
          "time":{"hour":9,"part":"pagi"},"world":{},"flags":{"met_before":true,"quest_done":false}}"#)
}
fn pick(l: &Library, topic: &str, c: &Value, h: &[HistoryEntry], now: u64, seed: u64) -> Selection { select(l, Some(topic), c, h, 1, 2, now, seed) }
fn said(s: &Selection) -> String { s.line.as_ref().map(|l| l.id.clone()).unwrap_or_default() }
fn hist(line: &str, tick: u64) -> HistoryEntry { HistoryEntry { tick, speaker: 1, listener: 2, library: "t".into(), line: line.into(), topic: "greet".into(), choice: String::new() } }

#[test]
fn operators_evaluate_against_state_relationship_memory_knowledge_and_time() {
    let c = ctx();
    let t = |s: &str| eval(&v(s), &c).0;
    assert!(t(r#"{"path":"speaker.emotion.joy","op":">","value":0.5}"#));
    assert!(!t(r#"{"path":"speaker.emotion.anger","op":">=","value":0.3}"#));
    assert!(t(r#"{"path":"relationship.warmth","op":"between","value":[0.5,0.7]}"#));
    assert!(t(r#"{"path":"relationship.context","op":"in","value":["friend","spouse"]}"#));
    assert!(t(r#"{"path":"memory.keys","op":"contains","value":"help_received"}"#));
    assert!(t(r#"{"path":"listener.reputation.society","op":"contains","value":"Hero"}"#));
    assert!(t(r#"{"path":"knowledge.about_listener","op":"contains","value":"pencurian"}"#));
    assert!(t(r#"{"path":"knowledge.about_listener.pencurian.valence","op":"<","value":-0.5}"#));
    assert!(t(r#"{"path":"time.part","op":"==","value":"pagi"}"#));
    assert!(t(r#"{"path":"flags.met_before","op":"==","value":true}"#));
    assert!(t(r#"{"not":{"path":"world.nothing","op":"exists"}}"#));
    assert!(t(r#"{"path":"flags.met_before","op":"exists"}"#));
    // jalur yang tidak ada tidak pernah lolos, kecuali dinegasikan
    assert!(!t(r#"{"path":"speaker.emotion.fear","op":"<","value":0.5}"#));
    assert!(t(r#"{"all":[{"path":"speaker.emotion.joy","op":">","value":0.5},{"any":[{"path":"time.hour","op":"<","value":5},{"path":"time.hour","op":"<","value":12}]}]}"#));
    assert!(!t(r#"{"not":{"path":"flags.met_before","op":"==","value":true}}"#));
}

#[test]
fn the_most_specific_line_wins_and_priority_beats_specificity() {
    let l = lib(r#"{"id":"t","lines":[
      {"id":"plain","topic":"greet","text":"Halo."},
      {"id":"warm","topic":"greet","text":"Halo {listener.name}!","when":{"path":"relationship.warmth","op":">","value":0.4}},
      {"id":"warm_hero","topic":"greet","text":"Pahlawan!","when":{"all":[{"path":"relationship.warmth","op":">","value":0.4},{"path":"listener.reputation.society","op":"contains","value":"Hero"}]}},
      {"id":"cold","topic":"greet","text":"...","when":{"path":"relationship.warmth","op":"<","value":0.0}}]}"#);
    let s = pick(&l, "greet", &ctx(), &[], 100, 1);
    assert_eq!(said(&s), "warm_hero");
    assert_eq!(s.eligible, 3);
    let l2 = lib(r#"{"id":"t","lines":[
      {"id":"specific","topic":"greet","text":"a","when":{"path":"relationship.warmth","op":">","value":0.4}},
      {"id":"urgent","topic":"greet","text":"b","priority":10}]}"#);
    assert_eq!(said(&pick(&l2, "greet", &ctx(), &[], 100, 1)), "urgent");
}

#[test]
fn placeholders_are_filled_from_context_and_missing_ones_warn() {
    let l = lib(r#"{"id":"t","lines":[{"id":"a","topic":"greet","text":"Halo {listener.name}, pagi ini {speaker.name} {tidak.ada}"}]}"#);
    let s = pick(&l, "greet", &ctx(), &[], 0, 1);
    assert_eq!(s.line.unwrap().text, "Halo Budi, pagi ini Sari ");
    assert_eq!(s.warnings.len(), 1);
}

#[test]
fn flags_are_game_owned_inputs() {
    let l = lib(r#"{"id":"t","lines":[
      {"id":"needs","topic":"quest","text":"x","requires_flags":["quest_done"]},
      {"id":"blocked","topic":"quest","text":"y","forbids_flags":["met_before"]},
      {"id":"ok","topic":"quest","text":"z","requires_flags":["met_before"],"sets_flags":["heard_z"]}]}"#);
    let s = pick(&l, "quest", &ctx(), &[], 0, 1);
    assert_eq!(said(&s), "ok");
    assert_eq!(s.line.unwrap().sets_flags, vec!["heard_z".to_string()]);
}

#[test]
fn anti_repetition_once_cooldown_and_rotation() {
    let l = lib(r#"{"id":"t","lines":[
      {"id":"intro","topic":"greet","text":"i","priority":5,"once":true},
      {"id":"a","topic":"greet","text":"a"},{"id":"b","topic":"greet","text":"b"},{"id":"c","topic":"greet","text":"c"}]}"#);
    assert_eq!(said(&pick(&l, "greet", &ctx(), &[], 0, 1)), "intro");
    let mut h = vec![hist("intro", 0)];
    assert_ne!(said(&pick(&l, "greet", &ctx(), &h, 1, 1)), "intro", "once tidak boleh berulang");
    // rotasi: dalam 60 ucapan berurutan tidak ada yang sama dengan sebelumnya terlalu sering, dan semua baris dipakai
    let mut counts = std::collections::BTreeMap::new();
    let mut back_to_back = 0;
    let mut prev = String::new();
    for i in 0..60u64 {
        let id = said(&pick(&l, "greet", &ctx(), &h, i + 1, i * 7919 + 3));
        if id == prev { back_to_back += 1; }
        *counts.entry(id.clone()).or_insert(0) += 1;
        h.push(hist(&id, i + 1));
        prev = id;
    }
    println!("sebaran {counts:?}, berulang berturut-turut {back_to_back}");
    assert_eq!(counts.len(), 3, "semua baris harus terpakai");
    assert!(counts.values().all(|&n| n >= 10), "penalti pemakaian harus meratakan: {counts:?}");
    let cd = lib(r#"{"id":"t","lines":[{"id":"x","topic":"greet","text":"x","cooldown_hours":24},{"id":"y","topic":"greet","text":"y","priority":-1}]}"#);
    let hh = [hist("x", 100)];
    assert_eq!(said(&pick(&cd, "greet", &ctx(), &hh, 110, 1)), "y", "cooldown 24 jam");
    let hh2 = [hist("x", 100), hist("y", 101)];
    assert_eq!(said(&pick(&cd, "greet", &ctx(), &hh2, 110, 1)), "y", "cooldown 24 jam masih berlaku");
    assert_eq!(said(&pick(&cd, "greet", &ctx(), &hh2, 130, 1)), "x", "cooldown sudah lewat dan x tidak baru diucapkan");
}

#[test]
fn when_every_candidate_is_blocked_the_least_recent_is_reused_and_flagged() {
    let l = lib(r#"{"id":"t","lines":[{"id":"a","topic":"greet","text":"a","once":true},{"id":"b","topic":"greet","text":"b","once":true}]}"#);
    let h = [hist("a", 1), hist("b", 5)];
    let s = pick(&l, "greet", &ctx(), &h, 10, 1);
    assert!(s.repeated);
    assert_eq!(said(&s), "a", "a lebih lama tidak dipakai");
    let none = pick(&l, "tidak_ada", &ctx(), &h, 10, 1);
    assert!(none.line.is_none() && none.eligible == 0 && !none.repeated);
}

#[test]
fn selection_is_deterministic_for_the_same_seed_and_varies_across_seeds() {
    let l = lib(r#"{"id":"t","lines":[{"id":"a","topic":"g","text":"a"},{"id":"b","topic":"g","text":"b"},{"id":"c","topic":"g","text":"c"}]}"#);
    let run = |seed| said(&pick(&l, "g", &ctx(), &[], 0, seed));
    assert_eq!(run(5), run(5));
    let kinds: std::collections::BTreeSet<String> = (0..50).map(run).collect();
    assert_eq!(kinds.len(), 3);
}

#[test]
fn branching_follows_choices_and_rechecks_conditions() {
    let l = lib(r#"{"id":"t","lines":[
      {"id":"ask","topic":"help","text":"Bisa bantu?","choices":[
         {"id":"yes","text":"Tentu","next":"thanks"},
         {"id":"rich","text":"Ambil ini","next":"thanks","when":{"path":"flags.rich","op":"==","value":true}},
         {"id":"no","text":"Maaf","next":""},
         {"id":"gated","text":"Rahasia","next":"secret"}]},
      {"id":"thanks","topic":"help_reply","text":"Terima kasih, {listener.name}"},
      {"id":"secret","topic":"help_reply","text":"s","when":{"path":"flags.quest_done","op":"==","value":true}}]}"#);
    let c = ctx();
    let s = pick(&l, "help", &c, &[], 0, 1).line.unwrap();
    let ids: Vec<&str> = s.choices.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["yes", "no", "gated"], "pilihan 'rich' tersembunyi karena syaratnya tidak terpenuhi");
    assert_eq!(advance(&l, "ask", "yes", &c).unwrap().line.unwrap().text, "Terima kasih, Budi");
    assert!(advance(&l, "ask", "no", &c).unwrap().line.is_none(), "pilihan penutup");
    assert!(advance(&l, "ask", "rich", &c).is_err());
    assert!(advance(&l, "ask", "gated", &c).unwrap().line.is_none(), "baris tujuan gugur karena syarat");
    assert!(advance(&l, "ask", "tidak_ada", &c).is_err());
}

#[test]
fn validation_reports_authoring_mistakes_before_import() {
    assert!(Library::parse(&v(r#"{"id":"t","lines":[{"id":"a","topic":"g"}]}"#)).is_err(), "text wajib");
    assert!(Library::parse(&v(r#"{"lines":[]}"#)).is_err(), "id pustaka wajib");
    let l = lib(r#"{"id":"t","lines":[
      {"id":"a","topic":"g","text":"{bukan.akar}","when":{"path":"xxx.y","op":">","value":1}},
      {"id":"a","topic":"g","text":"dup","when":{"path":"flags.f","op":"~","value":1},"choices":[{"id":"c","text":"t","next":"hilang"}]},
      {"id":"b","topic":"h","text":"x","when":{"path":"flags.f","op":"==","value":true}}]}"#);
    let (errs, warns) = l.validate();
    let all = errs.join(" | ");
    for want in ["id ganda", "akar jalur tidak dikenal", "operator tidak sah", "merujuk baris tidak ada", "placeholder tidak dikenal"] { assert!(all.contains(want), "{want} tidak terdeteksi: {all}"); }
    assert!(warns.iter().any(|w| w.contains("topik h")), "topik tanpa baris cadangan: {warns:?}");
}

#[test]
fn explain_gives_a_reason_for_every_line() {
    let l = lib(r#"{"id":"t","lines":[
      {"id":"a","topic":"g","text":"a"},{"id":"b","topic":"g","text":"b","when":{"path":"relationship.warmth","op":"<","value":0}},
      {"id":"c","topic":"g","text":"c","requires_flags":["quest_done"]},{"id":"d","topic":"g","text":"d","once":true}]}"#);
    let e = explain(&l, Some("g"), &ctx(), &[hist("d", 1)], 1, 2, 5);
    let reasons: Vec<&str> = e.iter().map(|x| x.str_of("reason").unwrap()).collect();
    assert_eq!(reasons, ["lolos", "syarat tidak terpenuhi", "flag wajib belum ada: quest_done", "kena anti-pengulangan (once/cooldown)"]);
}

#[test]
fn the_most_specific_line_is_not_repeated_back_to_back_but_returns_after_the_window() {
    let l = lib(r#"{"id":"t","lines":[
      {"id":"specific","topic":"g","text":"s","when":{"path":"relationship.warmth","op":">","value":0.4}},
      {"id":"plain1","topic":"g","text":"p1"},{"id":"plain2","topic":"g","text":"p2"}]}"#);
    let mut h = vec![];
    let mut seq = vec![];
    for i in 0..12u64 {
        let id = said(&pick(&l, "g", &ctx(), &h, i, i * 31 + 1));
        h.push(hist(&id, i));
        seq.push(id);
    }
    println!("urutan {seq:?}");
    assert!(seq.windows(2).all(|w| w[0] != w[1]), "tidak boleh sama berturut-turut: {seq:?}");
    assert!(seq.iter().filter(|x| *x == "specific").count() >= 3, "baris spesifik tetap muncul secara berkala: {seq:?}");
    // bila satu-satunya kandidat baru saja dipakai, tetap boleh diucapkan (bukan 'repeated' keras)
    let only = lib(r#"{"id":"t","lines":[{"id":"solo","topic":"g","text":"x"}]}"#);
    let s = pick(&only, "g", &ctx(), &[hist("solo", 1)], 2, 1);
    assert_eq!(said(&s), "solo");
    assert!(!s.repeated);
}

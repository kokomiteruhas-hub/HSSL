//! Demografi yang dapat diatur. Jalankan: cargo test --release --offline --test demography
use hsl_api::Api;
use hsl_shared::Value;

fn call(api: &mut Api, req: &str) -> Value { Value::parse(&api.call(req)).unwrap() }
fn ok(api: &mut Api, req: &str) -> Value {
    let r = call(api, req);
    assert_eq!(r.get("ok"), Some(&Value::Bool(true)), "{req} -> {}", r.to_string());
    r.get("result").cloned().unwrap()
}
fn err(api: &mut Api, req: &str) -> String {
    let r = call(api, req);
    assert_eq!(r.get("ok"), Some(&Value::Bool(false)), "{req} seharusnya ditolak");
    r.str_of("error").unwrap().to_string()
}
fn api(tag: &str) -> Api { Api::new(std::env::temp_dir().join(format!("hsl-demo-{tag}-{}", std::process::id()))) }

#[test]
fn presets_are_listed_and_standard_matches_old_hardcoded_values() {
    let mut a = api("list");
    let presets = match ok(&mut a, r#"{"op":"demography_presets"}"#) { Value::Arr(v) => v, _ => panic!() };
    let names: Vec<&str> = presets.iter().map(|p| p.str_of("preset").unwrap()).collect();
    assert_eq!(names, ["standar", "stabil", "tumbuh", "menua", "indonesia"]);
    let std = &presets[0];
    assert_eq!(std.get("birth_rates"), Some(&Value::parse("[0.15,0.12,0.07,0.02]").unwrap()));
    assert_eq!(std.get("mortality_base"), Some(&Value::parse("0.00002").unwrap()));
    // dunia standar tidak menulis field demography (hash dan simpanan lama tidak berubah)
    ok(&mut a, r#"{"op":"create","seed":1,"config":{"population":10}}"#);
    assert!(ok(&mut a, r#"{"op":"config"}"#).get("demography").is_none());
}

#[test]
fn preset_by_name_override_and_validation() {
    let mut a = api("cfg");
    ok(&mut a, r#"{"op":"create","seed":1,"config":{"population":10,"lifecycle":true,"demography":"indonesia"}}"#);
    let d = ok(&mut a, r#"{"op":"config"}"#).get("demography").cloned().unwrap();
    assert_eq!(d.str_of("preset"), Some("indonesia"));
    assert_eq!(d.get("infant_mortality"), Some(&Value::parse("0.01412").unwrap()));
    // objek sebagian: field lain dari preset, ditandai kustom
    ok(&mut a, r#"{"op":"create","seed":1,"config":{"population":10,"demography":{"preset":"indonesia","birth_gap_years":1.5}}}"#);
    let d = ok(&mut a, r#"{"op":"config"}"#).get("demography").cloned().unwrap();
    assert_eq!(d.str_of("preset"), Some("kustom"));
    assert_eq!(d.get("birth_gap_years"), Some(&Value::parse("1.5").unwrap()));
    assert_eq!(d.get("mortality_slope"), Some(&Value::parse("0.09").unwrap()));
    // penolakan dengan pesan jelas
    assert!(err(&mut a, r#"{"op":"create","config":{"demography":"tidak_ada"}}"#).contains("preset demografi tidak dikenal"));
    assert!(err(&mut a, r#"{"op":"create","config":{"demography":{"birth_rates":[0.1,0.1]}}}"#).contains("birth_rates harus 4"));
    assert!(err(&mut a, r#"{"op":"create","config":{"demography":{"mortality_slope":5}}}"#).contains("mortality_slope"));
    assert!(err(&mut a, r#"{"op":"create","config":{"demography":{"nama_ngawur":1}}}"#).contains("tidak dikenal"));
}

#[test]
fn life_expectancy_follows_the_sourced_target() {
    let mut a = api("e0");
    let presets = match ok(&mut a, r#"{"op":"demography_presets"}"#) { Value::Arr(v) => v, _ => panic!() };
    let e0 = |name: &str| presets.iter().find(|p| p.str_of("preset") == Some(name)).unwrap().get("life_expectancy_health_1").map(|v| match v { Value::Num(f) => *f, Value::Int(i) => *i as f64, _ => panic!() }).unwrap();
    assert!(e0("standar") > 78.0, "standar {}", e0("standar"));
    // sumber: World Bank 2024 = 71,288 tahun; model dicari pada kesehatan 0,95 sehingga pada kesehatan 1 sedikit lebih tinggi
    let id = e0("indonesia");
    assert!((70.5..=74.0).contains(&id), "indonesia {id}");
}

#[test]
fn persistence_roundtrip_keeps_custom_demography() {
    let mut a = api("save");
    ok(&mut a, r#"{"op":"create","seed":2,"config":{"population":12,"lifecycle":true,"demography":"tumbuh"}}"#);
    ok(&mut a, r#"{"op":"step","hours":48}"#);
    ok(&mut a, r#"{"op":"save","slot":"demo"}"#);
    let before = ok(&mut a, r#"{"op":"config"}"#);
    ok(&mut a, r#"{"op":"create","seed":9,"config":{"population":5}}"#);
    ok(&mut a, r#"{"op":"load","slot":"demo"}"#);
    assert_eq!(ok(&mut a, r#"{"op":"config"}"#), before);
    let exported = ok(&mut a, r#"{"op":"export"}"#);
    ok(&mut a, r#"{"op":"create","seed":9,"config":{"population":5}}"#);
    let imp = format!(r#"{{"op":"import","world":{}}}"#, exported.to_string());
    ok(&mut a, &imp);
    assert_eq!(ok(&mut a, r#"{"op":"config"}"#).get("demography").and_then(|d| d.str_of("preset")), Some("tumbuh"));
    ok(&mut a, r#"{"op":"slot_delete","slot":"demo"}"#);
}

fn births_after(rates: &str, days: u64) -> i64 {
    let mut a = api(&format!("b{}", rates.len()));
    let cfg = format!(r#"{{"op":"create","seed":4,"config":{{"population":60,"lifecycle":true,"year_days":30,"demography":{{"birth_rates":{rates}}}}}}}"#);
    ok(&mut a, &cfg);
    ok(&mut a, &format!(r#"{{"op":"step","hours":{}}}"#, days * 24));
    ok(&mut a, r#"{"op":"population"}"#).int_of("births").unwrap()
}

#[test]
fn birth_rates_actually_drive_births() {
    let none = births_after("[0,0,0,0]", 240);
    let many = births_after("[1,1,1,1]", 240);
    assert_eq!(none, 0, "peluang 0 tidak boleh melahirkan");
    assert!(many > 0, "peluang tinggi harus melahirkan");
}

#[test]
fn infant_mortality_raises_infant_deaths() {
    // infant_mortality 0,5 pada usia 0: bayi sangat sering meninggal; 0: jarang
    let run = |infant: &str| {
        let mut a = api(&format!("i{}", infant.len()));
        let cfg = format!(r#"{{"op":"create","seed":4,"config":{{"population":60,"lifecycle":true,"year_days":30,"demography":{{"birth_rates":[1,1,1,1],"infant_mortality":{infant}}}}}}}"#);
        ok(&mut a, &cfg);
        ok(&mut a, &format!(r#"{{"op":"step","hours":{}}}"#, 300 * 24));
        let w = ok(&mut a, r#"{"op":"export"}"#);
        let Some(Value::Obj(npcs)) = w.get("npcs") else { panic!() };
        // lahir di dalam simulasi (born >= 0): hitung yang sudah meninggal sebelum usia 1 tahun
        let born: Vec<&Value> = npcs.values().filter(|n| n.int_of("born").unwrap() >= 0).collect();
        let dead_babies = born.iter().filter(|n| n.get("alive") == Some(&Value::Bool(false)) && n.int_of("age").unwrap() == 0).count();
        (born.len() as i64, dead_babies as i64)
    };
    let (b0, d0) = run("0");
    let (b1, d1) = run("0.5");
    assert!(b0 > 5 && b1 > 5, "lahir {b0} / {b1}");
    assert!(d1 as f64 / b1 as f64 > d0 as f64 / b0 as f64 + 0.1, "bayi meninggal: {d1}/{b1} dengan 0,5 vs {d0}/{b0} dengan 0");
}

#[test]
fn birth_min_money_gates_births() {
    let run = |money: i64| {
        let mut a = api(&format!("m{money}"));
        let cfg = format!(r#"{{"op":"create","seed":4,"config":{{"population":60,"lifecycle":true,"year_days":30,"demography":{{"birth_rates":[1,1,1,1],"birth_min_money":{money}}}}}}}"#);
        ok(&mut a, &cfg);
        ok(&mut a, &format!(r#"{{"op":"step","hours":{}}}"#, 240 * 24));
        ok(&mut a, r#"{"op":"population"}"#).int_of("births").unwrap()
    };
    assert_eq!(run(100_000), 0, "syarat uang mustahil terpenuhi: tanpa kelahiran");
    assert!(run(0) >= run(80), "tanpa syarat ekonomi tidak boleh lebih sedikit");
    let mut a = api("mv");
    assert!(err(&mut a, r#"{"op":"create","config":{"demography":{"birth_min_money":-5}}}"#).contains("birth_min_money"));
}

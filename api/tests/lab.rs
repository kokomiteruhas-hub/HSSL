//! Op antarmuka Lab (Tahap 7). Jalankan: cargo test --release --offline --test lab
use hsl_api::Api;
use hsl_shared::Value;

fn call(api: &mut Api, req: &str) -> Value { Value::parse(&api.call(req)).unwrap() }
fn ok(api: &mut Api, req: &str) -> Value {
    let r = call(api, req);
    assert_eq!(r.get("ok"), Some(&Value::Bool(true)), "{req} -> {}", r.to_string());
    r.get("result").cloned().unwrap()
}
fn world(seed: u64) -> Api {
    let mut api = Api::new(std::env::temp_dir().join(format!("hsl-lab-{seed}-{}", std::process::id())));
    ok(&mut api, &format!(r#"{{"op":"create","seed":{seed},"config":{{"population":50}}}}"#));
    ok(&mut api, r#"{"op":"step","hours":720}"#);
    api
}
fn arr(v: &Value, k: &str) -> Vec<Value> { match v.get(k) { Some(Value::Arr(a)) => a.clone(), _ => panic!("{k} bukan array") } }

#[test]
fn graph_is_consistent_with_bonds() {
    let mut api = world(3);
    let g = ok(&mut api, r#"{"op":"graph","id":1,"depth":2,"limit":15}"#);
    let nodes = arr(&g, "nodes");
    assert!(nodes.len() > 1 && nodes.len() <= 15, "jumlah simpul {}", nodes.len());
    let ids: Vec<i64> = nodes.iter().map(|n| n.int_of("id").unwrap()).collect();
    assert_eq!(nodes.iter().filter(|n| n.get("center") == Some(&Value::Bool(true))).count(), 1);
    let mut pairs = std::collections::BTreeSet::new();
    for e in arr(&g, "edges") {
        let (a, b) = (e.int_of("a").unwrap(), e.int_of("b").unwrap());
        assert!(a < b && ids.contains(&a) && ids.contains(&b), "sisi di luar simpul");
        assert!(pairs.insert((a, b)), "sisi ganda");
        // sisi harus berasal dari ikatan nyata
        let real = ok(&mut api, &format!(r#"{{"op":"relationships","id":{a}}}"#));
        let back = ok(&mut api, &format!(r#"{{"op":"relationships","id":{b}}}"#));
        let has = |v: &Value, to: i64| arr(&Value::obj([("x", v.clone())]), "x").iter().any(|r| r.int_of("to") == Some(to));
        assert!(has(&real, b) || has(&back, a), "sisi {a}-{b} tanpa ikatan");
    }
    // deterministik dan tidak mengubah dunia
    let again = ok(&mut api, r#"{"op":"graph","id":1,"depth":2,"limit":15}"#);
    assert_eq!(g.to_string(), again.to_string());
    assert_eq!(call(&mut api, r#"{"op":"graph","id":99999}"#).get("ok"), Some(&Value::Bool(false)));
}

#[test]
fn evaluate_reports_engine_criteria() {
    let mut api = world(1);
    let r = ok(&mut api, r#"{"op":"lab_evaluate"}"#);
    let ids: Vec<String> = arr(&r, "checks").iter().map(|c| c.str_of("id").unwrap().to_string()).collect();
    for id in ["N3", "N4", "N5", "L2", "L3", "L4", "M1"] { assert!(ids.contains(&id.to_string()), "{id} hilang"); }
    assert_eq!(r.int_of("failed"), Some(0));
}

#[test]
fn sdk_info_and_example_dialogue() {
    let mut api = world(1);
    let i = ok(&mut api, r#"{"op":"sdk_info"}"#);
    assert_eq!(i.str_of("abi_version"), Some("1.0"));
    assert_eq!(i.int_of("schema_version"), Some(hsl_shared::SCHEMA_VERSION as i64));
    let lib = ok(&mut api, r#"{"op":"dialogue_example"}"#);
    let req = Value::obj([("op", Value::Str("dialogue_import".into())), ("library", lib)]);
    ok(&mut api, &req.to_string());
}

fn fail(api: &mut Api, req: &str) -> String {
    let r = call(api, req);
    assert_eq!(r.get("ok"), Some(&Value::Bool(false)), "{req} seharusnya gagal");
    r.str_of("error").unwrap_or("").to_string()
}
fn state(api: &mut Api) -> String { ok(api, r#"{"op":"export"}"#).to_string() }

#[test]
fn sha256_matches_fips_vectors() {
    assert_eq!(hsl_api::lab::sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(hsl_api::lab::sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(hsl_api::lab::sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
}

#[test]
fn editor_creates_and_edits_with_validation() {
    let mut api = world(5);
    let before = state(&mut api);
    for bad in [
        r#"{"op":"npc_edit","id":1,"personality":{"openness":1.5}}"#,
        r#"{"op":"npc_edit","id":1,"personality":{"kebaikan":0.5}}"#,
        r#"{"op":"npc_edit","id":1,"values":{"honesty":0.5},"health":2}"#,
        r#"{"op":"npc_edit","id":1}"#,
        r#"{"op":"npc_edit","id":9999,"health":0.5}"#,
        r#"{"op":"npc_create","name":"X","age":10,"gender":"L","attracted_to":"P"}"#,
    ] { fail(&mut api, bad); }
    assert_eq!(before, state(&mut api), "permintaan ditolak tidak boleh mengubah dunia");
    ok(&mut api, r#"{"op":"npc_edit","id":1,"personality":{"extraversion":0.95},"values":{"honesty":0.1}}"#);
    let n = ok(&mut api, r#"{"op":"npc","id":1}"#);
    assert_eq!(n.get("mind").and_then(|m| m.get("personality")).and_then(|p| p.get("extraversion")), Some(&Value::Num(0.95)));
    let id = ok(&mut api, r#"{"op":"npc_create","name":"Warga Baru","age":30,"gender":"P","attracted_to":"L","money":120,"personality":{"agreeableness":0.9}}"#).int_of("id").unwrap();
    assert_eq!(id, 51);
    ok(&mut api, r#"{"op":"step","hours":240}"#);
    let integ = ok(&mut api, r#"{"op":"integrity"}"#);
    assert_eq!(integ.get("ok"), Some(&Value::Bool(true)), "{}", integ.to_string());
    assert_eq!(ok(&mut api, r#"{"op":"status"}"#).int_of("population"), Some(51));
}

#[test]
fn editor_is_deterministic() {
    let run = || {
        let mut api = world(8);
        ok(&mut api, r#"{"op":"npc_edit","id":2,"personality":{"neuroticism":0.9}}"#);
        ok(&mut api, r#"{"op":"npc_create","name":"Baru","age":25,"gender":"L","attracted_to":"P"}"#);
        ok(&mut api, r#"{"op":"step","hours":240}"#);
        state(&mut api)
    };
    assert_eq!(run(), run());
}

#[test]
fn seed_scenario_benchmark_do_not_touch_current_world() {
    let mut api = world(2);
    let before = state(&mut api);
    let c = ok(&mut api, r#"{"op":"seed_check","hours":72}"#);
    assert_eq!(c.get("identical"), Some(&Value::Bool(true)));
    let s = ok(&mut api, r#"{"op":"scenario_run","days":5,"seeds":2,"config":{"population":30,"employment_rate":0.3}}"#);
    assert_eq!(arr(&s, "rows").len(), 2);
    assert!(s.get("mean").is_some());
    assert!(fail(&mut api, r#"{"op":"scenario_run","config":{"populasi":30}}"#).contains("tidak dikenal"));
    assert!(fail(&mut api, r#"{"op":"scenario_run","days":180,"seeds":8,"config":{"population":1000}}"#).contains("terlalu besar"));
    let b = ok(&mut api, r#"{"op":"benchmark","population":40,"days":2}"#);
    assert!(b.int_of("save_bytes").unwrap() > 0 && b.int_of("population") == Some(40));
    assert_eq!(before, state(&mut api));
}

#[test]
fn slots_log_and_sdk_export() {
    let mut api = world(4);
    ok(&mut api, r#"{"op":"save","slot":"uji"}"#);
    let slots = ok(&mut api, r#"{"op":"slots"}"#);
    assert!(arr(&Value::obj([("x", slots)]), "x").iter().any(|r| r.str_of("slot") == Some("uji")));
    ok(&mut api, r#"{"op":"slot_delete","slot":"uji"}"#);
    fail(&mut api, r#"{"op":"slot_delete","slot":"uji"}"#);
    fail(&mut api, r#"{"op":"slot_delete","slot":"../x"}"#);
    let log = ok(&mut api, r#"{"op":"api_log","limit":50}"#);
    let rows = arr(&Value::obj([("x", log)]), "x");
    assert!(rows.iter().any(|r| r.str_of("op") == Some("slot_delete") && r.get("ok") == Some(&Value::Bool(false))));
    assert!(!rows.iter().any(|r| r.str_of("op") == Some("api_log")));
    // ekspor SDK: nama sah, tak menimpa, hash manifes cocok dengan berkas
    fail(&mut api, r#"{"op":"sdk_export","name":"../buruk"}"#);
    let r = ok(&mut api, r#"{"op":"sdk_export","name":"paket-uji"}"#);
    let dir = std::path::PathBuf::from(r.str_of("dir").unwrap());
    fail(&mut api, r#"{"op":"sdk_export","name":"paket-uji"}"#);
    let m = Value::parse(&std::fs::read_to_string(dir.join("MANIFEST.json")).unwrap()).unwrap();
    assert_eq!(m.get("contains_gui"), Some(&Value::Bool(false)));
    for f in arr(&m, "files") {
        let bytes = std::fs::read(dir.join(f.str_of("path").unwrap())).unwrap();
        assert_eq!(f.str_of("sha256").unwrap(), hsl_api::lab::sha256_hex(&bytes));
    }
    assert!(dir.join("include/hsl.h").exists());
    // proyek Godot standar siap pakai; .gdextension menunjuk ke hsl_api (satu pustaka, tanpa kompilasi)
    for f in ["project.godot", "hsl.gdextension", "main.gd", "main.tscn", "README.md", "data/village.json", ".godot/extension_list.cfg"] { assert!(dir.join("godot_project").join(f).exists(), "godot_project/{f}"); }
    let ext = std::fs::read_to_string(dir.join("godot_project/hsl.gdextension")).unwrap();
    assert!(ext.contains("hsl_gdext_init") && ext.contains("res://bin/hsl_api.dll") && ext.contains("res://bin/libhsl_api.so") && !ext.contains("hsl_gdext.so"));
    assert!(!std::fs::read_to_string(dir.join("godot_project/project.godot")).unwrap().contains("C#"));
    assert!(m.get("warnings").is_some());
    // dengan pustaka ditemukan (HSL_LIB_DIR), hsl_api masuk lib/ dan godot_project/bin/
    let rel = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/release");
    let so = if cfg!(windows) { "hsl_api.dll" } else { "libhsl_api.so" };
    if rel.join(so).exists() {
        std::env::set_var("HSL_LIB_DIR", &rel);
        let r2 = ok(&mut api, r#"{"op":"sdk_export","name":"paket-uji2"}"#);
        std::env::remove_var("HSL_LIB_DIR");
        let d2 = std::path::PathBuf::from(r2.str_of("dir").unwrap());
        assert!(d2.join("lib").join(so).exists() && d2.join("godot_project/bin").join(so).exists());
        let m2 = Value::parse(&std::fs::read_to_string(d2.join("MANIFEST.json")).unwrap()).unwrap();
        assert!(arr(&m2, "files").iter().any(|f| f.str_of("path") == Some(&format!("godot_project/bin/{so}"))));
        assert_eq!(arr(&m2, "warnings").len(), 0);
    }
    let _ = std::fs::remove_dir_all(dir.parent().unwrap().parent().unwrap());
}

/// Penjaga regresi Tahap 8: optimasi performa tidak boleh mengubah hasil simulasi. Nilai ini direkam dari kode SEBELUM optimasi
/// (seed 7, 100 NPC, 20 hari) dan identik sesudahnya. Bila perilaku simulasi sengaja diubah, perbarui nilai ini dengan alasan di CHANGELOG.
#[test]
fn state_hash_is_unchanged_by_performance_work() {
    let mut cfg = hsl_sim::Config::standard(7, 100);
    cfg.population = 100;
    let mut w = hsl_sim::World::new(cfg).unwrap();
    w.step(20 * 24);
    assert_eq!(hsl_api::lab::sha256_hex(hsl_persistence::export(&w).to_string().as_bytes()), "cc44a71146f1b5b08c234e55bee8a9328cc27a77a38d392ef66f7c9917094945");
}

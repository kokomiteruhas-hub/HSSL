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

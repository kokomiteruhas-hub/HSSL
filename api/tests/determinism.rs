//! Determinisme lintas-platform (Tahap 9). Hash SHA-256 seluruh keadaan dunia direkam di Linux; tes yang sama dijalankan
//! di CI Windows (MSVC). Kecocokan berarti hasil identik bit-demi-bit antar-platform untuk skenario ini.
//! Mengubah perilaku simulasi dengan sengaja mengubah nilai di bawah; catat alasannya di CHANGELOG.
use hsl_api::{lab::sha256_hex, Api};
use hsl_shared::Value;

fn call(api: &mut Api, req: &str) -> Value {
    let r = Value::parse(&api.call(req)).unwrap();
    assert_eq!(r.get("ok"), Some(&Value::Bool(true)), "{req} -> {}", r.to_string());
    r.get("result").cloned().unwrap_or(Value::Null)
}
fn hash(api: &mut Api) -> String { sha256_hex(call(api, r#"{"op":"export"}"#).to_string().as_bytes()) }
fn api(tag: &str) -> Api { Api::new(std::env::temp_dir().join(format!("hsl-det-{tag}-{}", std::process::id()))) }

fn check(name: &str, got: String, want: &str) {
    println!("{name}: {got}");
    assert_eq!(got, want, "determinisme {name} berubah");
}

#[test]
fn society_lifecycle_and_politics() {
    let mut a = api("soc");
    call(&mut a, r#"{"op":"create","seed":11,"config":{"population":60,"lifecycle":true,"politics":true,"year_days":90}}"#);
    for _ in 0..2 { call(&mut a, &format!(r#"{{"op":"step","hours":{}}}"#, 24 * 200)); }
    check("masyarakat", hash(&mut a), "e3c3814db0021c0888f478b6ac717f1ae17b5adb9d9706587cd2a73bfeb43b62");
}

#[test]
fn player_and_approaches() {
    let mut a = api("pl");
    call(&mut a, r#"{"op":"create","seed":5,"config":{"population":50}}"#);
    call(&mut a, r#"{"op":"step","hours":252}"#);
    let p = call(&mut a, r#"{"op":"player_create","name":"Uji","age":27,"gender":"P","attracted_to":"L"}"#).int_of("id").unwrap();
    for h in 0..14 {
        call(&mut a, &format!(r#"{{"op":"step","hours":{}}}"#, 12 + h));
        let here = call(&mut a, &format!(r#"{{"op":"player","id":{p}}}"#));
        let loc = here.str_of("location").unwrap_or("taman").to_string();
        let npcs = call(&mut a, r#"{"op":"npcs"}"#);
        if let Value::Arr(l) = npcs {
            if let Some(t) = l.iter().find(|n| n.str_of("location") == Some(loc.as_str()) && n.get("alive") == Some(&Value::Bool(true))) {
                let id = t.int_of("id").unwrap();
                let _ = a.call(&format!(r#"{{"op":"player_act","id":{p},"action":"chat","target":{id}}}"#));
            }
        }
    }
    check("pemain", hash(&mut a), "8d2328ebe04cfefaeb3d095a71e69ade67a71eda5c2bfc80e1d7fbd9e17e8073");
}

#[test]
fn dialogue_log_and_edits() {
    let mut a = api("dl");
    call(&mut a, r#"{"op":"create","seed":3,"config":{"population":40}}"#);
    call(&mut a, r#"{"op":"step","hours":120}"#);
    let lib = call(&mut a, r#"{"op":"dialogue_example"}"#);
    call(&mut a, &Value::obj([("op", Value::Str("dialogue_import".into())), ("library", lib)]).to_string());
    for (s, l) in [(1, 2), (2, 3), (3, 1), (4, 5)] {
        let _ = a.call(&format!(r#"{{"op":"dialogue_say","library":"village","speaker":{s},"listener":{l}}}"#));
    }
    call(&mut a, r#"{"op":"npc_edit","id":3,"personality":{"neuroticism":0.9},"values":{"honesty":0.2}}"#);
    call(&mut a, r#"{"op":"step","hours":120}"#);
    check("dialog+editor", hash(&mut a), "1d416ba23c85a00aca6ec18438a5cc68f7d403d310484aa248a06f292d543bbd");
}

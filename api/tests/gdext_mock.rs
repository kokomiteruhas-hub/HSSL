//! Menguji GDExtension `HslSim` (api/src/gdext.rs) memakai anfitrion Godot palsu (core/shared/src/gdext_mock.rs).
//! Ini menguji logika lem dan pustaka, BUKAN Godot sungguhan; uji di Godot dilakukan oleh CI `gdext.yml`.
use hsl_shared::gdext_mock as host;
use hsl_shared::Value;

fn ok(s: &str) -> bool { s.contains("\"ok\":true") }

#[test]
fn hslsim_lewat_anfitrion_palsu() {
    unsafe {
        host::start(hsl_api::gdext::hsl_gdext_init, "/tmp/hsl_api.so").expect("init");
        assert!(host::has_class("HslSim"));
        assert_eq!(host::parent_of("HslSim").as_deref(), Some("RefCounted"));
        let mut names = host::method_names("HslSim");
        names.sort();
        assert_eq!(names, vec!["abi_version", "call_json", "set_save_root"]);

        let a = host::instantiate("HslSim");
        let b = host::instantiate("HslSim");
        // versi ABI lewat kedua jalur
        assert_eq!(host::call("HslSim", a, "abi_version", &[]).unwrap().as_deref(), Some("1.0"));
        assert_eq!(host::ptrcall("HslSim", a, "abi_version", &[]).as_deref(), Some("1.0"));
        // jumlah argumen salah -> galat panggilan, bukan crash
        assert_eq!(host::call("HslSim", a, "call_json", &[]).unwrap_err(), 4);
        assert_eq!(host::call("HslSim", a, "abi_version", &["x"]).unwrap_err(), 3);
        // set_save_root tidak mengembalikan nilai
        let d1 = std::env::temp_dir().join(format!("hsl_gdext_a_{}", std::process::id()));
        let d2 = std::env::temp_dir().join(format!("hsl_gdext_b_{}", std::process::id()));
        assert_eq!(host::call("HslSim", a, "set_save_root", &[d1.to_str().unwrap()]).unwrap(), None);
        host::ptrcall("HslSim", b, "set_save_root", &[d2.to_str().unwrap()]);
        let create = r#"{"op":"create","seed":7,"config":{"population":20}}"#;
        assert!(ok(&host::call("HslSim", a, "call_json", &[create]).unwrap().unwrap()));
        assert!(ok(&host::ptrcall("HslSim", b, "call_json", &[create]).unwrap()));
        let step = r#"{"op":"step","hours":48}"#;
        host::call("HslSim", a, "call_json", &[step]).unwrap();
        host::call("HslSim", b, "call_json", &[step]).unwrap();
        let ea = host::call("HslSim", a, "call_json", &[r#"{"op":"export"}"#]).unwrap().unwrap();
        let eb = host::call("HslSim", b, "call_json", &[r#"{"op":"export"}"#]).unwrap().unwrap();
        assert!(ok(&ea) && ea == eb, "dua instance dengan seed sama harus identik");
        // ke instance lain tidak bocor: langkah tambahan hanya di A
        host::call("HslSim", a, "call_json", &[step]).unwrap();
        let ea2 = host::call("HslSim", a, "call_json", &[r#"{"op":"export"}"#]).unwrap().unwrap();
        let eb2 = host::call("HslSim", b, "call_json", &[r#"{"op":"export"}"#]).unwrap().unwrap();
        assert!(ea2 != eb2, "dunia A dan B independen");
        // op tak dikenal, JSON rusak, UTF-8 non-ASCII, string kosong
        for bad in [r#"{"op":"tidak_ada"}"#, "bukan json", r#"{"op":"tidak_ada_é世🙂"}"#, ""] {
            let r = host::call("HslSim", a, "call_json", &[bad]).unwrap().unwrap();
            let v = Value::parse(&r).expect("respons harus JSON");
            assert_eq!(v.get("ok"), Some(&Value::Bool(false)), "{bad}: {r}");
        }
        // pemain dengan nama non-ASCII bolak-balik
        let pl = r#"{"op":"player_create","name":"Pemain é世","gender":"L","attracted_to":"P","age":25,"location":"taman"}"#;
        let r = host::call("HslSim", a, "call_json", &[pl]).unwrap().unwrap();
        assert!(ok(&r) && r.contains("Pemain é世"), "{r}");
        // instance tanpa save_root memakai bawaan dan tetap berfungsi (handle malas)
        let c = host::instantiate("HslSim");
        assert!(host::call("HslSim", c, "call_json", &[r#"{"op":"version"}"#]).unwrap().unwrap().contains("api_version"));
        host::free_object("HslSim", a);
        host::free_object("HslSim", b);
        host::free_object("HslSim", c);
        let _ = std::fs::remove_dir_all(d1);
        let _ = std::fs::remove_dir_all(d2);
    }
}

#[test]
fn sim_murni_tanpa_godot() {
    let mut s = hsl_api::gdext::Sim::new();
    assert!(s.call_json("{\"op\":\"version\"}").contains("api_version"));
    let mut t = hsl_api::gdext::Sim::new();
    t.set_save_root("saves-gdext-unit");
    assert!(t.call_json(r#"{"op":"tidak_ada"}"#).contains("\"ok\":false"));
}

//! Menguji `HslEngine` lewat anfitrion Godot palsu (core/shared/src/gdext_mock.rs) dengan pustaka engine nyata
//! yang dicari di folder yang sama (target/release). Engine yang pustakanya tidak ada harus mengembalikan galat "tidak disertakan".
use hsl_shared::gdext_mock as host;
use hsl_shared::Value;
use std::path::PathBuf;

fn release_dir() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/release") }
fn ok(s: &str) -> bool { s.contains("\"ok\":true") }

#[test]
fn hslengine_lewat_anfitrion_palsu() {
    // Folder uji: hanya engine moral dan events disalin (love dan npc sengaja tidak ada).
    let src = release_dir();
    let dir = std::env::temp_dir().join(format!("hsl_gdext_eng_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ext = if cfg!(windows) { "dll" } else { "so" };
    let pre = if cfg!(windows) { "" } else { "lib" };
    let mut copied = vec![];
    for n in ["moral", "events"] {
        let f = format!("{pre}hsl_{n}.{ext}");
        if std::fs::copy(src.join(&f), dir.join(&f)).is_ok() { copied.push(n); }
    }
    if copied.len() < 2 { eprintln!("PERINGATAN: pustaka engine belum dibangun (cargo build --release); uji dimuat dilewati"); }
    hsl_gdext_engines::set_dir(Some(dir.clone()));
    unsafe {
        host::start(hsl_gdext_engines::hsl_gdext_engines_init, dir.join("hsl_gdext_engines.so").to_str().unwrap()).expect("init");
        assert!(host::has_class("HslEngine"));
        assert_eq!(host::parent_of("HslEngine").as_deref(), Some("RefCounted"));
        let mut names = host::method_names("HslEngine");
        names.sort();
        assert_eq!(names, vec!["events", "love", "moral", "npc"]);
        let e = host::instantiate("HslEngine");
        // engine yang tidak disertakan -> galat JSON, bukan crash
        for n in ["love", "npc"] {
            let r = host::call("HslEngine", e, n, &[r#"{"op":"describe"}"#]).unwrap().unwrap();
            let v = Value::parse(&r).expect("JSON");
            assert_eq!(v.get("ok"), Some(&Value::Bool(false)), "{r}");
            assert!(r.contains(&format!("engine {n} tidak disertakan dalam paket ini")), "{r}");
        }
        assert_eq!(host::call("HslEngine", e, "love", &[]).unwrap_err(), 4);
        if copied.len() == 2 {
            let r = host::call("HslEngine", e, "moral", &[r#"{"op":"standard_norms"}"#]).unwrap().unwrap();
            assert!(ok(&r), "{r}");
            let r = host::ptrcall("HslEngine", e, "events", &[r#"{"op":"default_defs"}"#]).unwrap();
            assert!(ok(&r), "{r}");
            // masukan rusak dan UTF-8 non-ASCII -> galat JSON dari engine, bukan crash
            let r = host::call("HslEngine", e, "moral", &["rusak é世"]).unwrap().unwrap();
            assert_eq!(Value::parse(&r).unwrap().get("ok"), Some(&Value::Bool(false)), "{r}");
        }
        host::free_object("HslEngine", e);
    }
    let _ = std::fs::remove_dir_all(dir);
}

//! Ekspor engine mentah: paket hasil ekspor harus berdiri sendiri dan dapat dibangun.
use hsl_api::Api;
use hsl_shared::Value;
use std::path::PathBuf;

fn call(api: &mut Api, req: &str) -> Value { Value::parse(&api.call(req)).unwrap() }

#[test]
fn exported_raw_engines_build_standalone_and_manifest_is_honest() {
    let root = std::env::temp_dir().join(format!("hsl-engexp-{}", std::process::id()));
    let mut api = Api::new(root.clone());
    let r = call(&mut api, r#"{"op":"engine_export","name":"uji","engines":["moral","events"],"libraries":false}"#);
    assert_eq!(r.get("ok"), Some(&Value::Bool(true)), "{}", r.to_string());
    let dir = PathBuf::from(r.get("result").unwrap().str_of("dir").unwrap());
    // isi: hanya engine yang dipilih + shared; tidak ada engine lain, simulasi, atau GUI
    assert!(dir.join("source/moral_engine/src/lib.rs").exists() && dir.join("source/random_event_engine/src/default_events.json").exists());
    assert!(!dir.join("source/npc_engine").exists() && !dir.join("source/love_engine").exists());
    assert!(dir.join("docs/MORAL_ENGINE.md").exists() && !dir.join("docs/NPC_ENGINE.md").exists());
    assert!(dir.join("include/hsl.h").exists() && dir.join("README.txt").exists());
    // proyek Godot standar siap pakai + sumber jembatan; peringatan jujur karena pustaka tidak diekspor
    for f in ["project.godot", "hsl_engines.gdextension", "main.gd", "main.tscn", "README.md", ".godot/extension_list.cfg", "hss_narrative.gd", "data/narasi_contoh.json"] { assert!(dir.join("godot_project").join(f).exists(), "godot_project/{f}"); }
    assert!(dir.join("source/gdext_engines/src/lib.rs").exists() && dir.join("source/shared/src/gdext.rs").exists());
    assert!(!dir.join("godot_project/bin").exists(), "tanpa libraries tidak ada bin/");
    // manifest: ukuran dan SHA-256 cocok dengan berkas di disk
    let m = Value::parse(&std::fs::read_to_string(dir.join("MANIFEST.json")).unwrap()).unwrap();
    assert_eq!(m.get("contains_simulation"), Some(&Value::Bool(false)));
    let Some(Value::Arr(files)) = m.get("files") else { panic!() };
    for f in files {
        let b = std::fs::read(dir.join(f.str_of("path").unwrap())).unwrap();
        assert_eq!(f.int_of("bytes").unwrap() as usize, b.len());
        assert_eq!(f.str_of("sha256").unwrap(), hsl_api::lab::sha256_hex(&b), "{}", f.str_of("path").unwrap());
    }
    // proyek hasil ekspor dibangun mandiri (tanpa repositori, tanpa jaringan)
    let st = std::process::Command::new("cargo").args(["build", "--release", "--offline"]).current_dir(dir.join("source")).status().expect("cargo");
    assert!(st.success(), "proyek hasil ekspor gagal dibangun");
    let t = dir.join("source/target/release");
    let has = |n: &str| t.join(n).exists();
    let (m_lib, e_lib) = if cfg!(windows) { ("hsl_moral.dll", "hsl_events.dll") } else if cfg!(target_os = "macos") { ("libhsl_moral.dylib", "libhsl_events.dylib") } else { ("libhsl_moral.so", "libhsl_events.so") };
    assert!(has(m_lib) && has(e_lib), "pustaka engine tidak terbentuk");
    let bridge = if cfg!(windows) { "hsl_gdext_engines.dll" } else if cfg!(target_os = "macos") { "libhsl_gdext_engines.dylib" } else { "libhsl_gdext_engines.so" };
    assert!(has(bridge), "jembatan Godot tidak terbentuk dari source/");
    // dengan libraries=true dan HSL_LIB_DIR: pustaka engine terpilih + jembatan masuk lib/ dan godot_project/bin/; engine lain TIDAK
    let rel = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/release");
    if rel.join(m_lib).exists() && rel.join(bridge).exists() {
        std::env::set_var("HSL_LIB_DIR", &rel);
        let r2 = call(&mut api, r#"{"op":"engine_export","name":"uji-lib","engines":["moral"],"source":false}"#);
        assert_eq!(r2.get("ok"), Some(&Value::Bool(true)), "{}", r2.to_string());
        let d2 = PathBuf::from(r2.get("result").unwrap().str_of("dir").unwrap());
        for f in [m_lib, bridge] { assert!(d2.join("lib").join(f).exists() && d2.join("godot_project/bin").join(f).exists(), "{f}"); }
        assert!(!d2.join("lib").join(e_lib).exists() && !d2.join("godot_project/bin").join(e_lib).exists(), "engine tak dipilih tidak boleh ikut");
        let m2 = Value::parse(&std::fs::read_to_string(d2.join("MANIFEST.json")).unwrap()).unwrap();
        let Some(Value::Arr(fs2)) = m2.get("files") else { panic!() };
        assert!(fs2.iter().any(|f| f.str_of("path") == Some(&format!("godot_project/bin/{bridge}")) ), "manifest memuat berkas bin/");
        for f in fs2 { let b = std::fs::read(d2.join(f.str_of("path").unwrap())).unwrap(); assert_eq!(f.str_of("sha256").unwrap(), hsl_api::lab::sha256_hex(&b)); }
        std::env::remove_var("HSL_LIB_DIR");
    } else { eprintln!("PERINGATAN: pustaka belum dibangun; uji ekspor pustaka dilewati"); }
    // penolakan jelas
    let again = call(&mut api, r#"{"op":"engine_export","name":"uji","engines":["moral"]}"#);
    assert_eq!(again.get("ok"), Some(&Value::Bool(false)));
    for bad in [r#"{"op":"engine_export","name":"x1","engines":["ngawur"]}"#, r#"{"op":"engine_export","name":"x2","engines":[]}"#, r#"{"op":"engine_export","name":"../x","engines":"all"}"#, r#"{"op":"engine_export","name":"x3","source":false,"libraries":false}"#] {
        assert_eq!(call(&mut api, bad).get("ok"), Some(&Value::Bool(false)), "{bad}");
    }
    let _ = std::fs::remove_dir_all(root);
}

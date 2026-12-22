//! Kontrak API publik: satu pintu `permintaan JSON -> respons JSON`.
//! Dipakai oleh C ABI, CLI, server pengembangan, dan cangkang Tauri.
mod dialogue;
pub mod lab;
mod views;

use hsl_shared::{ffi, Json, Result, Value};
use hsl_sim::{integrity, Config, World};
use std::ffi::{c_char, CStr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct Api {
    pub world: Option<World>,
    save_root: PathBuf,
    running: bool,
    /// jam simulasi per detik nyata saat berjalan otomatis
    speed: u64,
    /// pustaka dialog yang diimpor game (bukan bagian simpanan dunia)
    libs: std::collections::BTreeMap<String, hsl_dialogue::Library>,
    /// log panggilan untuk debugging di Lab (maks. 300; op status/api_log tidak dicatat)
    log: std::collections::VecDeque<Value>,
    calls: u64,
}

impl Api {
    pub fn new(save_root: impl Into<PathBuf>) -> Self { Api { world: None, save_root: save_root.into(), running: false, speed: 12, libs: Default::default(), log: Default::default(), calls: 0 } }

    pub fn call(&mut self, request: &str) -> String {
        let start = std::time::Instant::now();
        let out = ffi::envelope(request, |v| self.dispatch(v));
        // catat ringkas untuk panel log (op dibaca dari permintaan kecil saja)
        let op = if request.len() < 8192 { Value::parse(request).ok().and_then(|v| v.str_of("op").map(str::to_string)) } else { Some("(besar)".into()) };
        if let Some(op) = op.filter(|o| o != "status" && o != "api_log") {
            self.calls += 1;
            let err = if out.contains("\"ok\":false") { Value::parse(&out).ok().and_then(|r| r.str_of("error").map(str::to_string)) } else { None };
            self.log.push_back(Value::obj([("n", self.calls.to_json()), ("op", Value::Str(op)), ("ok", Value::Bool(err.is_none())), ("ms", (start.elapsed().as_micros() as u64 / 1000).to_json()), ("error", err.to_json())]));
            while self.log.len() > 300 { self.log.pop_front(); }
        }
        out
    }

    /// Dipanggil host pada interval tetap. Waktu simulasi tidak bergantung pada rendering.
    pub fn advance(&mut self, elapsed_ms: u64, carry: &mut u64) {
        if !self.running { *carry = 0; return; }
        *carry += elapsed_ms * self.speed;
        let hours = (*carry / 1000).min(48);
        *carry %= 1000;
        if let Some(w) = &mut self.world { w.step(hours); }
    }

    fn world(&mut self) -> Result<&mut World> { self.world.as_mut().ok_or_else(|| "belum ada dunia; panggil op 'create'".into()) }

    fn slot(&self, v: &Value) -> Result<PathBuf> {
        let s: String = v.req("slot")?;
        if s.is_empty() || s.len() > 40 || !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { return Err("nama slot hanya huruf, angka, - dan _".into()); }
        Ok(self.save_root.join(s))
    }

    fn status(&self) -> Value {
        let mut v = Value::obj([("loaded", Value::Bool(self.world.is_some())), ("running", Value::Bool(self.running)), ("speed", self.speed.to_json())]);
        if let Some(w) = &self.world {
            for (k, x) in [("tick", w.tick.to_json()), ("day", w.day().to_json()), ("hour", w.hour().to_json()), ("population", w.npcs.len().to_json()), ("seed", w.config.seed.to_json())] { v.set(k, x); }
        }
        v
    }

    fn dispatch(&mut self, v: &Value) -> Result<Value> {
        let op: String = v.req("op")?;
        match op.as_str() {
            "status" => Ok(self.status()),
            "version" => Ok(Value::obj([
                ("api_version", Value::Str(hsl_shared::API_VERSION.into())),
                ("schema_version", hsl_shared::SCHEMA_VERSION.to_json()),
                ("package", Value::Str(env!("CARGO_PKG_VERSION").into())),
            ])),
            "create" => {
                let mut cfg = Config::standard(v.int_of("seed").unwrap_or(1) as u64, 100);
                if let Some(Value::Obj(given)) = v.get("config") {
                    let mut base = cfg.to_json();
                    for (k, x) in given {
                        if base.get(k).is_none() && k != "demography" { return Err(format!("field konfigurasi tidak dikenal: {k}")); }
                        base.set(k, x.clone());
                    }
                    cfg = Config::from_json(&base)?;
                }
                self.world = Some(World::new(cfg)?);
                self.running = false;
                Ok(self.status())
            }
            "reset" => {
                let cfg = self.world()?.config.clone();
                self.world = Some(World::new(cfg)?);
                self.running = false;
                Ok(self.status())
            }
            "step" => {
                let hours: u64 = v.req("hours")?;
                if hours > 24 * 366 { return Err("maksimum 366 hari per panggilan".into()); }
                self.world()?.step(hours);
                Ok(self.status())
            }
            "run" => {
                self.world()?;
                self.speed = v.int_of("speed").unwrap_or(12).clamp(1, 240) as u64;
                self.running = true;
                Ok(self.status())
            }
            "pause" => { self.running = false; Ok(self.status()) }
            "save" => {
                let dir = self.slot(v)?;
                let s = hsl_persistence::save(self.world()?, &dir)?;
                Ok(Value::obj([("written", s.written.to_json()), ("unchanged", s.unchanged.to_json()), ("removed", s.removed.to_json())]))
            }
            "load" => {
                self.world = Some(hsl_persistence::load(&self.slot(v)?)?);
                self.running = false;
                Ok(self.status())
            }
            "export" => Ok(hsl_persistence::export(self.world()?)),
            "import" => {
                self.world = Some(hsl_persistence::import(v.req("world")?)?);
                self.running = false;
                Ok(self.status())
            }
            "integrity" => Ok(integrity::check(self.world()?).to_json()),
            "default_config" => {
                let mut c = Config::standard(1, 100).to_json();
                c.set("demography", hsl_sim::demography::Demography::standard().to_json());
                Ok(c)
            }
            "demography_presets" => Ok(Value::Arr(hsl_sim::demography::PRESETS.iter().map(|n| {
                let d = hsl_sim::demography::Demography::preset(n).expect("preset");
                let mut o = d.to_json();
                o.set("life_expectancy_health_1", d.life_expectancy(1.0, 360).to_json());
                o
            }).collect())),
            "dialogue_example" | "graph" | "lab_evaluate" | "sdk_info" | "engine_export" => self.lab(&op, v),
            "slots" | "slot_delete" | "npc_create" | "npc_edit" | "seed_check" | "scenario_run" | "benchmark" | "api_log" | "sdk_export" => self.lab2(&op, v),
            o if o.starts_with("dialogue_") => self.dialogue(o, v),
            _ => views::view(self.world()?, &op, v),
        }
    }
}

/// Host siap pakai: `Api` bersama plus thread jam simulasi.
pub fn start_host(save_root: impl Into<PathBuf>) -> Arc<Mutex<Api>> {
    let api = Arc::new(Mutex::new(Api::new(save_root)));
    let clock = api.clone();
    std::thread::spawn(move || {
        let mut carry = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            clock.lock().unwrap_or_else(|p| p.into_inner()).advance(100, &mut carry);
        }
    });
    api
}

// ---- C ABI ----

pub mod gdext;

pub struct HslHandle(Mutex<Api>);

/// # Safety
/// `save_root` boleh NULL (memakai "saves") atau string C UTF-8 yang valid.
#[no_mangle]
pub unsafe extern "C" fn hsl_create(save_root: *const c_char) -> *mut HslHandle {
    let root = if save_root.is_null() { "saves" } else { CStr::from_ptr(save_root).to_str().unwrap_or("saves") };
    Box::into_raw(Box::new(HslHandle(Mutex::new(Api::new(root)))))
}

/// # Safety
/// `h` harus dari `hsl_create`; `request` string C valid. Bebaskan hasil dengan `hsl_free_string`.
#[no_mangle]
pub unsafe extern "C" fn hsl_call(h: *mut HslHandle, request: *const c_char) -> *mut c_char {
    let Some(h) = h.as_ref() else { return ffi::into_c(r#"{"ok":false,"error":"handle NULL"}"#.into()) };
    let mut api = h.0.lock().unwrap_or_else(|p| p.into_inner());
    ffi::into_c(api.call(ffi::read_cstr(request)))
}

/// # Safety
/// `p` harus berasal dari `hsl_call`.
#[no_mangle]
pub unsafe extern "C" fn hsl_free_string(p: *mut c_char) { ffi::free(p) }

/// # Safety
/// `h` harus dari `hsl_create` dan tidak dipakai lagi setelahnya.
#[no_mangle]
pub unsafe extern "C" fn hsl_destroy(h: *mut HslHandle) {
    if !h.is_null() { drop(Box::from_raw(h)); }
}

/// Versi kontrak C ABI sebagai string statis (tidak perlu dibebaskan), mis. "1.0".
/// Host sebaiknya memeriksanya sebelum memakai fungsi lain.
#[no_mangle]
pub extern "C" fn hsl_abi_version() -> *const c_char {
    concat!("1.0", "\0").as_ptr() as *const c_char
}

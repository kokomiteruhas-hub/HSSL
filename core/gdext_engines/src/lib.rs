//! GDExtension "engine mentah" untuk Godot 4.4+ standar. Kelas `HslEngine` (turunan `RefCounted`, tanpa status):
//!   npc(request: String) -> String     // hsl_npc_call
//!   love(request: String) -> String    // hsl_love_call
//!   moral(request: String) -> String   // hsl_moral_call
//!   events(request: String) -> String  // hsl_events_call
//! Pustaka ini TIDAK menautkan engine apa pun. Engine dimuat saat dipakai dari pustaka `hsl_<engine>` yang ada di folder yang
//! sama dengan pustaka ini; hasil `*_call` dibebaskan dengan `*_free` pasangannya dari pustaka yang sama. Engine yang tidak
//! diekspor ke paket (berkasnya tidak ada) mengembalikan `{"ok":false,"error":"engine <nama> tidak disertakan dalam paket ini"}`.
//! Engine bersifat stateless: status (mind, bond, state event) disimpan dan dikirim ulang oleh pemanggil.
use hsl_shared::gdext::{self, ctx, register_class, register_method, GetProcAddress, Initialization, MethodImpl};
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::PathBuf;
use std::sync::OnceLock;

pub mod loader;

pub const ENGINES: [&str; 4] = ["npc", "love", "moral", "events"];
const ERR_PANIC: &str = r#"{"ok":false,"error":"kesalahan internal (panic)"}"#;

type CallFn = unsafe extern "C" fn(*const c_char) -> *mut c_char;
type FreeFn = unsafe extern "C" fn(*mut c_char);

struct Engine { call: CallFn, free: FreeFn }
static LOADED: [OnceLock<Option<Engine>>; 4] = [OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new()];
static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();

fn json_error(msg: &str) -> String {
    let esc: String = msg.chars().flat_map(|c| match c { '"' => vec!['\\', '"'], '\\' => vec!['\\', '\\'], '\n' => vec![' '], c => vec![c] }).collect();
    format!("{{\"ok\":false,\"error\":\"{esc}\"}}")
}

/// Folder tempat mencari pustaka engine: folder berkas pustaka ini (dari sistem operasi, cadangan: Godot), kecuali `set_dir` dipakai.
pub fn set_dir(dir: Option<PathBuf>) { let _ = DIR.set(dir); }

fn engine_dir() -> Option<PathBuf> {
    DIR.get_or_init(|| {
        if let Some(d) = loader::own_dir() { return Some(d); }
        let p = gdext::library_path()?;
        // Godot memberi jalur `res://...` atau jalur absolut; ubah `res://` memakai jalur proyek tidak mungkin di sini,
        // jadi hanya jalur absolut yang dipakai; selain itu serahkan pada pencarian bawaan sistem.
        let pb = PathBuf::from(p);
        if pb.is_absolute() { pb.parent().map(|d| d.to_path_buf()) } else { None }
    }).clone()
}

fn load(idx: usize) -> Option<&'static Engine> {
    LOADED[idx].get_or_init(|| {
        let name = ENGINES[idx];
        let file = loader::file_name(&format!("hsl_{name}"));
        let path = match engine_dir() { Some(d) => d.join(&file), None => PathBuf::from(&file) };
        let lib = loader::open(&path)?;
        let call = loader::symbol(lib, &format!("hsl_{name}_call"))?;
        let free = loader::symbol(lib, &format!("hsl_{name}_free"))?;
        Some(Engine { call: unsafe { std::mem::transmute::<*const c_void, CallFn>(call) }, free: unsafe { std::mem::transmute::<*const c_void, FreeFn>(free) } })
    }).as_ref()
}

/// Memanggil satu engine. Murni (tanpa Godot) agar dapat diuji.
pub fn call_engine(idx: usize, request: &str) -> String {
    let Some(e) = load(idx) else { return json_error(&format!("engine {} tidak disertakan dalam paket ini", ENGINES[idx])) };
    let req = CString::new(request.replace('\0', "")).unwrap_or_default();
    unsafe {
        let res = (e.call)(req.as_ptr());
        if res.is_null() { return json_error(&format!("hsl_{}_call mengembalikan NULL", ENGINES[idx])); }
        let text = CStr::from_ptr(res).to_string_lossy().into_owned();
        (e.free)(res);
        text
    }
}

fn make_state() -> *mut c_void { Box::into_raw(Box::new(0u8)) as *mut c_void }
unsafe fn drop_state(p: *mut c_void) { drop(Box::from_raw(p as *mut u8)); }
unsafe fn m_engine(_inst: *mut c_void, idx: usize, arg: Option<String>) -> Option<String> { Some(call_engine(idx, &arg.unwrap_or_default())) }

unsafe extern "C" fn initialize(_ud: *mut c_void, level: i32) {
    let _ = std::panic::catch_unwind(|| {
        if level != gdext::INIT_SCENE { return; }
        let Some(c) = ctx() else { return };
        let k = register_class(c, "HslEngine", "RefCounted", make_state, drop_state);
        for (i, n) in ENGINES.iter().enumerate() {
            register_method(c, k, n, MethodImpl { f: m_engine, user: i, has_arg: true, fallback_error: ERR_PANIC }, true);
        }
    });
}

/// Titik masuk GDExtension (`entry_symbol = "hsl_gdext_engines_init"`).
///
/// # Safety
/// Dipanggil oleh Godot dengan argumen yang valid.
#[no_mangle]
pub unsafe extern "C" fn hsl_gdext_engines_init(gpa: Option<GetProcAddress>, lib: *mut c_void, init: *mut Initialization) -> u8 {
    gdext::init(gpa, lib, init, initialize)
}

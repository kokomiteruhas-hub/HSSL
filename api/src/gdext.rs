//! GDExtension HSS untuk Godot 4.4+ standar (GDScript murni, tanpa .NET, tanpa kompilasi oleh pengguna).
//! Port dari `adapters/godot/gdextension/hsl_gdext.c` ke Rust: titik masuk `hsl_gdext_init` diekspor dari pustaka yang SAMA
//! (`hsl_api.dll` / `libhsl_api.so`), sehingga hanya ada satu pustaka. Kelas `HslSim` (turunan `RefCounted`):
//!   call_json(request: String) -> String   // satu operasi API JSON (documentation/API.md)
//!   abi_version() -> String                // "1.0"
//!   set_save_root(path: String)            // sebelum panggilan pertama
//! Handle dibuat malas pada `call_json` pertama; dua instance = dua dunia independen.
use crate::{hsl_abi_version, hsl_call, hsl_create, hsl_destroy, hsl_free_string, HslHandle};
use hsl_shared::gdext::{self, ctx, register_class, register_method, GetProcAddress, Initialization, MethodImpl};
use std::ffi::{c_void, CStr, CString};

const ERR_NULL: &str = r#"{"ok":false,"error":"hsl_call mengembalikan NULL"}"#;
const ERR_PANIC: &str = r#"{"ok":false,"error":"kesalahan internal (panic)"}"#;

/// Status satu instance `HslSim`.
pub struct Sim { handle: *mut HslHandle, root: Option<CString> }

impl Sim {
    pub fn new() -> Sim { Sim { handle: std::ptr::null_mut(), root: None } }
    pub fn set_save_root(&mut self, root: &str) { self.root = CString::new(root.replace('\0', "")).ok(); }
    /// Meneruskan ke `hsl_call`. Handle dibuat pada panggilan pertama (dengan `save_root` yang sudah diatur).
    pub fn call_json(&mut self, request: &str) -> String {
        unsafe {
            if self.handle.is_null() { self.handle = hsl_create(self.root.as_ref().map_or(std::ptr::null(), |r| r.as_ptr())); }
            let req = CString::new(request.replace('\0', "")).unwrap_or_default();
            let res = hsl_call(self.handle, req.as_ptr());
            if res.is_null() { return ERR_NULL.to_string(); }
            let text = CStr::from_ptr(res).to_string_lossy().into_owned();
            hsl_free_string(res);
            text
        }
    }
}
impl Default for Sim { fn default() -> Self { Self::new() } }
impl Drop for Sim { fn drop(&mut self) { if !self.handle.is_null() { unsafe { hsl_destroy(self.handle) }; self.handle = std::ptr::null_mut(); } } }

fn make_state() -> *mut c_void { Box::into_raw(Box::new(Sim::new())) as *mut c_void }
unsafe fn drop_state(p: *mut c_void) { drop(Box::from_raw(p as *mut Sim)); }

unsafe fn m_call_json(inst: *mut c_void, _u: usize, arg: Option<String>) -> Option<String> {
    let sim = (inst as *mut Sim).as_mut()?;
    Some(sim.call_json(&arg.unwrap_or_default()))
}
unsafe fn m_abi(_inst: *mut c_void, _u: usize, _arg: Option<String>) -> Option<String> {
    Some(CStr::from_ptr(hsl_abi_version()).to_string_lossy().into_owned())
}
unsafe fn m_root(inst: *mut c_void, _u: usize, arg: Option<String>) -> Option<String> {
    if let Some(sim) = (inst as *mut Sim).as_mut() { sim.set_save_root(&arg.unwrap_or_default()); }
    None
}

unsafe extern "C" fn initialize(_ud: *mut c_void, level: i32) {
    let _ = std::panic::catch_unwind(|| {
        if level != gdext::INIT_SCENE { return; }
        let Some(c) = ctx() else { return };
        let k = register_class(c, "HslSim", "RefCounted", make_state, drop_state);
        register_method(c, k, "call_json", MethodImpl { f: m_call_json, user: 0, has_arg: true, fallback_error: ERR_PANIC }, true);
        register_method(c, k, "abi_version", MethodImpl { f: m_abi, user: 0, has_arg: false, fallback_error: ERR_PANIC }, true);
        register_method(c, k, "set_save_root", MethodImpl { f: m_root, user: 0, has_arg: true, fallback_error: ERR_PANIC }, false);
    });
}

/// Titik masuk GDExtension (`entry_symbol = "hsl_gdext_init"` pada `hsl.gdextension`).
///
/// # Safety
/// Dipanggil oleh Godot dengan argumen yang valid.
#[no_mangle]
pub unsafe extern "C" fn hsl_gdext_init(gpa: Option<GetProcAddress>, lib: *mut c_void, init: *mut Initialization) -> u8 {
    gdext::init(gpa, lib, init, initialize)
}

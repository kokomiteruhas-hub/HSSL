//! Pemuat pustaka dinamis tanpa crate eksternal: `LoadLibraryW`/`GetProcAddress` (Windows), `dlopen`/`dlsym` (Unix).
use std::ffi::{c_void, CString};
use std::path::Path;

/// Nama berkas pustaka dinamis untuk platform ini, mis. `hsl_npc` -> `hsl_npc.dll` / `libhsl_npc.so`.
pub fn file_name(base: &str) -> String {
    if cfg!(windows) { format!("{base}.dll") } else if cfg!(target_os = "macos") { format!("lib{base}.dylib") } else { format!("lib{base}.so") }
}

#[cfg(windows)]
mod sys {
    use std::ffi::{c_char, c_void};
    #[link(name = "kernel32")]
    extern "system" {
        pub fn LoadLibraryW(name: *const u16) -> *mut c_void;
        pub fn GetProcAddress(h: *mut c_void, name: *const c_char) -> *const c_void;
        pub fn GetModuleHandleExW(flags: u32, addr: *const c_void, out: *mut *mut c_void) -> i32;
        pub fn GetModuleFileNameW(h: *mut c_void, buf: *mut u16, size: u32) -> u32;
    }
}
#[cfg(unix)]
mod sys {
    use std::ffi::{c_char, c_int, c_void};
    #[repr(C)]
    pub struct DlInfo { pub fname: *const c_char, pub fbase: *mut c_void, pub sname: *const c_char, pub saddr: *mut c_void }
    extern "C" {
        pub fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
        pub fn dlsym(h: *mut c_void, name: *const c_char) -> *const c_void;
        pub fn dladdr(addr: *const c_void, info: *mut DlInfo) -> c_int;
    }
}

/// Membuka pustaka (tidak pernah ditutup: hidup selama proses). None bila berkas tidak ada atau gagal dimuat.
pub fn open(path: &Path) -> Option<*mut c_void> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let w: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let h = unsafe { sys::LoadLibraryW(w.as_ptr()) };
        if h.is_null() { None } else { Some(h) }
    }
    #[cfg(unix)]
    {
        let c = CString::new(path.to_str()?).ok()?;
        let h = unsafe { sys::dlopen(c.as_ptr(), 2 /* RTLD_NOW */) };
        if h.is_null() { None } else { Some(h) }
    }
}

pub fn symbol(lib: *mut c_void, name: &str) -> Option<*const c_void> {
    let c = CString::new(name).ok()?;
    #[cfg(windows)]
    let p = unsafe { sys::GetProcAddress(lib, c.as_ptr()) };
    #[cfg(unix)]
    let p = unsafe { sys::dlsym(lib, c.as_ptr()) };
    if p.is_null() { None } else { Some(p) }
}

/// Folder berkas pustaka ini sendiri (tempat `hsl_<engine>` dicari), ditentukan dari alamat kode sendiri lewat sistem operasi
/// (tidak bergantung pada Godot).
pub fn own_dir() -> Option<std::path::PathBuf> {
    let addr = own_dir as *const c_void;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let mut h: *mut c_void = std::ptr::null_mut();
        unsafe {
            if sys::GetModuleHandleExW(0x4 | 0x2, addr, &mut h) == 0 { return None; }
            let mut buf = vec![0u16; 4096];
            let n = sys::GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) as usize;
            if n == 0 || n >= buf.len() { return None; }
            std::path::PathBuf::from(std::ffi::OsString::from_wide(&buf[..n])).parent().map(|p| p.to_path_buf())
        }
    }
    #[cfg(unix)]
    {
        let mut info = sys::DlInfo { fname: std::ptr::null(), fbase: std::ptr::null_mut(), sname: std::ptr::null(), saddr: std::ptr::null_mut() };
        unsafe {
            if sys::dladdr(addr, &mut info) == 0 || info.fname.is_null() { return None; }
            let p = std::path::PathBuf::from(std::ffi::CStr::from_ptr(info.fname).to_str().ok()?);
            let p = if p.is_absolute() { p } else { std::fs::canonicalize(p).ok()? };
            p.parent().map(|d| d.to_path_buf())
        }
    }
}

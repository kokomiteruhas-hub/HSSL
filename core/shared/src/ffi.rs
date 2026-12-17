//! Pembungkus C ABI: setiap library mengekspor `<nama>_call(json) -> json` dan `<nama>_free`.
use crate::{Result, Value, API_VERSION};
use std::ffi::{c_char, CStr, CString};

/// Amplop respons standar. Panic ditangkap agar tidak melintasi batas C.
pub fn envelope(request: &str, f: impl FnOnce(&Value) -> Result<Value>) -> String {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Value::parse(request).and_then(|v| f(&v))
    }))
    .unwrap_or_else(|_| Err("kesalahan internal (panic)".into()));
    let (ok, key, val) = match result {
        Ok(v) => (true, "result", v),
        Err(e) => (false, "error", Value::Str(e)),
    };
    Value::obj([("ok", Value::Bool(ok)), (key, val), ("api_version", Value::Str(API_VERSION.into()))]).to_string()
}

/// # Safety
/// `request` harus NULL atau string C ber-terminator NUL yang valid.
pub unsafe fn read_cstr<'a>(request: *const c_char) -> &'a str {
    if request.is_null() { return ""; }
    CStr::from_ptr(request).to_str().unwrap_or("")
}

pub fn into_c(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

/// # Safety
/// `p` harus berasal dari `into_c` dan belum dibebaskan.
pub unsafe fn free(p: *mut c_char) {
    if !p.is_null() { drop(CString::from_raw(p)); }
}

/// Ekspor engine stateless: state dikirim dan dikembalikan sebagai JSON oleh pemanggil.
#[macro_export]
macro_rules! export_engine {
    ($call:ident, $free:ident, $dispatch:path) => {
        /// # Safety
        /// `request` harus string C yang valid. Bebaskan hasil dengan fungsi `_free` pasangannya.
        #[no_mangle]
        pub unsafe extern "C" fn $call(request: *const ::std::ffi::c_char) -> *mut ::std::ffi::c_char {
            $crate::ffi::into_c($crate::ffi::envelope($crate::ffi::read_cstr(request), $dispatch))
        }
        /// # Safety
        /// Pointer harus berasal dari fungsi `_call` pasangannya.
        #[no_mangle]
        pub unsafe extern "C" fn $free(p: *mut ::std::ffi::c_char) {
            $crate::ffi::free(p)
        }
    };
}

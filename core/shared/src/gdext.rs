//! Lem GDExtension minimal untuk Godot 4.4+ (tanpa crate eksternal, tanpa godot-cpp).
//!
//! Hanya memuat deklarasi `#[repr(C)]` yang dibutuhkan (disalin dari `gdextension_interface.h` Godot 4.4.1) dan
//! pembantu untuk mendaftarkan kelas turunan `RefCounted` yang metodenya menerima/mengembalikan satu `String`.
//! Semua fungsi Godot diambil lewat `get_proc_address` berdasarkan nama, sehingga tidak terikat versi tertentu.
//! Aturan: panik tidak pernah melintasi batas FFI (setiap titik masuk dibungkus `catch_unwind`).
use std::ffi::{c_char, c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::OnceLock;

pub const VT_STRING: i32 = 4; // GDEXTENSION_VARIANT_TYPE_STRING
pub const INIT_SCENE: i32 = 2; // GDEXTENSION_INITIALIZATION_SCENE
pub const CALL_OK: i32 = 0;
pub const CALL_ERR_TOO_MANY: i32 = 3;
pub const CALL_ERR_TOO_FEW: i32 = 4;
pub const METHOD_FLAGS_DEFAULT: u32 = 1;

/// String/StringName/Variant Godot bersifat buram. Di 64-bit Godot 4.x String dan StringName = 8 byte, Variant = 24 byte;
/// kita sisakan 32 byte (rata 8) agar aman untuk semuanya.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Opaque(pub [u64; 4]);
impl Opaque { pub const ZERO: Opaque = Opaque([0; 4]); }

#[repr(C)]
pub struct CallError { pub error: i32, pub argument: i32, pub expected: i32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyInfo {
    pub vtype: i32, pub name: *mut c_void, pub class_name: *mut c_void, pub hint: u32, pub hint_string: *mut c_void, pub usage: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassCreationInfo4 {
    pub is_virtual: u8, pub is_abstract: u8, pub is_exposed: u8, pub is_runtime: u8,
    pub icon_path: *const c_void, pub set_func: *const c_void, pub get_func: *const c_void,
    pub get_property_list_func: *const c_void, pub free_property_list_func: *const c_void,
    pub property_can_revert_func: *const c_void, pub property_get_revert_func: *const c_void,
    pub validate_property_func: *const c_void, pub notification_func: *const c_void, pub to_string_func: *const c_void,
    pub reference_func: *const c_void, pub unreference_func: *const c_void,
    pub create_instance_func: Option<unsafe extern "C" fn(*mut c_void, u8) -> *mut c_void>,
    pub free_instance_func: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    pub recreate_instance_func: *const c_void, pub get_virtual_func: *const c_void,
    pub get_virtual_call_data_func: *const c_void, pub call_virtual_with_data_func: *const c_void,
    pub class_userdata: *mut c_void,
}

pub type MethodCall = unsafe extern "C" fn(*mut c_void, *mut c_void, *const *const c_void, i64, *mut c_void, *mut CallError);
pub type MethodPtrCall = unsafe extern "C" fn(*mut c_void, *mut c_void, *const *const c_void, *mut c_void);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassMethodInfo {
    pub name: *mut c_void, pub method_userdata: *mut c_void,
    pub call_func: Option<MethodCall>, pub ptrcall_func: Option<MethodPtrCall>,
    pub method_flags: u32, pub has_return_value: u8,
    pub return_value_info: *mut PropertyInfo, pub return_value_metadata: i32,
    pub argument_count: u32, pub arguments_info: *mut PropertyInfo, pub arguments_metadata: *mut i32,
    pub default_argument_count: u32, pub default_arguments: *mut c_void,
}

#[repr(C)]
pub struct Initialization {
    pub minimum_initialization_level: i32, pub userdata: *mut c_void,
    pub initialize: Option<unsafe extern "C" fn(*mut c_void, i32)>,
    pub deinitialize: Option<unsafe extern "C" fn(*mut c_void, i32)>,
}

pub type GetProcAddress = unsafe extern "C" fn(*const c_char) -> *const c_void;
type SnNew = unsafe extern "C" fn(*mut Opaque, *const c_char, u8);
type StrNew = unsafe extern "C" fn(*mut Opaque, *const c_char);
type StrUtf8 = unsafe extern "C" fn(*const c_void, *mut c_char, i64) -> i64;
type Construct = unsafe extern "C" fn(*const c_void) -> *mut c_void;
type SetInstance = unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void);
type VarFromType = unsafe extern "C" fn(*mut c_void, *mut c_void);
type TypeFromVar = unsafe extern "C" fn(*mut c_void, *mut c_void);
type PtrDtor = unsafe extern "C" fn(*mut c_void);
type RegClass = unsafe extern "C" fn(*mut c_void, *const c_void, *const c_void, *const ClassCreationInfo4);
type RegMethod = unsafe extern "C" fn(*mut c_void, *const c_void, *const ClassMethodInfo);
type GetLibPath = unsafe extern "C" fn(*mut c_void, *mut Opaque);

/// Fungsi Godot yang sudah diambil. Diisi sekali oleh `init`.
pub struct Ctx {
    lib: *mut c_void,
    sn_new: SnNew, str_new: StrNew, str_utf8: StrUtf8, construct: Construct, set_instance: SetInstance,
    str_to_variant: VarFromType, variant_to_str: TypeFromVar, str_destroy: PtrDtor,
    reg_class: RegClass, reg_method: RegMethod, get_lib_path: Option<GetLibPath>,
}
unsafe impl Send for Ctx {}
unsafe impl Sync for Ctx {}

static CTX: OnceLock<Ctx> = OnceLock::new();

pub fn ctx() -> Option<&'static Ctx> { CTX.get() }

/// Mengambil semua fungsi yang dibutuhkan. Mengembalikan 0 bila ada yang tidak tersedia.
///
/// # Safety
/// Dipanggil dari titik masuk GDExtension dengan argumen dari Godot.
pub unsafe fn init(gpa: Option<GetProcAddress>, lib: *mut c_void, init: *mut Initialization, initialize: unsafe extern "C" fn(*mut c_void, i32)) -> u8 {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let (Some(gpa), false) = (gpa, init.is_null()) else { return 0u8 };
        macro_rules! get { ($n:expr, $t:ty) => {{
            let p = gpa(concat!($n, "\0").as_ptr() as *const c_char);
            if p.is_null() { return 0u8; }
            std::mem::transmute::<*const c_void, $t>(p)
        }}; }
        let from_c: unsafe extern "C" fn(i32) -> VarFromType2 = get!("get_variant_from_type_constructor", _);
        let to_c: unsafe extern "C" fn(i32) -> TypeFromVar2 = get!("get_variant_to_type_constructor", _);
        let dtor: unsafe extern "C" fn(i32) -> PtrDtor2 = get!("variant_get_ptr_destructor", _);
        let lp = gpa(c"get_library_path".as_ptr());
        let c = Ctx {
            lib,
            sn_new: get!("string_name_new_with_latin1_chars", SnNew),
            str_new: get!("string_new_with_utf8_chars", StrNew),
            str_utf8: get!("string_to_utf8_chars", StrUtf8),
            construct: get!("classdb_construct_object2", Construct),
            set_instance: get!("object_set_instance", SetInstance),
            str_to_variant: std::mem::transmute::<VarFromType2, VarFromType>(from_c(VT_STRING)),
            variant_to_str: std::mem::transmute::<TypeFromVar2, TypeFromVar>(to_c(VT_STRING)),
            str_destroy: std::mem::transmute::<PtrDtor2, PtrDtor>(dtor(VT_STRING)),
            reg_class: get!("classdb_register_extension_class4", RegClass),
            reg_method: get!("classdb_register_extension_class_method", RegMethod),
            get_lib_path: if lp.is_null() { None } else { Some(std::mem::transmute::<*const c_void, GetLibPath>(lp)) },
        };
        let _ = CTX.set(c);
        (*init).minimum_initialization_level = INIT_SCENE;
        (*init).userdata = std::ptr::null_mut();
        (*init).initialize = Some(initialize);
        (*init).deinitialize = Some(deinit_noop);
        1u8
    }));
    r.unwrap_or(0)
}
// Alias tipe agar transmute dari nilai kembalian get_*_constructor eksplisit.
type VarFromType2 = unsafe extern "C" fn(*mut c_void, *mut c_void);
type TypeFromVar2 = unsafe extern "C" fn(*mut c_void, *mut c_void);
type PtrDtor2 = unsafe extern "C" fn(*mut c_void);

unsafe extern "C" fn deinit_noop(_: *mut c_void, _: i32) {}

/// Membuat String Godot dari teks UTF-8 (byte NUL dibuang karena C-string tidak dapat memuatnya).
///
/// # Safety
/// `out` menunjuk memori String yang belum diinisialisasi.
pub unsafe fn new_string(c: &Ctx, out: *mut c_void, text: &str) {
    let cs = CString::new(text.replace('\0', "")).unwrap_or_default();
    (c.str_new)(out as *mut Opaque, cs.as_ptr());
}

/// Membaca String Godot sebagai teks UTF-8 (byte tidak sah diganti U+FFFD, tidak pernah panik).
///
/// # Safety
/// `s` menunjuk String Godot yang valid.
pub unsafe fn read_string(c: &Ctx, s: *const c_void) -> String {
    let n = (c.str_utf8)(s, std::ptr::null_mut(), 0);
    if n <= 0 { return String::new(); }
    let mut buf = vec![0u8; n as usize + 1];
    (c.str_utf8)(s, buf.as_mut_ptr() as *mut c_char, n);
    buf.truncate(n as usize);
    String::from_utf8_lossy(&buf).into_owned()
}

/// Jalur berkas pustaka ekstensi ini (Godot 4.1+), bila tersedia.
pub fn library_path() -> Option<String> {
    let c = ctx()?;
    let f = c.get_lib_path?;
    let mut o = Opaque::ZERO;
    unsafe {
        f(c.lib, &mut o);
        let s = read_string(c, &o as *const Opaque as *const c_void);
        (c.str_destroy)(&mut o as *mut Opaque as *mut c_void);
        if s.is_empty() { None } else { Some(s) }
    }
}

/// Satu kelas: nama, induk, dan cara membuat/membuang status per instance.
pub struct ClassNames {
    pub name: Opaque, pub parent: Opaque,
    pub make: fn() -> *mut c_void,
    pub drop_state: unsafe fn(*mut c_void),
}

unsafe extern "C" fn create_glue(ud: *mut c_void, _notify: u8) -> *mut c_void {
    catch_unwind(AssertUnwindSafe(|| {
        let (Some(c), false) = (ctx(), ud.is_null()) else { return std::ptr::null_mut() };
        let k = &*(ud as *const ClassNames);
        let obj = (c.construct)(&k.parent as *const Opaque as *const c_void);
        if obj.is_null() { return obj; }
        (c.set_instance)(obj, &k.name as *const Opaque as *const c_void, (k.make)());
        obj
    })).unwrap_or(std::ptr::null_mut())
}

unsafe extern "C" fn free_glue(ud: *mut c_void, inst: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if ud.is_null() || inst.is_null() { return; }
        let k = &*(ud as *const ClassNames);
        (k.drop_state)(inst);
    }));
}

/// Mendaftarkan kelas turunan `RefCounted`. Mengembalikan penunjuk `ClassNames` yang dibocorkan sengaja (hidup selama proses).
///
/// # Safety
/// Dipanggil dari `initialize` pada level SCENE.
pub unsafe fn register_class(c: &Ctx, name: &str, parent: &str, make: fn() -> *mut c_void, drop_state: unsafe fn(*mut c_void)) -> *mut ClassNames {
    let (n, p) = (CString::new(name).unwrap(), CString::new(parent).unwrap());
    let k = Box::leak(Box::new(ClassNames { name: Opaque::ZERO, parent: Opaque::ZERO, make, drop_state }));
    (c.sn_new)(&mut k.name, n.as_ptr(), 0);
    (c.sn_new)(&mut k.parent, p.as_ptr(), 0);
    let mut ci: ClassCreationInfo4 = std::mem::zeroed();
    ci.is_exposed = 1;
    ci.create_instance_func = Some(create_glue);
    ci.free_instance_func = Some(free_glue);
    ci.class_userdata = k as *mut ClassNames as *mut c_void;
    (c.reg_class)(c.lib, &k.name as *const Opaque as *const c_void, &k.parent as *const Opaque as *const c_void, &ci);
    k
}

/// Isi metode: menerima nol/satu String, mengembalikan String (atau tidak ada). `user` dikirim apa adanya.
pub struct MethodImpl {
    pub f: unsafe fn(inst: *mut c_void, user: usize, arg: Option<String>) -> Option<String>,
    pub user: usize,
    pub has_arg: bool,
    pub fallback_error: &'static str,
}

unsafe extern "C" fn method_call_glue(ud: *mut c_void, inst: *mut c_void, args: *const *const c_void, argc: i64, ret: *mut c_void, err: *mut CallError) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let (Some(c), false) = (ctx(), ud.is_null()) else { return };
        let m = &*(ud as *const MethodImpl);
        let want = m.has_arg as i64;
        if argc < want { (*err).error = CALL_ERR_TOO_FEW; (*err).expected = want as i32; return; }
        if argc > want { (*err).error = CALL_ERR_TOO_MANY; (*err).expected = want as i32; return; }
        let arg = if m.has_arg {
            let mut tmp = Opaque::ZERO;
            (c.variant_to_str)(&mut tmp as *mut Opaque as *mut c_void, *args as *mut c_void);
            let s = read_string(c, &tmp as *const Opaque as *const c_void);
            (c.str_destroy)(&mut tmp as *mut Opaque as *mut c_void);
            Some(s)
        } else { None };
        let out = catch_unwind(AssertUnwindSafe(|| (m.f)(inst, m.user, arg))).unwrap_or_else(|_| Some(m.fallback_error.to_string()));
        if let Some(text) = out {
            let mut o = Opaque::ZERO;
            new_string(c, &mut o as *mut Opaque as *mut c_void, &text);
            (c.str_to_variant)(ret, &mut o as *mut Opaque as *mut c_void);
            (c.str_destroy)(&mut o as *mut Opaque as *mut c_void);
        }
        (*err).error = CALL_OK;
    }));
}

unsafe extern "C" fn method_ptr_glue(ud: *mut c_void, inst: *mut c_void, args: *const *const c_void, ret: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let (Some(c), false) = (ctx(), ud.is_null()) else { return };
        let m = &*(ud as *const MethodImpl);
        let arg = if m.has_arg { Some(read_string(c, *args)) } else { None };
        let out = catch_unwind(AssertUnwindSafe(|| (m.f)(inst, m.user, arg))).unwrap_or_else(|_| Some(m.fallback_error.to_string()));
        if let Some(text) = out { new_string(c, ret, &text); }
    }));
}

/// Mendaftarkan satu metode kelas.
///
/// # Safety
/// `class` dari `register_class`.
pub unsafe fn register_method(c: &Ctx, class: *mut ClassNames, name: &str, m: MethodImpl, returns: bool) {
    let nm = Box::leak(Box::new(Opaque::ZERO));
    let cn = CString::new(name).unwrap();
    (c.sn_new)(nm, cn.as_ptr(), 0);
    let empty_sn = Box::leak(Box::new(Opaque::ZERO));
    (c.sn_new)(empty_sn, c"".as_ptr(), 0);
    let empty_str = Box::leak(Box::new(Opaque::ZERO));
    (c.str_new)(empty_str, c"".as_ptr());
    let arg_name = Box::leak(Box::new(Opaque::ZERO));
    (c.sn_new)(arg_name, c"request".as_ptr(), 0);
    let (esn, ests) = (empty_sn as *mut Opaque as *mut c_void, empty_str as *mut Opaque as *mut c_void);
    let mk = |n: *mut Opaque| Box::leak(Box::new(PropertyInfo {
        vtype: VT_STRING, name: n as *mut c_void, class_name: esn, hint: 0,
        hint_string: ests, usage: 6,
    }));
    let ret_name = Box::leak(Box::new(Opaque::ZERO));
    (c.sn_new)(ret_name, c"".as_ptr(), 0);
    let ret_info = mk(ret_name);
    let arg_info = mk(arg_name);
    let meta = Box::leak(Box::new(0i32));
    let has_arg = m.has_arg;
    let ud = Box::leak(Box::new(m)) as *mut MethodImpl as *mut c_void;
    let mi = ClassMethodInfo {
        name: nm as *mut Opaque as *mut c_void, method_userdata: ud,
        call_func: Some(method_call_glue), ptrcall_func: Some(method_ptr_glue),
        method_flags: METHOD_FLAGS_DEFAULT, has_return_value: returns as u8,
        return_value_info: ret_info, return_value_metadata: 0,
        argument_count: has_arg as u32, arguments_info: arg_info, arguments_metadata: meta,
        default_argument_count: 0, default_arguments: std::ptr::null_mut(),
    };
    (c.reg_method)(c.lib, &(*class).name as *const Opaque as *const c_void, &mi);
}

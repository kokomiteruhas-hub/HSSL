//! Anfitrion Godot PALSU untuk menguji lem `gdext` tanpa Godot: menyediakan `get_proc_address`, mencatat pendaftaran kelas
//! dan metode, lalu memanggil metode lewat jalur `call` (Variant) dan `ptrcall` persis seperti yang dilakukan Godot.
//! Ini bukan pengganti uji di Godot sungguhan (itu dilakukan CI `gdext.yml`); ia hanya memeriksa logika lem dan pustaka.
//! String Godot dipalsukan sebagai penunjuk ke `Vec<u8>` di slot pertama `Opaque`. Hanya satu proses-satu anfitrion.
use crate::gdext::*;
use std::ffi::{c_char, c_void, CStr};
use std::sync::Mutex;

pub type EntryFn = unsafe extern "C" fn(Option<GetProcAddress>, *mut c_void, *mut Initialization) -> u8;

struct Reg {
    classes: Vec<(String, String, ClassCreationInfo4)>,
    methods: Vec<(String, String, ClassMethodInfo)>,
    lib_path: String,
}
unsafe impl Send for Reg {}
static REG: Mutex<Reg> = Mutex::new(Reg { classes: vec![], methods: vec![], lib_path: String::new() });

pub struct MockObj { pub inst: *mut c_void, pub class: String }

unsafe fn put(out: *mut c_void, bytes: Vec<u8>) { (*(out as *mut Opaque)).0[0] = Box::into_raw(Box::new(bytes)) as u64; }
unsafe fn get(p: *const c_void) -> Vec<u8> {
    let a = (*(p as *const Opaque)).0[0];
    if a == 0 { vec![] } else { (*(a as *const Vec<u8>)).clone() }
}
unsafe fn text_of(p: *const c_void) -> String { String::from_utf8_lossy(&get(p)).into_owned() }

unsafe extern "C" fn sn_new(out: *mut Opaque, s: *const c_char, _st: u8) { put(out as *mut c_void, CStr::from_ptr(s).to_bytes().to_vec()) }
unsafe extern "C" fn str_new(out: *mut Opaque, s: *const c_char) { put(out as *mut c_void, CStr::from_ptr(s).to_bytes().to_vec()) }
unsafe extern "C" fn str_utf8(s: *const c_void, buf: *mut c_char, n: i64) -> i64 {
    let b = get(s);
    if !buf.is_null() { let k = (n as usize).min(b.len()); std::ptr::copy_nonoverlapping(b.as_ptr(), buf as *mut u8, k); }
    b.len() as i64
}
unsafe extern "C" fn construct(name: *const c_void) -> *mut c_void { Box::into_raw(Box::new(MockObj { inst: std::ptr::null_mut(), class: text_of(name) })) as *mut c_void }
unsafe extern "C" fn set_instance(o: *mut c_void, name: *const c_void, inst: *mut c_void) { let o = &mut *(o as *mut MockObj); o.inst = inst; o.class = text_of(name); }
unsafe extern "C" fn copy_str(dest: *mut c_void, src: *mut c_void) { put(dest, get(src)) }
unsafe extern "C" fn dtor(p: *mut c_void) {
    let o = &mut *(p as *mut Opaque);
    if o.0[0] != 0 { drop(Box::from_raw(o.0[0] as *mut Vec<u8>)); o.0[0] = 0; }
}
unsafe extern "C" fn from_type(_t: i32) -> unsafe extern "C" fn(*mut c_void, *mut c_void) { copy_str }
unsafe extern "C" fn to_type(_t: i32) -> unsafe extern "C" fn(*mut c_void, *mut c_void) { copy_str }
unsafe extern "C" fn get_dtor(_t: i32) -> unsafe extern "C" fn(*mut c_void) { dtor }
unsafe extern "C" fn reg_class(_l: *mut c_void, name: *const c_void, parent: *const c_void, ci: *const ClassCreationInfo4) {
    REG.lock().unwrap().classes.push((text_of(name), text_of(parent), *ci));
}
unsafe extern "C" fn reg_method(_l: *mut c_void, class: *const c_void, mi: *const ClassMethodInfo) {
    REG.lock().unwrap().methods.push((text_of(class), text_of((*mi).name), *mi));
}
unsafe extern "C" fn lib_path(_l: *mut c_void, out: *mut Opaque) { let p = REG.lock().unwrap().lib_path.clone(); put(out as *mut c_void, p.into_bytes()) }

unsafe extern "C" fn gpa(name: *const c_char) -> *const c_void {
    match CStr::from_ptr(name).to_str().unwrap_or("") {
        "string_name_new_with_latin1_chars" => sn_new as *const c_void,
        "string_new_with_utf8_chars" => str_new as *const c_void,
        "string_to_utf8_chars" => str_utf8 as *const c_void,
        "classdb_construct_object2" => construct as *const c_void,
        "object_set_instance" => set_instance as *const c_void,
        "get_variant_from_type_constructor" => from_type as *const c_void,
        "get_variant_to_type_constructor" => to_type as *const c_void,
        "variant_get_ptr_destructor" => get_dtor as *const c_void,
        "classdb_register_extension_class4" => reg_class as *const c_void,
        "classdb_register_extension_class_method" => reg_method as *const c_void,
        "get_library_path" => lib_path as *const c_void,
        _ => std::ptr::null(),
    }
}

/// Memanggil titik masuk ekstensi dan menjalankan `initialize` level SCENE. `gpa_override` bisa meniadakan satu fungsi (uji kegagalan).
///
/// # Safety
/// `entry` harus titik masuk GDExtension yang valid.
pub unsafe fn start(entry: EntryFn, library_path: &str) -> Result<(), String> {
    REG.lock().unwrap().lib_path = library_path.to_string();
    let mut init = Initialization { minimum_initialization_level: -1, userdata: std::ptr::null_mut(), initialize: None, deinitialize: None };
    if entry(Some(gpa), 0x1000 as *mut c_void, &mut init) != 1 { return Err("titik masuk mengembalikan 0".into()); }
    if init.minimum_initialization_level != INIT_SCENE { return Err("level inisialisasi bukan SCENE".into()); }
    (init.initialize.ok_or("initialize kosong")?)(init.userdata, INIT_SCENE);
    Ok(())
}

pub fn has_class(name: &str) -> bool { REG.lock().unwrap().classes.iter().any(|c| c.0 == name) }
pub fn parent_of(name: &str) -> Option<String> { REG.lock().unwrap().classes.iter().find(|c| c.0 == name).map(|c| c.1.clone()) }
pub fn method_names(class: &str) -> Vec<String> { REG.lock().unwrap().methods.iter().filter(|m| m.0 == class).map(|m| m.1.clone()).collect() }

fn class_info(name: &str) -> ClassCreationInfo4 { REG.lock().unwrap().classes.iter().find(|c| c.0 == name).expect("kelas tidak terdaftar").2 }
fn method_info(class: &str, m: &str) -> ClassMethodInfo { REG.lock().unwrap().methods.iter().find(|x| x.0 == class && x.1 == m).expect("metode tidak terdaftar").2 }

/// # Safety
/// Hanya untuk uji.
pub unsafe fn instantiate(class: &str) -> *mut c_void {
    let ci = class_info(class);
    (ci.create_instance_func.unwrap())(ci.class_userdata, 0)
}

/// # Safety
/// `obj` dari `instantiate`.
pub unsafe fn free_object(class: &str, obj: *mut c_void) {
    let ci = class_info(class);
    let o = Box::from_raw(obj as *mut MockObj);
    (ci.free_instance_func.unwrap())(ci.class_userdata, o.inst);
}

/// Jalur Variant (`call_func`). Hasil: Err(kode galat panggilan) atau Ok(teks hasil, bila ada).
///
/// # Safety
/// `obj` dari `instantiate`.
pub unsafe fn call(class: &str, obj: *mut c_void, method: &str, args: &[&str]) -> Result<Option<String>, i32> {
    let mi = method_info(class, method);
    let mut vars: Vec<Opaque> = args.iter().map(|a| { let mut o = Opaque::ZERO; put(&mut o as *mut Opaque as *mut c_void, a.as_bytes().to_vec()); o }).collect();
    let ptrs: Vec<*const c_void> = vars.iter_mut().map(|v| v as *mut Opaque as *const c_void).collect();
    let mut ret = Opaque::ZERO;
    let mut err = CallError { error: -1, argument: 0, expected: 0 };
    (mi.call_func.unwrap())(mi.method_userdata, (*(obj as *mut MockObj)).inst, ptrs.as_ptr(), args.len() as i64, &mut ret as *mut Opaque as *mut c_void, &mut err);
    for v in vars.iter_mut() { dtor(v as *mut Opaque as *mut c_void); }
    if err.error != CALL_OK { return Err(err.error); }
    let out = if mi.has_return_value != 0 { Some(text_of(&ret as *const Opaque as *const c_void)) } else { None };
    dtor(&mut ret as *mut Opaque as *mut c_void);
    Ok(out)
}

/// Jalur `ptrcall` (argumen dan hasil berupa String langsung).
///
/// # Safety
/// `obj` dari `instantiate`.
pub unsafe fn ptrcall(class: &str, obj: *mut c_void, method: &str, args: &[&str]) -> Option<String> {
    let mi = method_info(class, method);
    let mut vars: Vec<Opaque> = args.iter().map(|a| { let mut o = Opaque::ZERO; put(&mut o as *mut Opaque as *mut c_void, a.as_bytes().to_vec()); o }).collect();
    let ptrs: Vec<*const c_void> = vars.iter_mut().map(|v| v as *mut Opaque as *const c_void).collect();
    let mut ret = Opaque::ZERO;
    (mi.ptrcall_func.unwrap())(mi.method_userdata, (*(obj as *mut MockObj)).inst, ptrs.as_ptr(), &mut ret as *mut Opaque as *mut c_void);
    for v in vars.iter_mut() { dtor(v as *mut Opaque as *mut c_void); }
    let out = if mi.has_return_value != 0 { Some(text_of(&ret as *const Opaque as *const c_void)) } else { None };
    dtor(&mut ret as *mut Opaque as *mut c_void);
    out
}

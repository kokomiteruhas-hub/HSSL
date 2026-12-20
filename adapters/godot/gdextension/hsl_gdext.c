/* GDExtension native untuk HSS Lab (Godot 4.4+). Ditulis dalam C murni agar bisa dibangun
 * dengan gcc/MSVC tanpa godot-cpp. Mengekspos kelas `HslSim` (turunan RefCounted):
 *   call_json(request: String) -> String   // satu operasi API JSON (lihat documentation/API.md)
 *   abi_version() -> String                // "1.0"
 *   set_save_root(path: String)            // sebelum panggilan pertama
 * Pustaka hsl_api (Rust) harus berada di folder yang sama dengan pustaka ini. */
#include <stdlib.h>
#include <string.h>
#include "gdextension_interface.h"

#ifdef _WIN32
#define HSL_EXPORT __declspec(dllexport)
#else
#define HSL_EXPORT __attribute__((visibility("default")))
#endif

/* C ABI Rust (api/src/lib.rs) */
typedef struct HslHandle HslHandle;
extern HslHandle *hsl_create(const char *save_root);
extern char *hsl_call(HslHandle *h, const char *request);
extern void hsl_free_string(char *p);
extern void hsl_destroy(HslHandle *h);
extern const char *hsl_abi_version(void);

typedef struct { HslHandle *h; char *root; } Sim;

static GDExtensionInterfaceGetProcAddress gpa;
static GDExtensionClassLibraryPtr lib;
static GDExtensionInterfaceStringNameNewWithLatin1Chars sn_new;
static GDExtensionInterfaceStringNewWithUtf8Chars str_new;
static GDExtensionInterfaceStringToUtf8Chars str_utf8;
static GDExtensionInterfaceClassdbConstructObject2 construct;
static GDExtensionInterfaceObjectSetInstance set_instance;
static GDExtensionVariantFromTypeConstructorFunc str_to_variant;
static GDExtensionTypeFromVariantConstructorFunc variant_to_str;
static GDExtensionPtrDestructor str_destroy;

/* StringName/String opaque di Godot 4.x 64-bit = 8 byte; sisakan ruang lebih. */
typedef struct { uint64_t b[2]; } Opaque;
static Opaque cls_name, parent_name;

static char *read_str(GDExtensionConstStringPtr s) {
	GDExtensionInt n = str_utf8(s, NULL, 0);
	char *buf = (char *)malloc((size_t)n + 1);
	if (!buf) return NULL;
	str_utf8(s, buf, n);
	buf[n] = 0;
	return buf;
}

static void sim_set_root(Sim *s, const char *root) {
	free(s->root);
	s->root = root ? strdup(root) : NULL;
}

static HslHandle *sim_handle(Sim *s) {
	if (!s->h) s->h = hsl_create(s->root);
	return s->h;
}

static GDExtensionObjectPtr create_instance(void *ud, GDExtensionBool notify) {
	(void)ud; (void)notify;
	GDExtensionObjectPtr obj = construct(&parent_name);
	Sim *s = (Sim *)calloc(1, sizeof(Sim));
	set_instance(obj, &cls_name, s);
	return obj;
}

static void free_instance(void *ud, GDExtensionClassInstancePtr p) {
	(void)ud;
	Sim *s = (Sim *)p;
	if (!s) return;
	if (s->h) hsl_destroy(s->h);
	free(s->root);
	free(s);
}

/* call_json */
static void do_call_json(Sim *s, GDExtensionConstStringPtr req, GDExtensionUninitializedStringPtr out) {
	char *r = read_str(req);
	char *res = hsl_call(sim_handle(s), r ? r : "");
	free(r);
	str_new(out, res ? res : "{\"ok\":false,\"error\":\"hsl_call mengembalikan NULL\"}");
	if (res) hsl_free_string(res);
}

static void call_json_call(void *ud, GDExtensionClassInstancePtr inst, const GDExtensionConstVariantPtr *args,
		GDExtensionInt argc, GDExtensionVariantPtr ret, GDExtensionCallError *err) {
	(void)ud;
	if (argc < 1) { err->error = GDEXTENSION_CALL_ERROR_TOO_FEW_ARGUMENTS; err->expected = 1; return; }
	Opaque in, out;
	variant_to_str(&in, (GDExtensionVariantPtr)args[0]);
	do_call_json((Sim *)inst, &in, &out);
	str_destroy(&in);
	str_to_variant(ret, &out);
	str_destroy(&out);
	err->error = GDEXTENSION_CALL_OK;
}
static void call_json_ptr(void *ud, GDExtensionClassInstancePtr inst, const GDExtensionConstTypePtr *args, GDExtensionTypePtr ret) {
	(void)ud;
	do_call_json((Sim *)inst, args[0], ret);
}

/* abi_version */
static void abi_call(void *ud, GDExtensionClassInstancePtr inst, const GDExtensionConstVariantPtr *args,
		GDExtensionInt argc, GDExtensionVariantPtr ret, GDExtensionCallError *err) {
	(void)ud; (void)inst; (void)args;
	if (argc > 0) { err->error = GDEXTENSION_CALL_ERROR_TOO_MANY_ARGUMENTS; err->expected = 0; return; }
	Opaque out;
	str_new(&out, hsl_abi_version());
	str_to_variant(ret, &out);
	str_destroy(&out);
	err->error = GDEXTENSION_CALL_OK;
}
static void abi_ptr(void *ud, GDExtensionClassInstancePtr inst, const GDExtensionConstTypePtr *args, GDExtensionTypePtr ret) {
	(void)ud; (void)inst; (void)args;
	str_new(ret, hsl_abi_version());
}

/* set_save_root */
static void root_call(void *ud, GDExtensionClassInstancePtr inst, const GDExtensionConstVariantPtr *args,
		GDExtensionInt argc, GDExtensionVariantPtr ret, GDExtensionCallError *err) {
	(void)ud; (void)ret;
	if (argc < 1) { err->error = GDEXTENSION_CALL_ERROR_TOO_FEW_ARGUMENTS; err->expected = 1; return; }
	Opaque in;
	variant_to_str(&in, (GDExtensionVariantPtr)args[0]);
	char *r = read_str(&in);
	str_destroy(&in);
	sim_set_root((Sim *)inst, r);
	free(r);
	err->error = GDEXTENSION_CALL_OK;
}
static void root_ptr(void *ud, GDExtensionClassInstancePtr inst, const GDExtensionConstTypePtr *args, GDExtensionTypePtr ret) {
	(void)ud; (void)ret;
	char *r = read_str(args[0]);
	sim_set_root((Sim *)inst, r);
	free(r);
}

static Opaque empty_sn, empty_str, arg_name, ret_name, m_call, m_abi, m_root;
static GDExtensionPropertyInfo arg_info, ret_info;
static GDExtensionClassMethodArgumentMetadata meta_none = GDEXTENSION_METHOD_ARGUMENT_METADATA_NONE;

static void fill_prop(GDExtensionPropertyInfo *p, Opaque *name) {
	p->type = GDEXTENSION_VARIANT_TYPE_STRING;
	p->name = name;
	p->class_name = &empty_sn;
	p->hint = 0;
	p->hint_string = &empty_str;
	p->usage = 6; /* PROPERTY_USAGE_DEFAULT */
}

static void reg_method(Opaque *name, const char *latin, GDExtensionClassMethodCall c, GDExtensionClassMethodPtrCall pc,
		int has_ret, int has_arg) {
	GDExtensionInterfaceClassdbRegisterExtensionClassMethod reg =
		(GDExtensionInterfaceClassdbRegisterExtensionClassMethod)gpa("classdb_register_extension_class_method");
	sn_new(name, latin, 0);
	GDExtensionClassMethodInfo mi;
	memset(&mi, 0, sizeof mi);
	mi.name = name;
	mi.call_func = c;
	mi.ptrcall_func = pc;
	mi.method_flags = GDEXTENSION_METHOD_FLAGS_DEFAULT;
	mi.has_return_value = has_ret ? 1 : 0;
	mi.return_value_info = &ret_info;
	mi.return_value_metadata = GDEXTENSION_METHOD_ARGUMENT_METADATA_NONE;
	mi.argument_count = has_arg ? 1 : 0;
	mi.arguments_info = &arg_info;
	mi.arguments_metadata = &meta_none;
	reg(lib, &cls_name, &mi);
}

static void init_level(void *ud, GDExtensionInitializationLevel level) {
	(void)ud;
	if (level != GDEXTENSION_INITIALIZATION_SCENE) return;
	GDExtensionInterfaceClassdbRegisterExtensionClass4 reg =
		(GDExtensionInterfaceClassdbRegisterExtensionClass4)gpa("classdb_register_extension_class4");
	sn_new(&cls_name, "HslSim", 0);
	sn_new(&parent_name, "RefCounted", 0);
	sn_new(&empty_sn, "", 0);
	str_new(&empty_str, "");
	sn_new(&arg_name, "request", 0);
	sn_new(&ret_name, "", 0);
	fill_prop(&arg_info, &arg_name);
	fill_prop(&ret_info, &ret_name);

	GDExtensionClassCreationInfo4 ci;
	memset(&ci, 0, sizeof ci);
	ci.is_exposed = 1;
	ci.create_instance_func = create_instance;
	ci.free_instance_func = free_instance;
	reg(lib, &cls_name, &parent_name, &ci);

	reg_method(&m_call, "call_json", call_json_call, call_json_ptr, 1, 1);
	reg_method(&m_abi, "abi_version", abi_call, abi_ptr, 1, 0);
	reg_method(&m_root, "set_save_root", root_call, root_ptr, 0, 1);
}

static void deinit_level(void *ud, GDExtensionInitializationLevel level) { (void)ud; (void)level; }

HSL_EXPORT GDExtensionBool hsl_gdext_init(GDExtensionInterfaceGetProcAddress p_gpa, GDExtensionClassLibraryPtr p_lib,
		GDExtensionInitialization *init) {
	gpa = p_gpa;
	lib = p_lib;
	sn_new = (GDExtensionInterfaceStringNameNewWithLatin1Chars)gpa("string_name_new_with_latin1_chars");
	str_new = (GDExtensionInterfaceStringNewWithUtf8Chars)gpa("string_new_with_utf8_chars");
	str_utf8 = (GDExtensionInterfaceStringToUtf8Chars)gpa("string_to_utf8_chars");
	construct = (GDExtensionInterfaceClassdbConstructObject2)gpa("classdb_construct_object2");
	set_instance = (GDExtensionInterfaceObjectSetInstance)gpa("object_set_instance");
	GDExtensionInterfaceGetVariantFromTypeConstructor from_c =
		(GDExtensionInterfaceGetVariantFromTypeConstructor)gpa("get_variant_from_type_constructor");
	GDExtensionInterfaceGetVariantToTypeConstructor to_c =
		(GDExtensionInterfaceGetVariantToTypeConstructor)gpa("get_variant_to_type_constructor");
	GDExtensionInterfaceVariantGetPtrDestructor dtor =
		(GDExtensionInterfaceVariantGetPtrDestructor)gpa("variant_get_ptr_destructor");
	if (!sn_new || !str_new || !str_utf8 || !construct || !set_instance || !from_c || !to_c || !dtor) return 0;
	str_to_variant = from_c(GDEXTENSION_VARIANT_TYPE_STRING);
	variant_to_str = to_c(GDEXTENSION_VARIANT_TYPE_STRING);
	str_destroy = dtor(GDEXTENSION_VARIANT_TYPE_STRING);
	init->minimum_initialization_level = GDEXTENSION_INITIALIZATION_SCENE;
	init->userdata = NULL;
	init->initialize = init_level;
	init->deinitialize = deinit_level;
	return 1;
}

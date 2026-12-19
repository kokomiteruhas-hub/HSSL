/* Human Society Simulator - C ABI v1.
 * Semua string UTF-8 berisi JSON. Setiap hasil *_call WAJIB dibebaskan dengan *_free pasangannya.
 * Respons: {"ok":true,"result":...,"api_version":"1.0"} atau {"ok":false,"error":"...","api_version":"1.0"} */
#ifndef HSL_H
#define HSL_H
#ifdef __cplusplus
extern "C" {
#endif

/* Simulasi penuh (library hsl_api). Aman dipanggil dari banyak thread per handle. */
typedef struct HslHandle HslHandle;
HslHandle *hsl_create(const char *save_root);
char *hsl_call(HslHandle *h, const char *request_json);
void hsl_free_string(char *s);
void hsl_destroy(HslHandle *h);
const char *hsl_abi_version(void); /* string statis, jangan dibebaskan; mis. "1.0" */

/* Engine mandiri, stateless: state dikirim dan diterima kembali sebagai JSON. */
char *hsl_npc_call(const char *request_json);    void hsl_npc_free(char *s);    /* library hsl_npc    */
char *hsl_love_call(const char *request_json);   void hsl_love_free(char *s);   /* library hsl_love   */
char *hsl_moral_call(const char *request_json);  void hsl_moral_free(char *s);  /* library hsl_moral  */
char *hsl_events_call(const char *request_json); void hsl_events_free(char *s); /* library hsl_events */

#ifdef __cplusplus
}
#endif
#endif

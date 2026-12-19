/* Uji C ABI dari host C murni (tanpa Rust). Linux/macOS: butuh pthread. Keluar 0 bila semua lolos. */
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hsl.h"

static int failures = 0;
#define CHECK(cond, msg) do { if (!(cond)) { printf("GAGAL: %s\n", msg); failures++; } else printf("ok: %s\n", msg); } while (0)

static char *call(HslHandle *h, const char *req) { return hsl_call(h, req); }
static int ok(const char *r) { return r && strstr(r, "\"ok\":true") != NULL; }

/* ambil bilangan bulat sesudah "key": pertama dalam r; -1 bila tidak ada */
static long num_after(const char *r, const char *key) {
    char pat[64]; snprintf(pat, sizeof pat, "\"%s\":", key);
    const char *p = strstr(r, pat); return p ? strtol(p + strlen(pat), NULL, 10) : -1;
}

static void *worker(void *arg) {
    HslHandle *h = arg; int good = 0;
    for (int i = 0; i < 200; i++) {
        char *r = call(h, i % 2 ? "{\"op\":\"status\"}" : "{\"op\":\"npcs\"}");
        good += ok(r); hsl_free_string(r);
    }
    return (void *)(long)good;
}

int main(void) {
    CHECK(hsl_abi_version() && strcmp(hsl_abi_version(), "1.0") == 0, "hsl_abi_version = 1.0");

    /* input tidak sah tidak boleh membuat proses mati */
    char *r = hsl_call(NULL, "{\"op\":\"status\"}");           CHECK(r && !ok(r), "handle NULL ditolak"); hsl_free_string(r);
    HslHandle *h = hsl_create("saves-cabi-test");
    r = hsl_call(h, NULL);                                      CHECK(r && !ok(r), "request NULL ditolak"); hsl_free_string(r);
    r = hsl_call(h, "bukan json");                              CHECK(r && !ok(r), "JSON rusak ditolak"); hsl_free_string(r);
    r = hsl_call(h, "{\"op\":\"tidak_ada\"}");                 CHECK(r && !ok(r), "op tidak dikenal ditolak"); hsl_free_string(r);
    r = hsl_call(h, "{\"op\":\"npcs\"}");                      CHECK(r && !ok(r), "op sebelum create ditolak (tanpa dunia)"); hsl_free_string(r);
    hsl_free_string(NULL); hsl_destroy(NULL);
    CHECK(1, "free/destroy NULL aman");

    r = call(h, "{\"op\":\"version\"}");                        CHECK(ok(r) && strstr(r, "schema_version"), "op version"); hsl_free_string(r);
    r = call(h, "{\"op\":\"create\",\"seed\":7,\"config\":{\"population\":30}}"); CHECK(ok(r), "create 30 NPC"); hsl_free_string(r);
    r = call(h, "{\"op\":\"step\",\"hours\":48}");              CHECK(ok(r), "step 48 jam"); hsl_free_string(r);

    /* alur Player lewat C ABI */
    r = call(h, "{\"op\":\"player_create\",\"name\":\"Uji\",\"gender\":\"L\",\"attracted_to\":\"P\",\"age\":25,\"location\":\"taman\"}");
    CHECK(ok(r), "player_create"); long pid = num_after(r, "id"); CHECK(pid > 1000000, "ID pemain >= 1000001"); hsl_free_string(r);
    char req[256];
    snprintf(req, sizeof req, "{\"op\":\"player_move\",\"id\":%ld,\"location\":\"taman\"}", pid);
    r = call(h, req); CHECK(ok(r), "player_move"); hsl_free_string(r);
    snprintf(req, sizeof req, "{\"op\":\"player_inbox\",\"id\":%ld}", pid);
    r = call(h, req); CHECK(ok(r), "player_inbox"); hsl_free_string(r);
    snprintf(req, sizeof req, "{\"op\":\"reputation\",\"id\":%ld}", pid);
    r = call(h, req); CHECK(ok(r), "reputation pemain"); hsl_free_string(r);
    snprintf(req, sizeof req, "{\"op\":\"player_act\",\"id\":%ld,\"action\":\"chat\",\"target\":999999}", pid);
    r = call(h, req); CHECK(!ok(r), "aksi ke NPC tidak ada ditolak"); hsl_free_string(r);

    /* simpan -> muat -> integritas */
    r = call(h, "{\"op\":\"save\",\"slot\":\"cabi\"}");         CHECK(ok(r), "save"); hsl_free_string(r);
    r = call(h, "{\"op\":\"load\",\"slot\":\"cabi\"}");         CHECK(ok(r), "load"); hsl_free_string(r);
    snprintf(req, sizeof req, "{\"op\":\"player\",\"id\":%ld}", pid);
    r = call(h, req); CHECK(ok(r), "pemain ada setelah load"); hsl_free_string(r);
    r = call(h, "{\"op\":\"integrity\"}");                      CHECK(ok(r) && strstr(r, "\"ok\":true"), "integrity"); hsl_free_string(r);

    /* beberapa thread pada satu handle */
    pthread_t t[4]; long total = 0;
    for (int i = 0; i < 4; i++) pthread_create(&t[i], NULL, worker, h);
    for (int i = 0; i < 4; i++) { void *g; pthread_join(t[i], &g); total += (long)g; }
    CHECK(total == 800, "4 thread x 200 panggilan semua ok");
    r = call(h, "{\"op\":\"integrity\"}");                      CHECK(ok(r), "integrity setelah panggilan paralel"); hsl_free_string(r);

    /* dua handle independen */
    HslHandle *h2 = hsl_create(NULL);
    r = call(h2, "{\"op\":\"create\",\"seed\":7,\"config\":{\"population\":30}}"); hsl_free_string(r);
    r = call(h2, "{\"op\":\"step\",\"hours\":48}");             hsl_free_string(r);
    r = call(h2, "{\"op\":\"status\"}");                        CHECK(ok(r) && num_after(r, "population") == 30, "handle kedua independen"); hsl_free_string(r);
    hsl_destroy(h2); hsl_destroy(h);

    printf(failures ? "C ABI: %d GAGAL\n" : "C ABI: SEMUA LOLOS\n", failures);
    return failures ? 1 : 0;
}

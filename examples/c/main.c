/* Host C tanpa GUI: menjalankan simulasi penuh, lalu memakai Moral Engine sendirian. */
#include <stdio.h>
#include <string.h>
#include "hsl.h"

static int call(HslHandle *h, const char *req, int show) {
    char *res = hsl_call(h, req);
    int ok = strstr(res, "\"ok\":true") != NULL;
    if (show) printf("%s\n  -> %.200s\n", req, res);
    hsl_free_string(res);
    return ok;
}

int main(void) {
    HslHandle *h = hsl_create("saves-c");
    int ok = call(h, "{\"op\":\"create\",\"seed\":42,\"config\":{\"population\":10}}", 1)
          && call(h, "{\"op\":\"step\",\"hours\":720}", 1)
          && call(h, "{\"op\":\"integrity\"}", 1)
          && call(h, "{\"op\":\"save\",\"slot\":\"demo\"}", 1)
          && call(h, "{\"op\":\"load\",\"slot\":\"demo\"}", 1)
          && call(h, "{\"op\":\"relationships\",\"id\":1}", 0);
    hsl_destroy(h);

    char *v = hsl_moral_call("{\"op\":\"evaluate\","
        "\"values\":{\"empathy\":0.8,\"honesty\":0.8,\"fairness\":0.7,\"loyalty\":0.6,\"responsibility\":0.6,\"principle\":0.7},"
        "\"act\":{\"name\":\"steal\",\"harm\":0.6,\"deception\":0.6,\"unfairness\":0.9,\"betrayal\":0,\"neglect\":0,\"care\":0},"
        "\"norms\":{\"harm\":0.8,\"deception\":0.6,\"unfairness\":0.7,\"betrayal\":0.75,\"neglect\":0.5,\"care\":0.6},"
        "\"situation\":{\"need\":0.9,\"provocation\":0,\"closeness\":0,\"witnesses\":1}}");
    printf("Moral Engine mandiri:\n  -> %s\n", v);
    ok = ok && strstr(v, "\"ok\":true");
    hsl_moral_free(v);
    puts(ok ? "CONTOH C: LOLOS" : "CONTOH C: GAGAL");
    return ok ? 0 : 1;
}

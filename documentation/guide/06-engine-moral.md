# Moral Engine

Menilai sebuah tindakan dari sudut pandang pelaku. Masukan: **nilai** pelaku (empati, kejujuran, keadilan, kesetiaan, tanggung jawab, prinsip), **tindakan** (`harm`, `deception`, `unfairness`, `betrayal`, `neglect`, `care`), **norma** masyarakat, dan **situasi** (kebutuhan, provokasi, kedekatan, jumlah saksi).

Keluaran (`Verdict`): `score` (−1 sangat salah … 1 sangat baik) = 0,7 × penilaian pribadi + 0,3 × sosial; `personal`, `social`, `situational` (keringanan), daftar `conflicts` (pertentangan yang dirasakan), dan `justification` bila pelaku meringankan penilaiannya. `aftermath` menghitung rasa bersalah, bangga, dan reputasi.

## Contoh engine mandiri dari C (diuji kompilasi dan jalan)
```c verify
#include <stdio.h>
#include <string.h>
#include "hsl.h"
int main(void) {
    char *v = hsl_moral_call("{\"op\":\"evaluate\","
        "\"values\":{\"empathy\":0.8,\"honesty\":0.8,\"fairness\":0.7,\"loyalty\":0.6,\"responsibility\":0.6,\"principle\":0.7},"
        "\"act\":{\"name\":\"steal\",\"harm\":0.6,\"deception\":0.6,\"unfairness\":0.9,\"betrayal\":0,\"neglect\":0,\"care\":0},"
        "\"norms\":{\"harm\":0.8,\"deception\":0.6,\"unfairness\":0.7,\"betrayal\":0.75,\"neglect\":0.5,\"care\":0.6},"
        "\"situation\":{\"need\":0.9,\"provocation\":0,\"closeness\":0,\"witnesses\":1}}");
    int ok = strstr(v, "\"ok\":true") != NULL && strstr(v, "\"score\"") != NULL;
    printf("%s\n", v);
    hsl_moral_free(v);
    return ok ? 0 : 1;
}
```

## Di HSS Lab
- **Engine Inspector**: penilaian moral tiap keputusan beserta pertentangan dan pembenaran.
- **Engine Progress**: jumlah penilaian, skor rata-rata, aksi dengan penilaian terburuk, norma masyarakat. Angka berasal dari jejak keputusan yang masih disimpan.

Parameter: [MODEL](#MODEL). Status: **Implemented & Tested** (uji unit, `hsl-eval` M1–M4, C ABI; Linux dan Windows CI).

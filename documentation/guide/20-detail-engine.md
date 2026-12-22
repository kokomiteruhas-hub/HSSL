# Detail engine untuk developer (teknis)

Halaman ini untuk developer yang memakai engine mentah lewat C atau Godot. Untuk pengantar yang ramah, baca halaman tiap engine dan [Ekspor SDK dan engine](#18-ekspor-sdk-engine).

## Pola umum
Setiap engine adalah dua fungsi C: `hsl_<engine>_call(JSON) -> JSON` dan `hsl_<engine>_free(hasil)`. Engine tidak menyimpan status. Game menyimpan status dan mengirimnya lagi. Hasil selalu berbentuk `{"ok":true,"result":...}` atau `{"ok":false,"error":"..."}`.

| Engine | Fungsi C | Perintah (`op`) |
|---|---|---|
| NPC | `hsl_npc_call` / `hsl_npc_free` | new_mind, tick, experience, retrieve, consolidate, learn, learn_fact, decide |
| Love | `hsl_love_call` / `hsl_love_free` | new_bond, apply, decay, describe |
| Moral | `hsl_moral_call` / `hsl_moral_free` | evaluate, aftermath, standard_norms |
| Random Event | `hsl_events_call` / `hsl_events_free` | default_defs, step |

Aturan memori: bebaskan hasil dengan fungsi `_free` pasangannya dari pustaka yang sama.

## Di Godot: kelas `HslEngine`
Metode `npc`, `love`, `moral`, `events` menerima satu teks JSON dan mengembalikan satu teks JSON, dan memanggil fungsi C di atas. Engine yang tidak ikut paket mengembalikan `{"ok":false,"error":"engine <nama> tidak disertakan dalam paket ini"}`.

## NPC Engine
Host menyusun daftar kandidat aksi (`Candidate`: action, target, gains, traits, moods, goal, affinity, moral, base) dan memanggil `decide`. Contoh penyusunan: `core/simulation/src/actions.rs`. Parameter lengkap: [MODEL](#MODEL).

## Love Engine
`new_bond` membuat ikatan A ke B. `apply` menerapkan stimulus (chat, gossip, help_received, gift_received, flirt_*, date, partnered, married, rejected, breakup, argue, insulted, betrayed, lost, dan lainnya). Hasilnya `bond` baru dan `warmth`. Ikatan dua arah berarti dua ikatan terpisah.

## Moral Engine
Contoh dari C (dikompilasi dan dijalankan oleh pengujian panduan):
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

## Random Event Engine
`default_defs` memberi daftar definisi bawaan. `step` menerima defs, state, metrik dunia, subjek, tick, seed, lalu mengembalikan state baru dan `fired[]`. State awal: `{"next_uid":0,"active":[],"pending":[],"cooldown":{}}`. Seed masuk sebagai integer dan keluar sebagai string u64 (lihat [API](#API)).

## Rujukan
[MODEL](#MODEL), [INTEGRATION](#INTEGRATION), [API Reference](#16-api-reference).

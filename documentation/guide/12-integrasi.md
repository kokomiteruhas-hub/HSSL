# Integrasi: C ABI, Godot, Unity, Unreal, RPG Creator

## Ringkasan dukungan (berdasarkan bukti, bukan niat)
| Target | Status | Bukti / catatan |
|---|---|---|
| **C ABI** (`hsl.h`, C++ `hsl.hpp`) | Implemented & Tested | Linux: `tests/cabi/run.sh` (23 pemeriksaan), g++ `-Wall -Wextra`; Windows: `tools\windows_cabi.cmd` (MSVC) di CI |
| **Python (ctypes)** | Implemented & Tested | `examples/python/engines.py` (Linux dan Windows CI) |
| **Godot 4.4.1 .NET (C#)** | Implemented & Tested | CI Linux dan Windows, headless: [GODOT](#GODOT) |
| **Godot 4 standar, GDScript murni (GDExtension Rust: `HslSim`, `HslEngine`)** | Implemented & Tested (CI Linux+Windows, Godot 4.4.1 dan 4.8) | tanpa kompilasi oleh pengguna: [GODOT](#GODOT) |
| **Unity** (`adapters/unity`) | Implemented but Untested | kode ditulis dan dilintas-periksa simbolnya; belum dikompilasi di Unity (ditunda) |
| **Unreal** (`adapters/unreal`) | Implemented but Untested | idem; belum dikompilasi di Unreal (ditunda) |
| **Android** (`libhsl_api.so`) | Built, belum dijalankan | CI membangun aarch64 dan x86_64; adapter/APK: Planned |
| **RPG Creator** (aplikasi pembuat game di atas Godot) | Engine mentah di Godot: Tested (CI). Di dalam RPG Creator dan game hasil ekspornya: Not tested | lihat [Memakai engine mentah di RPG Creator](#21-integrasi-rpg-creator). Zip serah-terima: `tools/package_handoff.py` |
| **macOS** | Unsupported | di luar cakupan |

## Prinsip semua integrasi
1. Game memanggil **satu fungsi**: `hsl_call(handle, request_json)` → string JSON.
2. Game **memegang jam**: panggil `step`.
3. Game **memiliki pemain**: kirim `player_move`, `player_act`; HSS tidak menggerakkannya.
4. Setiap string hasil wajib dibebaskan dengan `hsl_free_string`.

## C / C++
```c verify
#include <stdio.h>
#include <string.h>
#include "hsl.h"
int main(void) {
    printf("ABI %s\n", hsl_abi_version());
    HslHandle *h = hsl_create("saves-panduan");
    const char *reqs[] = {
        "{\"op\":\"create\",\"seed\":42,\"config\":{\"population\":10}}",
        "{\"op\":\"step\",\"hours\":24}",
        "{\"op\":\"integrity\"}"};
    int ok = 1;
    for (int i = 0; i < 3; i++) {
        char *res = hsl_call(h, reqs[i]);
        ok = ok && strstr(res, "\"ok\":true") != NULL;
        hsl_free_string(res);
    }
    hsl_destroy(h);
    puts(ok ? "LOLOS" : "GAGAL");
    return ok ? 0 : 1;
}
```
Bangun: `gcc -Iadapters/generic contoh.c -Ltarget/release -lhsl_api -o contoh` lalu jalankan dengan `LD_LIBRARY_PATH=target/release` (Linux) atau salin `hsl_api.dll` ke folder exe (Windows). Contoh lengkap: `examples/c/main.c`, `examples/c/main.cpp`.

## Godot
- **C#** (build .NET): salin `HslSimulation.cs` (dari `adapters/unity`), `HslNode.cs`, `HslSmokeNode.cs`, `hsl_client.gd`; taruh `hsl_api.dll`/`libhsl_api.so` di folder yang dapat dimuat.
- **GDScript murni (Godot 4 standar, tanpa .NET, tanpa kompilasi)**: ekspor paket SDK, buka `godot_project/` di Godot 4.4+, tekan F5. Langkah rinci: [Ekspor SDK dan engine](#18-ekspor-sdk-engine). Pemakaian:
```
var s = HslSim.new()
var r = JSON.parse_string(s.call_json('{"op":"status"}'))
```
Status: Implemented & Tested di CI Linux dan Windows, Godot 4.4.1 dan 4.8 ([GODOT](#GODOT)). Belum diuji: build ekspor game, editor non-headless, Android.

## Unity dan Unreal
Ikuti langkah di [SDK](#SDK) (bagian "Uji adapter di mesin Anda"). Statusnya baru naik setelah ada hasil kompilasi/uji nyata.

## Engine mandiri dan sumber
`python tools/export_engine.py love ../proyekku/hsl` menyalin satu engine + `shared`. Lihat [INTEGRATION](#INTEGRATION).

## Paket SDK
```
python3 tools/package_sdk.py --out dist/hss-sdk --modules api --adapters generic,godot
```
Berisi `lib/`, `include/hsl.h`, adapter, skema, dokumen, `SDK_MANIFEST.json` (SHA-256). Tidak berisi GUI. Diuji oleh `tools/test_sdk_package.py` (Linux).

Tutorial lengkap ekspor SDK dan engine mentah (HSS Lab, API, baris perintah): [Ekspor SDK dan engine](#18-ekspor-sdk-engine).

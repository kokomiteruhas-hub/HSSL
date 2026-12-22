# HSS SDK: paket runtime dan adapter

HSS SDK adalah runtime lokal dan offline yang dibundel ke game. Tidak butuh HSS Lab, server, internet, LLM, atau AI generatif.
Semua fungsi lewat C ABI v1 (`adapters/generic/hsl.h`): `hsl_create`, `hsl_call`, `hsl_free_string`, `hsl_destroy`, `hsl_abi_version`,
dan satu pasang `*_call`/`*_free` per engine mandiri (npc, love, moral, events). Kontrak JSON ada di [API.md](API.md).

## Membuat paket
```
cargo build --release
python3 tools/package_sdk.py --out dist/hss-sdk --modules api --adapters generic,unity
python3 tools/package_sdk.py --out dist/npc-saja --modules npc            # hanya NPC Engine
```
Modul: `api` (simulasi penuh, memuat keempat engine, Player, simpan/muat), `npc`, `love`, `moral`, `events` (engine mandiri tanpa
status). Paket berisi `lib/`, `include/hsl.h`, adapter terpilih, skema JSON, dokumen API/SDK/Player, contoh C, dan `SDK_MANIFEST.json`
(versi ABI dan skema, platform, SHA-256 tiap berkas). Paket **tidak** berisi GUI, aplikasi desktop, `hsl-eval`, `hsl-cli`,
`hsl-server`, dokumen riset, atau data NPC. Nama pustaka mengikuti platform (`.dll`+`.dll.lib`, `.so`, `.dylib`).

## Status per bagian (jujur)
| Bagian | Status |
|---|---|
| C ABI (Linux x86_64) | Tested: `tests/cabi/run.sh` (23 pemeriksaan: input NULL/rusak, alur Player, simpan/muat, 4 thread, dua handle) |
| `hsl_abi_version`, op `version` | Tested (Linux) |
| Paket SDK, modular | Tested (Linux): `tools/test_sdk_package.py`: checksum, tanpa alat Lab, kompilasi dan jalan dari isi paket saja, paket NPC-saja |
| Pembungkus C++ `hsl.hpp` | Tested (Linux, g++ -std=c++17 -Wall -Wextra) |
| Lintas-periksa simbol adapter | Tested (Linux): `tools/check_adapters.py`; ini **bukan** uji kompilasi engine |
| Windows DLL | Built dan Tested di CI sebelum Tahap 3 (commit c93351d). Tahap 3, 3b, 4 belum dijalankan di Windows |
| Unity adapter | Written. Belum dikompilasi/diuji di Unity |
| Godot .NET adapter | Implemented; diuji di CI Godot 4.4.1 headless (lihat GODOT.md) |
| Godot GDExtension (GDScript murni, `HslSim` dan `HslEngine`, Rust, tanpa kompilasi pengguna) | Implemented; Tested dengan Godot palsu di Linux; uji Godot sungguhan menunggu CI `gdext.yml` (lihat GODOT.md). Versi C lama Tested di Godot 4.4.1 |
| Unreal adapter | Written. Belum dikompilasi/diuji di Unreal |
| Android .so | Built di CI (aarch64, x86_64); belum dijalankan di perangkat. macOS: di luar cakupan |
| Narrative & Dialogue Runtime | Implemented & Tested di Linux (lihat DIALOGUE.md) |

## Uji adapter di mesin Anda (ditulis, belum dijalankan oleh siapa pun)
Tiap adapter punya uji asap yang mengerjakan: cek versi ABI, create, step, player_create, save, load, integrity, dan op palsu yang harus ditolak.
Keluaran akhir `LOLOS` atau `GAGAL` dengan daftar baris per pemeriksaan.

1. **Unity**: bangun paket (`--adapters unity`), salin `lib/hsl_api.dll` ke `Assets/Plugins/x86_64/`, salin `HslSimulation.cs` dan
   `HslSmokeBehaviour.cs` ke `Assets/`, tempel `HslSmokeBehaviour` ke GameObject, Play, baca Console (`[HSL] SMOKE TEST: ...`).
2. **Godot 4 .NET**: salin `hsl_api.dll` ke folder proyek, tambahkan `HslSimulation.cs` dan `HslNode.cs`, pasang `HslSmokeNode` di scene, jalankan, baca Output.
3. **Unreal**: tambahkan `adapters/generic` ke `PublicIncludePaths` di Build.cs, link `hsl_api.dll.lib`, salin DLL ke Binaries, taruh `HslSubsystem.h`
   di modul game, panggil `SelfTest()` dari Blueprint, baca hasilnya.

Jika kompilasi atau uji gagal, kirim pesan galat lengkap. Itu bahan perbaikan, dan statusnya baru berubah setelah ada hasil nyata.

## Batas yang diketahui
- Satu handle dilindungi satu mutex: panggilan serial, aman dari banyak thread. Tidak ada callback/event push; game memanggil `step`.
- Pemain dan lokasi dimiliki game: HSS hanya menerima `player_move` dan `player_act`, tidak pernah menggerakkan pemain.
- Header memuat deklarasi semua modul; menautkan hanya pustaka yang dipakai sudah cukup.

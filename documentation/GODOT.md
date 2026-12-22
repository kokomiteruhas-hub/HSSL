# Adapter Godot (.NET)

Status: Implemented. Pengujian dilakukan di CI (`.github/workflows/godot.yml`, Godot 4.4.1 mono, Linux headless); hasil di bagian "Bukti" setelah CI berjalan. Belum diuji di Godot Windows, macOS, Android, atau Godot versi lain.

## Berkas
| Berkas | Fungsi |
|---|---|
| `adapters/unity/HslSimulation.cs` | pembungkus C ABI (dipakai bersama Unity) |
| `adapters/godot/HslNode.cs` | `Node` C#: `CallJson`, `AbiVersion`, `SaveRoot` (export) |
| `adapters/godot/HslSmokeNode.cs` | uji asap, properti `Passed` |
| `adapters/godot/hsl_client.gd` | pembungkus GDScript (`HslClient.call_op(Dictionary) -> Dictionary`) |
| `tests/godot/` | proyek uji (main.gd, csproj, project.godot) |

## Pemakaian
1. Gunakan Godot 4 build **.NET**. Salin `HslSimulation.cs`, `HslNode.cs`, `HslSmokeNode.cs`, `hsl_client.gd` ke proyek; tambahkan `.csproj` bila belum ada.
2. Taruh `hsl_api.dll` (Windows), `libhsl_api.so` (Linux), atau `libhsl_api.dylib` (macOS) di folder yang dapat dicari pemuat pustaka (di samping executable atau `LD_LIBRARY_PATH`).
3. GDScript: `const HslClientScript = preload("res://hsl_client.gd")` (atau `class_name HslClient` setelah proyek dibuka di editor/`--import`), lalu `var hsl = HslClientScript.new(); add_child(hsl); var r := hsl.call_op({"op": "status"})`.

## Batas
- Adapter C# butuh Godot build .NET. Untuk GDScript murni (Godot standar) pakai GDExtension native di bawah.
- Satu panggilan sinkron memblokir thread pemanggil; langkah simulasi panjang sebaiknya di thread lain (satu sesi aman dari banyak thread, panggilan diserialkan).
- Angka dari `JSON.parse_string` berupa float; id harus dikonversi ke int sebelum dikirim kembali.

## GDExtension native (GDScript murni, tanpa .NET, tanpa kompilasi oleh pengguna)

Status: **Implemented & Tested** (ditulis ulang dalam Rust) di CI Linux dan Windows, Godot standar 4.4.1 dan 4.8 (rilis stabil terbaru saat CI berjalan), headless: run 50939411078 (`gdext.yml`, 4 job hijau). Belum diuji: editor non-headless, build ekspor game, Android, macOS (di luar cakupan).

Dua ekstensi, keduanya tanpa dependensi eksternal dan tanpa kompilasi oleh pengguna:

| Ekstensi | Pustaka | Kelas | Isi |
|---|---|---|---|
| Simulasi penuh | `hsl_api.dll` / `libhsl_api.so` (titik masuk `hsl_gdext_init` diekspor pustaka yang SAMA) | `HslSim` (RefCounted) | `call_json(String) -> String`, `abi_version() -> "1.0"`, `set_save_root(String)` |
| Engine mentah | `hsl_gdext_engines.dll` / `libhsl_gdext_engines.so` (titik masuk `hsl_gdext_engines_init`) | `HslEngine` (RefCounted, tanpa status) | `npc(String)`, `love(String)`, `moral(String)`, `events(String)`, masing-masing -> String |

### Berkas
| Berkas | Fungsi |
|---|---|
| `core/shared/src/gdext.rs` | lem GDExtension minimal: deklarasi `#[repr(C)]` dari `gdextension_interface.h` (4.4.1), fungsi Godot diambil lewat `get_proc_address` berdasarkan nama, `catch_unwind` di setiap titik masuk |
| `core/shared/src/gdext_mock.rs` | anfitrion Godot palsu untuk uji (bukan untuk produksi) |
| `api/src/gdext.rs` | kelas `HslSim` dan `hsl_gdext_init` (dalam `hsl_api`) |
| `core/gdext_engines/` | kelas `HslEngine`; memuat `hsl_<engine>` saat dipakai dari folder pustakanya sendiri (`dlopen`/`LoadLibrary`) |
| `adapters/godot/gdextension/hsl.gdextension` | deskriptor `HslSim` (`res://bin/hsl_api.dll`, `res://bin/libhsl_api.so`) |
| `adapters/godot/project_template/` | proyek Godot siap pakai untuk SDK penuh (diekspor sebagai `godot_project/`) |
| `adapters/godot/engine_template/` | proyek Godot siap pakai untuk engine mentah (diekspor sebagai `godot_project/`) |
| `adapters/godot/gdextension/hsl_gdext.c`, `gdextension_interface.h` | versi C lama (referensi; tidak lagi dibutuhkan) dan header resmi Godot 4.4.1 (lisensi MIT Godot) |
| `tools/godot_ci.py`, `.github/workflows/gdext.yml` | menjalankan hasil ekspor apa adanya di Godot headless |

### Pemakaian (tanpa kompilasi)
1. Ekspor paket SDK (HSS Lab, menu Project, atau `tools/package_sdk.py --modules api --adapters generic,godot`).
2. Buka folder `godot_project/` di Godot 4.4+ standar, tekan F5. Pustaka ada di `godot_project/bin/`.
3. Di skrip: `var s = HslSim.new(); var r = JSON.parse_string(s.call_json('{"op":"status"}'))`.

Engine mentah: ekspor lewat "Ekspor engine mentah" (atau `tools/export_engine.py`), buka `godot_project/`, lalu
`var e = HslEngine.new(); var r = JSON.parse_string(e.moral('{"op":"standard_norms"}'))`.
Hanya engine yang dipilih saat ekspor ada di `bin/`; engine lain mengembalikan `{"ok":false,"error":"engine <nama> tidak disertakan dalam paket ini"}`.
Engine mentah **tidak punya ingatan**: game menyimpan dan mengirim ulang status (mind, bond, state event).

### Mengapa engine mentah memakai pemuatan dinamis (bukan menautkan statis)
Paket hanya bisa MENYALIN pustaka yang sudah dibangun, tidak membangunnya. Menautkan engine terpilih secara statis ke satu DLL berarti
15 kombinasi DLL. Jembatan `hsl_gdext_engines` tidak menautkan engine apa pun; ia memuat `hsl_<engine>` dari folder yang sama saat dipakai.
Engine yang tidak dipilih tidak ada di paket (ukuran dan lisensi tetap minimal), dan satu jembatan prabangun cukup untuk semua pilihan.

### Kompatibilitas versi Godot
- Deklarasi struct disalin dari header 4.4.1 dan dipakai lewat `classdb_register_extension_class4`/`..._method`, API yang dipertahankan Godot untuk
  kompatibilitas ke belakang. `compatibility_minimum = "4.4"`; `compatibility_maximum` sengaja tidak diisi.
- Godot 4.4.1 dan 4.8 diuji di CI (Linux dan Windows). Versi di antaranya dan yang lebih baru dari 4.8 tidak diuji; struktur dipertahankan Godot lewat `classdb_register_extension_class4`, tetapi itu asumsi.
- Header Godot versi baru tidak tersedia di lingkungan pengembangan (tanpa Godot dan jaringan), jadi tidak diperiksa terhadap `--dump-gdextension-interface` versi baru.

### Dua proyek contoh siap jalan
Artifact `godot-contoh-linux` dan `godot-contoh-windows` dari workflow `gdext` berisi `godot-contoh-sdk/` (simulasi penuh) dan `godot-contoh-engine/` (NPC, Love, Moral, Random Event mentah). Keduanya dibuat dari hasil ekspor nyata dan sudah dijalankan di Godot headless sebelum diunggah. Untuk membuatnya sendiri: `cargo build --release` lalu `python tools/make_godot_examples.py <folder>`.

### Bukti
- Linux, lokal: `cargo test --release --offline -p hsl-api --test gdext_mock` (HslSim) dan `-p hsl-gdext-engines` (HslEngine, memuat pustaka engine nyata) lolos; `nm -D` menunjukkan `hsl_gdext_init` dan `hsl_gdext_engines_init` diekspor.
- Godot sungguhan, run 50939411078 (`tools/godot_ci.py`), tiap job menjalankan HASIL EKSPOR apa adanya sebagai proyek Godot headless: proyek `tests/godot_native` (HslSim, 13 pemeriksaan), paket `tools/package_sdk.py`, `sdk_export` dan `engine_export` (moral+events) dari server lokal, serta `tools/export_engine.py love`. Semua lolos di Linux dan Windows pada Godot 4.4.1 dan 4.8. Engine yang tidak dipilih memberi galat "tidak disertakan dalam paket ini" dan tidak ada di `bin/`; `hsl_gdext_init` terlihat diekspor (`nm -D`, `dumpbin`).
- Temuan: `JSON.parse_string` Godot menghasilkan semua angka sebagai float, sedangkan engine meminta integer untuk id, tick, dan hitungan; status yang dikirim ulang harus dikonversi: ubah setiap float bulat menjadi int (`fix_ints` di `engine_template/main.gd`; engine menerima int juga untuk field desimal). Ditemukan oleh CI pada percobaan pertama dan kedua (NPC mind, ikatan Love) dan sudah diperbaiki.

Batasan: belum diuji di build ekspor game, Android, macOS (di luar cakupan), maupun editor non-headless.

## Bukti adapter C# (Godot 4.4.1 mono, headless)
Run 50613939475 (`godot.yml`): job Linux dan Windows sukses; 8 pemeriksaan C# + 13 GDScript lolos, "GODOT ADAPTER: LOLOS", kode keluar 0 di Windows.

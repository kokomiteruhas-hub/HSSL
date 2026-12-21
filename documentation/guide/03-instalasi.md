# Instalasi dan konfigurasi

## Prasyarat (sesuai repositori)
| Kebutuhan | Versi / catatan |
|---|---|
| Rust | toolchain 1.97.0 dipakai CI; tanpa crate eksternal untuk inti simulasi |
| C++ Build Tools (Windows) | untuk MSVC; dipakai CI |
| Python 3 | opsional: contoh, validasi skema, pembuat paket SDK |
| TypeScript (`tsc`) | hanya bila mengubah GUI; `desktop/ui/dist/app.js` sudah ikut repositori |
| Tauri CLI v2 | hanya untuk membangun aplikasi desktop |

## Membangun
```
cargo build --release --offline
cargo test --release --offline        # beberapa menit
```
Hasil di `target/release/`: `hsl_api` (pustaka C ABI: `.dll`+`.dll.lib` / `.so`), `hsl_npc`, `hsl_love`, `hsl_moral`, `hsl_events`, serta alat `hsl-server`, `hsl-cli`, `hsl-eval`, `hsl-bench`, `hsl-soak`.

## Menjalankan HSS Lab
- **Windows**: `run-windows.bat` (membangun lalu membuka browser ke server lokal). Aplikasi desktop Tauri dibangun oleh CI (`windows.yml`).
- **Server pengembangan** (Linux/Windows): `target/release/hsl-server --port 8787 --saves saves` lalu buka `http://127.0.0.1:8787`. Hanya mendengarkan 127.0.0.1.
- **CLI tanpa GUI**: `target/release/hsl-cli --npcs 100 --days 30`.

## Konfigurasi dunia
Field `config` pada op `create` (boleh sebagian; field tak dikenal ditolak):
| Field | Bawaan | Rentang | Arti |
|---|---|---|---|
| seed | 1 | bilangan bulat | menentukan seluruh hasil |
| population | 100 | 2..2000 | jumlah NPC |
| employment_rate | 0,75 | 0..1 | kapasitas kerja |
| social_media_rate | 0,7 | 0..1 | proporsi pemakai media sosial |
| start_rainfall | 0,45 | 0..1 | curah hujan awal |
| lifecycle | false | bool | penuaan, kematian, kelahiran, warisan |
| politics | false | bool | pemilu, kebijakan, evolusi norma |
| year_days | 30 | 30..720 | hari per tahun simulasi |
| demography | standar | nama preset atau objek | kelahiran dan kematian; preset standar, stabil, tumbuh, menua, indonesia (lihat [DEMOGRAPHY](#DEMOGRAPHY)); hanya berlaku bila lifecycle aktif |
| norms, events | bawaan | | norma moral dan definisi event (kosong = bawaan) |

Contoh (diverifikasi otomatis oleh `tools/test_help.py`):
```hss-request
{"op":"default_config"}
{"op":"create","seed":7,"config":{"population":30,"lifecycle":true,"politics":true}}
{"op":"version"}
```

## Platform (jujur)
| Platform | Status |
|---|---|
| Linux x86_64 (pustaka, uji C ABI, paket SDK) | Implemented & Tested |
| Windows x64 (DLL, EXE, installer, uji determinisme) | Implemented & Tested di GitHub Actions (`windows.yml`) |
| Android (`libhsl_api.so` aarch64/x86_64) | Built di CI; belum dijalankan di perangkat; APK Planned |
| macOS | Unsupported (di luar cakupan) |

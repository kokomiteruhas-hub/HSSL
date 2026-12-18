# Human Society Simulator Lab (prototipe 0.1)

Laboratorium simulasi masyarakat virtual dengan empat engine Rust independen:
NPC, Love, Moral, dan Random Event. Tanpa LLM, tanpa layanan AI, tanpa jaringan, tanpa dependensi crate eksternal.

**Baca dulu [documentation/STATUS.md](documentation/STATUS.md)**: apa yang sudah diuji dan apa yang belum.

## Menjalankan
Windows (build dan installer diuji di CI): pasang Rust dari https://rustup.rs lalu klik `run-windows.bat`.

Linux/macOS:

    cargo build --release --offline
    ./target/release/hsl-server --port 8787          # GUI di http://127.0.0.1:8787
    ./target/release/hsl-cli --npcs 100 --days 30    # tanpa GUI

GUI sudah terkompilasi di `desktop/ui/dist`. Bila mengubah `src/app.ts`: `cd desktop/ui && tsc -p .`

## Pengujian
    cargo test --release --offline
    python tools/validate_schemas.py <folder-kosong>   # butuh paket jsonschema

## Struktur
    core/        shared, npc_engine, love_engine, moral_engine, random_event_engine, simulation
    modules/     family, social_media, economy, career, social_groups
    persistence/ simpan/muat JSON, migrasi
    api/         kontrak JSON, C ABI, hsl-cli, hsl-server, tests/
    adapters/    generic (C/C++), unity, godot, unreal
    desktop/     ui (HTML/CSS/TS), src-tauri
    schemas/  examples/  tools/  documentation/

Dokumen: [Changelog](CHANGELOG.md) · [Status](documentation/STATUS.md) · [Arsitektur](documentation/ARCHITECTURE.md) · [API](documentation/API.md) · [Integrasi](documentation/INTEGRATION.md) · [Model](documentation/MODEL.md) · [Pengembangan](documentation/PENGEMBANGAN.md) · [Rencana](documentation/ROADMAP.md) · [Player dan Reputasi](documentation/PLAYER.md) · [Riset](documentation/research/README.md)

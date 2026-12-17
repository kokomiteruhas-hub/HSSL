# Panduan pengembangan

## Persiapan
Rust (rustup.rs). Tidak ada crate eksternal untuk inti simulasi. Opsional: Python 3 (contoh dan validasi skema),
TypeScript (`tsc`, bila mengubah GUI), Tauri CLI v2 (aplikasi desktop).

## Perintah
    cargo build --release --offline
    cargo test --release --offline
    ./target/release/hsl-eval [--seeds 10] [--from 1]   # evaluasi perilaku, beberapa menit
    ./target/release/hsl-cli --npcs 100 --days 30
    ./target/release/hsl-server --port 8787

Windows: `run-windows.bat`, atau alur `.github/workflows/windows.yml` (jalan pada tiap push;
tambahkan `[skip ci]` pada pesan commit untuk perubahan dokumen saja).

## Aturan kerja
- Audit sebelum mengubah kode; pertahankan implementasi yang sudah valid.
- Tiap perubahan punya alasan teknis dan tes regresi.
- Tidak ada implementasi dummy. Bedakan Implemented, Built, Tested, Validated, Proposed.
- Jangan menyatakan platform atau adapter berhasil sebelum diuji di sana.
- Kriteria evaluasi ditulis sebelum pengukuran. Setel pada seed 1-10, uji pada seed lain.
- Keempat engine tidak saling bergantung.
- Perubahan format simpanan: naikkan `SCHEMA_VERSION` dan tambahkan langkah migrasi.
- Catat perubahan di `CHANGELOG.md`.

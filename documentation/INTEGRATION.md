# Mengambil engine untuk proyek lain

## 1. Library biner
`cargo build --release` menghasilkan di `target/release/`:

| Kebutuhan | Windows | Linux | Fungsi |
|---|---|---|---|
| Simulasi penuh | hsl_api.dll / .lib | libhsl_api.so / .a | hsl_* |
| NPC Engine | hsl_npc.dll | libhsl_npc.so / .a | hsl_npc_* |
| Love Engine | hsl_love.dll | libhsl_love.so / .a | hsl_love_* |
| Moral Engine | hsl_moral.dll | libhsl_moral.so / .a | hsl_moral_* |
| Event Engine | hsl_events.dll | libhsl_events.so / .a | hsl_events_* |

Header: `adapters/generic/hsl.h` (C) dan `hsl.hpp` (C++). Nama berkas Windows belum diverifikasi.

Menautkan beberapa library **statis** Rust sekaligus dapat menimbulkan simbol ganda; pakai library dinamis, atau `hsl_api` saja.

## 2. Sumber
    python tools/export_engine.py love ../proyekku/hsl     # satu engine + shared
    python tools/export_engine.py all  ../proyekku/hsl     # keempatnya
Proyek Rust lain cukup: `hsl-love = { path = "hsl/love_engine" }`.

## 3. Per engine game
| Target | Berkas | Status |
|---|---|---|
| C / C++ | adapters/generic | diuji (gcc, g++) |
| Python | examples/python/engines.py | diuji |
| Unity (C#) | adapters/unity/HslSimulation.cs | belum diuji (ditunda) |
| Godot .NET | adapters/godot/HslNode.cs + berkas Unity | diuji di CI Linux dan Windows (Godot 4.4.1) |
| Godot GDScript | adapters/godot/gdextension, project_template, engine_template | Rust; diuji dengan Godot palsu (Linux); uji Godot sungguhan menunggu CI (lihat GODOT.md) |
| Unreal | adapters/unreal/HslSubsystem.h | belum diuji (ditunda) |

## Contoh C
    cargo build --release
    gcc -Iadapters/generic examples/c/main.c -Ltarget/release -lhsl_api -lhsl_moral -o demo
    LD_LIBRARY_PATH=target/release ./demo

## Antarmuka adapter
Host bertanggung jawab atas: (1) jam, dengan memanggil `step`; (2) lokasi penyimpanan, lewat `hsl_create`;
(3) tampilan, dengan membaca op proyeksi. Bila memakai engine mandiri, host juga menyimpan state (mind, bond, event state)
dan menyusun kandidat aksi; `core/simulation/src/actions.rs` adalah contoh lengkapnya.
Pemain dapat diwakili sebagai satu ID di state host; tidak ada engine yang mengistimewakannya.

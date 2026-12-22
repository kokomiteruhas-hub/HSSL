# Proyek Godot siap pakai (engine mentah HSS)

Tidak ada langkah kompilasi. Ekstrak paket, buka `godot_project/` di **Godot 4.4 atau lebih baru (edisi standar)**, tekan **F5**.
Hasilnya tercetak di panel Output.

## Isi `bin/`
- `hsl_gdext_engines.dll` / `libhsl_gdext_engines.so`: jembatan GDExtension (kelas `HslEngine`).
- `hsl_npc`, `hsl_love`, `hsl_moral`, `hsl_events` (`.dll` / `libhsl_*.so`): HANYA engine yang Anda pilih saat ekspor.
Jembatan memuat engine dari folder yang sama saat dipakai, jadi engine yang tidak dipilih tidak ikut dalam paket.

## Pemakaian
```gdscript
var eng = HslEngine.new()
var norms = JSON.parse_string(eng.moral(JSON.stringify({"op": "standard_norms"})))
```
Metode: `npc(String)`, `love(String)`, `moral(String)`, `events(String)`. Masukan dan hasil berupa JSON (lihat `docs/`).
Engine yang tidak ada di paket mengembalikan `{"ok":false,"error":"engine <nama> tidak disertakan dalam paket ini"}`.

## Penting: engine ini tidak punya ingatan
Engine mentah tidak menyimpan apa pun. Status NPC (`mind`), ikatan (`bond`), dan status event harus disimpan oleh game Anda
dan dikirim ulang pada panggilan berikutnya (lihat alur `love.new_bond` lalu `love.apply` di `main.gd`).
Tidak ada dunia, waktu, atau populasi di sini; untuk itu gunakan paket SDK penuh.

Uji tanpa tampilan: `godot --headless --path . -- --selftest`.

## Hati-hati: angka di Godot
`JSON.parse_string` membuat semua angka menjadi float (1 menjadi 1.0), sedangkan id, tick, dan hitungan harus bilangan bulat. Sebelum mengirim ulang
status yang diterima dari engine, ubah setiap float yang bulat menjadi int (lihat fungsi `fix_ints` di `main.gd`; engine menerima int juga untuk field desimal).

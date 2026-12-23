# Pemasangan dan menjalankan HSS Lab

## Memasang aplikasi Windows
1. Unduh installer dari hasil build di GitHub (halaman *Actions*, artifact `hsl-windows`).
2. Jalankan installer, lalu buka **Human Society Simulator Lab** dari menu Start.
3. Buka menu **World Configuration**, lalu klik **Buat dunia**.

Installer ini hanya untuk Windows 64-bit. macOS tidak didukung.

Memasang dari sumber (untuk developer) dijelaskan di [Build dan deploy](#15-build-deploy).

## Mengatur dunia
Di **World Configuration** Anda bisa mengatur dunia sebelum membuatnya. Pengaturan yang paling sering dipakai:

| Pengaturan | Arti | Bawaan |
|---|---|---|
| Seed | Angka awal. Seed sama berarti dunia sama | 1 |
| Populasi | Banyaknya NPC (2 sampai 2000) | 100 |
| Siklus hidup (lahir/mati) | Menyalakan penuaan, kematian, kelahiran, dan warisan | mati |
| Politik desa (pemilu) | Menyalakan pemilu, kebijakan, dan perubahan norma | mati |
| Preset (Demografi) | Pola kelahiran dan kematian (hanya jika siklus hidup menyala) | standar |

Penjelasan lengkap tiap pengaturan ada di [Dunia dan waktu](#22-menu-dunia-waktu).

Contoh di bawah dijalankan otomatis oleh pengujian panduan ini:
```hss-request
{"op":"default_config"}
{"op":"create","seed":7,"config":{"population":30,"lifecycle":true,"politics":true}}
{"op":"version"}
```

## Platform yang didukung (apa adanya)
| Platform | Status |
|---|---|
| Linux 64-bit (pustaka, uji C ABI, paket SDK) | Implemented & Tested |
| Windows 64-bit (aplikasi, installer, uji) | Implemented & Tested di GitHub Actions |
| Android (pustaka `.so`) | Hanya dibangun di CI; belum dijalankan di perangkat. Aplikasi Android: Planned |
| macOS | Unsupported |

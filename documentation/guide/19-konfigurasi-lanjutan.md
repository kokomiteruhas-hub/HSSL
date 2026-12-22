# Konfigurasi lanjutan (teknis)

Halaman ini untuk Anda yang ingin mengatur dunia lebih rinci. Pengguna biasa cukup memakai pengaturan bawaan di **World Configuration**.

## Pengaturan dunia (`config` pada perintah `create`)
Semua boleh diisi sebagian. Nama pengaturan yang tidak dikenal akan ditolak.

| Nama | Bawaan | Rentang | Arti |
|---|---|---|---|
| seed | 1 | bilangan bulat | Angka awal. Menentukan seluruh hasil |
| population | 100 | 2 sampai 2000 | Jumlah NPC |
| employment_rate | 0,75 | 0 sampai 1 | Banyaknya lapangan kerja |
| social_media_rate | 0,7 | 0 sampai 1 | Proporsi pemakai media sosial |
| start_rainfall | 0,45 | 0 sampai 1 | Curah hujan awal |
| lifecycle | false | true/false | Penuaan, kematian, kelahiran, warisan |
| politics | false | true/false | Pemilu, kebijakan, perubahan norma |
| year_days | 30 | 30 sampai 720 | Jumlah hari dalam satu tahun simulasi |
| demography | standar | nama preset atau objek | Pola kelahiran dan kematian (hanya jika lifecycle aktif). Preset: standar, stabil, tumbuh, menua, indonesia. Lihat [DEMOGRAPHY](#DEMOGRAPHY) |
| norms, events | bawaan | | Aturan moral dan daftar kejadian (kosong berarti bawaan) |

Contoh (dijalankan otomatis oleh pengujian panduan):
```hss-request
{"op":"default_config"}
{"op":"create","seed":7,"config":{"population":30,"lifecycle":true,"politics":true}}
{"op":"version"}
```

## Demografi singkat
Demografi hanya berlaku jika `lifecycle` aktif. Anda bisa memilih preset (misalnya `"demography":"indonesia"`) atau mengisi sebagian angkanya. Perubahan apa pun membuat nama presetnya menjadi `kustom`. Preset tidak menjamin jumlah penduduk stabil dalam jangka panjang; penjelasan jujurnya ada di [DEMOGRAPHY](#DEMOGRAPHY).

## Nomor versi
| Apa | Nilai |
|---|---|
| Versi API | 1.0 |
| Versi antarmuka C (ABI) | 1.0 |
| Versi format simpanan | 5 |

Simpanan lama dimigrasi otomatis. Simpanan dari versi yang lebih baru ditolak.

## Platform yang didukung
| Platform | Status |
|---|---|
| Linux 64-bit (pustaka, uji C ABI, paket SDK) | Implemented & Tested |
| Windows 64-bit (DLL, exe, installer, uji determinisme) | Implemented & Tested di GitHub Actions |
| Android (pustaka `.so` aarch64/x86_64) | Hanya dibangun di CI; belum dijalankan di perangkat. APK: Planned |
| macOS | Unsupported |

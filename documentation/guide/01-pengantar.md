# Pengenalan HSS, HSS Lab, Raw Engine, dan HSS SDK

**Human Society Simulator (HSS)** mensimulasikan masyarakat virtual: warga (NPC) punya kebutuhan, emosi, ingatan, hubungan, nilai moral, pekerjaan, dan keluarga. Ini **laboratorium simulasi**, bukan game. Seluruh simulasi berjalan lokal, deterministik (seed sama → dunia sama), dan **tanpa LLM, API AI, Ollama, cloud, atau internet**.

## Empat bagian yang perlu dibedakan
| Istilah | Artinya | Ada di |
|---|---|---|
| **Raw Engine** | Empat engine mandiri: NPC, Love, Moral, Random Event. Tiap engine stateless: kirim state, terima state baru. Tidak saling bergantung. | `core/npc_engine`, `core/love_engine`, `core/moral_engine`, `core/random_event_engine` |
| **Simulation Core** | Orkestrator yang merangkai engine dengan modul pendukung (keluarga, ekonomi, karier, kelompok, media sosial, pemain, dialog) menjadi dunia yang berjalan. | `core/simulation`, `modules/*` |
| **HSS SDK** | Runtime yang dibundel ke game Anda: pustaka dinamis dengan C ABI + header + adapter + skema + dokumen. Tidak memuat GUI. | `api` + `tools/package_sdk.py` |
| **HSS Lab** | Aplikasi desktop/web (menu yang Anda lihat sekarang) untuk menjalankan, mengamati, dan menguji simulasi. Bukan dependensi runtime game. | `desktop/` |

## Status fitur: arti label
Dokumen ini memakai label yang sama di seluruh bagian:
| Label | Arti |
|---|---|
| **Implemented & Tested** | Ada di kode dan sudah dijalankan dalam uji nyata (disebutkan di mana). |
| **Implemented but Untested** | Kode ditulis, belum dijalankan di lingkungan sasaran. |
| **Planned** | Direncanakan, belum ada kode. |
| **Unsupported** | Tidak didukung / di luar cakupan. |

Implemented tidak sama dengan Tested. Bila sebuah halaman tidak menyebut hasil uji, anggap belum diuji.

## Prinsip
- **Zero dummy**: setiap angka di layar dihitung dari keadaan simulasi; tidak ada data tiruan.
- **Dapat dijelaskan**: keputusan NPC, perubahan hubungan, dan event menyimpan penyebabnya (lihat *Engine Inspector*, *Event History*).
- **Opt-in**: fitur baru (siklus hidup, politik) mati secara bawaan agar perilaku lama tidak berubah.
- **Offline**: Help Center ini sendiri tersimpan di dalam aplikasi.

Lanjut: [Arsitektur](#02-arsitektur), [Instalasi](#03-instalasi), [Tutorial](#13-tutorial).

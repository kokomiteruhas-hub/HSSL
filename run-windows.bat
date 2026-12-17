@echo off
rem Jalankan lab di browser (butuh Rust + C++ Build Tools). Tanpa Tauri, tanpa unduhan paket.
rem Argumen "nobrowser" menjalankan server saja.
cd /d "%~dp0"
cargo build --release --offline -p hsl-api || exit /b 1
rem buka browser hanya setelah server menjawab (maksimum 30 detik)
if /i not "%~1"=="nobrowser" start "" /b powershell -NoProfile -Command "foreach($i in 1..60){try{(New-Object Net.Sockets.TcpClient('127.0.0.1',8787)).Close();Start-Process 'http://127.0.0.1:8787';break}catch{Start-Sleep -Milliseconds 500}}"
target\release\hsl-server.exe --port 8787 --ui desktop\ui --saves saves

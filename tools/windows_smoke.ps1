# Uji run-windows.bat, lalu pasang installer secara senyap dan uji aplikasinya. Hanya untuk Windows.
$ErrorActionPreference = 'Stop'
function Wait-Api($port) {
    foreach ($i in 1..600) {
        try { return Invoke-RestMethod "http://127.0.0.1:$port/api" -Method Post -ContentType 'application/json' -Body '{"op":"status"}' }
        catch { Start-Sleep -Milliseconds 500 }
    }
    throw "server di port $port tidak menjawab"
}

Write-Host '== run-windows.bat'
$bat = Start-Process cmd.exe -ArgumentList '/c', 'run-windows.bat nobrowser' -PassThru
try {
    if (-not (Wait-Api 8787).ok) { throw 'status tidak ok' }
    $ui = Invoke-WebRequest 'http://127.0.0.1:8787/' -UseBasicParsing
    if ($ui.Content -notmatch 'Human Society Simulator Lab') { throw 'UI tidak tersaji' }
} finally {
    Get-Process hsl-server -ErrorAction SilentlyContinue | Stop-Process -Force
    # cmd bisa sudah keluar sendiri begitu server dimatikan
    Stop-Process -Id $bat.Id -Force -ErrorAction SilentlyContinue
}

Write-Host '== installer'
$setup = Get-ChildItem desktop/src-tauri/target/release/bundle/nsis/*.exe | Select-Object -First 1
if (-not $setup) { throw 'installer tidak ditemukan' }
$p = Start-Process $setup.FullName -ArgumentList '/S' -PassThru -Wait
if ($p.ExitCode -ne 0) { throw "installer gagal: $($p.ExitCode)" }
$exe = Get-ChildItem $env:LOCALAPPDATA, $env:ProgramFiles -Recurse -Filter hsl-desktop.exe -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $exe) { throw 'hsl-desktop.exe tidak terpasang' }
Write-Host "terpasang: $($exe.FullName)"

Write-Host '== aplikasi (WebView2)'
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9222'
$app = Start-Process $exe.FullName -PassThru
try {
    node tools/app_smoke.js
    if ($LASTEXITCODE -ne 0) { throw 'uji GUI aplikasi gagal' }
} finally {
    Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue
}

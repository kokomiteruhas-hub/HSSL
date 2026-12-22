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
$instDir = $exe.DirectoryName
foreach ($f in 'hsl_api.dll','hsl_npc.dll','hsl_love.dll','hsl_moral.dll','hsl_events.dll','hsl_gdext_engines.dll') {
  if (-not (Get-ChildItem $instDir -Recurse -Filter $f -ErrorAction SilentlyContinue)) { Get-ChildItem $instDir -Recurse | ForEach-Object { Write-Host $_.FullName }; throw "pustaka $f tidak ikut terpasang di $instDir" }
}
Write-Host 'pustaka SDK terpasang bersama aplikasi'

Write-Host '== aplikasi (WebView2)'
# WebView2 150+ mengabaikan variabel lingkungan pada proses ber-hak admin (seperti runner CI),
# jadi porta debug dibuka lewat kebijakan mesin, hanya selama uji ini.
$policy = 'HKLM:\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments'
New-Item $policy -Force | Out-Null
New-ItemProperty $policy -Name 'hsl-desktop.exe' -Value '--remote-debugging-port=9222' -PropertyType String -Force | Out-Null
$app = Start-Process $exe.FullName -PassThru
try {
    node tools/app_smoke.js
    if ($LASTEXITCODE -ne 0) {
        Write-Host "aplikasi masih hidup: $(-not $app.HasExited)"
        Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Select-Object -First 1 -ExpandProperty CommandLine
        throw 'uji GUI aplikasi gagal'
    }
} finally {
    Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty $policy -Name 'hsl-desktop.exe' -ErrorAction SilentlyContinue
}

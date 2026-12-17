@echo off
rem Uji C ABI dengan MSVC, lalu catat ekspor dan dependensi DLL. Jalankan dari akar repo setelah cargo build --release.
for /f "usebackq delims=" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -property installationPath`) do set "VS=%%i"
call "%VS%\VC\Auxiliary\Build\vcvars64.bat" || exit /b 1
if not exist out mkdir out
cl /nologo /utf-8 /W3 /Iadapters\generic examples\c\main.c /Fo:out\ /Fe:out\cdemo.exe /link target\release\hsl_api.dll.lib target\release\hsl_moral.dll.lib || exit /b 1
cl /nologo /utf-8 /std:c++17 /EHsc /W3 /Iadapters\generic examples\c\main.cpp /Fo:out\ /Fe:out\cppdemo.exe /link target\release\hsl_api.dll.lib || exit /b 1
set "PATH=%CD%\target\release;%PATH%"
pushd out
cdemo.exe || exit /b 1
cppdemo.exe || exit /b 1
popd
for %%n in (api npc love moral events) do (
  echo === hsl_%%n.dll
  dumpbin /nologo /exports target\release\hsl_%%n.dll | findstr /c:" hsl_" || exit /b 1
  dumpbin /nologo /dependents target\release\hsl_%%n.dll
)

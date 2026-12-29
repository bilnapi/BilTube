@echo off
setlocal EnableExtensions DisableDelayedExpansion
title BTube - Windows x64 builder
cd /d "%~dp0"
if not defined BTUBE_LICENSE_URL set "BTUBE_LICENSE_URL=%BILTUBE_LICENSE_URL%"
if not defined BTUBE_LEASE_PUBLIC_KEY set "BTUBE_LEASE_PUBLIC_KEY=%BILTUBE_LEASE_PUBLIC_KEY%"
if not defined BTUBE_LICENSE_URL (echo Set BTUBE_LICENSE_URL to the HTTPS Worker /v1/check endpoint. & pause & exit /b 1)
if not defined BTUBE_LEASE_PUBLIC_KEY (echo Set BTUBE_LEASE_PUBLIC_KEY to the separate online public key. & pause & exit /b 1)
echo ====================================================
echo   BTube 1.2.21 - Windows 10/11 x64
echo   BUILD SOURCE - create real Windows installer
echo ====================================================
if /i "%PROCESSOR_ARCHITECTURE%"=="x86" if not defined PROCESSOR_ARCHITEW6432 goto :arch
if /i "%PROCESSOR_ARCHITECTURE%"=="ARM64" goto :arch
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo.exe >nul 2>&1 || goto :rust
where rustup.exe >nul 2>&1 || goto :rust
set "NSIS=%ProgramFiles(x86)%\NSIS\makensis.exe"
if not exist "%NSIS%" set "NSIS=%ProgramFiles%\NSIS\makensis.exe"
if not exist "%NSIS%" goto :nsis
where cl.exe >nul 2>&1
if not errorlevel 1 goto :compiler_ready
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" goto :vs
for /f "usebackq tokens=*" %%I in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSROOT=%%I"
if not defined VSROOT goto :vs
call "%VSROOT%\VC\Auxiliary\Build\vcvars64.bat"
if errorlevel 1 goto :error
:compiler_ready
where cl.exe >nul 2>&1 || goto :vs
if not exist "third_party\mpv\libmpv-2.dll" goto :runtime
if not exist "third_party\vulkan\vulkan-1.dll" goto :runtime
echo [1/4] Checking Rust x64 target...
rustup target add x86_64-pc-windows-msvc || goto :error
echo [2/4] Building native x64 app (first build may take a long time)...
cargo build --release --locked --target x86_64-pc-windows-msvc -j 4 || goto :error
if not exist "target\x86_64-pc-windows-msvc\release\btube.exe" goto :error
if not exist "target\release" mkdir "target\release"
copy /y "target\x86_64-pc-windows-msvc\release\btube.exe" "target\release\btube.exe" >nul || goto :error
echo [3/4] Checking 64-bit executable header...
powershell -NoProfile -Command "$f=[IO.File]::OpenRead('target\release\btube.exe'); try {$b=New-Object IO.BinaryReader($f); if($b.ReadUInt16() -ne 0x5A4D){exit 1}; $f.Position=0x3C; $pe=$b.ReadInt32(); $f.Position=$pe; if($b.ReadUInt32() -ne 0x4550 -or $b.ReadUInt16() -ne 0x8664){exit 1}} finally {$f.Dispose()}" || goto :error
echo [4/4] Creating the official NSIS installer...
set "STAGE=%CD%\dist\stage-btube"
if not exist "%STAGE%\vulkan" mkdir "%STAGE%\vulkan"
copy /y "target\release\btube.exe" "%STAGE%\BTube.exe" >nul || goto :error
copy /y "assets\btube.ico" "%STAGE%\BTube.ico" >nul || goto :error
copy /y "third_party\mpv\libmpv-2.dll" "%STAGE%\libmpv-2.dll" >nul || goto :error
copy /y "third_party\vulkan\vulkan-1.dll" "%STAGE%\vulkan\vulkan-1.dll" >nul || goto :error
copy /y "third_party\vulkan\LICENSE.txt" "%STAGE%\vulkan\LICENSE.txt" >nul || goto :error
copy /y "DOC_TRUOC.txt" "%STAGE%\DOC_TRUOC.txt" >nul || goto :error
copy /y "LICENSE" "%STAGE%\LICENSE.txt" >nul || goto :error
if not exist "installer\notices\RUST_DEPENDENCY_NOTICES.txt" (
 powershell -NoProfile -Command "$i=[IO.File]::OpenRead('installer\notices\RUST_DEPENDENCY_NOTICES.txt.gz');$g=New-Object IO.Compression.GZipStream($i,[IO.Compression.CompressionMode]::Decompress);$o=[IO.File]::Create('installer\notices\RUST_DEPENDENCY_NOTICES.txt');try{$g.CopyTo($o)}finally{$o.Dispose();$g.Dispose();$i.Dispose()}" || goto :error
)
for %%F in (THIRD_PARTY_NOTICE.txt RUST_DEPENDENCY_NOTICES.txt GPL-2.0.txt GPL-3.0.txt) do (
 copy /y "installer\notices\%%F" "%STAGE%\%%F" >nul || goto :error
)
powershell -NoProfile -Command "$ErrorActionPreference='Stop'; $c=$env:CARGO_HOME; if(-not $c){$c=Join-Path $env:USERPROFILE '.cargo'}; $q=Get-ChildItem (Join-Path $c 'registry\src\*\qrcode-0.14.1\LICENSE*') -File; if(-not $q){throw 'qrcode license files missing'}; $out=Join-Path $env:STAGE 'THIRD_PARTY_NOTICE.txt'; [IO.File]::AppendAllText($out,[Environment]::NewLine+'qrcode 0.14.1 - MIT OR Apache-2.0'+[Environment]::NewLine); foreach($f in $q){[IO.File]::AppendAllText($out,[Environment]::NewLine+$f.Name+[Environment]::NewLine+[IO.File]::ReadAllText($f.FullName)+[Environment]::NewLine)}" || goto :error
"%NSIS%" /INPUTCHARSET UTF8 /V2 "/DSTAGE_DIR=%STAGE%" "/DOUTPUT_EXE=%CD%\dist\BTube_1.2.21_Setup.exe" "installer\btube.nsi" || goto :error
if not exist "dist\BTube_1.2.21_Setup.exe" goto :error
echo.
copy /y "dist\BTube_1.2.21_Setup.exe" "dist\BilTube_1.2.21_Setup.exe" >nul || goto :error
echo SUCCESS: dist\BTube_1.2.21_Setup.exe
echo Compatibility copy for existing clients: dist\BilTube_1.2.21_Setup.exe
explorer "%~dp0dist"
pause
exit /b 0
:arch
echo This builder is intended for an Intel or AMD x64 Windows PC.
goto :end
:rust
echo Install Rust using https://rustup.rs/ then run this file again.
goto :end
:vs
echo Install Visual Studio Build Tools with Desktop development with C++.
echo https://visualstudio.microsoft.com/visual-cpp-build-tools/
goto :end
:nsis
echo Install NSIS from https://nsis.sourceforge.io/Download
goto :end
:runtime
echo Missing runtime DLLs. Extract the entire ZIP before building.
goto :end
:error
echo BUILD FAILED. No working installer has been verified.
:end
pause
exit /b 1

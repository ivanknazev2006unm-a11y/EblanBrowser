@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0"
title EblanBrowser - Windows build

echo =====================================
echo          EblanBrowser 0.8.1
echo       Windows x64 build + VPN
echo =====================================
echo.

where cargo >nul 2>nul
if errorlevel 1 (
  echo ERROR: Cargo was not found.
  echo Install Rust from https://rustup.rs/ and reopen this window.
  pause
  exit /b 1
)

if not exist "dist" mkdir "dist"

echo Checking Rust project...
cargo check --release
if errorlevel 1 goto failed

echo Running unit tests...
cargo test --release
if errorlevel 1 goto failed

echo Building EblanBrowser...
cargo build --release
if errorlevel 1 goto failed

copy /Y "target\release\eblan_browser.exe" "dist\EblanBrowser.exe" >nul
if errorlevel 1 goto failed

echo Downloading and verifying the embedded VPN engine...
powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\bundle-sing-box.ps1" -Destination "%~dp0dist"
if errorlevel 1 goto failed

echo.
echo BUILD COMPLETE.
echo Keep EblanBrowser.exe and sing-box.exe in the same folder.
echo Output folder: %CD%\dist
pause
exit /b 0

:failed
echo.
echo BUILD FAILED. Review the error messages above.
pause
exit /b 1

@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0"
title EblanBrowser - сборка

echo =====================================
echo          EblanBrowser
echo        Сборка для Windows
echo =====================================
echo.

where cargo >nul 2>nul
if errorlevel 1 (
  echo ОШИБКА: Cargo не найден.
  echo Установите Rust с https://rustup.rs/ и перезапустите это окно.
  pause
  exit /b 1
)

echo Сборка приложения...
cargo build --release
if errorlevel 1 (
  echo.
  echo Сборка завершилась с ошибкой. Проверьте сообщения выше.
  pause
  exit /b 1
)

if not exist "dist" mkdir "dist"
copy /Y "target\release\eblan_browser.exe" "dist\EblanBrowser.exe" >nul
if errorlevel 1 (
  echo Не удалось скопировать EXE в папку dist.
  pause
  exit /b 1
)

echo.
echo ГОТОВО! Исполняемый файл:
echo %CD%\dist\EblanBrowser.exe
pause

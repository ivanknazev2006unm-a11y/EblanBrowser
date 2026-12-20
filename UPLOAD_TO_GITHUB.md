# Обновление EblanBrowser 0.7.1 на GitHub

1. Распакуй архив проекта.
2. Загрузи **содержимое** архива прямо в корень репозитория (не сам ZIP и не дополнительную вложенную папку).
3. Убедись, что в корне видны `Cargo.toml`, `src/`, `assets/`, `build.rs`, `scripts/` и `.github/workflows/build.yml`.
4. Сделай Commit changes.
5. Открой вкладку Actions. Workflow `Build EblanBrowser` запускается автоматически для `main`/`master` или вручную через Run workflow.
6. Дождись шагов `cargo check`, `cargo test`, `cargo build` и `Bundle and verify sing-box VPN engine`.
7. Скачай артефакт `EblanBrowser-windows-x64-with-VPN`. Внутри должны быть `EblanBrowser.exe`, `sing-box.exe` и уведомление о сторонней лицензии. Держи оба EXE в одной папке.

Для локальной сборки Windows запусти `build_windows.bat`. Нужны Rust stable 1.92+, Visual Studio Build Tools с MSVC C++ и Microsoft Edge WebView2 Runtime.

Для VPN импортируй sing-box JSON профиль провайдера в Настройки → VPN. Сам браузер не предоставляет VPN-сервер или подписку; VPN применяется только к вкладкам EblanBrowser.

Для AI-помощницы установи Ollama и скачай модель, например `ollama pull qwen3:8b`, либо укажи совместимый облачный API в Настройки → Нейросеть. Модель и её веса в EXE не включены.

Не загружай `target/` и `dist/` в репозиторий: они создаются при сборке.

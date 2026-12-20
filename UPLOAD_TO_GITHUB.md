# Загрузка EblanBrowser 0.5.1 на GitHub

1. Распакуй архив.
2. Загрузи **содержимое** папки проекта в корень репозитория (не архив целиком).
3. Проверь, что в корне видны `Cargo.toml`, `src/`, `assets/`, а workflow находится в `.github/workflows/build.yml`.
4. Сделай Commit changes.
5. Открой вкладку Actions. Workflow `Build EblanBrowser` запустится автоматически на `main`/`master` или вручную через Run workflow.
6. После успешного запуска открой завершённый workflow и скачай Artifact `EblanBrowser-windows-x64`.

Для локальной сборки Windows запусти `build_windows.bat`. Нужны Rust stable, MSVC Build Tools и WebView2 Runtime.

Не загружай папки `target/` и `dist/` в репозиторий: они создаются при сборке.

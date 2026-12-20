# Загрузка EblanBrowser 0.6.1 на GitHub

1. Распакуй архив `EblanBrowser_0.6.1_searchbar-avatar-ui.zip`.
2. Загрузи **содержимое** архива прямо в корень репозитория (не сам ZIP и не дополнительную вложенную папку).
3. Проверь, что в корне видны `Cargo.toml`, `src/`, `assets/`, `build.rs` и `.github/workflows/build.yml`.
4. Сделай Commit changes.
5. Открой вкладку Actions. Workflow `Build EblanBrowser` запустится автоматически для `main`/`master` или вручную через Run workflow.
6. Дождись шагов `cargo check`, `cargo test` и `cargo build`.
7. После успешного запуска открой завершённый workflow и скачай Artifact `EblanBrowser-windows-x64`.

Для локальной сборки Windows запусти `build_windows.bat`. Нужны Rust stable, Visual Studio Build Tools с MSVC C++ и Microsoft Edge WebView2 Runtime.

Не загружай папки `target/` и `dist/` в репозиторий: они создаются при сборке.

**Важно:** в проекте верхняя адресная строка встроена непосредственно в `src/main.rs`; отдельные `toolbar_inline.js` и `home_inline.js` не нужны для сборки.

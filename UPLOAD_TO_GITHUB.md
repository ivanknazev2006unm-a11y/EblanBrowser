# Как обновить EblanBrowser до 0.8.0

1. Распакуй архив.
2. Загрузи **содержимое** папки `EblanBrowser_0.8.0` в корень репозитория GitHub с заменой прежних файлов.
3. Убедись, что существует `.github/workflows/build.yml`.
4. Нажми Commit changes.
5. Открой Actions и дождись `cargo check`, тестов и `cargo build`.
6. Скачай artifact `EblanBrowser-0.8.0-windows-x64-with-VPN`. В нём должны быть `EblanBrowser.exe` и `sing-box.exe`. Не запускай браузер отдельно от sing-box, если хочешь использовать VPN.

В настройках EblanBrowser открой `Основные → Импортировать избранное`, чтобы перенести bookmarks/favorites из Edge. Пароли, cookies и history не импортируются.

В `Нейросеть` укажи endpoint, модель с function calling и API key (если нужен). Для OpenRouter endpoint: `https://openrouter.ai/api/v1`. Ключ не добавляй в GitHub.

# Changelog

## 0.8.3 — browser chrome, session and navigation fixes

- Moved the injected browser toolbar to a fixed top overlay so host-page flex/grid/sticky styles (notably YouTube) no longer control its position.
- Added a dedicated layout spacer so page content starts below the toolbar instead of being covered.
- Added restore-on-startup for the last open tabs and the previously active tab.
- Added automatic persistence when ordinary settings controls change; API keys still require an explicit save.
- Wired mouse Back/Forward buttons to WebView navigation.
- Note: the Windows page engine remains WebView2; this is not a standalone Chromium fork and still requires Microsoft Edge WebView2 Runtime.

# EblanBrowser — история изменений

## 0.8.2 — исправление проверки AI API и окно нейросети

- Удалены быстрые кнопки выбора порта; используется одно редактируемое поле API endpoint.
- Переработана вкладка «Нейросеть»: компактные карточки, поля endpoint / модели / API key, отдельный индикатор состояния подключения.
- Проверка API выполняется в отдельном потоке с connect timeout 2 секунды и общим timeout 6 секунд. Для localhost обходятся системные HTTP-прокси.
- Если `GET /models` не поддерживается (404/405), выполняется короткая проверка `POST /chat/completions` с выбранной моделью.
- Добавлен UI-watchdog на 8 секунд, уникальный request ID и автоматическое разблокирование кнопки; поздние ответы от старых проверок игнорируются.
- Результат проверки передаётся в окна вкладок, чтобы не теряться при смене активной вкладки.

## 0.8.1

- Настройки локального OpenAI-compatible API и обнаружение моделей.
- Поддержка локального AI endpoint и хранения ключа в профиле.
- Добавлен браузерный VPN на sing-box, пользовательский фон и импорт избранного Edge.

## 0.8.0

- Вкладки браузера, история AI-чата, tool calling и импорт Edge bookmarks.
- Персонализированная модель Миры, темы оформления и загрузки.

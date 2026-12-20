# Changelog

## 0.8.5
- YouTube and other sites that replace their top-level document receive an idempotent toolbar re-install after navigation completion.
- Blank popups are no longer allowed to create detached native windows; popup navigation stays inside the tabbed browser.
- Closing the last tab creates a fresh Home tab instead of silently reusing the existing tab.
- Normal browser startup always opens Home. The previous session is saved on orderly exit and can be restored explicitly from the browser menu.
- Added a visible "Restore previous session" command when a restorable session exists.

## 0.8.4
- Moved the new-tab button out of the horizontally scrolling tab list so it remains stable and aligned.
- Reworked toolbar placement: the browser bar stays fixed while the document root reserves its height; removed the injected flex/grid spacer that could distort sites.
- Made address-bar navigation use the WebView's direct URL navigation, with IPC fallback.
- Added a WebView2 IPC fallback bridge for browser commands.
- Reworked settings navigation with delegated click handling, explicit active-state updates, and a reset scroll position.
- Improved settings-panel flex sizing and scrolling.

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

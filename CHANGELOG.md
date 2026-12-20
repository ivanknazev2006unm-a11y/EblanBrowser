# Changelog

## 0.5.1
- Fixed the blank start page on Windows by writing the built-in home screen to `%APPDATA%\EblanBrowser\home.html` and loading it with a normal `file://` navigation instead of WebView2 `NavigateToString`.
- Allow only the exact generated local home-page URL through the navigation filter; other local-file navigation remains blocked.
- If the local home page cannot be written, fall back to Yandex instead of showing an empty window.
- Added the `url` crate for correct Windows file URL escaping (including spaces and non-Latin user profile paths).

# История изменений

## 0.5.0
- Реализовано перетаскивание вкладок для изменения порядка.
- Исправлено применение тем к браузерным панелям через наследуемые CSS-переменные.
- Исправлено значение `select` для масштаба 100% и 200%.
- Добавлен индикатор активных загрузок на кнопке загрузок.
- Добавлена безопасная маршрутизация разрешённых внешних URI-схем (mailto, tel, Happ и VPN-профили) к системным приложениям.
- Исправлена привязка callback завершения скачивания при одинаковых URL: сначала используется путь сохранённого файла.
- Исправлен callback разрешений Wry 0.58.2: используется `PermissionResponse::Default`.

## 0.4.0
- Добавлена верхняя панель вкладок с независимыми WebView.
- Добавлены менеджер загрузок, настройки, темы и боковая анимированная помощница.
- Добавлена передача ссылок/профилей в Happ.
- Удалены плитки быстрого доступа с домашней страницы.

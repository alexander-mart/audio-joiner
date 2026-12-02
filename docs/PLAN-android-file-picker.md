# Системный выбор файла на Android

Сейчас аудио попадает в приложение двумя путями: лист «Поделиться» (`ACTION_SEND` / `ACTION_SEND_MULTIPLE` в [src-tauri/mobile/android/AndroidManifest.xml](../src-tauri/mobile/android/AndroidManifest.xml) и [ShareReceiveActivity.kt](../src-tauri/gen/android/app/src/main/java/com/audiojoiner/app/ShareReceiveActivity.kt)) и перетаскивание на Linux в [AssignTopic.svelte](../src/lib/screens/AssignTopic.svelte). Кнопка, которая открывает проводник телефона, отсутствует. `import_files` в [commands.rs](../src-tauri/src/commands.rs) умеет принять уже скопированный путь и положить заметку во входящие.

SPEC запрещает лишние плагины Tauri. `tauri-plugin-dialog` не добавляем. `<input type="file">` в Android WebView не открывает проводник без `onShowFileChooser`.

## Замысел реализации

- Кнопка «Выбрать файлы» на экране входящих. На Android (`Android` в user agent WebView) она вызывает новую команду уже существующего `AudioJoinerPlugin`. На Linux кнопка не показывается: там по-прежнему перетаскивание.
- Команда запускает `ACTION_OPEN_DOCUMENT` + `CATEGORY_OPENABLE`, `EXTRA_ALLOW_MULTIPLE`, MIME `audio/*` и `application/octet-stream`. Это системный проводник (DocumentsUI / «Файлы»), не лист «Поделиться». Отмена пользователем — пустой результат без ошибки.
- Результат обрабатывается тем же `ShareMimeValidator` и `ShareFileCopier`, что и шаринг: MP3 и M4A/AAC, иначе уже существующая строка отказа. Поток копируется во временный каталог приложения. Исходный файл и постоянный доступ к URI не нужны.
- Фронтенд передаёт полученные пути в существующий `import_files`. Повторный хеш не создаёт вторую заметку. Файлы остаются во входящих, пока не выбрана тема. Шаринг из диктофона не меняется.

```mermaid
flowchart LR
  button[ChooseFiles]
  picker[OpenDocument]
  copy[ShareFileCopier]
  importCmd[import_files]
  inbox[Inbox]
  button --> picker --> copy --> importCmd --> inbox
```
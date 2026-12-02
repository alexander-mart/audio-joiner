# Реализация MVP через workflow

Репозиторий сейчас только [README.md](../README.md) и [SPEC-mvp-v0.0.1.md](../SPEC-mvp-v0.0.1.md). Код по SPEC ещё не писали. После подтверждения плана workflow пишется в [.bb/workflows/implement-mvp.js](../.bb/workflows/implement-mvp.js), валидируется и запускается в фоне. SPEC не переписываем и `docs/SPEC.md` не создаём.

Провайдер только Cursor (`acp-cursor`). Pi и Timeweb не используем. Реализация: `model: "composer-2.5"`, `reasoningLevel: "medium"` (у Composer 2.5 только этот уровень). Финальная сверка со SPEC: Cursor `grok-4.7` / `medium`. Модель в списке More, в каталоге она selected-only. Явный кортеж в скрипте workflow её не видит, поэтому агент аудита модель не указывает и наследует этот тред: проектный дефолт уже `acp-cursor` / `grok-4.7` / `medium`.

## Как устроен прогон

Воркеры делят один каталог, отдельных worktree нет. Параллель только после каркаса и только по непересекающимся файлам. Общие `lib.rs`, `Cargo.toml` и корень UI трогает один агент за раз.

```mermaid
flowchart LR
  scaffold[Scaffold]
  planMod[Chunk planner]
  db[SQLite and commands]
  audio[Linux ffmpeg audio]
  ui[Svelte screens]
  android[Android share and codec]
  integrate[Integrate and cargo test]
  audit[Spec audit]
  scaffold --> planMod
  scaffold --> db
  scaffold --> audio
  scaffold --> ui
  scaffold --> android
  planMod --> integrate
  db --> integrate
  audio --> integrate
  ui --> integrate
  android --> integrate
  integrate --> audit
```

Фазы в `meta.phases`: Scaffold, Implement, Integrate, Audit.

1. **Scaffold** — один агент. Tauri 2, Svelte 5, Vite, TypeScript, Tailwind 4, только нужные куски shadcn-svelte. Без SvelteKit, Node-сервера, ffmpeg в пакете, React. Пустые модули и контракт команд, чтобы следующие агенты не дрались за одни файлы. README приводится к локальному приложению из SPEC (сейчас там PWA и 1,3×).
2. **Implement** — `parallel` из пяти агентов, каждому свой каталог:
   - планировщик чанков и тесты: предел 29 минут, тишина 0,4 с входит в предел, длинная запись режется ровно по пределу, хвост остаётся открытым, полный кусок не подмешивается;
   - SQLite: Topic, Note, Join, хеш, входящие без темы, снимки состава;
   - Linux: системные `ffmpeg`/`ffprobe`, PCM, тишина, MP3 моно 64 kbps и Markdown состава;
   - экраны на английском: Assign topic, Topics, Topic, Chunks, Settings, History; drag-and-drop без отдельного DnD-фреймворка;
   - Android: `ACTION_SEND` / `ACTION_SEND_MULTIPLE`, MP3 и M4A/AAC, MediaExtractor/MediaCodec и узкий libmp3lame, arm64 release. Сборку APK в этом прогоне не требуем: SDK может отсутствовать.
3. **Integrate** — один агент собирает команды Tauri и чинит код. Фаза 2 (1,3×, Piper, транскрибация, аккаунты, синхронизация, Windows, PWA) не входит. Тяжёлые команды он не запускает на `pc`.
4. **Audit** — один агент Cursor Grok 4.7 medium только читает и возвращает дыры относительно SPEC. Код не правит. Если найдёт блокеры, это отдельный следующий прогон, а не бесконечный цикл в этом скрипте.

Каждый агент получает кусок SPEC в промпте и запрет коммитить. Скрипт валидируется через `bb workflows validate`, затем стартует `bb_workflow_run`. В ответ попадает его `previewDirective` одной строкой. Коммиты кода не делаем, пока отдельно не попросите.

## Где тяжёлое

Правки остаются в checkout на машине `pc` (`host_nwtew9qpe5`, `/home/person/p/audio-joiner`): воркеры workflow живут в окружении этого треда. Установка тулчейна, `cargo test`, сборка фронта и прогон ffmpeg идут на уже подключённом облачном ПК `host_tpn2tieq5h` (имя `20dd16fd6868`, ядро `cloud-amd64`). Команды туда отправляет Integrate через `bb terminal run --machine host_tpn2tieq5h`.

На облаке сейчас есть git и Node, нет Rust, ffmpeg и копии репозитория. Свободно около 4 ГБ из 30. Перед сборкой туда синхронизируется рабочее дерево и ставятся rustup и ffmpeg. Android SDK не ставим. Scaffold и Implement только пишут файлы и ничего не собирают локально. Если места на облаке не хватит, сборку останавливаем и говорим об этом, а не переносим её на `pc`.

Когда Linux-бинарник собрался, Integrate публикует его GitHub Release и возвращает ссылку на скачивание. APK не публикуем. Остальной код на GitHub не пушим.

## Где смотреть прогресс

Живой ход агентов — карточка прогона в этом чате. Она появляется после старта и группирует агентов по фазам Scaffold, Implement, Integrate, Audit. У каждого агента свой label.

В боковой ленте этих агентов нет: воркеры workflow скрытые и не создают папку. Канбан этого треда — статус всей задачи, не отдельных агентов. Короткий статус по запросу снимается `bb workflows status <run-id>` и приносится в этот чат.

## Шаги запуска

- Написать `.bb/workflows/implement-mvp.js`: реализация на composer-2.5, аудит на Cursor `grok-4.7` medium, тяжёлые команды только на `host_tpn2tieq5h`.
- Провалидировать скрипт и запустить workflow, отдать previewDirective.

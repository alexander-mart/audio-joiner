# Context

## Goal
Все планы проекта лежат в `docs/PLAN-*.md`; канон — `origin/main`.

## Modified Files
- `docs/PLAN-*.md`: перенос из корня + новый `PLAN-android-file-picker.md`.
- `.bb/workflows/fix-linux-black-screen.js`, `implement-mvp.js`: пути к планам в `docs/`.

## Decisions
Имена `PLAN-<topic>.md` только под `docs/`. Корень репозитория для планов не используем. Реализация file picker — по `docs/PLAN-android-file-picker.md`, отдельным коммитом.

## Current State
Планы: `android-file-picker`, `linux-black-screen`, `mvp-workflow`, `redmi-7a`. Android file picker и приём из диктофона реализованы. Длительность на Android берётся из MediaExtractor: у платформы нет ffprobe. Очередь шаринга — `pending-share.json` в `app_data_dir`. Версия релиза 0.1.3.

## Next Step
Проверить на Redmi 7A APK `audio-joiner-0.1.3-armeabi-v7a.apk`: выбор файлов, отмена picker, шаринг MP3 из диктофона, дедуп по хешу. Перед установкой удалить предыдущую сборку: ключ подписи каждый раз новый.
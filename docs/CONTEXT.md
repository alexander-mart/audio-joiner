# Context

## Goal
Все планы проекта лежат в `docs/PLAN-*.md`; канон — `origin/main`.

## Modified Files
- `docs/PLAN-*.md`: перенос из корня + новый `PLAN-android-file-picker.md`.
- `.bb/workflows/fix-linux-black-screen.js`, `implement-mvp.js`: пути к планам в `docs/`.

## Decisions
Имена `PLAN-<topic>.md` только под `docs/`. Корень репозитория для планов не используем. Реализация file picker — по `docs/PLAN-android-file-picker.md`, отдельным коммитом.

## Current State
Планы: `android-file-picker`, `linux-black-screen`, `mvp-workflow`, `redmi-7a`. Код picker не реализован.

## Next Step
Реализация Android file picker по `docs/PLAN-android-file-picker.md`.
# Context

## Goal
Процесс агентов и файл состояния лежат на origin/main.

## Modified Files
- `.cursor/rules/workflow.mdc`: канонический процесс. Коммит `dcbb4c1`.
- `docs/CONTEXT.md`: handoff. Первый коммит файла — `cd55cc8`.

## Decisions
Коммиты делают сабагенты `acp-cursor` / `composer-2.5` / `medium`. Сначала прочие локальные изменения, затем отдельно файл правила. Сценарии в `.bb/workflows/` в репозиторий не входят.

## Current State
`main` и `origin/main` на `cd55cc8`. Поверх правила лежит `4613ee6` (сохранение ABI APK) и `cd55cc8`. Workflow `wfr_bd05b915-9b91-43c6-9990-2f9bcdbaa66c` запушил этот файл. Локально неотслеживаемые только `.bb/workflows/commit-context.js` и `.bb/workflows/commit-then-rule.js`.

## Next Step
Открытого шага нет. Следующая задача идёт по `.cursor/rules/workflow.mdc`.

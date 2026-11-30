# Context

## Goal
Правило процесса агентов лежит в git и на origin.

## Modified Files
- `.cursor/rules/workflow.mdc`: канонический процесс (контекст, handoff, параллельные правки, коммиты через Composer 2.5). Коммит `dcbb4c1`.

## Decisions
Сабагенты для коммитов: `acp-cursor` / `composer-2.5` / `medium`. Сначала пушатся прочие локальные изменения, затем отдельно этот файл правила. Сценарий workflow в `.bb/` в репозиторий не входит.

## Current State
`main` и `origin/main` на `dcbb4c1`. Workflow `wfr_2c1b781e-6a21-4620-8ff8-25b54922f7bd` завершился успешно: других файлов для первого коммита не было. Неотслеживаемый локальный файл: `.bb/workflows/commit-then-rule.js`.

## Next Step
Дальше агенты следуют `.cursor/rules/workflow.mdc`. Этот файл состояния коммитит отдельный сабагент Composer 2.5.

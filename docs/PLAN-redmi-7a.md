# Redmi 7A: пакет armeabi-v7a

Redmi 7A (pine, Snapdragon 439) имеет 64-битный процессор, но прошивка Xiaomi — 32-битная: `ro.product.cpu.abi=armeabi-v7a`. Текущий релиз v0.1.0 содержит только `arm64-v8a`, поэтому установщик MIUI на Android 10 пишет «Не удалось установить приложение» (`INSTALL_FAILED_NO_MATCHING_ABIS`).

Второе исправление в том же релизе: AGP 8.7 кладёт `.so` несжатыми. Установщик Android 10 такой пакет часто отклоняет. В `scripts/prepare-android-ci.sh` после `tauri android init` выставляется `jniLibs.useLegacyPackaging = true`.

## Что меняется

- Версия 0.1.1, `versionCode` 2.
- Rust-цели: `armv7-linux-androideabi` и `aarch64-linux-android`. Init запоминает установленные цели, поэтому armv7 ставится до `scripts/prepare-android-ci.sh`.
- Два подписанных APK. Каждая команда `tauri android build --target` перезаписывает один и тот же `app-universal-release-unsigned.apk`, поэтому файл копируется сразу после своей сборки:
  - `audio-joiner-0.1.1-armeabi-v7a.apk` — Redmi 7A.
  - `audio-joiner-0.1.1-arm64-v8a.apk` — 64-битные телефоны.
  Сборка падает, если в копии нет её `.so`.
- Ключ подписи по-прежнему новый на каждую сборку. Уже стоящую копию Android попросит удалить перед обновлением. На Redmi 7A старой установки нет.

## Где собирать

Локальный `pc` (`host_nwtew9qpe5`) для этой сборки не используем.

Облако `host_tpn2tieq5h`: на диске 30 ГБ занято около 29 ГБ, свободно меньше 1 ГБ. Снаружи контейнера место не освободить. Внутри можно удалить только старые остатки, если никто их не собирает: `/tmp/audio-joiner`, `/tmp/debparts`, `/tmp/node-gyp-tmp-*`. Не трогать `/tmp/bb-host-*`, `/data/bb-machine`, rustup и чужой живой `cargo`/`gradle`. После очистки SDK и NDK всё равно не влезают (нужно около 6 ГБ). Пока свободно меньше 6 ГБ, SDK на облако не ставим.

Релиз собирает GitHub Actions (репозиторий публичный, раннеры бесплатные): тег `v0.1.1` запускает `.github/workflows/android-apk.yml`. Если облако всё же опубликует релиз с фразой `Built on host_tpn2tieq5h`, Actions эту сборку пропустит.

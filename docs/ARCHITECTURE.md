# Архитектура Ады / Ada

## Решения

- Windows 10 22H2 / Windows 11 x64 — первая целевая матрица. ARM64 и другие ОС отдельно после проверки зависимостей.
- Продуктовый код на Rust, Cargo workspace, MSVC toolchain. Один GUI EXE, внутренние потоки, без Windows-службы, внешнего лаунчера, Electron, WebView, npm, Python и отдельного ASR-сервера. Нативная библиотека Vosk (C/C++) и модель — допустимые пакетные зависимости, не отдельные процессы. Полностью Rust ASR — исследовательская альтернатива после сравнительных тестов.
- Интерфейс: компактный Win32 с программной отрисовкой/GDI; сравнить с egui/eframe в прототипе, не принимать зависимость от GPU как обязательную. Windows bindings: windows/windows-sys. Оверлей — отдельное окно того же процесса, без фокуса и перехвата мыши, DPI/монитор Dota, без внедрения в игру. Эксклюзивный fullscreen не гарантируется.
- Аудио: CPAL/WASAPI shared по умолчанию, прямой WASAPI только при подтверждённой необходимости. Выбор endpoint, горячее подключение и смена устройства. Нативная частота и формат устройства, mono PCM, однократное качественное преобразование частоты только по контракту движка, ограниченный кольцевой буфер, никаких блокирующих операций в callback. Сохранить предварительный буфер 250 мс и проверить задержку/дедупликацию. В 1.1.2a getUserMedia запрашивает echoCancellation=true, noiseSuppression=true и mono; AudioWorklet агрегирует 1024 отсчёта, а Vosk получает частоту AudioContext. Нативный захват не гарантирует эквивалентную обработку: сравнить raw и DSP, опциональное шумоподавление, усиление и эхоподавление при наличии корректного render reference. Не форсировать 48 кГц всем устройствам и не выполнять двойной ресемплинг. [Аудио и модели](AUDIO_AND_MODELS.md).
- GSI: локальный HTTP только loopback, официальный формат GSI, собственный токен с проверкой, лимит тела и времени, проверка свежести, типизированный snapshot, отдельное подтверждение состояния игры и результата отправки ввода. OBS-выдача опциональна, не нужна для GUI/ASR.
- Настройки: serde JSON, версионированная схема, атомарное сохранение и backup. Импорт прежнего config.json только после явного выбора, оригинал не менять; новый каталог данных отдельно. Импорт Steam/Dota только для чтения; не переписывать индивидуальные бинды и Quickcast. Конфликтующие LaunchOptions только по отдельному подтверждённому сценарию при закрытом Steam, после проверки аккаунта и резервной копии.
- Установщик: один офлайн EXE (NSIS как исходный кандидат), содержит приложение, модель, библиотеки, лицензии и необходимые VC runtime компоненты при необходимости. Проверить статический CRT/совместимость ABI; не обещать один физический файл после установки. Ярлык, обновление, ремонт, деинсталляция с сохранением данных по умолчанию, запуск после установки без повышения. Хеши, SBOM, подпись при наличии сертификата. Никаких скачиваний зависимостей при обычном запуске.

## Границы модулей

```text
crates/
  core/          типы, команды, настройки, состояние, безопасное тестирование
  audio/         WASAPI capture, ring buffer, resampler
  speech/        recognizer trait, native Vosk adapter, model registry, grammar, results
  dota/          GSI, discovery, read-only bindings, launch settings
  platform/      Windows process identity, permissions, window/tray lifecycle
  ui/            settings, support, native overlay
  app/           composition root, supervisor, single-instance
assets/          model manifest, fonts, icon, phrases (with provenance)
tools/model/     external preparation, adaptation, packaging, validation and benchmarking
installer/       offline package, update/repair/uninstall
tests/           parity fixtures, audio, mock GSI, Windows integration
docs/
```

Dependency direction: ui/audio/speech/dota/platform -> core; app wires ports and adapters. No cyclic crate dependencies. Unsafe/FFI limited to audited wrappers. Model/audio/GSI lifecycle independent of GUI; shutdown closes streams and workers predictably. Bounded queues, typed errors, cancellation, monotonic timing, no busy waits.

## Права и безопасность

SendInput subject to UIPI: equal or lower integrity target. Detect token integrity level, verified process identity and foreground window; not merely window title or elevation flag. Normal asInvoker by default. If Dota is elevated, explain and offer normal restart of Steam/Dota or explicit UAC-approved relaunch of the application. Cancel input when rights are incompatible or unknown; preserve speech test and manual control. No silent elevation, kernel driver, injection, VAC bypass, changes to UAC, or permanent privileged service. Elevated mode must not consume untrusted external commands; threat-model local HTTP/GSI and disable privileged external control. Do not promise acceptance by the game. Steam rules apply.

## Проверки и ресурсы

All app logic is Rust; vendor components are tracked separately. Pin versions and Cargo.lock. Before release: cargo fmt, clippy, tests, audit/deny, license inventory, build, clean-machine offline install/upgrade/uninstall, real Win10/11 training tests. Baseline compare 1.1.2a on same devices: process-tree RAM, idle CPU, GPU usage, startup-to-ready, audio overruns, recognition accuracy, latency p50/p95/p99. Targets (not measurements): no dedicated VRAM dependency, idle CPU <1% on reference desktop, lower RAM than Electron version, installer <=100 MiB if feasible, startup <=3s warm on reference SSD, processing real-time on reference CPU. Revise after measurements, never trade recognition correctness for size.

## References

- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput
- https://github.com/microsoft/windows-rs
- https://github.com/RustAudio/cpal
- https://docs.rs/vosk/latest/vosk/
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-updatelayeredwindow
- https://store.steampowered.com/subscriber_agreement/

## Replaceable recognition models

Recognition backend is independent of command parsing. A versioned model manifest declares backend, model format, language, supported PCM/sample rate, capabilities, provenance/license and hashes. V2 is a replaceable compatibility/fallback candidate, not an architectural dependency. Select release default by measured Russian intent quality, resource use and distribution compatibility. Import only compatible data files, not arbitrary DLLs/plugins/scripts; validate archives, limit extracted size and entries, reject traversal/symlinks, verify hashes and load/test before atomic activation. Switching is explicit, drains recognition safely, and leaves previous working model available. Native Vosk is an existing comparison baseline; other engines require a compiled and tested adapter, not merely a different file extension. Optional external tooling for text/phonetic graph adaptation and acoustic training is separate from the installer. No recording/upload/training without explicit user action. See [AUDIO_AND_MODELS.md](AUDIO_AND_MODELS.md).

## Universal input platform

The command interpreter selects a hero catalog independently of universal commands. Grid, gaze, cursor and later head/hand are separate targeting providers. Speech, intent interpretation and target resolution never issue OS input directly. All commands are explicit user intents; real input integration remains a later gated milestone. See [ADA.md](ADA.md) and [RESEARCH.md](RESEARCH.md).

## Самостоятельность — обязательное архитектурное решение

Ada is not an Invoker rewrite or an Electron port. All modules, contracts and persistent state are Ada-owned. References (Voice Invoker 1.1.2a and portable QueenOfPain archive) establish examples of workable behavior, not an implementation mandate. No monkey patching, runtime patches to either reference, no required reference executable/files/config/IPC. Do not copy unlicensed source or binary assets. Legacy regression fixtures and independently acquired compatible model data are allowed, optional and provenance-tracked. Dependency-free core tests must run without either application or their model archives. The no-hero state contains no hero-specific commands. Numbered ability slots and items have neutral types; hero-specific mechanics resolve through explicit hero capabilities and current validated state. A hero module must not change universal command, microphone, window, input, or UI contracts. Prefer declarative capability metadata and an isolated strategy only for genuinely distinct mechanics (Invoker invocation is such a strategy). No names `quas/wex/exort/invoke` in general bindings or UI configuration except within the Invoker module. [Review gate](../AGENTS.md) and [reference audit](REFERENCE_AUDIT.md).

## Current product scope and handoff
Full voice accessibility for permitted private custom games, explicit user intentions only. Independent fast typed path plus optional bounded semantic classifier/LLM and TTS, both through common context validator. No autonomous decisions or required GPU/LLM. Distinguish unknown/absent/not-visible, no hidden game data; no guessed bindings/pixels. See [MASTER_PLAN.md](MASTER_PLAN.md) and [PROJECT_STATUS.md](PROJECT_STATUS.md).

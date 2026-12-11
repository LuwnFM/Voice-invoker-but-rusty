# Архитектура Voice Invoker Rust

## Решения

- Windows 10 22H2 / Windows 11 x64 — первая целевая матрица. ARM64 и другие ОС отдельно после проверки зависимостей.
- Продуктовый код на Rust, Cargo workspace, MSVC toolchain. Один GUI EXE, внутренние потоки, без Windows-службы, внешнего лаунчера, Electron, WebView, npm, Python и отдельного ASR-сервера. Нативная библиотека Vosk (C/C++) и модель — допустимые пакетные зависимости, не отдельные процессы. Полностью Rust ASR — исследовательская альтернатива после сравнительных тестов.
- Интерфейс: компактный Win32 с программной отрисовкой/GDI; сравнить с egui/eframe в прототипе, не принимать зависимость от GPU как обязательную. Windows bindings: windows/windows-sys. Оверлей — отдельное окно того же процесса, без фокуса и перехвата мыши, DPI/монитор Dota, без внедрения в игру. Эксклюзивный fullscreen не гарантируется.
- Аудио: CPAL/WASAPI shared либо прямой WASAPI после прототипа, выбор endpoint, горячее подключение и смена устройства. Фактическая частота устройства (часто 48 кГц), преобразование в mono PCM 16 кГц при необходимости, качественный ресемплинг, ограниченный кольцевой буфер, никаких блокирующих операций в audio callback. Локальный Vosk через нативную библиотеку, ограниченная грамматика, профилирование частичных/финальных результатов и дедупликации.
- GSI: локальный HTTP только loopback, прежний формат и токен с проверкой, лимит тела и времени, проверка свежести, типизированный snapshot, отдельное подтверждение состояния игры и результата отправки ввода. OBS-выдача опциональна, не нужна для GUI/ASR.
- Настройки: serde JSON, версионированная схема, атомарное сохранение и backup. Импорт прежнего config.json только после явного выбора, оригинал не менять; новый каталог данных отдельно. Импорт Steam/Dota только для чтения; не переписывать индивидуальные бинды и Quickcast. Конфликтующие LaunchOptions только по отдельному подтверждённому сценарию при закрытом Steam, после проверки аккаунта и резервной копии.
- Установщик: один офлайн EXE (NSIS как исходный кандидат), содержит приложение, модель, библиотеки, лицензии и необходимые VC runtime компоненты при необходимости. Проверить статический CRT/совместимость ABI; не обещать один физический файл после установки. Ярлык, обновление, ремонт, деинсталляция с сохранением данных по умолчанию, запуск после установки без повышения. Хеши, SBOM, подпись при наличии сертификата. Никаких скачиваний зависимостей при обычном запуске.

## Границы модулей

```text
crates/
  core/          типы, команды, настройки, состояние, безопасное тестирование
  audio/         WASAPI capture, ring buffer, resampler
  speech/        Vosk adapter, grammar, recognition results
  dota/          GSI, discovery, read-only bindings, launch settings
  platform/      Windows process identity, permissions, window/tray lifecycle
  ui/            settings, support, native overlay
  app/           composition root, supervisor, single-instance
assets/          model manifest, fonts, icon, phrases (with provenance)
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

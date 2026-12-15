# План разработки Ады / Ada

Самостоятельная универсальная платформа; Инвокер — один из модулей. Правила обязательны для всех следующих аудитов: [AGENTS.md](../AGENTS.md). [Концепция](ADA.md) · [Исследование](RESEARCH.md). Первый текстовый прототип реализован; CI и реальная интеграция проверяются отдельно. **Актуальный статус: [PROJECT_STATUS.md](PROJECT_STATUS.md); консолидированный план и текущие приоритеты: [MASTER_PLAN.md](MASTER_PLAN.md).** Исторические записи ниже сохраняются как хронология, не как актуальная оценка.

## P0 — независимая основа и технические прототипы
- [ ] Зафиксировать исходный коммит 1.1.2a: 311d71e1a72848c1476744a9a077dc83db0b3247 (старый репозиторий не изменять).
- [ ] Инвентаризировать 143 фразы, 11 способностей, 6 префиксов, предметы, касты, очередь, хоткеи, настройки и диагностические сценарии; сохранить контрольные примеры для совместимости при необходимости; не переносить архитектуру, проверить права распространения.
- [ ] Проверить native Vosk x64 с Invoker V2: 46 102 389 bytes, SHA256 dcba103f27b209415fae50065d420ab59f171bff7da047f60f3801c09de8ba90. Сравнить native decoder с WASM на одинаковых WAV; проверить зависимые DLL, лицензии и воспроизводимость.
- [ ] WASAPI shared capture, native formats, 250 ms pre-roll, resampler and no-input speech test. Compare raw capture and optional DSP with existing Chromium echo/noise processing.
- [ ] Model registry and interchangeable recognizer interface; validated import, selection, rollback, V2 fallback, model test without game actions.
- [ ] Native GUI/GDI overlay prototype on Windows 10/11, no GPU requirement.
- [ ] Cargo workspace, CI and mock integrations.

## P1 — универсальное ядро и независимые адаптеры
- [ ] Typed configuration with migration, safe defaults, bounded queues and errors.
- [ ] Optional reference phrase parity within Invoker module, custom phrases, dictionary validation, preparation, item slots/named items, deduplication.
- [ ] External model toolkit: manifest/pack/validate, offline PCM/WAV evaluation, pronunciation/graph adaptation recipe, documented acoustic adaptation prerequisites; compare additional engines only after V2 baseline.
- [ ] Benchmark reference timings (35/90/60/30/40, 20/90/30/20/20, 10/90/10/10/10 ms, 1500 ms slot wait, optional held 0/40 ms); choose Ada-owned defaults from measured reliability, not mandatory parity.
- [ ] GSI parser, mock fixtures, stale/no-hero/chat/focus cases, read-only binding import, manual modes and actual cast mode diagnostics.
- [ ] Standard Windows permissions detection, explicit UAC relaunch or normal game restart; verify with local test application, never bypass integrity restrictions.
- [ ] Training-only game validation, stop/cancel and cleanup, no input on unknown target or unsafe state.

## P2 — GUI, support and packaging
- [ ] Compact RU UI, existing visual identity, tray, onboarding, device picker, mic level, speech test, overlay, six configurable hotkeys, diagnostic page.
- [ ] Three rolling logs, privacy-safe report, opt-in detailed diagnostic mode, export ZIP, recovery and restart, no automatic log uploads.
- [ ] One offline installer with model and native dependencies, clean-machine tests (no Node/Python/SDK), update/repair/rollback, keep existing data, shortcuts, optional startup. No privileged persistent process.
- [ ] OBS compatibility optional; GSI remains local HTTP, GUI does not use a web server.

## P3 — validation and first alpha
- [ ] Compare old/new recognition accuracy and p50/p95/p99 latency, CPU, process-tree RAM, GPU, disk, install size, startup; report measured results, not estimates. Use same PCM to isolate decoder, and paired captures to evaluate audio preprocessing; count false commands, missed commands, wrong commands, clipping, overruns and real-time factor. Hold out speakers/recordings from adaptation.
- [ ] Windows 10/11: ordinary/elevated Dota (consent/refusal), clean install, USB/Bluetooth/default mic, 44.1/48 kHz, multi-monitor/DPI, borderless, GPU-disabled scenario, disconnect/reconnect, long sessions.
- [ ] CI green including native integration tests and offline install, manual real game training validation with user and affected Win11 tester.
- [ ] Publish separate alpha only after gates, SHA256 and release notes; stable 1.1.2a remains independent.

## Non-goals
No kernel driver, injection, VAC bypass, silent privilege escalation, automatic rewriting of Quickcast/hero bindings, or claim of universal compatibility. Do not change the original repository. Pure Rust ASR is a separate feasibility experiment; model compatibility and accuracy take priority.

Version proposal: 2.0.0-alpha.1 for first working Rust edition, not for planning-only commits.

## Универсальная платформа — без зависимости от паритета Invoker

- [ ] Optional/required wake address, акустическая проверка слова «Ада», русских чисел и уточнений.
- [ ] Независимые модульные каталоги героев и статические данные с привязкой к патчу.
- [ ] Нативная сетка 3/5/7/9, физические координаты окна, голосовая навигация, отмена и проверка устаревших целей.
- [ ] Универсальные команды героя, камеры, курьера, предметов и магазина, с явным решением пользователя.
- [ ] Опциональные провайдеры взгляда, головы, жестов; не загружать при выключении.
- [ ] Локальный LLM/intent classifier benchmark, ограниченный типизированный вывод, отказ при неопределённости; без обязательных весов в Installer.

## Русский контекст Dota

- [x] Закреплённый каталог 128 героев, 798 связей герой–способность и 522 записей предметов.
- [x] Общие типизированные команды независимо от героя: слоты способностей/предметов, движение, атака, камера, курьер, магазин, таблица счёта.
- [x] Стартовый оригинальный RU корпус: 207 терминов и контекстов, 647 синтетических отрицательных примеров. [Корпус](../datasets/ru-dota/README.md).
- [ ] Проверка реальных произношений, расширение русских алиасов на всех героев, динамические бинды и состояния; GSI/микрофон/ASR по прежнему плану.
- [ ] Отдельный retrieval/classifier для разговорного контекста; не использовать знания или шутки как разрешение на действие.
- [ ] Сбор лицензированных/согласованных реальных текстов и записей, дедупликация, независимая оценка.

- [x] Интернет-расширение RU корпуса v0.2: 343 терминов, 1070 отрицательных примеров, источники на уровне записей. Это синтетический текстовый корпус, не обученная модель.
- [x] Отдельный native speech probe CPAL + Vosk C ABI; CI проверяет сборку и загрузку модели, реальные аудиоустройства и паритет распознавания ещё не подтверждены.

- [x] RU корпус v0.3: 358 терминов и 1100 отрицательных примеров; разговорные формы «кура» и отдельные явные команды выбора курьера.
- [x] Native probe пропускает частичные и финальные транскрипты через FinalGate с обязательным обращением; печатает только диагностическое решение, не выполняет действие. Физический микрофон и акустика остаются непроверенными.

- [x] Experimental native command grammar: generated from parser configuration, full-phrase OOV rejection, [unk], separate explicit mode and CI smoke. Live switching and acoustic comparison pending.

- [x] Offline native WAV evaluation for full/grammar modes, strict bounded PCM16 decoding, load/throughput metrics. Paired recordings and WASM comparison remain to be collected.

- [x] Hero-scoped named-ability intent and grammar candidates, 215 curated spoken aliases, 39 heroes; all 128 IDs selectable, others use universal slots only until curated. No ability binding inference or GSI yet.

- [x] Native probe device enumeration and explicit unique name selection; fail if missing/ambiguous rather than switching. Persistent endpoint IDs, reconnect and real devices pending.

- [x] Initial Russian alias coverage of all 128 hero modules (127 named-ability sets + original Invoker), 600 non-Invoker spoken aliases. Remaining abilities, vocabulary/real speech and patch review still open.

- [x] Local read-only authenticated GSI receiver, five-second freshness, explicit playing state and known hero selection; candidate grammar diagnostics. Actual Dota payload compatibility and live ASR switching pending.

- [x] V2 per-hero vocabulary audit across all legacy and named aliases; CI reports missing words and phrases without modifying model or claiming acoustic recognition.

- [x] Integrated optional GSI microphone diagnostics: shared local receiver, context revisions, reuse acoustic model when replacing decoder, discard old PCM and partials. No game input; real device/GSI validation pending.

- [x] Read-only Win32 foreground/process/client-pixel/DPI probe and explicit F8/Mouse4/Mouse5 PTT transition diagnostics. No native dispatch, focus/chat/permissions real-world validation pending.

- [x] Isolated offline rubato A/B probe for PCM16 44.1/48 to 16 kHz; preallocated FFT buffers, filter-delay trimming, tail flush and synthetic signal tests. CI and transitive lock verification pending; live capture unchanged.

- [x] Pin rubato transitive Cargo.lock from successful CI and keep locked builds.
- [x] Recover exact V2 adaptation inputs; deterministic V3 text/OOV seed exported by CI, lightweight ASR candidate review. V3 graph build and Zipformer benchmark remain open.

- [x] External opt-in CPU V2/Zipformer streaming-chunk WAV comparison runner; CI smoke with pinned public model snapshot and identical PCM hashes. Actual gaming corpus evaluation and native backend remain pending.

- [x] Record successful V2/Zipformer baseline throughput and extend comparison with BPE coverage and parser-generated per-hero hotwords. CI results pending; tinyasr GPL candidate only, no bundling.

- [x] Add 27 synthetic command/conversation smoke fixtures and intent-level comparison of V2, Zipformer greedy and hero bias via the same Rust interpreter. Real microphone corpus remains required.

- [x] Add pinned tinyasr Russian token reachability audit of all aliases and unique words; no audio inference or release integration.

- [x] Static review of user-supplied QueenOfPain portable archive; no binaries executed or imported. Reference-only policy and neutral default interpreter; explicit hero selection; see [REFERENCE_AUDIT.md](REFERENCE_AUDIT.md).
- [ ] Define neutral binding schema and typed per-hero capabilities (target/cast/prepare/toggle/channel, availability and dynamic slot resolution). No reuse of Invoker keys for unrelated heroes.
- [ ] Implement bounded cancellation-aware intent scheduler with context revision, TTL, verified postconditions and release-all cleanup; reference behavior only, independent design.
- [ ] Compare Vosk frames-per-chunk tuning on separately built model variant; no mutation at startup. Compare TinyASR / Zipformer / Vosk by real data rather than reference implementation.
- [ ] Native UI with generic device and game status, hero chooser, custom phrases, binding preview, diagnostics; no per-hero executable/profile requirement, no hardwired Invoker overlay.

- [x] Reassess ASR using supplied real command audit and CI findings; V2 remains reference, T-one WFST and TinyASR acoustic evaluation are independent experiments. See [ASR_DECISION.md](ASR_DECISION.md).
- [x] Separate addressed and bare/PTT-simulated synthetic tests; normalize identical 16 kHz PCM and assert matching hashes. Await CI.
- [ ] Verify T-one CTC graph against pinned decoder implementation; compare constrained and background-aware graph and optional smaller KenLM, no graph-only forced command acceptance.

- [x] Pin isolated TinyASR native acoustic experiment, two CPU profiles and same 27 synthetic fixtures in addressed/bare modes; compile/CI results pending. No user audio in CI.

- [x] Сохранить обезличенный аудит 66666 (8 полных режимов, 6 сравнений по клипам, GigaAM short-stream и V2 chunk variants) с агрегатами и блокерами: [ASR_66666](audits/ASR_66666.ru.md).
- [x] Проверить завершившийся CI TinyASR, CPU comparison и словаря; качество addressed/PTT synthetic низкое, см. PROJECT_STATUS.
- [ ] P0: исправить oracle A05/A08 после проверки, activation, bounded sequence, named item gaps; grammar false accept D04, wake MissingAddress. Далее согласно MASTER_PLAN.

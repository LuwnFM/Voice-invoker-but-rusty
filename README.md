# Ада / Ada

Универсальная локальная платформа голосового управления Dota 2, самостоятельно разработанная на Rust с нативными C/C++ библиотеками при необходимости. Voice Invoker 1.1.2a и Voice Invoke QueenOfPain — только справочные реализации и эталоны наблюдаемого поведения, не ядро и не обязательные зависимости.

**Статус: текстовое ядро и отдельный нативный эксперимент с микрофоном.** Нет GUI, игровых нажатий и установщика. Не предназначен для матчей.

```sh
cargo run -p ada -- --hero invoker
```

Ввести текст: «Ада, метеор, шесть два», «метеор шесть два», «подготовь торнадо», «ада стоп». Программа печатает типизированную команду и ничего не отправляет в игру. Сетка 3×3 по умолчанию, поддерживает 3/5/7/9 и до трёх уровней. Режим обращения optional/required в ядре; gaze — пока только тип цели. Голосовое распознавание слова Ада требует отдельной проверки.

- [Концепция Ады](docs/ADA.md)
- [План](docs/ROADMAP.md)
- [Архитектура](docs/ARCHITECTURE.md)
- [Аудио и модели](docs/AUDIO_AND_MODELS.md)
- [Исследование зависимостей](docs/RESEARCH.md)
- [Исходные фразы](docs/LEGACY_COMMANDS.md)
- [Эталон Voice Invoker 1.1.2a](https://github.com/LuwnFM/Voice-invoker/tree/311d71e1a72848c1476744a9a077dc83db0b3247)

По умолчанию без повышения прав, обхода UIPI, внедрения в игру и скрытого сбора данных. Совместимость с правилами Valve не гарантируется. 

Имя активации «Ада» проверяется как отдельное слово в начале фразы. «Надо», «да», «а да» и другие варианты не принимаются автоматически. Из-за короткого имени необходима акустическая проверка ложных срабатываний. Старый репозиторий Voice Invoker не изменяется.

## Инструменты разработчика

`cargo run -p ada -- --required-address --grid 5` — текстовая проверка обязательного обращения и размера сетки.

`cargo run -p ada -- --check-words <path-to-words.txt>` — проверка словаря распакованной модели (обычно graph/words.txt). Показывает наличие «ада» и отсутствующие слова команд, не изменяет модель. Это не акустический тест.

В ядре добавлены ограниченный pre-roll 250 мс, преобразование F32/i16 в mono PCM16 и интерфейс потокового распознавателя; обработчик не отправляет игровые действия из частичных/повторных результатов. Нативный Vosk и CPAL подключены в отдельной разработческой сборке; основной GUI, ресемплер и проверка физического микрофона ещё не завершены.

Для оригинальной модели V2 используйте `cargo run -p ada -- --check-graph <path-to-Gr.fst>`: символы читаются из OpenFst, как в 1.1.2a. CI проверяет официальный архив старого релиза по размеру и SHA-256, извлекает только граф и публикует отчёт о словах. Отсутствие токенов не скрывается; модель не изменяется.

## Универсальные команды и корпус

`cargo run -p ada -- --required-address` (или явный `--universal`) — проверка общих команд без модуля Инвокера: «Ада способность два», «Ада предмет шесть», «Ада атакуй шесть два», «Ада выбери курьера» / «Ада выбери куру», «Ада камера вправо». Это только типизированные намерения, без нажатий. `--catalog` выводит героев и связанные способности из закреплённого снимка OpenDota.

[Русскоязычный корпус Dota](datasets/ru-dota/README.md) содержит 358 словарных статей, исходные определения, синтетические вопросы и отрицательные примеры для тестов. Корпус знаний отделён от управляющей грамматики. Он не означает дообучение V2 или LLM.

`cargo run -p ada -- --meaning бкб` — локальный текстовый словарь без LLM. Для многословных терминов используй кавычки; неоднозначные термины возвращают все значения. Данные не превращаются в действия.

## Нативный эксперимент

[Native speech probe](docs/NATIVE_PROBE.md) — отдельная разработческая сборка CPAL + Vosk C API, без управления игрой. Тест загрузки модели и захват реального микрофона разделены; результаты CI и ручных тестов обязательны.

Экспериментальная ограниченная грамматика: `grammar-smoke` / `grammar-mic` в native probe. Словарь проверяется через native Vosk, фразы с отсутствующими словами пропускаются целиком. Обычный режим остаётся по умолчанию.

Офлайн-тест: `wav` / `grammar-wav` с одной PCM16 WAV-записью. Вывод времени загрузки, декодирования, RTF и решений парсера. Это не замер задержки реального микрофона.

### Герои

`cargo run -p ada -- --hero pudge --required-address` — «Ада примени хук шесть». `--hero lion` — «Ада примени хекс». Native probe accepts trailing `--hero pudge` in mic, wav and smoke modes. Named abilities are intents, not a guarantee of cast availability, target mode or slot. Explicit hero selection is required for hero-specific commands. The default is universal, with no active hero; legacy Invoker phrases remain unchanged in its optional module.

Russian spoken aliases seed expanded to 600 manually curated aliases for 468 ability IDs on all 127 non-Invoker heroes; Invoker retains 143 original phrases. Coverage means at least one named intent per hero, not every ability, patch state, official localization or acoustic support. New aliases are provisional and must be reviewed against V2 and speech samples.

[Локальный прототип GSI](docs/GSI.md): автоматически определяет героя по полученному снимку, показывает число фраз его грамматики; интегрированный диагностический режим переключает декодер, но не управляет игрой.

`cargo run -p ada -- --audit-hero-graph model-Gr.fst` — аудит точного словарного покрытия 743 алиасов по каждому герою. Отчёт CI включает отсутствующие слова; не проверяет акустику или целые команды с префиксом.

GSI + микрофон: native probe `grammar-mic <lib> <model> 120 --gsi-port 53000` (или `mic`). При изменении героя заменяется декодер без повторной загрузки акустической модели, старые фразы отбрасываются; только диагностика.

Windows diagnostic: `ada-native-probe window-probe 30 mouse4` (or `f8`, `mouse5`). Reports Dota foreground client rectangle, DPI, grid center, PTT transitions. No simulated keystrokes or mouse movement.

Опциональный офлайн-эксперимент [rubato](docs/NATIVE_DESKTOP.md): `cargo run --release --manifest-path crates/resample-probe/Cargo.toml -- input.wav new-output.wav`. Сравнение с внутренним преобразованием Vosk, без изменения рабочего аудиопотока.

[Адаптация V3](model-tools/README.md) и [лёгкие альтернативы ASR](docs/ASR_CANDIDATES.md): корпус и список отсутствующих слов генерируются CI; модель ещё не пересобрана. V2 сохранена без изменений.

Экспериментальный сравнительный стенд V2/Zipformer CPU: [описание](docs/ASR_CANDIDATES.md), [workflow](.github/workflows/asr-comparison.yml). Python только для разработки.

**Правила для всех будущих изменений:** [AGENTS.md](AGENTS.md), [аудит справочных приложений](docs/REFERENCE_AUDIT.md). Ada не требует установленного Voice Invoker / Voice Invoke, их JS, настроек или runtime. Прежние механики и UX — только кандидаты, независимые решения выбираются по тестам.

## Актуальные планы и результаты

- [Единый статус проекта](docs/PROJECT_STATUS.md) — что реализовано, проверено и чего ещё нет.
- [Консолидированный план разработки](docs/MASTER_PLAN.md) — текущие приоритеты всех частей самостоятельной Ады.
- [Аудит ASR 66666](docs/audits/ASR_66666.ru.md) — новые реальные метрики и ограничения.
- [743 голосовых алиаса для проверки словаря](assets/dota/asr-coverage-aliases-743.tsv).

Text-only new intent preview: `cargo run -p ada -- --draft-preview --required-address` or `--hero invoker --sequence-preview`. `--export-intent-seed` emits new offline adaptation phrases. [Alias audit](docs/ALIAS_AUDIT.md). Not live dispatch.

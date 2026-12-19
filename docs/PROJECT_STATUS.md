# Ада — единый актуальный статус (15.12.2026)

Снимок кода проверен на 87d1b2382b2d148ff38d03c884d7dae25b4f53fb. Это НЕ готовый релиз, а документация разработки. [MASTER_PLAN.md](MASTER_PLAN.md) — консолидированные будущие задачи; [ROADMAP.md](ROADMAP.md) — исторические этапы; [AGENTS.md](../AGENTS.md) — обязательные правила; [аудит 66666](audits/ASR_66666.ru.md) — новые результаты. Если старый чекбокс противоречит этому статусу, актуален данный документ.

| Компонент | Состояние | Что отсутствует |
|---|---|---|
| Rust core/app | Реализован текстовый CLI preview, независимый нейтральный default, явный выбор/сброс героя; команды/цели/сетка 3/5/7/9, подготовка Invoker, стоп/отмена | Реальные действия, составные намерения, универсальные способности, режимы драфта, named items, покупка, ответы о состоянии, валидация плана |
| Каталог Dota | 128 hero IDs, 798 hero-ability associations, 522 items; 600 алиасов 127 героев + 143 Invoker = 743 строки, 772 уникальных слова. [Точный TSV](../assets/dota/asr-coverage-aliases-743.tsv) | Покрытие всех способностей/патчей и всех возможных форм, предметы и мемы, семантика типов целей; не путать число алиасов с числом уникальных фраз глобально |
| RU контекст | v0.3 358 терминов и 1100 отрицательных текстовых примеров; glossary и «кура» | Живой корпус, разметка и проверка сленга/мемов в контексте, полноценный retrieval |
| ASR contract | Recognizer + FinalGate, partial preview, monotonic utterance, stale/duplicate reject, preparation cue guard | Полноценная активация/voice gate; утрата отрицания ASR; кросс-сессионная отмена и timestamp semantics; переключаемый production registry |
| Vosk native | CPAL/WASAPI shared probe, F32/I16/U16 downmix, SPSC 2s, 20ms блоки; dynamic grammar/OOV/[unk], full/grammar WAV, Windows/Linux smoke | Физический микрофон, reconnect, интеграция pre-roll/PTT, live resampling, согласованный CPU/DSP |
| GSI | Локальный authenticated receiver, known hero/playing, freshness 5s, revision, диагностическое переключение decoder с reuse model | Реальный Dota payload, draft/alive/abilities/items/ownership, chat unknown, достоверность и динамические bindings; не путать с готовым game controller |
| Windows desktop | Read-only PID/exe/focus/DPI/client rectangle/selected key F8/Mouse4/Mouse5 probe; PttGate и проекция сетки | Интегрированное PTT, реальные Win10/11, нативный GUI/tray/overlay, управление в согласованной кастомке, без обходов |
| Resampling | Изолированный rubato 44.1/48→16k PCM, тесты сигнала/хвоста, locked CI | Live path, latency/CPU A/B |
| V2/V3 | V2 46,102,389 bytes archive, неизменённая акустика 0.22; V3 seed 8422 строки, 163 OOV слова, 44 legacy pronunciation rows восстановлены | Сборка совместимых HCLr/Gr, review pronunciation, background corpus/reject, acoustic adaptation только при доказанной необходимости |
| Zipformer | Public CPU smoke, greedy/hotwords, BPE 743/743 exact, отдельный Python стенд | Production adapter, качество команд и endpoint; в реальном аудите пока ниже V2 |
| TinyASR | Russian token audit 743/743 aliases, 772/772 words, isolated Rust probe с default/fast, CI build/exec, Work full-file | Нет положительных результатов synthetic intent, отдельные клипы/real latency/Windows adapter, лицензирование поставки |
| T-one | Истинный CTC streaming greedy испытан; исходники sherpa показывают возможность FST config | Реальный совместимый HLG/KenLM и INT8 НЕ построены/не проверены |
| GigaAM v4 RNN-T | Work short clips 160/320/640ms, true create_stream; full-file SIGKILL 137 | Причина остановки, bounded streaming, export, сравнительная точность/ресурсы |
| Semantic/LLM/TTS | Концепция, не реализация | Benchmark шаблонов/малых моделей, typed JSON + validator, TTS, feedback isolation |
| Release | Нет функциональной alpha Ada | Native GUI, inputs/permissions, installer, logs, Win10/11 and private test gates; старый Voice Invoker 1.1.2b независим и не изменён этой работой |

## Последние проверенные CI (до снимка)

- 49566829097 core, 49566829045 native, 49566828911 resample, 49566829041 vocabulary: success. 49566829071 comparison failed: ffmpeg missing; исправлено.
- 49567145268 core success, 49567145253 TinyASR acoustic success (стенд выполнен); 49567145159 comparison failed по той же отсутствующей зависимости до исправления.
- 49567221291 core, 49567221425 comparison: success после явной установки ffmpeg.
- 49571294409 core, 49571294397 TinyASR vocabulary: success на экспорте 743 алиасов.
- Проверки не являются доказательством качества ASR. Итоги 49567221425: addressed V2/Zipformer greedy/bias 0/16 каждый; PTT simulation V2 3/16, greedy 0/16, bias 2/16. У всех 11/11 rejects, wrong intents 0. TinyASR 49567145253: default/fast × addressed/PTT — 0/16 в каждом, 11/11 rejects. Не трактовать отсутствие ложных принятий у модели, почти ничего не распознающей, как победу. Разобрать публичные synthetic гипотезы и стенд, отдельно проверить естественный голос.

## Текущее решение ASR

PTT: V2 full reference (11/12 на новом реальном наборе, 7/7 прежнем). Addressed: нет победителя. Grammar 12/12 PTT и 8/19 addressed, но D04 false cast, не default. TinyASR 109–110 MiB peak в Work, 743/743 tokenization не равно accuracy; T-one greedy 3/12 и 559 MiB peak; граф ещё не испытан. GigaAM RNN-T частичный результат, полный файл не завершился. V2 frames-per-chunk 6/9 перспективны для отдельного A/B, штатный не изменять. См. аудит с численными таблицами.

## Материалы для продолжения

Первый пакет Work: 3 голосовых (128.4 s), 24 перекрывающихся фрагмента, 69 реплик сценария, предыдущий отчёт. Новый архив 66666 содержит отчёт и события нового прогона. Оригинальные записи, сырые тексты, метки, fingerprints и личные датасеты остаются приватно; в Git только обезличенные метрики/методика. Не считать, что все три старые записи были повторно проверены TinyASR/T-one/GigaAM: это ещё не подтверждено. Новая запись не вложена в архив отчёта. Все будущие сравнения различают развитие и holdout.

## Intent preview and alias expansion (new development)
New exact hero/item aliases, explicit draft preview phase and typed purchase/use/query intents; bounded sequence preview is opt-in and not connected to FinalGate or native input. New offline seed only, historical 743 unchanged. See [ALIAS_AUDIT.md](ALIAS_AUDIT.md). CI pending; no claim of acoustic or game execution validation.

Online OpenDota pinned comparison verifies all 600 non-Invoker alias associations. Behavior classification of 798 entries in [ability-coverage-online.tsv](../assets/dota/ability-coverage-online.tsv), 320 no-alias rows include non-castables. Initial core CI [49581502711](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49581502711) success. Supplemental Ice Wall phrase now goes through common cast/prepare parser, not a special early return. Historical 743 rows unchanged.

## Expanded vocabulary (16.12.2026)

Previous commit aad79bd: [core](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49582023259), [native](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49582023095), [resample](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49582023088), [vocabulary](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49582023052) succeeded; [ASR comparison](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49582023347) cancelled, no new accuracy result.

Expanded named preview coverage 506/506 active candidates in pinned metadata, +614 alias rows (113 RU, 501 EN); 393 separate language-only rows, 71/75 previously uncovered contextual records have proposed Russian forms; items 474 phrases/179 IDs. Historical corpus remains 743. New CLI export and text seed; no executable bindings or V3 graph built; CI for expansion pending. Next: context/capability validation, user alias configuration, background-aware graph and pronunciation review. See [ALIAS_AUDIT.md](ALIAS_AUDIT.md).

Expansion c5f6b85 [model vocabulary job](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49665331027/job/152974734706): success, unchanged 743 audit 558/743 present and 161 unique OOV, expanded seed 19,785 lines / 1,746 OOV. [TinyASR vocabulary](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49665331095) success on frozen baseline. Added separate RU-only review export (excludes whole Latin-containing lines); mixed seed retained. No evidence of acoustic improvements yet.

All five expansion checks completed successfully: [core](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49665331027), [native](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49665331150), [resample](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49665331113), [TinyASR vocabulary](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49665331095), [ASR comparison](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49665331770). Synthetic comparison unchanged: addressed V2/Zipformer/Zipformer-bias 0/16 each, PTT 3/16, 0/16, 2/16 respectively, 11/11 rejects each, no false accepts or wrong intents. This is not a recognition-quality success. New partition checks pending.

## Spoken Russian and custom phrases (16.12.2026)

Previous partition commit 1cba76c: all five CI workflows succeeded. Added 71 Russian spoken ability aliases (36 ability IDs), 59 item aliases, 24 **unreviewed** candidate phone rows including two stress variants for user-specified «глейсир». No automatic merge into the V2 dictionary. Original 743-row corpus unchanged. Runtime named preview 1285 alias rows plus 143 historical spell rows on export; 533 item phrases / 179 IDs. User TSV profile validates exact collisions/prefix scope and catalog IDs, checks OOV, supports text-only ability/item/Invoker spell preview and optional private adaptation seed; no GUI, live integration or sequence support yet. 

Pinned OpenDota items.json (same f39638469a9ef3fef03222ba9dda32153924ca05 snapshot): 522/522 matching IDs. Item review: 213 priced candidates, 89 recipes, 178 zero-cost/nonshop, 7 unnamed, 3 unknown cost, 5 tier tokens, 27 enhancements. Cost and active/passive metadata are NOT availability or buyability. Hidden capability review of 105 rows: 89 dynamic target hints, 10 Invoker special, 4 unnamed/metadata, 2 unknown. All require live capability verification; no added hidden commands or native actions. New CI pending. Full V3 graph not built; candidate phonetic rows need actual inventory and acoustic review. See [custom aliases](USER_ALIASES.ru.md) and model-tools README.

Spoken expansion ebfba2f: [core](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49667440658), [resampling](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49667440771), [TinyASR vocabulary](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49667440807), [ASR comparison](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49667440671) succeeded. Mixed seed 20,873 lines / 1,841 OOV; RU-only 13,909 / 723 OOV. Historical lexical audit still 558/743, 161 unique OOV. Synthetic ASR comparison unchanged: 0/16 addressed, PTT 3/16 V2, 0/16 Zipformer greedy, 2/16 bias; each 11/11 rejects. No new acoustic model. Added read-only CI preflight of official Russian compile archive against pinned V2: audit SHA identities, candidate phone inventory and recipe files; download bounded, never execute archive scripts, no personal data. Preflight result pending, not graph build.

[First preflight](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49667791559): synthetic audit unit test passed; official archive exceeded 1 GiB cap (curl 63), real inventory not read. Changed to bounded HTTP Range inspection (192 MiB transferred cap, no download fallback, no claimed full-kit checksum). New probe pending.

## Gamer slang and small-kit correction (16.12.2026)

Large compile kit range inspection [49668032495](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49668032495) succeeded but acoustic SHA256 did NOT match V2. Reject it for this build. Probe the distinct small RU 0.22 compile kit, bounded 512 MiB, full archive SHA256 and exact acoustic identity gate; print recipe for review without executing it. No compiled graph yet.

Slang review: added 183 hero forms, 51 item proposals retained, 106 active scoped ability aliases, 225 language-only entries. Removed ambiguous existing "бист", "молнии", "стики" from typed intents and retained them in LM; "молчанка" is also LM only (Orchid/Bloodthorn). Catalog IDs and per-scope uniqueness audited; 506 active candidates remain covered. 743 frozen rows unchanged, runtime ability aliases 1391, item phrases 582. User-provided vocabulary plus public slang references (see model-tools README). New CI pending; no claim of recognition accuracy.

Small kit preflight [49669323460](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49669323460): exact acoustic SHA256 36d67b53dc90d96ea48097f9e17e7c5937689ad76cb8bed25091317bbaf25919 in both exp/tdnn and model-out; kit SHA256 1da19d530a42dd72c93f13d07b91a0e843cb5b5f17769b3a80b556b275b04822. 31/31 candidate phones present in 48-symbol base inventory. Source compile recipe inspected, uses 95% baseline / 5% adapted LM. Core Ubuntu tests passed; [vocabulary audit](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49669323334) updated seed 23,099 lines / 2,069 V2 OOV; Russian-only 16,135 / 951. Full compile started as independent experimental known-pronunciation graph via OpenGRM Witten-Bell, pinned Kaldi/OpenFST/OpenGRM, following kit's lookahead recipe. OOVs against ORIGINAL lexicon exported separately; unreviewed candidate phones are not merged, unknown phrases excluded whole, no model release or acoustic quality claim. Full V3 requires pronunciation review, coverage of omitted phrases, packaging and audio validation.

2026-12-19: Conda bootstrap fixed; [run 49671597718](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/49671597718) compiled interpolated LM and passed Kaldi dictionary/language validation. Lookahead plugin dlopen failed; next workflow locates the actual installed plugin and adds its directory to loader search, verifies positional phone IDs and requires words.txt. Initial corpus coverage 3,492/16,143 lines, 967 unresolved unique words in upstream lexicon; no full V3 yet.

# Аудиодвижок и сменные модели

## Эталон 1.1.2a

Проверенные исходники: [voice-capture.js](https://github.com/LuwnFM/Voice-invoker/blob/311d71e1a72848c1476744a9a077dc83db0b3247/voice-capture.js) и [overlay.html](https://github.com/LuwnFM/Voice-invoker/blob/311d71e1a72848c1476744a9a077dc83db0b3247/overlay.html).

- getUserMedia запрашивает echoCancellation=true, noiseSuppression=true, channelCount=1. Фактически применённые параметры и автоматическое усиление отдельно не подтверждены.
- AudioWorklet передаёт блоки 1024 Float32 samples; при 48 kHz это около 21,3 ms накопления блока, не полная задержка.
- AudioContext sample rate передаётся Vosk, явного ресемплинга в voice-capture.js нет; Chromium/движок могут выполнять внутреннее преобразование.
- Буфер начала фразы около 250 ms; динамическая грамматика и [unk].

## Захват и DSP

CPAL/WASAPI shared, native supported sample format (F32/i16/etc), фактическая частота и выбранный endpoint. Audio callback пишет в bounded SPSC ring; DSP и ASR в отдельном потоке. Счётчики overflow/underrun, timestamps, отсутствие аллокаций и блокировок в callback. При потере данных текущая команда аннулируется вместо догадки. Не блокировать микрофон для других программ.

Прототипировать блоки 10–20 ms в обработчике (реальный callback определяется устройством), сохранить pre-roll 250 ms и корректный хвост push-to-talk. Преобразование в моно без клиппинга. Если движку нужен иной sample rate, один stateful band-limited resampler (кандидат rubato). Для Vosk сравнить штатное преобразование движка с внешним; не преобразовывать дважды.

Режимы обработки: raw, шумоподавление (кандидат RNNoise/nnnoiseless), контролируемое усиление/лимитер; эхоподавление только при корректном синхронизированном reference сигнала воспроизведения (кандидат WebRTC APM). Нельзя считать шумоподавление эквивалентом AEC. Встроенные Windows APO могут влиять на сигнал даже в raw-режиме приложения. Выбор безопасного default после A/B; отсутствие обязательного DSP/GPU, возможность отключить каждый эффект. Не записывать звук в журнал. WAV export только по явной команде пользователя.

## Контракт модели

Отдельный интерфейс распознавания принимает PCM и выдаёт частичные/финальные результаты, необязательную confidence, timestamps и ошибки; parser/command catalog независимы от ASR. Capability flags: streaming, dynamic grammar, vocabulary lookup, partial/final, word timestamps. Неподдерживаемые возможности явно отключаются; confidence разных моделей не считать сопоставимыми без калибровки.

Предлагаемый формат .vimodel — архив данных с manifest.json:
```json
{
  "schema_version": 1,
  "id": "invoker-v2",
  "version": "2",
  "backend": "vosk",
  "language": "ru",
  "format": "vosk-directory",
  "audio": {"channels": 1, "preferred_sample_rate": 16000, "encoding": "pcm_s16le"},
  "capabilities": ["streaming", "dynamic_grammar"],
  "license": "verify-upstream-and-derived-license",
  "files": []
}
```
Это схема-пример, не готовый проверенный манифест: реальные capabilities, лицензия и SHA-256 каждого файла обязательны при упаковке. 16 kHz — предпочтительная частота примера, не ограничение устройства.

UI: список моделей, импорт папки/архива, выбор, проверка словаря и совместимости, тест распознавания, удалить пользовательскую модель, возврат к V2. Пробная модель не активирует игровые команды. Установка в отдельный каталог данных, атомарное переключение после проверки; встроенная V2 не перезаписывается. Защита от Zip Slip, ссылок, чрезмерной распаковки, дубликатов, неизвестных форматов и произвольного выполнения кода. SHA-256 проверяет целостность, не доказывает доверенность источника. Native libraries только из сборки приложения. Импорт Vosk folder/zip и .vimodel; ONNX/Whisper/sherpa-onnx только после добавления отдельных адаптеров и тестов.

## Внешний инструментарий

План CLI: model inspect, validate, pack, benchmark, prepare-corpus. Формат корпуса WAV/FLAC + JSONL (relative path, transcript, speaker pseudonym, split). Тренировка только отдельно; пользователь сам предоставляет записи с разрешением, без скрытого сбора.

1. Грамматика: добавить фразы из имеющихся слов и настроить допустимые варианты, не изменяя акустическую модель.
2. Лексикон/языковой граф: подготовить текст и фонетические записи, Kaldi/OpenFst/OpenGRM/Phonetisaurus по существующему V2 recipe; возможность пересборки графа зависит от исходной модели.
3. Акустическая адаптация: отдельное исследование Kaldi/Vosk с размеченными записями, доступными training artifacts и recipe. Готовый inference archive не гарантирует возможность дообучения. Не обещать training from scratch на пользовательском ПК.
4. Альтернативный движок: сравнить потоковые ONNX модели и Whisper.cpp на CPU, размер, лицензии, качество команд и false activations. Не включать в обязательный Installer до измерений. Python/WSL/Linux допустимы только для внешней подготовки, не runtime.

## Acceptance

- Одинаковый PCM: Vosk WASM vs native, одинаковая grammar и модель V2, отдельно partial/final.
- Сопоставимые записи одного микрофона: Chromium processed vs native raw vs native DSP; USB/analog/Bluetooth, 44.1/48 kHz, шум игры, тишина, разные голоса и push-to-talk.
- Command accuracy, false activations (включая фоновые разговоры), missed/wrong command, WER как вторичная метрика, p50/p95/p99 от конца речи до распознанной команды, audio drops, clipping, CPU/RAM, RTF. Не измерять Invoke/GSI как latency ASR.
- Held-out speakers and recordings; не обучать на тестовом наборе. Критерий выпуска: отсутствие значимого ухудшения распознавания и ложных команд относительно 1.1.2a; пороги зафиксировать после baseline. Если DSP хуже, оставить переключатель и выбирать лучший измеренный default.
- Реальные тесты Windows 10/11; результаты не заявлять до запуска.

## References

- https://docs.rs/crate/cpal/latest
- https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API/Using_AudioWorklet
- https://alphacephei.com/vosk/lm
- https://github.com/alphacep/vosk-space/blob/master/adaptation.md
- https://docs.rs/vosk/latest/vosk/struct.Recognizer.html

## Реализованный фундамент

Модуль audio: проверка частоты/каналов, downmix PCM16/float без выделения памяти при преобразовании, ограниченная история 250 мс и сброс при разрыве. Это не WASAPI callback, не SPSC очередь и не ресемплер. Модуль speech: trait Recognizer, typed partial/final events, защита от повторного финального результата и потери префикса подготовки. Модуль vocabulary: read-only проверка Vosk words.txt с ограничением 32 MiB и проверкой точных токенов. Нативный backend, обработка реальных устройств и измерение задержки остаются следующим этапом.

V2 хранит словарь в graph/Gr.fst; добавлен ограниченный парсер embedded OpenFst symbol table на основе model-words.js 1.1.2a. CI проверяет хеш исходного архива и фактическую доступность слова «ада» и команд. Отдельная проверка распознавания записи обязательна даже при наличии токена.

# Ада — исследование зависимостей

## Локальный интерпретатор
Быстрый путь: детерминированная грамматика, без LLM. Сложные выражения — отдельный opt-in intent adapter, не источник произвольных клавиш/скриптов. Предложения LLM проверяются по типам, допустимым целям и явному запросу; неоднозначность и неизвестные сущности требуют уточнения. Не выполнять вывод модели непосредственно. No autonomous match decisions.

Кандидаты (не загружены и не проверены):
- Qwen2.5-0.5B-Instruct GGUF: русский язык, малый размер. https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF
- Qwen3-0.6B GGUF: non-thinking mode, проверить structured output, CPU latency; https://huggingface.co/ggml-org/Qwen3-0.6B-GGUF
- llama.cpp: встроенный C/C++ runtime, ограничение JSON/GBNF, без llama-server при релизе. https://github.com/ggml-org/llama.cpp
- Multilingual MiniLM: классификация/поиск команд, не генерация. https://huggingface.co/sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2/tree/main/onnx
- Сначала бенчмарк правил и маленького supervised classifier (n-grams); LLM только если лучше на сложных фразах. Не включать веса в основной установщик; отдельный локальный пакет, CPU default, ограниченные контекст/время/память, выгрузка при бездействии. Файловый размер весов не равен RAM/VRAM.
- Vosk V2 остаётся ASR. Проверить слово «ада» и числа в реальном словаре; если отсутствуют, отдельный расширенный граф модели с отдельной версией/хешем, оригинал не менять. Прототип понимает текст, не доказывает акустическое распознавание.

## Dota и доступность
- https://github.com/tomasfarias/dota-gsi — Rust GSI parser, сравнить с контрактами 1.1.2a, проверить лицензию и поддерживаемые поля; не считать данные всех юнитов доступными.
- https://github.com/odota/dotaconstants — статический каталог героев, способностей, предметов, pinned JSON snapshot; проверить права распространения данных и не зависеть от npm runtime.
- https://github.com/antonpup/Dota2GSI — независимый референс полей и событий.
- https://github.com/skylangy/Dota2-help-tool — пример локального GSI и статических данных; не заимствовать автоматические рекомендации в матчах.
- https://support.microsoft.com/en-us/accessibility/windows/voice-access/use-the-mouse-with-voice — UX рекурсивной голосовой сетки.
- https://store.steampowered.com/agreement/ — учитывать ограничения автоматизации. Реальные интеграционные тесты в локальных тренировках, не заявлять разрешённость matchmaking.
- Eye/head/hand tracking — провайдеры координат позже, без обязательной камеры или GPU; выбор точки замораживается при явном запросе, stale/unavailable targets reject.

## Русский игровой контекст

[Снимок каталога OpenDota](../assets/dota/SOURCES.md), [оригинальный стартовый корпус](../datasets/ru-dota/README.md). Hugging Face Sqls1/dota2-data — кандидат для изучения локализации, права использования данных игры требуют проверки. Не подключать весь датасет к ASR grammar: отдельные контексты знаний, алиасы и команды, обязательные отрицательные примеры. Маленькая локальная retrieval/intent модель предпочтительнее большого дообучения для первого прототипа.

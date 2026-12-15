# Invoker V3 / Ada graph adaptation inputs

The original V2 recipe was graph adaptation, not acoustic fine-tuning. Preserve the 44 reviewed pronunciation rows and original additional text from Voice-invoker commit 311d71e1a72848c1476744a9a077dc83db0b3247 in legacy-v2/ (copied unchanged). V2 stays byte-for-byte unchanged. Its archive SHA256: dcba103f27b209415fae50065d420ab59f171bff7da047f60f3801c09de8ba90.

Generate a new seed with the extracted V2 graph:
```
cargo run -p ada --locked -- --prepare-v3 model-Gr.fst v3-seed
```
Outputs extra.txt (deduplicated original and newly generated command lines), oov.txt, oov-frequency.tsv and legacy-reviewed.dic. For the Russian-first graph, use extra-ru.txt and the corresponding oov-ru.txt / oov-ru-frequency.tsv; entire lines containing Latin letters are excluded rather than corrupted by dropping words. The mixed extra.txt remains available for bilingual decoder research. Neither file provides validated pronunciations. All are synthetic vocabulary inputs, not speech samples or measured frequencies of real gameplay. Keep upstream generic language model and dictionary; do not train exclusively on command strings. Do not mix the negative evaluation set into adaptation. OOV checks are against V2 and must be repeated against the actual upstream compile dictionary.

External Linux/WSL graph build: acquire the matching small Russian 0.22 compilation package (small-kit candidate https://alphacephei.com/vosk/models/vosk-model-small-ru-0.22-compile.zip ; confirm availability, checksum and exact compatibility before use; large Russian kit is already known to have a different acoustic SHA256), install trusted Kaldi 5.5.1172 / OpenFst 1.8.4 / OpenGRM 1.3.17 / Phonetisaurus 0.3.0 as in V2. Review upstream path.sh and compile-graph.sh, set KALDI_ROOT. Append the reviewed Russian-first seed extra-ru.txt (or independently validated mixed seed) to the existing db/extra.txt, merge legacy-reviewed.dic into db/extra.dic without dropping original entries; generate G2P candidates for words absent in the compile dictionary and verify stress and phones against model inventory. Only after review, compile the matching lgraph (HCLr/Gr and associated symbol files). Keep original acoustic model and compatible i-vector/config files. Never mix graph files from incompatible acoustic models. Run decode.sh and Ada native smoke tests before packaging. The V3 candidate is not built yet. Upstream recipe: https://alphacephei.com/vosk/lm . Preserve separate V2 fallback; release only after license checks and independent audio validation.

CI exports the seed in v2-vocabulary-report. It does not execute external training scripts or publish V3.

## Russian gamer pronunciation

New Cyrillic spoken variants are independent from canonical English labels. User-confirmed example: Glacier → глейсир; глейшер/глейсер/глейсиер are retained/proposed alternatives. Candidate phone rows follow the notation of the existing legacy dictionary, but are **not reviewed against the upstream acoustic phone inventory**. `--prepare-v3` exports `pronunciation-candidates-ru.dic` separately. Never concatenate this file automatically with legacy-reviewed.dic. Check exact symbol spellings against the actual upstream **base** phone table (not suffixed position-dependent symbols):

```sh
cargo run -p ada --locked -- --check-pronunciation-phones /path/to/base-phones.txt
```

Even an empty unknown-symbol list does not validate stress/phonology/acoustic behavior. Review each row, compare Russian spoken variants to real recordings and preserve known dictionary words, then compile a separate candidate graph. Russian-first and mixed seeds stay separate. Local validated alias profiles can be included using `--aliases private.tsv --prepare-v3 ...`; never publish personal files.

The independent `v3_preflight.py` / Vosk V3 compile package preflight workflow examines archive members without extracting or running any upstream scripts. It records SHA256 of the acquired kit and both acoustic models, candidate phone coverage from any base phone inventory, position-symbol and lexicon evidence separately, and recipe presence. This does not certify the kit checksum, source licenses, stress, Vosk decoding or graph compatibility; explicit review required. The kit URL follows the official https://alphacephei.com/vosk/lm documentation. The first full-kit fetch exceeded 1 GiB. Remote ZIP inspection now requests only required ranges, capped at 192 MiB transferred; it rejects full-body responses and does not claim a complete archive hash. A failed fetch is a blocker, not evidence of incompatibility. Local `--kit` still supports a complete downloaded archive.

## Gamer slang review

User-provided hero/item/callout glossary and examples, supplemented by independently curated forms checked against the pinned catalog. Reference usage: https://steamcommunity.com/sharedfiles/filedetails/?id=2053788514 ; https://www.sportmaster.ru/media/articles/sokrashcheniya-i-sleng-dota-2/ ; https://toplay.io/blog/terminy-i-sleng-dota-2 ; https://dota2.ru/guides/602-sokrashheniya-i-sleng-dota-2/ . These community references establish usage, not current ability availability. Inflections and nicknames are candidate lexemes, not measured frequencies. General callouts, ambiguous aliases and map objects in gameplay-language-ru.txt are text-only; never generate command templates for them. Distinguish Shadow Blade (лотар/шб) from Silver Edge (сильвер). Generic сало, хекс, сетка can mean different things by hero/context; no global guesses. Ambiguous names such as жук, змея, медведь, бист, молнии, молчанка, стики remain vocabulary without new inferred actions. No edits to V2 or frozen corpus.

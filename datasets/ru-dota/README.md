# Russian Dota language corpus (seed v0.3)

358 curated entries, 358 synthetic QA examples, 1100 synthetic negative text samples. Definitions and example utterances are original summaries, not copied articles or scraped chat. Not a complete real-world dataset, not acoustic training data; no claim of corpus coverage or trained model. Intent = knowledge/discussion, never a game action. No chat identifiers or recordings.

The knowledge QA set is generated directly from the glossary and is NOT an independent test set. Negative samples are regression fixtures, not a held-out evaluation of ASR or LLM. Split future real recordings by speaker/session, deduplicate before training, keep patch provenance. Corpus terms can collide with legacy commands (инвиз, дизарм); context matters. Do not feed jokes, general text, quotes or teammate conversation into executable grammar. Unknown terms do not become commands. Keep voice activation, final transcript gate and explicit user intent separate.

External sources for later evaluation/import:
- OpenDota pinned metadata: ../../assets/dota/SOURCES.md.
- https://huggingface.co/datasets/Sqls1/dota2-data — game strings and localization candidate; redistribution and training rights not established, not downloaded or copied.
- https://toplay.io/blog/terminy-i-sleng-dota-2 and https://elib.sfu-kras.ru/handle/2311/135574 — vocabulary reference, not source-text redistribution.
- https://dota2luckycase.com/ru/blog/community/memy-dota-2 — meme vocabulary reference, not a corpus license.

Future import: require source/license, explicit user permission for private data, remove IDs, names of private persons, contact details, toxicity labels and sensitive personal info. Keep copyrighted material out of committed datasets unless rights allow. External model tools optional, no training or download at app startup.

`glossary.tsv` is a compact UTF-8 snapshot of glossary.jsonl for native read-only lookup in Rust. Keep both in sync with knowledge-qa.jsonl. CLI `--meaning` never enters the command pipeline.

## v0.2: internet-assisted expansion

Consulted public dictionaries and meme references; added original short definitions of factual terms, historical aliases and context labels, not copied articles or chat. Per-record source URL identifies the vocabulary reference, not a license grant or a verbatim excerpt. Historical terms are not current game actions. New negative cases include conversational context, negation, ambiguous hero names and team communications. Some search results were only available as snippets. No downloaded unlicensed full-text datasets. Source registry:
- steam: https://steamcommunity.com/sharedfiles/filedetails/?id=172122376
- sportmaster: https://www.sportmaster.ru/media/articles/sokrashcheniya-i-sleng-dota-2/
- slang: https://steamcommunity.com/sharedfiles/filedetails?id=198391896
- memes: https://meme-finder.online/memes/topics/dota/
- diff: https://dota2diff.club/humor

## v0.3: courier and spoken aliases

User-confirmed meaning «кура» = courier; public vocabulary references: https://escorenews.com/ru/dota-2/article/44886-studentka-iz-krasnoyarska-napisala-diplom-po-yazyku-doterov-ey-postavili-otlichno, https://steamcommunity.com/sharedfiles/filedetails/?id=2053788514, https://makefrag.ru/terminy-i-slengovye-oboznacheniya-v-dota-2. Original definitions and synthetic adversarial examples only. Bare aliases remain noncommands; explicit selection is handled separately by the universal interpreter.

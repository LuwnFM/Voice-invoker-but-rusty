# Russian alias audit — 2026-12-15

Historical coverage fixture is unchanged (743 rows; 772 words). New entity aliases: 432 hero names for all 128 pinned hero IDs; 143 item names for 66 of 522 catalog entries. These are curated written Russian forms, case variants via existing normalization, not independently acoustically validated. Some are author-proposed pronunciations or inflections, not quotations from a source. Exact aliases require explicit context/verb; no fuzzy execution. Same words across item/ability/hero domains need context, e.g. дагер, хекс, блинк. Meme «хочу пива» only explicit Draft preview context. No claim that hero/ability availability is current or that all item records are buyable.

Pinned ability snapshot: 798 rows; 478 rows associated with at least one original alias; 320 unreviewed rows in ability-alias-review.tsv. Includes passive, innate, hidden, subability and other non-castable records; do not generate executable commands indiscriminately. Need per-patch capability review and alias expansion. No automatic changes to the original 743 rows. The newly released Bex & Bogg (reported 7.42a, Dec 9) is represented by pinned internal bex; verify actual patch IDs/abilities before use. Current public official hero page snapshot may lag newest release.

Sources checked: https://www.dota2.com/heroes ; https://liquipedia.net/dota2/Heroes_by_release ; https://steamcommunity.com/sharedfiles/filedetails/?id=2878553740 ; https://steamcommunity.com/sharedfiles/filedetails/?id=2053788514 ; https://www.offstage.ru/dota2/articles/terminy-dota-2-polnyj-slovar-igrovogo-slenga ; https://www.sportmaster.ru/media/articles/sokrashcheniya-i-sleng-dota-2/ ; https://www.cybersport.ru/tags/dota-2/drova-padzhero-i-vodichka-valve-dobavila-novyye-alternativnyye-nazvaniya-geroyev ; https://pikabu.ru/story/russkie_imena_geroev_i_nazvaniya_ikh_sposobnostey_v_dote_2_7133857 . Sources establish common usage, not complete ground truth; local rows curated independently. Future review: actual Russian client search aliases, official patch data, ability names and speaker inflections; classify exact vs ambiguous vs slang-only, retain negatives.

New seed is for offline language-model adaptation with background speech, not a forced live grammar. Use `--export-intent-seed` and `--prepare-v3`. New entity names are not included in historical subword coverage until explicitly evaluated separately.

## Online ID/behavior audit

Pinned OpenDota dotaconstants `f39638469a9ef3fef03222ba9dda32153924ca05` (10.10.0), `build/hero_abilities.json` and `build/abilities.json`. All 600 named non-Invoker alias rows reference a matching hero/ability ID in this upstream snapshot (128 heroes). Compared all 798 local associations; see [ability-coverage-online.tsv](../assets/dota/ability-coverage-online.tsv). This validates IDs, not every spoken spelling or cast availability. Metadata flags are hints for review, not runtime authorization. `active_candidate` includes No Target, Unit Target, Point Target, Toggle or Vector Target without Hidden/Passive; passive takes precedence; hidden contextual requires special review; other/missing not enabled. Counts:

| Alias coverage / type | Rows |
|---|---:|
| has_alias:active_candidate | 447 |
| has_alias:hidden_contextual | 30 |
| has_alias:unknown_behavior | 1 |
| no_alias:active_candidate | 59 |
| no_alias:hidden_contextual | 75 |
| no_alias:passive | 184 |
| no_alias:unknown_behavior | 2 |

Invoker associations missing from upstream hero list: none. Legacy Cataclysm is a semantic special case, not necessarily a separate current ability ID. Explicit runtime extension «айс волл» works for cast and preparation; it remains outside frozen 743-row benchmark. Official spot checks: https://www.dota2.com/hero/tinker/?l=russian ; https://www.dota2.com/newfrontiers ; https://www.dota2.com/patches/7.36 ; https://www.dota2.com/patches/7.42 . Examples of uncovered active/contextual abilities: Glacier, Deploy Turrets, Reverse Time Walk, Planar Pocket. Review Russian spoken candidates manually before enabling; do not generate cast intents for all 320.

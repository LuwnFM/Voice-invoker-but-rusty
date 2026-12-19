# Vosk Dota RU V3 — preview (2026-12-19)

Recompiled HCLr/Gr with matching small-ru-0.22 acoustic model, preserving V2 unchanged. No runtime patching. Native Vosk loads full and dynamic recognizers; silence test passes. Russian-only seed coverage: zero unresolved OOV. G2P exact phoneme/stress comparison on 200 control words: 194 top-1, 199 top-3 (not an ASR accuracy metric). Manual stress/phoneme exceptions for abbreviations and EMP included.

Candidate: [refined graph run](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/50509908377), 47,687,518 bytes, SHA-256 `df1f174d354795f3b804de82ea6cc70971e39887328dcb6d15f0fbe854d1bf35`. Relative to actual V2 symbol table: 959 new words, zero lost. [Core CI](https://github.com/LuwnFM/Voice-invoker-but-rusty/actions/runs/50510038189) passed.

## Provisional private recording evaluation

68 isolated, provisionally labeled fragments, 360.4 s, 346 reference words. Only aggregate values are committed; audio remains private.

| Model, full graph | Exact fragments | Word edits | Approx. WER | Decode seconds |
|---|---:|---:|---:|---:|
| V2 | 9/68 | 220 | 63.58% | 35.45 |
| First V3 | 31/68 | 138 | 39.88% | 33.52 |
| Refined V3 | 32/68 | 137 | 39.60% | 34.18 |

First V3 and V2 with the same old broad V2 dynamic grammar both matched 19/68; refined V3 dynamic grammar accuracy not measured. Isolated EMP regression corrected; EMP within a long combo still fails. This recording influenced tuning and is not an independent holdout. No in-game command execution, live false trigger rate, Windows/browser V3 E2E or independent acoustic accuracy claimed.

[Electron opt-in preview integration](https://github.com/LuwnFM/Voice-invoker/pull/14); V2 stays default. Next: independent recordings, hero-specific grammar, safe action dispatch after GSI/slot/user binding verification; retain QoP scream calibration separately from ASR.

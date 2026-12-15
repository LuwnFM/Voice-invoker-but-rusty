# ASR decision — 2026-12-15

Supersedes earlier provisional ranking by vocabulary size and generic throughput. Ada is standalone; no old executable or runtime required. V2 is the current empirical baseline, not a mandatory architectural dependency. Do not select release engine yet. Never publish personal recordings, derived transcripts or voice embeddings in public CI; user-supplied audio stays local.

## Evidence supplied by project owner (external audit, not independently reproduced here)
The report compares seven Invoker commands from one speaker and two conversation controls, plus two synthetic voices. V2 7/7 isolated and repeated, Zipformer 0.54 hotwords 2/7 isolated and 1/7 repeated, 0.56 greedy and T-one greedy 0/7, GigaAM v4 full-context CTC INT8 3/7. The 0.42 custom HCLG also got 7/7 but 2/2 false accepts and first correct hypotheses 400–1200 ms later than V2. V2 default peak RSS 189.7 MiB versus GigaAM CTC 429 MiB in that Linux experiment. V2 frames-per-chunk=3 gained median 70 ms first hypothesis but increased compute ~4x median and caused one false accept in two conversation examples. No default parameter change. Results concern legacy parser and one command set; not Ada intent accuracy or end-to-end input latency. Treat preparation errors separately. Full report supplied privately; only aggregate findings here.

Our CI run 49553799417 with 27 addressed synthetic clips: all three engines (V2, Zipformer greedy, Zipformer bias) 0/16 correct, 16 missed, 11/11 rejects. Passing CI means the harness ran, not accurate recognition. Public ordinary-speech throughput and 743/743 subword representation do not predict command accuracy. Revised harness separates addressed and isolated bare-command/PTT simulation, normalizes identical PCM16 16 kHz, compares hashes, and emits both sets. No real PTT latency measured. Need real recordings of the wake word and different heroes.

## Candidate order
1. V2 standard settings baseline; V3 same acoustics with lexicon/graph and ordinary speech escape paths. Review 163 OOV words and preserve V2 fallback. Strict parsing of full finals + explicit activation, no substring execution. A constrained grammar can force unrelated speech into commands; [unk] alone cannot guarantee rejection.
2. TinyASR INT4 (en-ru-uk 31.85 MiB gzip, 36.48 MiB unpacked) actual acoustic evaluation in Russian mode, streaming versus second pass (beam 4), low_cpu and beam 1; include Silero VAD and full pipeline memory. No evidence yet that it beats V2 on game audio. GPL-compatible distribution accepted, full license/source obligations before bundling.
3. T-one CTC + separately built HLG/FST (sherpa-onnx). Official model trained on 80k+ hours, 71M parameters, primarily 8 kHz telephony; native chunks 300 ms. Official sherpa model.onnx listed as 138M, NOT a verified 70–80 MB INT8 export. Generic online CTC FST configuration is documented; verify the pinned T-one implementation and graph token conventions, output word IDs, symbol table and actual loading before claiming support. Original KenLM decoder is another candidate, not equivalent to a hard grammar. Evaluate greedy, modest domain LM, and graph with rejection/background alternatives. No stock multi-GB LM in default installer. Training hours for Vosk 0.22 and Zipformer 0.54 not confirmed; do not cite estimates as measured facts.
4. Zipformer 0.54/0.56: ordinary speech speed and BPE coverage good, game audio poor in supplied audit. Bias is not hard restriction; tune on separate development data, not held-out clips. No forced fuzzy aliases.
5. GigaAM v4 true streaming RNN-T (160/320/640ms model configs) separate optional experiment; v4 CTC full context is not streaming RNN-T. GigaAM v3/v4 CTC can use custom CTC decoding if scores/token API available, but heavier than target. No default package until measured. ru-0.42 custom HCLG lower priority due to false acceptance and resource cost.

## Test/release gate
Record exact intent (including preparation, target, repeats), false activation per hour of ordinary speech/game/Discord, wrong intents, misses, p50/p95/p99 end-of-speech to confirmed intent, CPU/peak process RSS, model/runtime/install sizes, load and device recovery. Separate real speakers and held-out examples from graph adaptation, no reuse of identical recording fragments as independent samples. Compare identical PCM and same Ada interpreter, separately report legacy scores. Never auto-dispatch partials or unknown hypotheses. Explicit PTT and wake-address mode measured separately. Default should beat baseline or demonstrate justified trade-offs without increased wrong intent rate, under real Windows 10/11 gameplay load. Full final gate does not protect against a wrong transcript that is itself a valid command.

Sources:
- https://huggingface.co/t-tech/T-one
- https://github.com/voicekit-team/T-one
- https://k2-fsa.github.io/sherpa/onnx/pretrained_models/online-ctc/t-one-ctc-models.html
- https://k2-fsa.github.io/sherpa/onnx/c-api/html/online_asr.html
- https://github.com/dkaraush/tinyasr
- https://huggingface.co/ai-sage/GigaAM-v4

"""Synthetic Russian command smoke; NOT independent real-speech accuracy evidence."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import time

from compare_asr import make_decoder, read_pcm


def interpret(app, hero, lines, mode):
    cmd = [str(app), "--hero", hero]
    if mode == "addressed":
        cmd.append("--required-address")
    result = subprocess.run(cmd,
                            input="\n".join(lines) + "\n", encoding="utf-8",
                            capture_output=True, check=True, timeout=30)
    # The Rust CLI prints one fixed banner followed by one Debug decision per line.
    decisions = result.stdout.splitlines()[1:]
    if len(decisions) != len(lines):
        raise ValueError("unexpected parser output")
    return decisions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", choices=["vosk", "zipformer", "zipformer-bias", "tinyasr"])
    parser.add_argument("model", type=Path)
    parser.add_argument("app", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--mode", choices=["addressed", "ptt"], default="addressed")
    parser.add_argument("--tiny-probe", type=Path)
    parser.add_argument("--tiny-vad", type=Path)
    parser.add_argument("--tiny-profile", choices=["default", "fast"], default="default")
    args = parser.parse_args()
    if args.engine == "tinyasr" and (args.tiny_probe is None or args.tiny_vad is None):
        parser.error("tinyasr requires --tiny-probe and --tiny-vad")
    app = args.app.resolve()
    rows = list(csv.DictReader(args.fixtures.open(encoding="utf-8"), delimiter="\t"))
    if args.mode == "ptt":
        for row in rows:
            row["text"] = row["text"].removeprefix("ада ")
    groups = sorted({row["hero"] for row in rows})
    results = []
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        # Generate deterministic source audio with eSpeak NG. Same settings in each mode.
        for i, row in enumerate(rows):
            path = root / f"{i}.wav"
            raw = root / f"{i}-raw.wav"
            subprocess.run(["espeak-ng", "-v", "ru", "-s", "150", "-w", str(raw), row["text"]],
                           check=True, timeout=15, capture_output=True)
            subprocess.run(["ffmpeg", "-v", "error", "-i", str(raw), "-ac", "1", "-ar", "16000",
                            "-c:a", "pcm_s16le", str(path)], check=True, timeout=15)
            row["path"] = path
            rate, pcm = read_pcm(path)
            assert rate == 16000
            row["pcm_sha256"] = hashlib.sha256(pcm.tobytes()).hexdigest()
        for hero in groups:
            subset = [row for row in rows if row["hero"] == hero]
            expected = interpret(app, hero, [row["text"] for row in subset], args.mode)
            for row, decision in zip(subset, expected):
                if decision.startswith("Ok(") != (row["kind"] == "command"):
                    raise ValueError(f"fixture expectation mismatch: {row['text']} => {decision}")
            bias = None
            if args.engine == "zipformer-bias":
                bias = root / f"{hero}.txt"
                bias_cmd = [str(app), "--export-hotwords", hero]
                if args.mode == "ptt":
                    bias_cmd.append("--ptt")
                bias.write_text(subprocess.run(bias_cmd, check=True,
                                capture_output=True, encoding="utf-8", timeout=30).stdout, encoding="utf-8")
            texts, elapsed = [], []
            if args.engine == "tinyasr":
                cmd = [str(args.tiny_probe.resolve()), str(args.model), str(args.tiny_vad),
                       args.tiny_profile, *[str(row["path"]) for row in subset]]
                run = subprocess.run(cmd, check=True, capture_output=True, encoding="utf-8", timeout=180)
                for line in run.stdout.splitlines():
                    if not line.startswith("TINY_RESULT\t"):
                        continue
                    _, index, ms, text = line.split("\t", 3)
                    assert int(index) == len(texts)
                    texts.append(text)
                    elapsed.append(float(ms))
                if len(texts) != len(subset):
                    raise ValueError("unexpected TinyASR probe output")
            else:
                engine = "vosk" if args.engine == "vosk" else "zipformer"
                decode = make_decoder(engine, args.model, 1, bias)
                for row in subset:
                    rate, samples = read_pcm(row["path"])
                    start = time.perf_counter()
                    texts.append(decode(rate, samples))
                    elapsed.append((time.perf_counter() - start) * 1000)
                del decode
            predicted = interpret(app, hero, [text.replace("\n", " ") for text in texts], args.mode)
            for row, ref, hyp, text, ms in zip(subset, expected, predicted, texts, elapsed):
                if row["kind"] == "negative":
                    outcome = "false_accept" if hyp.startswith("Ok(") else "correct_reject"
                elif hyp == ref:
                    outcome = "correct_intent"
                elif hyp.startswith("Ok("):
                    outcome = "wrong_intent"
                else:
                    outcome = "missed"
                results.append(dict(hero=hero, kind=row["kind"], reference=row["text"], transcript=text,
                                    mode=args.mode, pcm_sha256=row["pcm_sha256"],
                                    expected=ref, predicted=hyp, outcome=outcome, decode_ms=ms))
    with args.output.open("x", encoding="utf-8") as file:
        json.dump(results, file, ensure_ascii=False, indent=2)
    summary = {k: sum(row["outcome"] == k for row in results) for k in
               ["correct_intent", "wrong_intent", "missed", "false_accept", "correct_reject"]}
    print("SYNTH_COMMAND", args.engine, args.mode, json.dumps(summary, sort_keys=True))


if __name__ == "__main__":
    main()

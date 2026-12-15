"""Synthetic Russian command smoke; NOT independent real-speech accuracy evidence."""
import argparse
import csv
import json
from pathlib import Path
import subprocess
import tempfile
import time

from compare_asr import make_decoder, read_pcm


def interpret(app, hero, lines):
    result = subprocess.run([str(app), "--hero", hero, "--required-address"],
                            input="\n".join(lines) + "\n", encoding="utf-8",
                            capture_output=True, check=True, timeout=30)
    # The Rust CLI prints one fixed banner followed by one Debug decision per line.
    decisions = result.stdout.splitlines()[1:]
    if len(decisions) != len(lines):
        raise ValueError("unexpected parser output")
    return decisions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", choices=["vosk", "zipformer", "zipformer-bias"])
    parser.add_argument("model", type=Path)
    parser.add_argument("app", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    app = args.app.resolve()
    rows = list(csv.DictReader(args.fixtures.open(encoding="utf-8"), delimiter="\t"))
    groups = sorted({row["hero"] for row in rows})
    results = []
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        # Generate deterministic source audio with eSpeak NG. Same settings in each mode.
        for i, row in enumerate(rows):
            path = root / f"{i}.wav"
            subprocess.run(["espeak-ng", "-v", "ru", "-s", "150", "-w", str(path), row["text"]],
                           check=True, timeout=15, capture_output=True)
            row["path"] = path
        for hero in groups:
            subset = [row for row in rows if row["hero"] == hero]
            expected = interpret(app, hero, [row["text"] for row in subset])
            for row, decision in zip(subset, expected):
                if decision.startswith("Ok(") != (row["kind"] == "command"):
                    raise ValueError(f"fixture expectation mismatch: {row['text']} => {decision}")
            bias = None
            if args.engine == "zipformer-bias":
                bias = root / f"{hero}.txt"
                bias.write_text(subprocess.run([str(app), "--export-hotwords", hero], check=True,
                                capture_output=True, encoding="utf-8", timeout=30).stdout, encoding="utf-8")
            engine = "vosk" if args.engine == "vosk" else "zipformer"
            decode = make_decoder(engine, args.model, 1, bias)
            texts, elapsed = [], []
            for row in subset:
                rate, samples = read_pcm(row["path"])
                start = time.perf_counter()
                texts.append(decode(rate, samples))
                elapsed.append((time.perf_counter() - start) * 1000)
            predicted = interpret(app, hero, [text.replace("\n", " ") for text in texts])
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
                                    expected=ref, predicted=hyp, outcome=outcome, decode_ms=ms))
            del decode
    with args.output.open("x", encoding="utf-8") as file:
        json.dump(results, file, ensure_ascii=False, indent=2)
    summary = {k: sum(row["outcome"] == k for row in results) for k in
               ["correct_intent", "wrong_intent", "missed", "false_accept", "correct_reject"]}
    print("SYNTH_COMMAND", args.engine, json.dumps(summary, sort_keys=True))


if __name__ == "__main__":
    main()

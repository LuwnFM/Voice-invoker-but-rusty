"""Verify the independently compiled graph in the actual native decoder."""
import argparse
import json
from pathlib import Path
from vosk import Model, KaldiRecognizer, SetLogLevel

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", type=Path)
    parser.add_argument("corpus", type=Path)
    args = parser.parse_args()
    words = {w for line in args.corpus.read_text(encoding="utf-8").splitlines() for w in line.split()}
    SetLogLevel(-1)
    model = Model(str(args.model))
    missing = sorted(w for w in words if model.vosk_model_find_word(w) < 0)
    if missing:
        raise RuntimeError(f"compiled graph missing {len(missing)} accepted words: {missing[:30]}")
    tests = [" ".join(line.split()) for line in args.corpus.read_text(encoding="utf-8").splitlines() if line.strip()]
    grammar = json.dumps(tests[:100] + ["[unk]"], ensure_ascii=False)
    for recog in (KaldiRecognizer(model, 16000), KaldiRecognizer(model, 16000, grammar)):
        recog.AcceptWaveform(bytes(32000))
        result = json.loads(recog.FinalResult())
        if result.get("text", "").strip():
            raise RuntimeError(f"unexpected transcription on silence: {result}")
    print(json.dumps({"native_model_loaded": True, "accepted_vocabulary_checked": len(words), "missing": missing, "default_and_dynamic_recognizers_loaded": True, "silence_passed": True, "acoustic_accuracy_measured": False}))

if __name__ == "__main__":
    main()

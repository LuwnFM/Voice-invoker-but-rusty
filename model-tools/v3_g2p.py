"""Generate experimental Russian G2P candidates using the exact upstream Vosk kit.
No generated row is treated as manually reviewed or written to the source lexicon.
"""
import argparse
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import re

RUSSIAN = re.compile(r"[а-яё]+")
VOWEL = re.compile("[аеёиоуыэюя]")
# These are spoken letter/digit sequences, not ordinary one-stress words.
SPOKEN_ABBREVIATIONS = {"бкб", "т1", "т2", "т3", "т4", "тхд", "цм", "шб"}

def eligible(word):
    return bool(RUSSIAN.fullmatch(word) and VOWEL.search(word))

def valid_phones(phones, inventory, multiple_stresses=False):
    return bool(phones and set(phones) <= inventory and len(phones) <= 64
                and (1 <= sum(p.endswith("1") for p in phones) <= (4 if multiple_stresses else 1)))

def read_lexicon(path):
    words = defaultdict(set)
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        word, *phones = line.split() or ["", ""]
        if word:
            words[word].add(tuple(phones))
    return words

def generate(kit, work, manual, output, predict_fn):
    output.mkdir(parents=True, exist_ok=True)
    words = set((work / "unresolved-oov.txt").read_text(encoding="utf-8").split())
    lexicon = read_lexicon(kit / "data/dict/lexicon.txt")
    phones = set((kit / "db/phone/nonsilence_phones.txt").read_text().split())
    custom = read_lexicon(manual)
    model = kit / "db/g2p/ru.fst"
    # Check that the supplied G2P can reproduce real pronunciations from this acoustic inventory.
    known = sorted({w for w in (work / "extra-known.txt").read_text(encoding="utf-8").split()
                    if eligible(w) and any(valid_phones(p, phones) for p in lexicon.get(w, ()))})
    control = sorted(known, key=lambda x: hashlib.sha256(x.encode()).digest())[:200]
    hypotheses = defaultdict(list)
    for word, pron in predict_fn(sorted(w for w in words if eligible(w)) + control, model, nbest=3):
        value = tuple(pron)
        if valid_phones(value, phones) and value not in hypotheses[word]:
            hypotheses[word].append(value)
    top1 = sum(bool(hypotheses[w]) and hypotheses[w][0] in lexicon[w] for w in control)
    top3 = sum(any(p in lexicon[w] for p in hypotheses[w]) for w in control)
    generated = {}
    manual_rows = []
    for word in sorted(words | set(custom)):
        if word in custom:
            for p in sorted(custom[word]):
                if not valid_phones(p, phones, multiple_stresses=word in SPOKEN_ABBREVIATIONS):
                    raise ValueError(f"manual candidate has incompatible phones: {word} {p}")
                manual_rows.append((word, p))
        elif word in words and hypotheses[word]:
            generated[word] = hypotheses[word][0]
    def dump(path, rows):
        path.write_text("".join(f"{w} {' '.join(p)}\n" for w,p in rows), encoding="utf-8")
    dump(output / "g2p-candidates.dic", sorted(generated.items()))
    dump(output / "manual-candidates.dic", manual_rows)
    dump(output / "g2p-nbest.dic", ((w,p) for w in sorted(words) for p in hypotheses[w]))
    remaining = sorted(words - set(generated) - {w for w,_ in manual_rows})
    (output / "remaining-oov.txt").write_text("".join(w+"\n" for w in remaining), encoding="utf-8")
    report = {"initial_oov": len(words), "eligible_russian": sum(eligible(w) for w in words),
              "generated_words": len(generated), "manual_candidate_words": len({w for w,_ in manual_rows}),
              "remaining_oov": len(remaining), "control_words": len(control),
              "control_top1_exact": top1, "control_top3_exact": top3,
              "g2p_sha256": hashlib.sha256(model.read_bytes()).hexdigest(),
              "human_review_complete": False, "acoustic_accuracy_measured": False}
    (output / "g2p-report.json").write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps(report))
    if not control or not generated or not top3:
        raise RuntimeError("G2P control or candidate generation failed; inspect report")

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("kit","work","manual","output"):
        parser.add_argument("--"+name, type=Path, required=True)
    a = parser.parse_args()
    from phonetisaurus import predict
    generate(a.kit, a.work, a.manual, a.output, predict)

if __name__ == "__main__":
    main()

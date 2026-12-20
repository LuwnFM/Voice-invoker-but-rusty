"""Prepare independent lexicon and corpus; optional G2P additions are explicitly experimental."""
import argparse
import gzip
import json
from pathlib import Path

def read_rows(path):
    return [line.split() for line in path.read_text(encoding="utf-8-sig").splitlines() if line.strip()]

def prepare(kit, seed, reviewed, output, experimental=(), priority=None, full=False):
    output.mkdir(parents=True, exist_ok=True)
    source = kit / "data/dict/lexicon.txt"
    rows = read_rows(source)
    if not rows or any(len(row) < 2 for row in rows):
        raise ValueError("invalid original lexicon")
    phones = set((kit / "db/phone/nonsilence_phones.txt").read_text().split())
    # Preserve all upstream lexical entries; legacy reviewed additions are the
    # only additional pronunciations used in this initial infrastructure build.
    additions = read_rows(reviewed)
    for row in additions:
        if len(row) < 2 or not set(row[1:]) <= phones:
            raise ValueError(f"invalid reviewed pronunciation: {row}")
    guesses = [row for path in experimental for row in read_rows(path)]
    for row in guesses:
        if len(row) < 2 or not set(row[1:]) <= phones:
            raise ValueError(f"invalid experimental pronunciation: {row}")
    lexicon = {" ".join(row) for row in rows + additions + guesses}
    known = {row.split()[0] for row in lexicon}
    original = (kit / "db/extra.txt").read_text(encoding="utf-8-sig").splitlines()
    proposed = seed.read_text(encoding="utf-8").splitlines()
    corpus = sorted({" ".join(line.split()) for line in original + proposed if line.strip()})
    missing = sorted({word for line in corpus for word in line.split() if word not in known})
    accepted = [line for line in corpus if set(line.split()) <= known]
    if not accepted:
        raise ValueError("empty accepted corpus")
    (output / "lexicon.txt").write_text("\n".join(sorted(lexicon, key=lambda x: x.encode("utf-8"))) + "\n", encoding="utf-8")
    (output / "extra-known.txt").write_text("\n".join(accepted) + "\n", encoding="utf-8")
    # Repeat only explicitly weighted domain words, not all grammar sentences.
    # This changes the n-gram counts, not the underlying pronunciation lexicon.
    weights = {}
    if priority:
        for word, count in read_rows(priority):
            count = int(count)
            if not 1 <= count <= 8 or word in weights:
                raise ValueError(f"invalid priority: {word} {count}")
            weights[word] = count
    weighted = [line for line in accepted for _ in range(max((weights.get(w,1) for w in line.split()), default=1))]
    (output / "extra-weighted.txt").write_text("\n".join(weighted) + "\n", encoding="utf-8")
    (output / "unresolved-oov.txt").write_text("\n".join(missing) + "\n", encoding="utf-8")
    with gzip.open(kit / "db/ru-small-250k.lm.gz", "rt", encoding="utf-8") as stream:
        unigrams = []
        active = False
        for line in stream:
            if line.strip() == "\\1-grams:":
                active = True
                continue
            if active and line.strip().startswith("\\"):
                break
            if active and line.strip():
                fields = line.split()
                if len(fields) >= 2:
                    unigrams.append(fields[1])
    if not unigrams:
        raise ValueError("base language model unigram section missing")
    symbols = sorted((set(unigrams) | {word for line in accepted for word in line.split()} | {"<unk>"}) - {"<eps>", "<epsilon>"})
    (output / "symbols.txt").write_text("<epsilon> 0\n" + "".join(f"{word} {index}\n" for index, word in enumerate(symbols, 1)), encoding="utf-8")
    report = {"proposed_lines": len(corpus), "accepted_lines": len(accepted), "weighted_lines": len(weighted), "priority_weights": weights, "unresolved_unique_words": len(missing), "base_lexicon_rows": len(rows), "reviewed_rows": len(additions), "experimental_rows": len(guesses), "experimental_unique_words": len({row[0] for row in guesses}), "candidate_phones_merged": bool(guesses), "full_v3": bool(full)}
    (output / "coverage.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("kit", "seed", "reviewed", "output"):
        p.add_argument("--" + name, type=Path, required=True)
    p.add_argument('--experimental-additions', type=Path, action='append', default=[])
    p.add_argument('--priority', type=Path)
    p.add_argument('--full', action='store_true', help='mark the build as a full V3 release candidate')
    a = p.parse_args()
    prepare(a.kit, a.seed, a.reviewed, a.output, a.experimental_additions, a.priority, a.full)

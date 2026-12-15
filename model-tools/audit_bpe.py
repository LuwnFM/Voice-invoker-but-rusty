"""Check tokenizability, not acoustic recognition. No audio or networking."""
import argparse
import json
from pathlib import Path
import sentencepiece as spm


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("model", type=Path)
    p.add_argument("aliases", type=Path)
    p.add_argument("report", type=Path)
    p.add_argument("--export-vocab", type=Path, required=True)
    args = p.parse_args()
    sp = spm.SentencePieceProcessor(model_file=str(args.model / "bpe.model"))
    tokens = {line.rsplit(maxsplit=1)[0] for line in (args.model / "tokens.txt").read_text(encoding="utf-8").splitlines() if line.strip()}
    with args.export_vocab.open("x", encoding="utf-8") as out:
        for i in range(sp.get_piece_size()):
            out.write(f"{sp.id_to_piece(i)}\t{sp.get_score(i)}\n")
    rows = []
    for line in args.aliases.read_text(encoding="utf-8").splitlines():
        hero, ability, text = line.split("\t")
        ids = sp.encode(text, out_type=int)
        pieces = [sp.id_to_piece(i) for i in ids]
        decoded = sp.decode(ids)
        unknown = sp.unk_id() in ids or any(piece not in tokens for piece in pieces)
        exact = not unknown and decoded == text
        rows.append(dict(hero=hero, ability=ability, text=text, decoded=decoded,
                         unknown=unknown, exact=exact, pieces=pieces))
    assert len(rows) == 743
    with args.report.open("x", encoding="utf-8") as out:
        json.dump(rows, out, ensure_ascii=False, indent=2)
    print(f"BPE_AUDIT total={len(rows)} exact={sum(r['exact'] for r in rows)} unknown={sum(r['unknown'] for r in rows)}")
    for row in rows:
        if not row["exact"]:
            print("BPE_LOSS", row["text"], "=>", row["decoded"])


if __name__ == "__main__":
    main()

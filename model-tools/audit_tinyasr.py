"""Read-only vocabulary reachability audit for pinned tinyasr TZF models.

Format and Russian output mask documented in upstream src/model.rs, src/text.rs.
No upstream code or neural inference is executed. No training or audio.
"""
import argparse
from collections import defaultdict
import gzip
import hashlib
import json
import math
from pathlib import Path
import struct

MAX_BYTES = 128 * 1024 * 1024
MODEL_BLOB = "b3c9fc7d8f0270eaeae847dfb85d43e81450308f"
MODEL_SIZE = 33400935


class Reader:
    def __init__(self, data):
        self.data = memoryview(data)
        self.pos = 0

    def take(self, n):
        if not 0 <= n <= len(self.data) - self.pos:
            raise ValueError("truncated TZF")
        start = self.pos
        self.pos += n
        return self.data[start:self.pos]

    def number(self, fmt):
        return struct.unpack("<" + fmt, self.take(struct.calcsize("<" + fmt)))[0]

    def string(self):
        return bytes(self.take(self.number("H"))).decode("utf-8")

    def align(self):
        self.take((-self.pos) % 4)

    def count(self, limit):
        n = self.number("I")
        if n > limit:
            raise ValueError("unexpected count")
        return n


def vocabulary(data):
    r = Reader(data)
    magic = bytes(r.take(4))
    if magic not in (b"TZF3", b"TZF4", b"TZF5", b"TZF6", b"TZF7"):
        raise ValueError("unsupported TZF version")
    cfg = {r.string(): r.number("i") for _ in range(r.count(4096))}
    meta = {r.string(): r.string() for _ in range(r.count(4096))}
    # Skip weights, including alignment and quantization scales.
    for _ in range(r.count(10000)):
        r.string()
        integer = r.number("B")
        rank = r.number("B")
        if integer not in (0, 1) or rank > 16:
            raise ValueError("bad tensor")
        dims = [r.number("I") for _ in range(rank)]
        n = math.prod(dims)
        if not integer:
            r.align()
            r.take(n * 4)
            continue
        bits, group, scale_type = r.number("B"), r.number("I"), r.number("B")
        if bits not in (4, 8) or not dims or not n or not group:
            raise ValueError("bad quantized tensor")
        row = ((n // dims[0] + group - 1) // group) * group
        total = dims[0] * row
        r.align()
        r.take((total * bits + 7) // 8)
        r.align()
        r.take(total // group * (2 if scale_type == 1 else 4))
    pieces = [r.string() for _ in range(r.count(262144))]
    n, shared, size = cfg["n_langs"], cfg["shared"], cfg["lang_size"]
    if not 1 <= n <= 256 or min(shared, size) < 0 or shared + n * size > len(pieces):
        raise ValueError("bad language blocks")
    langs = [meta[f"lang.{i}"] for i in range(n)]
    k = langs.index("ru")
    own = set(meta.get(f"lang.{k}.own", ""))
    other = set("".join(meta.get(f"lang.{i}.own", "") for i in range(n))) - own
    first = shared + size if cfg.get("first_block_all", 1) or k == 0 else shared
    ids = set(range(first))
    if k:
        ids.update(range(shared + k * size, shared + (k + 1) * size))
    # Blank, EOU and special tags cannot be counted as text.
    ids = sorted(i for i in ids if i not in (0, 12) and pieces[i]
                 and not (set(pieces[i]) & other)
                 and not any(c in pieces[i] for c in "<>[]"))
    return magic.decode(), langs, len(pieces), [(i, pieces[i]) for i in ids]


def index(pieces, folded=False):
    out = defaultdict(list)
    for i, piece in pieces:
        p = piece.casefold() if folded else piece
        # Audit lexical Russian words only: no punctuation or other scripts as substitutes.
        if p and all(c == "▁" or "а" <= c.lower() <= "я" or c.lower() == "ё" or c == "-" for c in p):
            out[p[0]].append((i, p))
    return out


def segment(target, tokens):
    # Dynamic programming finds an actual shortest token sequence, not merely alphabet coverage.
    best = [None] * (len(target) + 1)
    best[0] = []
    for pos, char in enumerate(target):
        if best[pos] is None:
            continue
        for token_id, p in tokens.get(char, ()):
            if target.startswith(p, pos):
                end = pos + len(p)
                candidate = best[pos] + [token_id]
                if best[end] is None or len(candidate) < len(best[end]):
                    best[end] = candidate
    return best[-1]


def spell(text, tokens):
    # tinyasr words() starts a new word at ▁; the first token may lack ▁.
    target = text.replace(" ", "▁")
    options = [segment("▁" + target, tokens), segment(target, tokens)]
    return min((x for x in options if x is not None), key=len, default=None)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("model", type=Path)
    p.add_argument("aliases", type=Path)
    p.add_argument("report", type=Path)
    a = p.parse_args()
    if a.model.stat().st_size != MODEL_SIZE:
        raise ValueError("unexpected pinned model size")
    raw = a.model.read_bytes()
    blob = hashlib.sha1(f"blob {len(raw)}\0".encode() + raw).hexdigest()
    if blob != MODEL_BLOB:
        raise ValueError("wrong pinned git blob")
    with gzip.open(a.model, "rb") as f:
        model = f.read(MAX_BYTES + 1)
    if len(model) > MAX_BYTES:
        raise ValueError("expanded model too large")
    magic, langs, count, pieces = vocabulary(model)
    exact, folded = index(pieces), index(pieces, True)
    piece_by_id = dict(pieces)
    def row(text):
        e = spell(text, exact)
        f = spell(text.casefold(), folded)
        # Reconstruct the textual form of the witness sequence.
        rendered = None if f is None else "".join(piece_by_id[i] for i in f).replace("▁", " ").strip()
        if rendered is not None and rendered.casefold() != text.casefold():
            raise ValueError("invalid round-trip witness")
        return dict(text=text, exact=e is not None, casefold=f is not None,
                    pieces=None if f is None else [piece_by_id[i] for i in f],
                    rendered=rendered)
    aliases = [line.split("\t", 2)[2] for line in a.aliases.read_text(encoding="utf-8").splitlines()]
    assert len(aliases) == 743
    words = sorted({word for text in aliases for word in text.split()})
    results = {"aliases": [row(t) for t in aliases], "words": [row(t) for t in words]}
    print(f"TINYASR_MODEL format={magic} languages={','.join(langs)} pieces={count} ru_allowed={len(pieces)} compressed={len(raw)} expanded={len(model)}")
    for group, rows in results.items():
        print(f"TINYASR_AUDIT group={group} total={len(rows)} exact={sum(r['exact'] for r in rows)} casefold={sum(r['casefold'] for r in rows)} missing={sum(not r['casefold'] for r in rows)}")
        for r in rows:
            if not r["casefold"]:
                print("TINYASR_MISSING", group, r["text"])
    with a.report.open("x", encoding="utf-8") as f:
        json.dump({"model_sha256": hashlib.sha256(raw).hexdigest(), "format": magic, "languages": langs, **results}, f, ensure_ascii=False, indent=2)


if __name__ == "__main__":
    main()

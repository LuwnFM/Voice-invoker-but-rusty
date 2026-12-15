"""Read-only Vosk compile-package audit. No scripts from archives are executed."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import tarfile
import zipfile

MAX_MEMBER = 128 * 1024 * 1024


def digest_stream(stream):
    digest = hashlib.sha256()
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(block)
    return digest.hexdigest()


def digest_path(path):
    with path.open("rb") as stream:
        return digest_stream(stream)


def bounded_text(archive, member):
    if member.file_size > MAX_MEMBER:
        raise ValueError(f"oversized dictionary member: {member.filename}")
    with archive.open(member) as stream:
        return stream.read(MAX_MEMBER + 1).decode("utf-8-sig")


def audit(v2, kit, candidates):
    proposed = {p for line in candidates.read_text(encoding="utf-8").splitlines()
                for p in line.split()[1:]}
    v2_models = {}
    with tarfile.open(v2, "r:*") as archive:
        for member in archive:
            if member.isfile() and PurePosixPath(member.name).name == "final.mdl":
                if member.size > MAX_MEMBER:
                    raise ValueError("oversized V2 acoustic member")
                with archive.extractfile(member) as stream:
                    v2_models[member.name] = digest_stream(stream)
    if not v2_models:
        raise ValueError("V2 acoustic model not found")
    with zipfile.ZipFile(kit) as archive:
        members = [m for m in archive.infolist() if not m.is_dir()]
        model_hashes = {}
        inventories = []
        lexicons = []
        symbol_tables = []
        for m in members:
            base = PurePosixPath(m.filename).name
            if base == "final.mdl":
                if m.file_size > MAX_MEMBER:
                    raise ValueError("oversized compile acoustic member")
                with archive.open(m) as stream:
                    model_hashes[m.filename] = digest_stream(stream)
            elif base == "nonsilence_phones.txt":
                phones = set(bounded_text(archive, m).split())
                inventories.append({"path": m.filename, "unknown": sorted(proposed - phones),
                                    "phone_count": len(phones)})
            elif base == "phones.txt":
                symbols = {line.split()[0] for line in bounded_text(archive, m).splitlines() if line.split()}
                base_symbols = {p[:-2] if p.endswith(("_B", "_I", "_E", "_S")) else p for p in symbols}
                symbol_tables.append({"path": m.filename, "unknown_exact": sorted(proposed - symbols),
                                      "unknown_after_position_suffix_removal": sorted(proposed - base_symbols),
                                      "symbol_count": len(symbols)})
            elif base in ("lexicon.txt", "extra.dic", "lexiconp.txt"):
                # Lexicon evidence only; not the authoritative acoustic phone inventory.
                start = 2 if base == "lexiconp.txt" else 1
                phones = {p for line in bounded_text(archive, m).splitlines()
                          for p in line.split()[start:]}
                lexicons.append({"path": m.filename, "unknown": sorted(proposed - phones),
                                 "phone_count": len(phones)})
        names = {PurePosixPath(m.filename).name for m in members}
        exact_match = bool(set(model_hashes.values()) & set(v2_models.values()))
        return {"kit_sha256": digest_path(kit), "v2_sha256": digest_path(v2),
                "v2_acoustic": v2_models, "kit_acoustic": model_hashes,
                "acoustic_sha256_match": exact_match,
                "recipe_files": {n: n in names for n in
                                 ("compile-graph.sh", "decode.sh", "path.sh", "extra.txt", "extra.dic")},
                "candidate_phone_symbols": sorted(proposed),
                "base_phone_inventories": inventories, "phone_symbol_table_evidence": symbol_tables,
                "lexicon_evidence": lexicons,
                "review_required": True, "graph_compiled": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--v2", type=Path, required=True)
    parser.add_argument("--kit", type=Path, required=True)
    parser.add_argument("--candidates", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = audit(args.v2, args.kit, args.candidates)
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()

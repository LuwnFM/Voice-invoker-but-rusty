"""Read-only Vosk compile-package audit. No scripts from archives are executed."""
import argparse
import hashlib
import json
import io
import re
from urllib.request import Request, urlopen
from pathlib import Path, PurePosixPath
import tarfile
import zipfile

MAX_MEMBER = 128 * 1024 * 1024
MAX_TRANSFER = 192 * 1024 * 1024
RANGE_RE = re.compile(r'^bytes (\d+)-(\d+)/(\d+)$')


class RemoteZip(io.RawIOBase):
    """Bounded HTTP Range read; fails if server sends a full response."""

    def __init__(self, url):
        super().__init__()
        self.url = url
        self.position = 0
        self.transferred = 0
        self.size = None
        self.validator = None
        self._fetch(0, 0)

    def readable(self):
        return True

    def seekable(self):
        return True

    def tell(self):
        return self.position

    def seek(self, offset, whence=io.SEEK_SET):
        if whence == io.SEEK_CUR:
            offset += self.position
        elif whence == io.SEEK_END:
            offset += self.size
        elif whence != io.SEEK_SET:
            raise ValueError("invalid seek origin")
        if offset < 0:
            raise ValueError("negative seek")
        self.position = offset
        return offset

    def _fetch(self, first, last):
        expected = last - first + 1
        if self.transferred + expected > MAX_TRANSFER:
            raise ValueError("remote ZIP transfer limit exceeded")
        headers = {"Range": f"bytes={first}-{last}", "Accept-Encoding": "identity"}
        if self.validator:
            headers["If-Range"] = self.validator
        with urlopen(Request(self.url, headers=headers), timeout=45) as response:
            match = RANGE_RE.fullmatch(response.headers.get("Content-Range", ""))
            if response.status != 206 or not match:
                raise ValueError("server did not honor HTTP Range; refusing full response")
            start, end, size = map(int, match.groups())
            if (start, end) != (first, last) or (self.size is not None and size != self.size):
                raise ValueError("archive range or size changed")
            validator = response.headers.get("ETag") or response.headers.get("Last-Modified")
            if self.validator and validator != self.validator:
                raise ValueError("archive validator changed")
            if not self.validator and validator and not validator.startswith("W/"):
                self.validator = validator
            self.size = size
            data = response.read(expected + 1)
            if len(data) != expected:
                raise ValueError("truncated or oversized range")
            self.transferred += len(data)
            return data

    def readinto(self, buffer):
        length = min(len(buffer), max(0, self.size - self.position))
        if not length:
            return 0
        data = self._fetch(self.position, self.position + length - 1)
        buffer[:length] = data
        self.position += length
        return length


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


def audit(v2, kit, candidates, remote_url=None):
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
    remote = RemoteZip(remote_url) if remote_url else None
    source = io.BufferedReader(remote, buffer_size=4 * 1024 * 1024) if remote else kit
    with zipfile.ZipFile(source) as archive:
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
        result = {"kit_sha256": None if remote else digest_path(kit), "v2_sha256": digest_path(v2),
                "v2_acoustic": v2_models, "kit_acoustic": model_hashes,
                "acoustic_sha256_match": exact_match,
                "recipe_files": {n: n in names for n in
                                 ("compile-graph.sh", "decode.sh", "path.sh", "extra.txt", "extra.dic")},
                "candidate_phone_symbols": sorted(proposed),
                "base_phone_inventories": inventories, "phone_symbol_table_evidence": symbol_tables,
                "lexicon_evidence": lexicons,
                "review_required": True, "graph_compiled": False}
    if remote:
        result["remote_kit"] = {"url": remote_url, "archive_size": remote.size,
                                "bytes_transferred": remote.transferred, "validator": remote.validator,
                                "full_archive_hash_verified": False}
        source.close()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--v2", type=Path, required=True)
    kit_source = parser.add_mutually_exclusive_group(required=True)
    kit_source.add_argument("--kit", type=Path)
    kit_source.add_argument("--kit-url")
    parser.add_argument("--candidates", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = audit(args.v2, args.kit, args.candidates, remote_url=args.kit_url)
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()

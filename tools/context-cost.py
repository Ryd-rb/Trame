"""Measure complete development views offline. No runtime or model calls."""
import argparse
import csv
import hashlib
import importlib.metadata
import subprocess
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
ENCODER = "progress/provisional/self-host/encoder-01/work"
CASES = (
    ("stdlib/collections/bitset.trame", "count"),
    ("stdlib/collections/vector.trame", "insert"),
    ("stdlib/paths/weighted_csr.trame", "dijkstra"),
    (f"{ENCODER}/encoder.trame", "instruction"),
    (f"{ENCODER}/keys.trame", "remember"),
    (f"{ENCODER}/symbols.trame", "check_headers"),
    (f"{ENCODER}/layout.trame", "layout"),
)
BLOCK_CASES = (
    ("stdlib/collections/bitset.trame", "count", "bits"),
    ("stdlib/paths/weighted_csr.trame", "dijkstra", "settle"),
    (f"{ENCODER}/blocks.trame", "body_steps", "op"),
    (f"{ENCODER}/flow.trame", "flow_term", "pool"),
    (f"{ENCODER}/ops.trame", "invoke_op", "external"),
    (f"{ENCODER}/moves.trame", "move_term", "first"),
)
BPE = "446a9538cb6c348e3516120d7c08b09f57c36495e2acfffe59a5bf8b0cfb1a2d"
COLUMNS = ("source", "sha256", "declaration", "mode", "source_bytes", "view_bytes",
           "source_tokens", "view_tokens", "saved_tokens", "view_sha256")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def tokenizer(path):
    if importlib.metadata.version("tiktoken") != "0.12.0":
        raise SystemExit("use tiktoken 0.12.0 with the pinned o200k_base vocabulary")
    import tiktoken
    from tiktoken_ext import openai_public

    data = path.read_bytes()
    if sha(data) != BPE:
        raise SystemExit("wrong vocabulary digest")

    def offline(name, expected_hash=None):
        if not name.endswith("/o200k_base.tiktoken") or expected_hash != BPE:
            raise SystemExit("unexpected tokenizer dependency")
        return data

    # Supply verified bytes even on a machine without a configured cache.
    with patch("tiktoken.load.read_file_cached", offline):
        encoding = tiktoken.Encoding(**openai_public.o200k_base())
    return lambda text: len(encoding.encode_ordinary(text.decode("utf-8")))


def rows(exe, tokens, blocks):
    cases = BLOCK_CASES if blocks else [(path, name, None) for path, name in CASES]
    with tempfile.TemporaryDirectory(prefix="trame-context-") as directory:
        copy = Path(directory) / "view.trc"
        for relative, name, label in cases:
            source = ROOT / relative
            raw = source.read_bytes()
            baseline = tokens(raw)
            choices = [("outline", []), ("focus", [name]), ("local", ["--local", name])]
            if label:
                choices.append((f"block/{label}", ["--block", name, label]))
            for mode, args in choices:
                command = [exe, source, *args]
                view = subprocess.check_output(command)
                copy.write_bytes(view)
                subprocess.run([*command, "--check", copy], check=True)
                if source.read_bytes() != raw:
                    raise SystemExit(f"source changed during measurement: {relative}")
                measured = tokens(view)
                yield (relative, sha(raw), name if args else "-", mode, len(raw), len(view),
                       baseline, measured, baseline - measured, sha(view))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("vocabulary", type=Path)
    parser.add_argument("--focus", type=Path, default=ROOT / ".trame-build/native-bootstrap/release/examples/focus")
    parser.add_argument("--compare", type=Path, help="report changes from a prior TSV")
    parser.add_argument("--blocks", action="store_true", help="compare selected blocks with their full functions")
    args = parser.parse_args()
    exe = args.focus.resolve()
    if sys.platform == "win32" and not exe.suffix:
        exe = exe.with_suffix(".exe")
    current = list(rows(exe, tokenizer(args.vocabulary), args.blocks))
    if args.compare:
        with args.compare.open(encoding="utf-8", newline="") as file:
            table = csv.DictReader(file, delimiter="\t")
            if tuple(table.fieldnames or ()) != COLUMNS:
                raise SystemExit("wrong measurement columns")
            previous = {}
            for row in table:
                key = (row["source"], row["declaration"], row["mode"])
                if key in previous:
                    raise SystemExit("duplicate measurement")
                previous[key] = row
        for path, digest, name, mode, _, _, _, count, *_ in current:
            old = previous.pop((path, name, mode), None)
            if not old or old["sha256"] != digest:
                print(path, name, mode, "new subject", file=sys.stderr)
            else:
                print(path, name, mode, f"{count - int(old['view_tokens']):+d}", file=sys.stderr)
        if previous:
            raise SystemExit("prior cases missing from current workload")
    sys.stdout.reconfigure(newline="\n")
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(COLUMNS)
    writer.writerows(current)


if __name__ == "__main__":
    main()

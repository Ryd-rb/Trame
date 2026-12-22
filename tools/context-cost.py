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
COMPILER_CASES = (
    (f"{ENCODER}/statics.trame", "static_layout", "multiply"),
    (f"{ENCODER}/linker.trame", "link_core", "contracts"),
    (f"{ENCODER}/emitter.trame", "emit_core", "body"),
    (f"{ENCODER}/powers.trame", "power_mul", "reduce"),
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


def rows(exe, tokens, cases, *, only_block=False):
    with tempfile.TemporaryDirectory(prefix="trame-context-") as directory:
        copy = Path(directory) / "view.trc"
        for relative, name, label in cases:
            source = ROOT / relative
            raw = source.read_bytes()
            baseline = tokens(raw)
            choices = [("outline", []), ("focus", [name]), ("local", ["--local", name])]
            if only_block:
                choices = []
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


def rebuild_rows(tokens):
    """Reconstruct the discarded, redundant draft for this one fixed measurement."""
    import re

    relative = "bootstrap/rebuild/evidence/batch.trc"
    raw = (ROOT / relative).read_bytes()
    if sha(raw) != "df837559766cd8592ee7770fe4741e4aaf333cfd6e6eb553231d18dde1540b3f":
        raise SystemExit("unmeasured compiler batch")
    head, rest = raw.decode("ascii").split(" products [")
    products, tail = rest.split("] rust [")

    def atom(value):
        return f"'{value}'" if value[0].isdigit() else value

    # This pinned corpus uses only ASCII plus CR and LF escapes. No general
    # source reader, producer, service or approval path accepts the draft.
    cases, expanded = [], []
    pattern = r"\['([^']+)' (\d+ \d+ \d+) ('[a-f0-9]+'|~)\]"
    for source, result, image in re.findall(pattern, products):
        data = source.replace(r"\n", "\n").replace(r"\r", "\r").encode("ascii")
        product = "~" if image == "~" else atom(sha(bytes.fromhex(image.strip("'"))))
        cases.append(f"[{atom(sha(data))} {result} {product}]")
        expanded.append(f"[{atom(data.hex())} {result} {image}]")
    hex_rows = " ".join(expanded)
    tape = f"!1 (cases [{hex_rows}] format trame.compiler-observations/1)"
    head = head.replace(" format ", f" cases [{' '.join(cases)}] format ")
    head = head.replace(" pins ", f" observations {atom(sha(tape.encode()))} pins ")
    draft = f"{head} products [{hex_rows}] rust [{tail}".encode("ascii")
    if len(cases) != 18 or sha(draft) != "9e0c735a4b85228c1be54996ba1ff711d632d5025ff100fea28ca3548ace5ef8":
        raise SystemExit("changed paired compiler workload")
    original, measured = tokens(draft), tokens(raw)
    yield (relative, sha(draft), "-", "rebuild", len(draft), len(raw), original,
           measured, original - measured, sha(raw))


def seed_rows(exe, tokens):
    """Compare the exact aligned input, compact source and each checked block."""
    relative = "bootstrap/rivo/seed/seed.trame"
    raw = (ROOT / relative).read_bytes()
    # The formatter is also used to build the actual, pinned self-compilation job.
    adapter = """import {readFileSync, writeFileSync} from 'node:fs';
import {aligned} from './tools/rivo-align.mjs';
writeFileSync(1,aligned(readFileSync(0,'utf8')));"""
    frame = subprocess.check_output(
        ["node", "--input-type=module", "-e", adapter], cwd=ROOT, input=raw
    )
    if sha(frame) != "bfbbf59935c7aad49736d2d1274829d18ea257c3a4e8b2ad6b76807723db1e2f":
        raise SystemExit("different seed input")
    full, compact = tokens(frame), tokens(raw)
    yield (relative, sha(frame), "f", "compact", len(frame), len(raw), full, compact,
           full - compact, sha(raw))
    kinds = "BA GB HC GD DE GF DG EH MI MJ MK KL LM MN LO NP GQ LR LS JT GU KV LW LX NY GZ Ca Eb Bc"
    for i, label in enumerate(kinds.split()):
        yield from rows(exe, tokens, [(relative, "f", label)], only_block=i > 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("vocabulary", type=Path)
    parser.add_argument("--focus", type=Path, default=ROOT / ".trame-build/native-bootstrap/release/examples/focus")
    parser.add_argument("--compare", type=Path, help="report changes from a prior TSV")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--rebuild", action="store_true", help="compare two representations of the same compiler batch")
    modes.add_argument("--blocks", action="store_true", help="compare selected blocks with their full functions")
    modes.add_argument("--compiler", action="store_true", help="measure four compiler block views")
    modes.add_argument("--seed", action="store_true", help="measure the compact scalar compiler and every block")
    args = parser.parse_args()
    exe = args.focus.resolve()
    if sys.platform == "win32" and not exe.suffix:
        exe = exe.with_suffix(".exe")
    tokens = tokenizer(args.vocabulary)
    cases = [(path, name, None) for path, name in CASES]
    if args.compiler:
        cases = COMPILER_CASES
    elif args.blocks:
        cases = BLOCK_CASES
    if args.seed:
        current = list(seed_rows(exe, tokens))
    else:
        current = list(rebuild_rows(tokens) if args.rebuild else rows(exe, tokens, cases))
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

"""Reproduce the elapsed-time table in checked.md from the two fixed ZIPs."""
from fractions import Fraction
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import re
from statistics import median
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
RECORDS = (
    ("checked-loops", "1d89f93cd8251a00f246a9ed1fd2c6f0cf920237061d0b932988768245c831b1",
     ("current-e2", "current-e3")),
    ("paired-profile", "a04dd7ba5ed7c7c903e396c2912199ec877c684f4b899610343ade66c564b358",
     ("prof-base-f2", "prof-base-f3", "prof-pgo-f1", "prof-pgo-f4")),
)
# Same families as "Ten new collections" in README.md.
FAMILIES = {
    "robin_map": ("Robin Hood ", 60), "bplus": ("fixed B+ ", 12),
    "red_black": ("dense RB ", 8), "indexed_heap": ("indexed /", 40),
    "patricia": ("Binary trie", 30), "rollback_dsu": ("size log", 10),
    "adjacency": ("pool ", 14), "rank_select": ("packed ", 30),
    "interval_tree": ("arena AVL", 18), "monotone_queue": ("Ring ", 16),
}
# Only the fixed, hash-checked records below. Not a general compact parser.
ROW = re.compile(
    r"\(digest \d+ nanoseconds \[((?:\[\d+ \d+\] ?)+)\] operations \d+ rounds \d+ "
    r"rust ('(?:\\.|[^'])*'|[^ ]+) size (\d+) structure (\w+) trameTicks \d+ "
    r"warmups 3 workload ('(?:\\.|[^'])*'|[^)]+)\)"
)


def summarize(record):
    if "columns [trameNs rustNs]" not in record or " pairs 20 rows [" not in record:
        raise ValueError("unexpected columns or pair count")
    rows = {}
    groups = {name: [] for name in FAMILIES}
    for ns, control, size, name, job in ROW.findall(record):
        pairs = re.findall(r"\[(\d+) (\d+)\]", ns)
        key = (name, control, size, job)
        if key in rows or len(pairs) != 20:
            raise ValueError(key)
        rows[key] = median([Fraction(int(x), int(y)) for x, y in pairs])
        if name in groups and control.strip("'").startswith(FAMILIES[name][0]):
            groups[name].append(rows[key])
    if len(rows) != 512 or record.count("(digest ") != 512:
        raise ValueError("incomplete record")
    for name, (_, count) in FAMILIES.items():
        if len(groups[name]) != count:
            raise ValueError(name)
    closest = [v for group in groups.values() for v in group]
    return rows.keys(), {"All": list(rows.values()), "Closest": closest, **groups}


def table():
    columns = []
    jobs = None
    for name, expected, runs in RECORDS:
        raw = (ROOT / (name + ".zip")).read_bytes()
        if sha256(raw).hexdigest() != expected:
            raise ValueError(name)
        with ZipFile(BytesIO(raw)) as archive:
            for run in runs:
                keys, groups = summarize(archive.read(run + ".trc").decode())
                if jobs is not None and keys != jobs:
                    raise ValueError(run)
                jobs = keys
                columns.append(groups)
    for name in columns[0]:
        samples = [col[name] for col in columns]
        ratios = [f"{float(median(s)):.2f}×" for s in samples]
        print("|", name, "|", len(samples[0]), "|", " | ".join(ratios), "|")
    for name in ("All", "Closest"):
        wins = [sum(v < 1 for v in col[name]) for col in columns]
        print(name, "Trame wins", *wins)


if __name__ == "__main__":
    table()

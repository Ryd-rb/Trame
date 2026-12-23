"""Reproduce the checked native collection comparison from fixed records."""

import csv
import re
import sys
from fractions import Fraction
from hashlib import sha256
from io import BytesIO
from pathlib import Path
from statistics import median
from typing import NamedTuple
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT.parent / "7945hx"))
from ratios import FAMILIES, summarize

ARCHIVES = {
    "records": "58897ee72e9da56f9b7c5add26834a7d79c9965e67c2ea432941713babdd191c",
    "loops": "bc07fee4d8d6317825d33bc48781bbf2af30de4a90cffdfe0031159132a21a9c",
}
CONTROL = "1982a9b0bbd81d73aba07f9a733057a424e20e09b5590d1b9ccad534fb0547e9"
TRAINING = "ddd9fa63df5a1d258de78417774a653c7ac71c251cc1c95c134acb40094d96a3"
ORDER = (
    "base-1 opt-1 opt-2 base-2 opt-3 base-3 base-4 opt-4",
    "native-1 trained-1 trained-2 native-2",
)
PEER = {"base": "opt", "opt": "base", "native": "trained", "trained": "native"}
ROW = re.compile(
    r"\(digest (\d+) nanoseconds \[((?:\[\d+ \d+\] ?)+)\] operations (\d+) rounds (\d+) "
    r"rust ('(?:\\.|[^'])*'|[^ ]+) size (\d+) structure (\w+) trameTicks (\d+) "
    r"warmups 3 workload ('(?:\\.|[^'])*'|[^)]+)\)"
)


class Observation(NamedTuple):
    ratio: Fraction
    trame: Fraction
    rust: Fraction
    schedule: tuple[int, int, int, int]


def decode(raw):
    """Only for the pinned, replayed records. The Rust runner checks the wire."""
    data = raw.decode("utf-8")
    keys, _ = summarize(data)
    rows = {}
    for digest, ns, operations, rounds, control, size, name, ticks, job in ROW.findall(data):
        samples = [(int(t), int(r)) for t, r in re.findall(r"\[(\d+) (\d+)\]", ns)]
        if len(samples) != 20 or not all(t and r for t, r in samples):
            raise ValueError("invalid pairs")
        key = (name, control, size, job)
        rows[key] = Observation(
            median(Fraction(t, r) for t, r in samples),
            median(Fraction(t, int(operations)) for t, _ in samples),
            median(Fraction(r, int(operations)) for _, r in samples),
            (int(rounds), int(operations), int(ticks), int(digest)),
        )
    if rows.keys() != keys:
        raise ValueError("missing observations")
    return rows


def field(data, key):
    m = re.search(r"\b" + key + r" '?([0-9a-f]{64})'?(?= |\))", data.decode())
    if not m:
        raise ValueError(key)
    return m[1]


def load(experiment):
    raw = (ROOT / (experiment + ".zip")).read_bytes()
    if sha256(raw).hexdigest() != ARCHIVES[experiment]:
        raise ValueError("archive digest")
    subjects, runs = {}, {}
    with ZipFile(BytesIO(raw)) as archive:
        manifest = archive.read("runs.tsv").decode().splitlines()
        entries = list(csv.DictReader(manifest, delimiter="\t"))
        if [entry["run"] for entry in entries] != " ".join(ORDER).split():
            raise ValueError("unexpected run order")
        for binary in PEER:
            if (archive.read(binary + ".check.trc") !=
                    b"!1 (format trame.collection-check/1 status pass)\n"
                    or field(archive.read(binary + ".probe.trc"), "controlsSha256") != CONTROL):
                raise ValueError("controls " + binary)
        for binary in ("instrumented", "native", "trained"):
            if field(archive.read(binary + ".train.trc"), "controlsSha256") != TRAINING:
                raise ValueError("training " + binary)
        for batch in ORDER:
            for name in batch.split():
                binary = name.split("-")[0]
                sample = archive.read(name + ".trc")
                exe = field(sample, "executableSha256")
                if subjects.setdefault(binary, exe) != exe:
                    raise ValueError("executable changed within a batch")
                runs[name] = decode(sample)
        for entry in entries:
            name = entry["run"]
            binary = name.split("-")[0]
            digest = sha256(archive.read(name + ".trc")).hexdigest()
            replay = archive.read(name + ".replay.trc")
            receipt = archive.read(name + ".peer.trc")
            if (
                b"trame.collection-replay/1 status pass)" not in replay
                or b"trame.collection-schedule/1 " not in receipt
                or b" rows 512 " not in receipt
                or b" status pass)" not in receipt
                or field(receipt, "originalSha256") != subjects[binary]
                or field(receipt, "currentSha256") != subjects[PEER[binary]]
                or field(receipt, "samplesSha256") != digest
                or entry["executable_sha256"] != subjects[binary]
                or entry["raw_sha256"] != digest
            ):
                raise ValueError("schedule receipt " + name)
        if len(set(subjects.values())) != len(PEER):
            raise ValueError("expected four different builds")
    return runs


def read_all():
    experiments = {name: load(name) for name in ARCHIVES}
    runs = [run for batch in experiments.values() for run in batch.values()]
    keys = runs[0].keys()
    if any(run.keys() != keys for run in runs):
        raise ValueError("workloads changed")
    for key in keys:
        seen, sizes = {}, set()
        for run in runs:
            rounds, ops, ticks, digest = run[key].schedule
            sizes.add(Fraction(ops, rounds))
            if seen.setdefault(rounds, (ticks, digest)) != (ticks, digest):
                raise ValueError(("changed result or clock", key, rounds))
        if len(sizes) != 1:
            raise ValueError(("changed workload size", key))
    return experiments


def close(key):
    name, control, _, _ = key
    return name in FAMILIES and control.strip("'").startswith(FAMILIES[name][0])


def compare(runs, before, after):
    a, b = ([run for label, run in runs.items() if label.startswith(x + "-")]
            for x in (before, after))
    rows = {}
    for key in a[0]:
        old, new = ([run[key] for run in group] for group in (a, b))
        rows[key] = (
            median(v.ratio for v in old), median(v.ratio for v in new),
            median(v.trame for v in new) / median(v.trame for v in old),
            median(v.rust for v in new) / median(v.rust for v in old),
            sum(v.ratio < 1 for v in new),
            len({v.schedule for v in old + new}) == 1,
        )
    return rows, len(b)


def separated(runs, before, after, keys):
    """Compare every new median with every Rust median in the two builds."""
    new = [run for name, run in runs.items() if name.startswith(after + "-")]
    both = new + [run for name, run in runs.items() if name.startswith(before + "-")]
    ahead = behind = 0
    for key in keys:
        ratios = [run[key].ratio for run in new]
        trame = [run[key].trame for run in new]
        rust = [run[key].rust for run in both]
        ahead += max(ratios) < 1 and max(trame) < min(rust)
        behind += min(ratios) > 1 and min(trame) > max(rust)
    return ahead, behind


def show(runs):
    print("run all closest all-wins closest-wins")
    for label, run in runs.items():
        all_rows = [v.ratio for v in run.values()]
        selected = [v.ratio for k, v in run.items() if close(k)]
        print(label, f"{float(median(all_rows)):.3f}", f"{float(median(selected)):.3f}",
              sum(v < 1 for v in all_rows), sum(v < 1 for v in selected))
    print("build all-wins all-every-run closest-wins closest-every-run")
    for build in PEER:
        rows, repeats = compare(runs, build, build)
        closest = [v for k, v in rows.items() if close(k)]
        print(build, sum(v[1] < 1 for v in rows.values()),
              sum(v[4] == repeats for v in rows.values()),
              sum(v[1] < 1 for v in closest), sum(v[4] == repeats for v in closest))
    for before, after in (("base", "opt"), ("native", "trained")):
        rows, repeats = compare(runs, before, after)
        closest = [k for k in rows if close(k)]
        print(before, "vs", after, "with", repeats, "runs each")
        for label, keys in (("All", rows), ("Closest", closest)):
            print("Separated wins and losses", label, *separated(runs, before, after, keys))
        print("group rows before after Trame-change Rust-change improved wins every-run ratio-improved")
        groups = {"All": list(rows), "Closest": closest,
                  "Equal-rounds": [k for k in rows if rows[k][-1]]}
        for family in FAMILIES:
            groups[family] = [k for k in closest if k[0] == family]
        for family in sorted({k[0] for k in rows} - FAMILIES.keys()):
            groups[family] = [k for k in rows if k[0] == family]
        for name, keys in groups.items():
            if not keys:
                continue
            old, new, t, r, wins, _ = zip(*(rows[k] for k in keys))
            values = [f"{float(median(v)):.3f}" for v in (old, new, t, r)]
            print(name, len(keys), *values, sum(x < 1 for x in t),
                  sum(x < 1 for x in new), wins.count(repeats),
                  sum(y < x for x, y in zip(old, new)))


def detail(experiments):
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow(["experiment", "run", "structure", "control", "size", "workload", "closest",
                     "paired_ratio", "trame_ns", "rust_ns", "rounds", "ops", "ticks", "digest"])
    for experiment, runs in experiments.items():
        for label, run in runs.items():
            for key, row in run.items():
                output.writerow([experiment, label, *key, close(key), *map(float, row[:3]), *row.schedule])


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--csv"]):
        raise SystemExit("usage: python -B compare.py [--csv]")
    experiments = read_all()
    if sys.argv[1:]:
        detail(experiments)
    else:
        for name, runs in experiments.items():
            print(name)
            show(runs)

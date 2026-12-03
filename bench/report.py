"""The README's tables, rebuilt from the raw runs that full.py writes.

    python report.py results/raw-multi.csv
    python report.py results/raw-single.csv

Each cell is the median of the runs with the interquartile range (the middle half
of the runs) in brackets; "execution" is the median minus the median of the
start-up program in the same language and mode.
"""
import csv
import statistics
import sys

from full import LANGS, TESTS

LABEL = {name: label for name, _, label, _ in TESTS}


def secs(t):
    return f"{t:.2f} s" if t >= 0.1 else f"{t * 1000:.0f} ms"


def short(t):
    return f"{t:.2f}" if t >= 0.1 else f"{t * 1000:.0f} ms"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    runs = {}
    mem = {}
    for row in csv.DictReader(open(sys.argv[1], encoding="utf-8")):
        key = (row["test"], row["language"])
        runs.setdefault(key, []).append(float(row["seconds"]))
        if row["peak_bytes"]:
            mem[key] = max(mem.get(key, 0), int(row["peak_bytes"]))
    tests = [n for n, *_ in TESTS if any((n, l) in runs for l in LANGS)]

    def cell(key):
        ts = runs.get(key)
        if not ts:
            return "n/a"
        q = statistics.quantiles(ts, n=4, method="inclusive")
        return f"{secs(statistics.median(ts))} ({short(q[0])}–{short(q[2])})"

    def execution(key):
        ts, st = runs.get(key), runs.get(("startup", key[1]))
        if not ts or not st:
            return "n/a"
        return secs(max(0.0, statistics.median(ts) - statistics.median(st)))

    def megabytes(key):
        b = mem.get(key)
        return "n/a" if not b else f"{b / 1e6:.0f} MB"

    n = len(runs.get(("startup", "Globw"), []))
    print(f"Runs per program: {n}\n")
    print("| | " + " | ".join(LANGS) + " |")
    print("|---|" + "---:|" * len(LANGS))
    print("| Start-up (prints 1) | " + " | ".join(cell(("startup", l)) for l in LANGS) + " |\n")
    for title, f in (("Whole run: median (IQR)", cell), ("Execution: median minus start-up", execution),
                     ("Peak memory", megabytes)):
        print(f"#### {title}\n")
        print("| Test | " + " | ".join(LANGS) + " |")
        print("|---|" + "---:|" * len(LANGS))
        for t in tests:
            print(f"| {LABEL[t]} | " + " | ".join(f((t, l)) for l in LANGS) + " |")
        print()


if __name__ == "__main__":
    main()

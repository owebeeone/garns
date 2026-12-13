"""Check and combine order receipts from individually bounded driver jobs.

The certified range split is only for scripts of independent query steps in
OneSessionPerQuery mode. Each step in that mode opens a fresh session and
checks both passes. Recorded and Reverse always receive the complete script.
"""
from collections import defaultdict
import json
from pathlib import Path

KINDS = ("Recorded", "Reverse", "OneSessionPerQuery")


def require(ok, name):
    if not ok:
        raise ValueError(name)


def check(group, expected):
    require(all(item["failures"] == [] and type(item["warm"]) is bool for item in group), group)
    require(len(group) == len(expected) * 2, group)
    require({(item["order"], item["warm"]) for item in group}
            == {(kind, warm) for kind in expected for warm in (False, True)}, group)


def combine(files, work):
    groups = defaultdict(list)
    for file in files:
        for line in Path(file).read_bytes().splitlines():
            row = json.loads(line)
            name = row["name"]
            require(row["positions"] == work[name]["positions"] and row["n"] == work[name]["n"], name)
            groups[name].append(row)
    require(groups.keys() == work.keys(), groups.keys() ^ work.keys())
    result = {}
    for name, records in groups.items():
        whole = [r for r in records if "span" not in r]
        spans = [r for r in records if "span" in r]
        require(whole and all(len(r["orders"]) == 2 for r in whole), name)
        row = {k: whole[0][k] for k in ("name", "n", "positions")}
        row["orders"] = []
        if spans:
            require(name in ("supports/positive", "supports/work:consumers") and len(whole) == 1, name)
            require(all(r["span"][0] in (0, 1) and len(r["span"]) == 3 for r in spans), name)
        for size, positions in enumerate(row["positions"]):
            combined = sum((r["orders"][size] for r in whole), [])
            if spans:
                check(combined, KINDS[:2])
                selected = sorted((r for r in spans if r["span"][0] == size), key=lambda r: r["span"])
                offset = 0
                for r in selected:
                    _, start, end = r["span"]
                    require(start == offset and start < end <= min(start + 128, positions), (name, r["span"]))
                    check(r["orders"], KINDS[2:])
                    offset = end
                require(offset == positions, (name, size, offset))
                combined.extend(selected[0]["orders"])
            check(combined, KINDS)
            row["orders"].append(sorted(combined, key=lambda x: (KINDS.index(x["order"]), x["warm"])))
        result[name] = row
    return result

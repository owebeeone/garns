"""Check complete growth evidence against the original registry and the owner schedule."""
from hashlib import sha256
import json
from work import excess


def rows(path):
    parsed = {}
    for line in path.read_bytes().splitlines():
        record = json.loads(line)
        name = record["name"]
        if name in parsed:
            raise ValueError(f"Repeated measurement for {name}")
        parsed[name] = record
    return parsed


def check_pairs(plan, measured, controls):
    if sha256(plan.read_bytes()).hexdigest() != "2377e8f3517c1bfdb2a334881151d945dc4f57ddf389a3f710452926a6d95b63":
        raise ValueError("Expected the original plan from the pinned measurement driver")
    sizes = {g["name"]: g["n"] for g in json.loads(plan.read_bytes())["generators"]}
    data = rows(measured)
    if data.keys() != sizes.keys():
        raise ValueError(f"Unexpected inventory difference {sorted(sizes.keys() ^ data.keys())}")
    compared = rows(controls)
    if len(compared) < 4 or any(row != data.get(name) for name, row in compared.items()):
        raise ValueError("Incomplete or divergent cross-host controls")
    failures = []
    keys = None
    for name, size in sizes.items():
        row = data[name]
        if set(row) != {"name", "n", "positions", "correct", "metrics", "failures"}:
            raise ValueError(f"Incomplete record for {name}")
        if row["n"] != size or len(row["positions"]) != 2 or min(row["positions"]) < 1:
            raise ValueError(f"Unexpected sizes or query counts for {name}")
        if len(row["correct"]) != 2 or any(value is not True for value in row["correct"]):
            raise ValueError(f"Wrong or missing answer for {name}")
        small, large = row["metrics"]
        if keys is None:
            keys = set(small)
        if small.keys() != keys or excess(small, large) != row["failures"]:
            raise ValueError(f"Metric or threshold mismatch for {name}")
        if row["failures"]:
            failures.append(name)
    print(len(data), "completed pairs,", len(failures), "over bounds,", len(compared), "cross-host controls")
    print("Over bounds", sorted(failures))
    return sha256(json.dumps(data, sort_keys=True).encode()).hexdigest()

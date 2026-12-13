"""Independent arithmetic check of the original section 3.7 bounds on a review run."""
from collections import Counter
from hashlib import sha256
import json


def excess(small, large):
    if small.keys() != large.keys() or len(small) != 60:
        raise ValueError("Incomplete metric inventory")
    limits = {"pack.node_visits": (8, 1), "work.ordering_pairs": (81, 4)}
    errors = []
    for name, a in sorted(small.items()):
        b = large[name]
        if any(type(value) is not int or value < 0 for value in (a, b)):
            raise ValueError(name)
        numerator, denominator = limits.get(name, (9, 2))
        if b * denominator > numerator * max(1, a):
            errors.append(f"{name}: {a} -> {b}")
    return errors


def verify_work(native, logs, deferred):
    registry = (native / "conformance/cases/growth-generators.txt").read_text().splitlines()
    names = {line.split()[0] for line in registry if line.strip() and not line.startswith(("#", "drop "))}
    outcomes = {}
    rows = {}
    for log in logs:
        for line in log.read_bytes().splitlines():
            row = json.loads(line)
            name = row["name"]
            if name not in names or name in outcomes:
                raise ValueError(f"Unexpected or duplicate pair {name}")
            if "stopped" in row:
                if row != {"name": name, "stopped": -15}:
                    raise ValueError(f"Unexpected stop record for {name}")
                outcomes[name] = "unmeasured"
                rows[name] = row
                continue
            if row["correct"] != [True, True] or len(row["positions"]) != 2 or min(row["positions"]) < 1:
                raise ValueError(f"Incomplete or incorrect response for {name}")
            issues = excess(*row["metrics"])
            if issues != row["failures"]:
                raise ValueError(f"Disagreement with native bounds in {name}")
            outcomes[name] = ("deferred" if name in deferred else "excess") if issues else "pass"
            rows[name] = {k: row[k] for k in ("name", "n", "positions", "correct", "metrics", "failures")}
    if len(names) != 102 or names != outcomes.keys():
        raise ValueError(f"Missing results for {sorted(names - outcomes.keys())}")
    print(dict(Counter(outcomes.values())))
    print("Unmeasured", sorted(k for k, v in outcomes.items() if v == "unmeasured"))
    return sha256(json.dumps(rows, sort_keys=True).encode()).hexdigest()

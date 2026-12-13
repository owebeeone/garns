"""Validate a complete resolver_slice replay and its disposition supplements.

Run from any directory with the path to the built resolver_slice executable.
Set GARNS_ORACLE_REPLAY to the frozen replay executable. To check the nine
owner decisions, pass --intended with the Phase 4 evidence driver built
against the same candidate. Without it those differences remain open.
Any unresolved difference makes the check fail.
"""
import argparse
import csv
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
BASE = HERE.parent
EXTRA = HERE / "dr12"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def load(path, digest):
    data = path.read_bytes()
    require(sha256(data).hexdigest() == digest, f"changed input {path}")
    return json.loads(data)


def approved():
    ledger = load(EXTRA / "ledger.json", "15d8157b626ff30c1aa5a8af433df3b94413d3f85084918c08df1c895ba34a04")
    linked = {}
    with (EXTRA / "links.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    for row, entry in zip(rows, ledger["entries"], strict=True):
        name = row["capture"]
        require(name not in linked and row["id"] == entry["id"] and row["companion"] == entry["case"], name)
        require(entry["state"] == "closed" and entry["closed_by"] and entry["rule"] == "DR-12", name)
        original = load(BASE / "cases" / name, row["capture_sha256"])
        companion = load(EXTRA / "cases" / entry["case"], row["companion_sha256"])
        require(original["status"] == "captured" and companion["status"] == "authoritative", name)
        require(original["order"] == "independent" and companion["rule"] == "DR-12", name)
        changed = []
        for i, (before, after) in enumerate(zip(original["script"], companion["script"], strict=True)):
            if before != after:
                changed.append(i)
                prior = before["expected"]["result"]
                current = after["expected"]["result"]
                require(prior != current, name)
                require("error" in current and after["expected"]["class"] == 0, name)
                # Errors have no term-equivalence class. All metadata on
                # successful observations must still agree byte for byte.
                before["expected"]["class"] = 0
                before["expected"]["result"] = current
        require(changed == list(map(int, row["positions_zero_based"].split(","))), name)
        for key in ("rule", "status"):
            original[key] = companion[key]
        require(original == companion, f"additional difference in {name}")
        linked[name] = entry["id"]
    require(len(linked) == 18, "incomplete DR-12 ledger")
    return linked


def inventory():
    return {p.relative_to(BASE / "cases").as_posix() for p in (BASE / "cases").rglob("*.json")}


def check_failure_row(name, positions, changed, failures, raw):
    """The full runner and evidence driver must observe the same raw failures."""
    orders = {"recorded": "Recorded", "reverse": "Reverse", "one_session_per_query": "OneSessionPerQuery"}
    expected = []
    for order, label in orders.items():
        indices = [i for p in ("cold", "warm") if f"{order}:{p}" in changed for i in positions]
        if indices:
            results = ", ".join(f"Result({i})" for i in indices)
            expected.append(f"Mismatch {{ order: {label}, mismatches: [{results}] }}")
    require(failures[name] == len(expected), f"unexpected failure count for {name}")
    lines = [line for line in raw if line.startswith(name + " ")]
    require(lines == [f"{name} [{', '.join(expected)}]"], f"unexpected raw differences for {name}")


def intended(driver, failures, raw):
    """Check only the passes and positions the owner accepted on 2026-12-13."""
    folder = HERE / "intended"
    ledger = load(folder / "ledger.json", "6e009baa3e3e159ec6f6048a72974034aac4883de500c4bda52573126ef56702")
    targets = load(folder / "expectations.json", "5008517cb359b98430852434df10e52c80f5de73717bd90a6e815d5cd6f101c5")
    links = (folder / "links.tsv").read_bytes()
    require(sha256(links).hexdigest() == "21f154b0154d3b013ffc40525665af06e1026601860d8c01ad606adbc236946b",
            "changed intended-change links")
    rows = csv.DictReader(links.decode().splitlines(), delimiter="\t")
    all_passes = [f"{order}:{p}" for order in ("recorded", "reverse", "one_session_per_query")
                  for p in ("cold", "warm")]

    def passes(names):
        return all_passes if names == "all" else names.split()

    linked = set()
    expected = []
    for row, entry in zip(rows, ledger["entries"], strict=True):
        name, key = row["capture"], row["id"]
        require(name not in linked and name == entry["case"] and key == entry["id"], name)
        require(entry["class"] == "intended_change" and entry["state"] == "closed", name)
        require(entry["decision"] and entry["closed_by"] and entry["rule"] == "owner ruling 2026-12-13", name)
        case = load(BASE / "cases" / name, row["capture_sha256"])
        require(case["complete"] and case["status"] == "captured", name)
        require(all(step["step"] == "query" for step in case["script"]), name)
        asserted = all_passes if case["order"] == "independent" else case["agreeing"]
        require(asserted == passes(row["asserted_passes"]), name)
        changed = passes(row["changed_passes"])
        require(changed and set(changed) <= set(asserted), name)
        indices = list(map(int, row["positions_zero_based"].split(",")))
        target = targets[key]
        for i in indices:
            before = case["script"][i]["expected"]
            error = before["result"]["error"]
            if key == "IC-05":
                # Class zero is already used by Healthy. Preserve its metadata
                # and require a separate class for both completed Result queries.
                require("term" in target["result"] and not error["related"], name)
                require(target["class"] == 1 and not target["dependent"] and not target["equivalent_to"], name)
            else:
                after = target["result"]["error"]
                require(before != target, name)
                error.update(line=after["line"], column=after["column"])
                require(before == target, f"change beyond location for {name}")
        check_failure_row(name, indices, changed, failures, raw)
        observations = len(case["script"]) * len(asserted)
        changes = len(changed) * len(indices)
        expected.append(f"{key} {name} passes={len(asserted)} observations={observations} changes={changes}")
        linked.add(name)
    require(len(linked) == 9, "incomplete intended-change ledger")
    proof = subprocess.run([driver, BASE], check=True, text=True, stdout=subprocess.PIPE)
    require(proof.stdout.splitlines() == expected, "incomplete intended-change replay")
    print(proof.stdout, end="")
    return linked


def evaluate(binary, driver=None):
    reviewed = approved()
    raw = subprocess.run([binary, "full"], capture_output=True, text=True)
    require(raw.returncode in (0, 1), f"replay aborted {raw.returncode}")
    rows = {}
    for line in raw.stdout.splitlines():
        match = re.fullmatch(r"(\S+) positions=(\d+) orders=(.+) failed=(\d+)", line)
        require(match and match[1] not in rows, line)
        rows[match[1]] = int(match[4])
    require(rows.keys() == inventory() and len(rows) == 1152, "inventory mismatch")
    failed = {name for name, count in rows.items() if count}
    require(raw.returncode == int(bool(failed)), "inconsistent replay exit")
    require(reviewed.keys() <= failed, "reviewed oracle differences changed")
    proof = subprocess.run([binary, "supplement"], check=True, text=True, stdout=subprocess.PIPE)
    expected = [f"{key} {name} six passes confirmed" for name, key in reviewed.items()]
    require(proof.stdout.splitlines() == expected, "incomplete companion replay")
    print(raw.stdout, end="")
    print(raw.stderr, end="", file=sys.stderr)
    print(proof.stdout, end="")
    outstanding = failed - reviewed.keys()
    owner = ""
    if driver is not None:
        accepted = intended(driver, rows, raw.stderr.splitlines())
        require(accepted <= outstanding, "overlapping or missing intended changes")
        outstanding -= accepted
        owner = f"   Intended {len(accepted)}"
    for name in sorted(outstanding):
        print("OPEN", name)
    print(f"Direct {len(rows)-len(failed)}   Reviewed {len(reviewed)}{owner}   Open {len(outstanding)}")
    return bool(outstanding)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--intended", type=Path, metavar="DRIVER")
    args = parser.parse_args()
    sys.exit(evaluate(args.binary.resolve(), args.intended.resolve() if args.intended else None))

"""Capture the Phase 3 records twice and check their local GWZ evidence."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys

from gyld.authoring import capture
from gyld.model import encode_snapshot

HERE = Path(__file__).resolve().parent
PLAN = HERE.parent
sys.path.insert(0, str(PLAN / "phase1"))
from history import check_pair, git, require

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("lane", type=Path)
parser.add_argument("--probe", type=Path)
parser.add_argument("--work", type=Path, help="Verify a fresh resolver_slice work stdout file")
args = parser.parse_args()
lane = args.lane.resolve()
probe = args.probe or lane.with_name(lane.name + "-inplace-probe")
sources = {
    "execution_concepts": (PLAN / "concepts.py").read_text(),
    "execution_baseline": (PLAN / "baseline.gyld.py").read_text(),
}
attrs = json.loads((PLAN / "annotations.json").read_text())
attrs["source_pins"] = {k: v for k, v in attrs["source_pins"].items() if k in sources}
attrs["declarations"] = {k: v for k, v in attrs["declarations"].items() if k.split(":")[0] in sources}


def subject(name, pin, labels):
    sources[name] = (HERE / (name + ".gyld.py")).read_text()
    attrs["source_pins"][name] = pin
    for label in labels.split():
        key = name + ":" + label
        attrs["declarations"][key] = {"key": key}


def verify(entry, root):
    def build():
        return capture(sources, entry=entry, root=root,
                       lineage="garns-resolver-phase3-" + entry, revision="1",
                       annotations=attrs, context={"semantics": "GY-IC@0.2",
                                                   "scope": "resolver redesign phase 3 only"})

    snapshot = build()
    data = encode_snapshot(snapshot)
    require(data == encode_snapshot(build()), "Nonrepeatable capture " + root)
    print(root, sha256(data).hexdigest())
    definitions = snapshot.data["catalogue"]["definitions"].values()
    return {item["label"]: item["source"]["authoring"]["properties"] for item in definitions}


subject("candidate", "8d7d165d298d87b5f8a23bd30f0bf19d6e5fb78ce9533fe0f61c214249cef641",
        "Direction Steps Inputs EarlierReviews")
subject("comparison", "3a6a80973b1939662b7a8304fc92bad2e4cf6baf1e4795ae472938a42861cb54",
        "InPlace Growth Mechanism Timing")
subject("outcome", "3eed047a7bd3cb04569ba54cb5ea501e757eb9287061a981a20385f2033cf61c",
        "Checks FinalReviews Disposition PhaseThreeOutcome")

records = verify("outcome", "PhaseThreeOutcome")
base = check_pair(lane, records["Direction"]["start"])


def blob(repo, rev, path):
    return subprocess.check_output(["git", "--no-lazy-fetch", "show", rev + ":" + path], cwd=repo)


def confirm(repo, before, pair, expected, branch):
    root, member = check_pair(repo, pair)
    lock = git(repo, "show", root + ":gwz.conf/gwz.lock.yml")
    require("    branch: " + branch in lock.splitlines(), branch)
    for path, old, new in zip((repo, repo / "garns"), before, (root, member)):
        require(git(path, "show", "-s", "--format=%P", new) == old, new)
    files = git(repo, "diff", "--name-only", before[0], root).splitlines()
    require(all(p == "gwz.conf/gwz.lock.yml" or p.startswith("gwz.conf/markers/") for p in files), files)
    changes = git(repo / "garns", "diff", "--no-renames", "--numstat", before[1], member)
    plus = minus = 0
    for line in changes.splitlines():
        added, deleted, file = line.split("\t")
        if repo == probe:
            require(file.startswith("native/resolver/src/templates/") and file.endswith(".rs"), file)
        else:
            require(file.startswith(("native/engine/", "native/conformance/src/")) or
                    file in ("native/Cargo.lock", "native/conformance/Cargo.toml",
                             "native/conformance/tests/structure_lint.rs", "native/conformance/phase3/slice.txt"), file)
        if file.endswith(".rs"):
            plus += int(added)
            minus += int(deleted)
    require([plus, minus] == expected[:2], (member, plus, minus))
    if repo == probe:
        require(len(changes.splitlines()) == 19, changes)
    else:
        for crate, total in zip(("engine", "conformance"), expected[2:], strict=True):
            paths = git(repo / "garns", "ls-tree", "-r", "--name-only", member, "native/" + crate)
            count = sum(len(blob(repo / "garns", member, f).splitlines())
                        for f in paths.splitlines() if f.endswith(".rs"))
            require(count == total, (member, crate, count, total))
    print(branch, root[:12], member[:12], *expected)
    return root, member


tip = base
for label in "lint adapter reference binder selection aliases expansion review mixed".split():
    root, member, *counts = records["Steps"][label].split()
    tip = confirm(lane, tip, root + " " + member, list(map(int, counts)), "resolver-redesign")
confirm(probe, base, records["InPlace"]["pair"], [616, 453], "resolver-redesign-inplace-probe")


def source(path):
    return blob(lane / "garns", tip[1], path)


inventory = source(records["Inputs"]["file"])
require(sha256(inventory).hexdigest() == records["Inputs"]["digest"], "Slice inventory changed")
ids = inventory.decode().splitlines()
require(len(ids) == len(set(ids)) == 140, "Slice count")
ledger = source("native/conformance/ledger.json")
require(sha256(ledger).hexdigest() in records["Inputs"]["ledger"], "Ledger changed")
entries = {row["id"] for row in json.loads(ledger)["entries"] if row["case"] in ids}
require(entries == {f"OW-{n:02d}" for n in range(1, 20) if n not in (6, 16, 17, 18)}, entries)
scripts, probes = set(), set()
totals = {"authoritative": [0, 0], "captured": [0, 0]}
for name in ids:
    case = json.loads(source("native/conformance/cases/" + name))
    require(case["order"] == "independent" and case["complete"], name)
    require(all(s["step"] == "query" and s["environment"] is None for s in case["script"]), name)
    scripts.add(json.dumps([case["documents"], case["session"], [s["query"] for s in case["script"]]],
                           sort_keys=True))
    if name.startswith("authoritative/probes/"):
        probes.add(case["provenance"]["name"])
    tally = totals[case["status"]]
    tally[0] += 1
    tally[1] += len(case["script"])
require(len(probes) == 24 and len(scripts) == 88, (len(probes), len(scripts)))
require(totals == {"authoritative": [84, 374], "captured": [56, 322]}, totals)
print("Session inventory", totals, len(entries), "ledger entries")
if args.work:
    raw = args.work.read_bytes()
    growth = records["Growth"]
    require(sha256(raw).hexdigest() == growth["digest"], "Work output changed")
    rows = [json.loads(line) for line in raw.splitlines()]
    failures = {}
    for row in rows:
        small, large = row["metrics"]
        require(len(small) == 60 and small.keys() == large.keys(), row["name"])
        limits = {"pack.node_visits": 8, "work.ordering_pairs": 20.25}
        keys = sorted(k for k in small if large[k] > limits.get(k, 4.5) * max(small[k], 1))
        require(row["failures"] == [f"{k}: {small[k]} -> {large[k]}" for k in keys], row["name"])
        if keys:
            failures[row["name"]] = " ".join(str(v) for k in keys for v in (small[k], large[k]))
    require(len(rows) == 8 and failures == {"scheduler/work:peel": growth["peel"],
            "scheduler/causal_work:x14_projected": growth["projected"]}, failures)
    print("Reproduced both growth failures across 480 comparisons.")
for file, key in (("timing.py", "runner"), ("timing.rs", "source")):
    require(sha256((HERE / file).read_bytes()).hexdigest() == records["Timing"][key], file)

"""Verify the compact dependency implementation and optionally replay the receipt checks."""
import argparse
from hashlib import sha256
import json
import re
from pathlib import Path
import subprocess
import sys

from gyld.authoring import capture
from gyld.model import encode_snapshot

HERE = Path(__file__).resolve().parent
PLAN = HERE.parent
sys.path.insert(0, str(PLAN / "phase1"))
from history import check_pair, git, require
sys.path.insert(0, str(PLAN / "phase4"))
from receipts import check_pairs, rows
sys.path.insert(0, str(PLAN / "final"))
from orders import combine

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("lane", type=Path)
parser.add_argument("--work", nargs=3, type=Path, metavar=("PLAN", "ROWS", "CONTROLS"))
parser.add_argument("--orders", type=Path, nargs="+")
parser.add_argument("--timing", type=Path)
parser.add_argument("--resolved", type=Path)
args = parser.parse_args()
lane = args.lane.resolve()
sources = {
    "execution_concepts": (PLAN / "concepts.py").read_text(),
    "execution_baseline": (PLAN / "baseline.gyld.py").read_text(),
}
attrs = json.loads((PLAN / "annotations.json").read_text())
attrs["source_pins"] = {k: v for k, v in attrs["source_pins"].items() if k in sources}
attrs["declarations"] = {k: v for k, v in attrs["declarations"].items() if k.split(":")[0] in sources}


def subject(name, pin, labels):
    folder = HERE
    sources[name] = (folder / (name + ".gyld.py")).read_text()
    attrs["source_pins"][name] = pin
    for label in labels.split():
        key = name + ":" + label
        attrs["declarations"][key] = {"key": key}


snapshots = {}


def verify(entry, root):
    def build():
        return capture(sources, entry=entry, root=root,
                       lineage="garns-resolver-compact-" + entry, revision="1",
                       annotations=attrs, context={"semantics": "GY-IC@0.2",
                                                   "scope": "compact dependency sets after the engine review"})

    snapshot = build()
    data = encode_snapshot(snapshot)
    require(data == encode_snapshot(build()), "Nonrepeatable capture " + root)
    snapshots[entry] = sha256(data).hexdigest()
    print(root, snapshots[entry])
    definitions = snapshot.data["catalogue"]["definitions"].values()
    return {item["label"]: item["source"]["authoring"]["properties"] for item in definitions}



def verify_pair(previous, row, allowed, count):
    pair = check_pair(lane, row)
    for folder, parent, head in zip((lane, lane / "garns"), previous, pair):
        require(git(folder, "show", "-s", "--format=%P", head) == parent, head)
    for path in git(lane, "diff", "--name-only", previous[0], pair[0]).splitlines():
        require(re.fullmatch(r"gwz\.conf/(gwz\.lock\.yml|markers/(conf-integrity\.yml|[a-f0-9-]+\.yaml))", path), path)
    stats = git(lane / "garns", "diff", "--no-renames", "--numstat", previous[1], pair[1])
    added = removed = 0
    for entry in stats.splitlines():
        plus, minus, path = entry.split("\t")
        require(re.fullmatch("native/(" + allowed + ")", path), path)
        if path.endswith(".rs"):
            added += int(plus)
            removed += int(minus)
    require((added, removed) == count, (added, removed))
    print("Verified", pair[1], added, "added and", removed, "removed Rust lines")
    return pair

def committed_manifests(member):
    """Rebuild the tested input identities from a commit, even after a product switch."""
    repo = lane / "garns"
    tree = git(repo, "ls-tree", "-r", member, "--", "native").splitlines()
    blobs = {}
    release = {"Cargo.toml", "Cargo.lock", "conformance/cases/growth-generators.txt",
               "conformance/cases/growth-tests.txt"}
    for entry in tree:
        info, path = entry.split("\t")
        name = path.removeprefix("native/")
        if re.fullmatch(r"(engine|kernel|conformance|syntax|values|decl|cases)/(Cargo\.toml|src/.+\.rs)", name):
            release.add(name)
        if (name in release or re.fullmatch(r"(engine|kernel|decl|conformance)/tests/.+\.rs", name)
                or re.fullmatch(r"conformance/phase4/.+\.(py|json|tsv)", name)):
            blobs[name] = info.split()[-1]
    raw = subprocess.check_output(["git", "--no-lazy-fetch", "cat-file", "--batch"], cwd=repo,
                                  input="".join(obj + "\n" for obj in blobs.values()).encode())
    hashes = {}
    offset = 0
    sizes = {"kernel": 0, "engine": 0}
    for name, obj in blobs.items():
        start = raw.index(b"\n", offset) + 1
        oid, kind, size = raw[offset:start].decode().split()
        require((oid, kind) == (obj, "blob"), name)
        end = start + int(size)
        if name.endswith(".rs") and name.split("/")[0] in sizes:
            sizes[name.split("/")[0]] += len(raw[start:end].splitlines())
        hashes[name] = sha256(raw[start:end]).hexdigest()
        offset = end + 1
    require(offset == len(raw), "Unexpected source data")
    require(sizes == {"kernel": 13893, "engine": 12820}, sizes)
    print("Rust lines", sizes)
    return tuple(sha256(json.dumps({k: hashes[k] for k in keys}, sort_keys=True).encode()).hexdigest()
                 for keys in (release, hashes))


subject("result", "83c1f6408742068ddd5e900bd5fa181875691ad3c973ec98036214e17694d89e",
        "CompactBasis Representation Measurements Gate ResolverPerformance")
entry = verify("result", "ResolverPerformance")
basis = entry["CompactBasis"]
tested = entry["Measurements"]
previous = subprocess.check_output([sys.executable, "-B", PLAN / "final/check.py", lane], text=True)
require("FinalAssessment " + basis["prior"] in previous.splitlines(), "earlier performance review")
start = check_pair(lane, basis["previous"])
pair = verify_pair(start, tested["pair"],
                   r"engine/(src/(db|db/children|projection|projection/ranges|selection/deduction)|tests/position_runs)\.rs"
                   r"|kernel/src/(dependence|dependence/(runs|composition|composition/fan|groups)|recipe_sets)\.rs",
                   (1081, 70))
require(committed_manifests(pair[1]) == (tested["release"], tested["tested"]), "different source inputs")
if args.resolved:
    require(sha256(args.resolved.read_bytes()).hexdigest() == tested["differential"], "changed comparison")
if args.work:
    require(check_pairs(*args.work) == tested["combined"], "work changed")
    data = rows(args.work[1])
    require(len(data) == 102 and all(not row["failures"] for row in data.values()), "growth limits")
    for key in basis["cases"].split():
        row = data[key]
        a, b = row["metrics"]
        print(key, row["n"], 4 * row["n"], a["set.iteration_visits"], b["set.iteration_visits"])
if args.orders:
    require(args.work, "Supply --work when checking order evidence")
    data = combine(args.orders, rows(args.work[1]))
    print(len(data), "generators with cold and warm checks under three orders at both sizes")
    require(sha256(json.dumps(data, sort_keys=True).encode()).hexdigest() == tested["orders_digest"],
            "changed order results")
if args.timing:
    require(sha256(args.timing.read_bytes()).hexdigest() == tested["timings"], "changed timing run")
print("Verified the compact dependency checkpoint and supplied evidence.")

"""Check the final engine step, optional measurements and the open work limits."""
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
import re
sys.path.insert(0, str(PLAN / "phase4"))
from receipts import check_pairs, rows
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
                       lineage="garns-resolver-final-" + entry, revision="1",
                       annotations=attrs, context={"semantics": "GY-IC@0.2",
                                                   "scope": "resolver performance after phase 6"})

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
    import re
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
        if (name in release or re.fullmatch(r"(engine|decl|conformance)/tests/.+\.rs", name)
                or re.fullmatch(r"conformance/phase4/.+\.(py|json|tsv)", name)):
            blobs[name] = info.split()[-1]
    raw = subprocess.check_output(["git", "--no-lazy-fetch", "cat-file", "--batch"], cwd=repo,
                                  input="".join(obj + "\n" for obj in blobs.values()).encode())
    hashes = {}
    offset = 0
    for name, obj in blobs.items():
        start = raw.index(b"\n", offset) + 1
        oid, kind, size = raw[offset:start].decode().split()
        require((oid, kind) == (obj, "blob"), name)
        end = start + int(size)
        hashes[name] = sha256(raw[start:end]).hexdigest()
        offset = end + 1
    require(offset == len(raw), "Unexpected source data")
    return tuple(sha256(json.dumps({k: hashes[k] for k in keys}, sort_keys=True).encode()).hexdigest()
                 for keys in (release, hashes))


subject("result", "37633a86d0bbb2e8467885e70690cb720e70545e80aef4439f81cb8d7a80afd6",
        "PerformanceBasis EngineChanges CheckEvidence GrowthResults RemainingCosts FinalAssessment")
entry = verify("result", "FinalAssessment")
basis = entry["PerformanceBasis"]
tested = entry["CheckEvidence"]
growth = entry["GrowthResults"]
previous = subprocess.check_output([sys.executable, "-B", PLAN / "phase6/check.py", lane], text=True)
require("PhaseSixDecision " + basis["prior"] in previous.splitlines(), "Phase 6 evidence")
start = check_pair(lane, basis["previous"])
pair = verify_pair(start, tested["pair"],
                   r"engine/(src/(binding|db|expansion|expansion/(builtins|indexed)|projection|projection/affine)|tests/expansion)\.rs",
                   (823, 118))
require(committed_manifests(pair[1]) == (tested["release"], tested["tested"]), "different source inputs")
for file, field in (("compare.py", "timing_recipe"), ("exact.rs", "nominal_recipe"),
                    ("orders.py", "order_checker"), ("validity.rs", "witness")):
    require(sha256((HERE / file).read_bytes()).hexdigest() == tested[field], file)
if args.resolved:
    require(sha256(args.resolved.read_bytes()).hexdigest() == tested["differential"], "changed comparison")
if args.work:
    require(check_pairs(*args.work) == growth["combined"], "work changed")
    data = rows(args.work[1])
    require(len(data) == 102 and {n for n, r in data.items() if r["failures"]} ==
            set(growth["open_pairs"].split()), "different growth result")
if args.orders:
    require(args.work, "Supply --work when checking order evidence")
    data = combine(args.orders, rows(args.work[1]))
    print(len(data), "generators with cold and warm checks under three orders at both sizes")
    require(sha256(json.dumps(data, sort_keys=True).encode()).hexdigest() == growth["orders_digest"],
            "changed order results")
if args.timing:
    require(sha256(args.timing.read_bytes()).hexdigest() == growth["timings"], "changed timing run")
print("Verified the engine checkpoint. The final performance gate is open.")

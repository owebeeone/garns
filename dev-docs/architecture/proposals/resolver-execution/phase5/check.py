"""Capture the Phase 5 records twice and check their local GWZ evidence."""
import argparse
import csv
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

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("lane", type=Path)
parser.add_argument("--evidence", nargs=2, type=Path, metavar=("SUMMARY", "TESTS"))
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
                       lineage="garns-resolver-phase5-" + entry, revision="1",
                       annotations=attrs, context={"semantics": "GY-IC@0.2",
                                                   "scope": "resolver redesign phase 5 only"})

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

subject("facade", "9d414452bd09ee50c004bf663029f633f063396eed999b5214b24e9f5b4279cc",
        "ProductAuthority FacadeStep TransitionChecks ResolverFacade")
first = verify("facade", "ResolverFacade")
previous = subprocess.check_output([sys.executable, "-B", PLAN / "phase4/check.py", lane], text=True)
require("PhaseFourExit " + first["ProductAuthority"]["exit"] in previous.splitlines(), "Previous gate")
start = check_pair(lane, first["ProductAuthority"]["previous"])
facade = verify_pair(start, first["FacadeStep"]["pair"],
                     r"Cargo\.lock|resolver/(Cargo\.toml|src/facade\.rs)|"
                     r"engine/src/(context|creation|db|db/(constant|lineage|publication))\.rs", (434, 12))


def check_producers(version):
    """Preserve the Phase 1.3 audit against original Git objects through retirement."""
    repo = lane / "garns"
    inventory = "native/engine/tests/inventory.rs"
    text = (repo / inventory).read_text() if version is None else git(repo, "show", version + ":" + inventory)
    original = git(repo, "show", facade[1] + ":" + inventory)
    begin = "/// A typo in a destination"
    require(text[text.index(begin):text.index("/// The cutover")] ==
            original[original.index(begin):original.index("/// Read-only audit")], "Typed mapping edited")
    variants = dict(re.findall(r'"(\w+)" => "([\w ]+)"', text))
    paths = {"Operation": "", "Output": "", "Source": "/source_task",
             "UseOp": "/source_uses", "EvaluationOwner": "/value_types"}
    require(variants.keys() == paths.keys(), "Producer inventory")
    for revision in ("c9255ad5e2ee0a01e610a49c9dee29b932d5c471", facade[1]):
        for name, suffix in paths.items():
            file = "native/resolver/src/templates/retained_selection" + suffix + ".rs"
            source = git(repo, "show", revision + ":" + file)
            body = source.split("enum " + name + " {", 1)[1].split("\n}", 1)[0]
            require(re.findall(r"^    ([A-Z]\w*)", body, re.M) == variants[name].split(), name)
    print("Original and pre-switch declarations verified against all five typed destination tables")

subject("switch", "25a87e77c309886ec3ff29841ca8770824a3d31599381875e5b98542bd3ab65d", "SwitchStep SwitchEvidence SwitchBoundary ResolverSwitch")
second = verify("switch", "ResolverSwitch")
switch = verify_pair(facade, second["SwitchStep"]["pair"],
                     r"engine/(src/.+|tests/inventory)\.rs|resolver/(examples/template_parity|"
                     r"tests/(support/)?\w+|src/(application|facade|lib|packs|templates/.+))\.rs",
                     (886, 38020))
patch = subprocess.check_output(["git", "--no-lazy-fetch", "diff", "--binary", "--no-ext-diff",
                                 facade[1], switch[1], "--", "."], cwd=lane / "garns/native")
require(sha256(patch).hexdigest() == second["SwitchStep"]["digest"], "Switch patch")
check_producers(switch[1])

subject("work", "972e2d8a37714e8dd7c526c237b3c725412fabf768b3398e4b798e027a639b4c",
        "WorkRestoration PatternRepair TestNames WorkBoundary ResolverWork")
work = verify("work", "ResolverWork")
cost = verify_pair(switch, work["WorkRestoration"]["pair"],
                   r"engine/src/(db|selection/patterns)\.rs|resolver/(src/facade|tests/(support/)?\w+)\.rs",
                   (533, 99))
patch = subprocess.check_output(["git", "--no-lazy-fetch", "diff", "--binary", "--no-ext-diff",
                                 switch[1], cost[1], "--", "."], cwd=lane / "garns/native")
require(sha256(patch).hexdigest() == work["WorkRestoration"]["digest"], "Work patch")
renamed = verify_pair(cost, work["TestNames"]["pair"], r"resolver/tests/\w+\.rs", (6492, 6492))
moves = git(lane / "garns", "diff", "--name-status", "--find-renames=100%", cost[1], renamed[1]).splitlines()
require(len(moves) == 24, moves)
for row in moves:
    require(re.fullmatch(r"R100\tnative/resolver/tests/(g6au_|retained_)\w+\.rs\t"
                         r"native/resolver/tests/(?!g6au_|retained_)\w+\.rs", row), row)
print("Verified 24 byte-identical file moves")

subject("outcome", "04dc1ef681c99396723897a021dd12879215a589b08dbf817da43a4672eb89a1", "ConsumerRun ProductExit PhaseFiveExit")
end = verify("outcome", "PhaseFiveExit")
member = lane / "garns"
tree = git(member, "rev-parse", renamed[1] + ":native")
require(tree == end["ConsumerRun"]["tree"], "Native tree")
for path in git(member, "diff", "--name-only", start[1], renamed[1]).splitlines():
    require(re.fullmatch(r"native/(Cargo\.lock|(engine|resolver)/.+)", path), path)
for path in ["parser", "resolver/tests/data", "oracle", "conformance", "kernel", "cases"]:
    objects = [git(member, "rev-parse", version + ":native/" + path) for version in (start[1], renamed[1])]
    require(objects[0] == objects[1], path)
if args.evidence:
    summary, tests = args.evidence
    for field, file in [("summary", summary), ("tests", tests)]:
        require(sha256(file.read_bytes()).hexdigest() == end["ConsumerRun"][field], field)
    run = json.loads(summary.read_text())
    require(run["head"] == renamed[1] and run["status"] == "passed" and not run["failures"], "Build")
    require(run["python_unit"] == {"ran": 1036} and run["unit_inventory"] == 1036, "Unit suite")
    require(run["rust"]["passed"] == 76 and run["graph_entry"]["passed"] == 2, "Graph tests")
    require(run["parser_files"] == 10 and run["graph_goldens"] == 22, "Freeze")
    log = tests.read_text()
    counts = re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out", log)
    require(len(counts) == 54 and sum(map(int, counts)) == 442, "Rust tests")
    require(log.count("test result:") == 55 and "Doc-tests garns_resolver" in log, "Coverage")
    require("11 filtered out" in log and "FAILED" not in log and "error:" not in log, "Resource child")
    print("Phase 5.4 execution receipts verified")
print(end["ProductExit"]["result"])

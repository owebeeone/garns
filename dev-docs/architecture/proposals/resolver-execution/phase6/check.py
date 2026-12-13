"""Capture the Phase 6 review twice and check their local GWZ evidence."""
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
                       lineage="garns-resolver-phase6-" + entry, revision="1",
                       annotations=attrs, context={"semantics": "GY-IC@0.2",
                                                   "scope": "resolver redesign phase 6 only"})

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

subject("review", "5483f3de1d870d73d3d137baf43906e0a50971e79edad4d6343da033ad5993f1", "ReviewBasis ReviewResult ToolingFollowup ReferenceDecision PhaseSixDecision")
entry = verify("review", "PhaseSixDecision")
basis = entry["ReviewBasis"]
result = entry["ReviewResult"]
previous = subprocess.check_output([sys.executable, "-B", PLAN / "phase5/check.py", lane], text=True)
require("PhaseFiveExit " + basis["prior"] in previous.splitlines(), "Phase 5 evidence")
start = check_pair(lane, basis["previous"])
pair = verify_pair(start, result["pair"], r"conformance/phase6/(review\.py|test_review\.py|reviews\.tsv)", (0, 0))
member = lane / "garns"


def read(path):
    return subprocess.check_output(["git", "--no-lazy-fetch", "show", pair[1] + ":native/" + path], cwd=member)


require(b'exclude = ["oracle"]' in read("Cargo.toml"), "Oracle exclusion")
for path in ("oracle", "conformance/cases", "conformance/phase1", "conformance/phase4", "engine", "resolver"):
    require(git(member, "rev-parse", start[1] + ":native/" + path) ==
            git(member, "rev-parse", pair[1] + ":native/" + path), path)
content = read("conformance/phase6/reviews.tsv")
require(sha256(content).hexdigest() == result["table"], "Case review changed")
rows = list(csv.DictReader(content.decode().splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE))
hashes = {row["path"]: row["sha256"] for row in rows}
require(len(rows) == len(hashes) == 986, "Capture inventory")
require(sha256(json.dumps(hashes, sort_keys=True).encode()).hexdigest() == basis["frozen"], "Frozen inputs")
confirmed = sum(row["decision"] == "CONFIRM" for row in rows)
gaps = sum(row["decision"] == "GAP" for row in rows)
require(confirmed + gaps == len(rows) and gaps >= 27, "Gaps")
require(result["cases"].startswith(f"{confirmed} reviewed and {gaps} gaps."), "Review totals")
print(result["cases"])
print(entry["ReferenceDecision"]["verdict"])
for filename, blob in (("RustResolver-CausalContract-Cells.md", "7032e8a1132f8693497951b36000514c7c1d18c5"),
                       ("Resolver-Scheduler-Phase2.md", "6df97c3544eaf985dfc4d1a471b52aa4fdd8adc4")):
    require(git(member, "rev-parse", start[1] + ":dev-docs/" + filename) == blob, filename)

read_api = subprocess.check_output(["git", "show", start[1] + ":garns/resolved_graph/api.py"], cwd=member)
require(sha256(read_api).hexdigest() == "bffde962ee8ca092ed793040045225514e616292cac741ee871384d44c1e6ea3",
        "PublicGraphAbcs")

# Review against the scoped root requirements, including the additions to the Phase 1 index.
sources_used = {
    'contracts/expressions_constants_and_occurrence_observations.gyld.py': '10d8fd8edd12c4549006b21f6daa5623f45f033cd8e8b923dcc99bc20b5ffde6',
    'contracts/expressions_constants_and_occurrence_observations_2.gyld.py': '6ac1e624308a38950fa22569f3f395e59ce17d87cc973022f433080b1b187740',
    'contracts/expressions_constants_and_occurrence_observations_3.gyld.py': 'f0c1ee42aaf2e4d19cb2b0ab063d2b99deae8945ae49b8f08b352a338e6e82b0',
    'contracts/namespace_domains_lookup_rows_and_pending_inspection.gyld.py': '020e46588434ad500f3fc5c81d4406f2ee0279f6aeb1710d2b540949e10e82ed',
    'contracts/namespace_domains_lookup_rows_and_pending_inspection_2.gyld.py': 'b63b551756f4ef11a52599ed260c9bd460c14b052272b03284659beb2729c6d0',
    'contracts/ownership_canonical_members_and_contextual_reference.gyld.py': '38c9191a6312682291b02e7c07b1d160efe8f34cdc07c57ff896d96c66284048',
    'contracts/ownership_canonical_members_and_contextual_reference_2.gyld.py': 'c5168b6af2e9a5bcf6946e9a72e74edd6b077f86d8dcb47d2d617ec9d363b43d',
    'contracts/surface_projection_with_one_complete_rule_set.gyld.py': 'e548a9da888774301211087eacd953c7e75de3f38435a024605eb72cc0d85999',
    'contracts/surface_projection_with_one_complete_rule_set_2.gyld.py': 'c6f0986b4cb21e2795d224c82c6b3b8007a9f8874f5dd8a61930918537e9abb1',
    'requirements/api_coverage.gyld.py': 'aeffe6267cf5517425f8a6ca5b72dce340c6eec14e365c74a35fc46ac87debee',
    'requirements/application.gyld.py': '9f8562fe9365398c91297691eccf1ac28940fb2e48d1918da6e1e5f5b994b8e0',
    'requirements/application_2.gyld.py': '370b3ef600aa57d72d70864e166a2797ba33163aa7c3566386ddbe2957ca4799',
    'requirements/causal_c_3.gyld.py': '0af101471d15ff5f4f1eabb80390ce79a3d9b839725433393853a9152f3f4194',
    'requirements/causal_c_4.gyld.py': '667c50f71f992a2b6db0bdc81d6935469d5ba44ee948f7b2cf105ca9c5fae284',
    'requirements/causal_l_16.gyld.py': 'e2e39c8e5b59aa9c5d8a0ba5efb45428ff15ff78165312e3e6b720518d7ee744',
    'requirements/causal_l_5.gyld.py': 'd2b15578b5b59497c4f1b1b108387ac1f324b81f350a735d1ec2c2499ebfef8d',
    'requirements/causal_l_9.gyld.py': 'cd6c408d955598634d63ac5702cdb46f3df40bc5a8345292b3c5b1d54eeacf0b',
    'requirements/causal_s_3.gyld.py': 'b5f225f5b249dff774c3ff1eae7251da613ee349fdb10ae6142e1d0d122d22fb',
    'requirements/language_d7.gyld.py': 'cbce406bb2668ae1439f0e398fd0195f6dca9523410fb95721a5c57463e425c3',
    'requirements/language_h2.gyld.py': 'f923e12b95571638580ed4c09c1355607aeb71b46671bd12f1e931b65c0d4b85',
    'requirements/language_h2_2.gyld.py': '135e5735efb45c92d047badaf0a40f9efa8a216862098228a6634c1c9573ff9a',
    'requirements/unchanged_variadic.gyld.py': '5db1efc2f0561beb2170677b4dac46c3e6a7440aaf4a92cfa6af65cb08612727',
    'sources/FrontendRevision.gyld.py': 'dad4e3346092cbc952269aca4732a4a8cfdf29d5d78e905bfdbcf1a014f1921a',
    'sources/ProductReadme.gyld.py': '2ae59d98b635e115793ca6067238527adfd12b219e5ebff8c273138eefd02967',
    'sources/TransportContract.gyld.py': '2ff5452aafbf175b0a34d2b8707b18afa45d899510f205c1750e14cf7952a09c',
}
for name, digest in sources_used.items():
    path = PLAN.parents[1] / "current/capture" / name
    require(sha256(path.read_bytes()).hexdigest() == digest, name)
print("Supplemental requirement pins verified")

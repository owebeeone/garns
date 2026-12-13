"""Capture the Phase 2 records twice and check their local GWZ evidence."""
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
lane = parser.parse_args().lane.resolve()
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
                       lineage="garns-resolver-phase2-" + entry, revision="1",
                       annotations=attrs, context={"semantics": "GY-IC@0.2",
                                                   "scope": "resolver redesign phase 2 only"})

    snapshot = build()
    data = encode_snapshot(snapshot)
    require(data == encode_snapshot(build()), "Nonrepeatable capture " + root)
    print(root, sha256(data).hexdigest())
    definitions = snapshot.data["catalogue"]["definitions"].values()
    return {item["label"]: item["source"]["authoring"]["properties"] for item in definitions}


subject("mandate", "9cd2e8ef0b6dda92b5752bf1592c380e4c26426e4a7d29ed7c6a494f7f0d2df7",
        "Direction Scope Interfaces PhaseTwoMandate")
prior = check_pair(lane, verify("mandate", "PhaseTwoMandate")["Direction"]["start"])


def verify_step(previous, pair, number, additions, removals):
    root, member = check_pair(lane, pair)
    for repo, current, old in zip((lane, lane / "garns"), (root, member), previous):
        require(git(repo, "show", "-s", "--format=%P", current) == old, current)
    paths = git(lane, "diff", "--name-only", previous[0], root).splitlines()
    require(all(p == "gwz.conf/gwz.lock.yml" or p.startswith("gwz.conf/markers/") for p in paths), paths)
    changes = git(lane / "garns", "diff", "--no-renames", "--numstat", previous[1], member)
    inserted = deleted = 0
    for line in changes.splitlines():
        count, removed, path = line.split("\t")
        if number == "2.1":
            require(path in ("native/Cargo.toml", "native/Cargo.lock", "native/resolver/Cargo.toml",
                             "native/resolver/src/lib.rs") or path.startswith("native/decl/")
                    or (count == "0" and path.startswith("native/resolver/src/")), path)
        else:
            require(path.startswith("native/kernel/") or
                    (number == "2.2" and path == "native/Cargo.lock"), path)
        if path.endswith(".rs"):
            inserted += int(count)
            deleted += int(removed)
    require((inserted, deleted) == (additions, removals), (number, inserted, deleted))
    print(number, root[:12], member[:12], inserted, deleted)
    return root, member


def source(rev, path):
    return subprocess.check_output(["git", "--no-lazy-fetch", "show", rev + ":native/" + path],
                                   cwd=lane / "garns")


def extraction(base, tip):
    names = git(lane / "garns", "ls-tree", "-r", "--name-only", base, "--",
                "native/resolver/src/declarations").splitlines()
    moves = [name.removeprefix("native/resolver/src/") for name in names]
    moves.extend(("cst.rs", "intern.rs", "stack.rs"))
    widened = 0
    for path in moves:
        before = source(base, "resolver/src/" + path)
        widened += before.count(b"pub(crate)")
        require(before.replace(b"pub(crate)", b"pub") == source(tip, "decl/src/" + path), path)
    require(widened == 14, widened)
    require(source(base, "resolver/src/packs.rs") == source(tip, "kernel/src/packs.rs"), "pack copy")
    changed = git(lane / "garns", "diff", "--name-only", base, tip, "--", "native/resolver")
    expected = {"native/resolver/Cargo.toml", "native/resolver/src/lib.rs"}
    expected.update("native/resolver/src/" + path for path in moves)
    require(set(changed.splitlines()) == expected, changed)
    print("Declaration moves", len(moves), "widenings", widened)


subject("candidate", "d111827000cf1efcff867e1b3acab5f1cd83c9458d9f458d98b232a2257894aa", "Steps KernelChecks Carry KernelCandidate")
steps = verify("candidate", "KernelCandidate")["Steps"]
base = prior[1]


def apply_step(previous, number, label):
    root, rev, a, d = label.split()
    return verify_step(previous, root + " " + rev, number, int(a), int(d))


for number, step in (("2.1", "declarations"), ("2.2", "foundation"), ("2.4", "identities"),
                     ("2.3", "runtime"), ("2.5", "matching"), ("2.6", "binding")):
    prior = apply_step(prior, number, steps[step])
extraction(base, prior[1])

subject("review", "59df9907b338d1e0531c63df053f0f7764e3b8b3e33db8526f3bd8526a9b6a4f",
        "IndependentJudgments Occurrences KeyRepair RegistrationEvidence FirstKernelReview")
review = verify("review", "FirstKernelReview")
prior = apply_step(prior, "registration", review["KeyRepair"]["pair"])

subject("followups", "56246bcad4dc2010230b7a89f4ce8a125582ad645b5f4974bf363389530dc47b",
        "DeclarationLint EngineBoundary")

subject("outcome", "b2d231910e55b5ea895a89c5a07159960000c8a3aa408ec35bd00db7b36d85ca",
        "FinalCandidate SecondReview GateChecks Disposition PhaseTwoOutcome")
outcome = verify("outcome", "PhaseTwoOutcome")
final = outcome["FinalCandidate"]
prior = apply_step(prior, "occurrences", final["pair"])
extraction(base, prior[1])
files = git(lane / "garns", "ls-tree", "-r", "--name-only", prior[1], "--", "native/kernel")
lines = sum(len(source(prior[1], path.removeprefix("native/")).splitlines())
            for path in files.splitlines() if path.endswith(".rs"))
require(lines == final["kernel_lines"] and lines < 14000, lines)
print("Kernel Rust lines", lines)

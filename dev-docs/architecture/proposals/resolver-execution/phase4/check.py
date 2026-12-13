"""Capture the Phase 4 records twice and check their local GWZ evidence."""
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
from history import check_pair, git, require, step
from work import excess, verify_work
from receipts import check_pairs, rows as pair_rows

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("lane", type=Path)
parser.add_argument("--draft", action="store_true", help="Also require the exact uncommitted candidate")
evidence = parser.add_mutually_exclusive_group()
evidence.add_argument("--rows", type=Path, help="Original review differential stdout")
evidence.add_argument("--resolved", type=Path, help="Approved replay.py stdout")
parser.add_argument("--interrupted", type=Path, nargs=3, metavar=("PLAN", "MEASURED", "CONTROLS"),
                    help="Historical 101-pair run with one unfinished generator. Cannot certify the full gate.")
parser.add_argument("--pairs", type=Path, nargs=3, metavar=("PLAN", "MEASURED", "CONTROLS"),
                    help="Complete post-approval growth receipts and local control rows")
parser.add_argument("--work", nargs="+", type=Path, help="Verify combined JSONL pair receipts, including explicit stop records")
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
    folder = PLAN / "rulings" if name == "performance" else HERE
    sources[name] = (folder / (name + ".gyld.py")).read_text()
    attrs["source_pins"][name] = pin
    for label in labels.split():
        key = name + ":" + label
        attrs["declarations"][key] = {"key": key}


snapshots = {}


def verify(entry, root):
    def build():
        return capture(sources, entry=entry, root=root,
                       lineage="garns-resolver-phase4-" + entry, revision="1",
                       annotations=attrs, context={"semantics": "GY-IC@0.2",
                                                   "scope": "resolver redesign phase 4 only"})

    snapshot = build()
    data = encode_snapshot(snapshot)
    require(data == encode_snapshot(build()), "Nonrepeatable capture " + root)
    snapshots[entry] = sha256(data).hexdigest()
    print(root, snapshots[entry])
    definitions = snapshot.data["catalogue"]["definitions"].values()
    return {item["label"]: item["source"]["authoring"]["properties"] for item in definitions}


subject("performance", "45638b5781faf93d52542e8ad01ad2d34ef7eac1b49d79f0c12857a03ff424bb",
        "PerformanceDirection Deferral FinalPerformance PerformanceSchedule")
subject("mandate", "cbcc62c75ed22d978fff254ed9ab8fbf25ade5abce2e0459beb7227b5a681ccc",
        "Continuation RemainingWork EntryReplay ResolverContinuation")
records = verify("mandate", "ResolverContinuation")
base = check_pair(lane, records["Continuation"]["start"])
subject("measurement", "ce05ba482fd22a54a6593d690438c159022b9b65a733108647861109c021e333", "GrowthRuns")
subject("review", "40206132fbee5e74edb37086de7a3504c19fa553902f098363963ff4854efc1e",
        "IntegrationDraft Replay DiagnosticDifferences UnionIdentity GrowthDecision Hold PhaseFourReview")
review = verify("review", "PhaseFourReview")
draft = review["IntegrationDraft"]
signatures, added = step(lane, base, draft["signatures"])
require(added == 289, added)
defaults, added = step(lane, signatures, draft["defaults"])
require(added == 106, added)
require(review["Hold"]["status"] == "HOLD", "Unexpected verdict")


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


def manifest(native, files):
    entries = {str(p.relative_to(native)): digest(p) for p in files}
    return sha256(json.dumps(entries, sort_keys=True).encode()).hexdigest()


growth = review["GrowthRuns"]
for name in ("driver", "measure", "work"):
    require(digest(HERE / (name + (".rs" if name == "driver" else ".py"))) == growth[name], name)
require(growth["candidate"] == draft["sources"], "Work measurements at another revision")
if args.work:
    actual = verify_work(lane / "garns/native", args.work, review["Deferral"]["scope"].split())
    require(actual == growth["combined"], f"Unexpected growth record {actual}")
if args.draft:
    native = lane / "garns/native"
    conf = native / "conformance"
    files = [native / "Cargo.lock", native / "Cargo.toml", conf / "cases/growth-generators.txt",
             conf / "cases/growth-tests.txt"]
    for crate in ("conformance", "engine", "cases", "decl", "kernel", "syntax", "values"):
        files.append(native / crate / "Cargo.toml")
        files.extend((native / crate / "src").rglob("*.rs"))
    require(manifest(native, files) == draft["sources"], "Changed candidate sources")
    for crate in ("conformance", "engine"):
        files.extend((native / crate / "tests").rglob("*.rs"))
    files.extend(p for p in (conf / "phase4").rglob("*") if p.is_file() and p.suffix in {".py", ".tsv", ".json"})
    require(manifest(native, files) == draft["with_tests"], "Changed test or companion inputs")
    require(digest(conf / "phase4/dr12/ledger.json") == review["Replay"]["ledger"], "Changed supplement")
    print("Candidate sources and test inputs match the draft")
if args.resolved:
    lines = args.resolved.read_text().splitlines()
    require(digest(args.resolved) == "1d07e2fdf94eb24d1fbaab9e992b89529b275720e4e6912f46a0a66b3d2999ed",
            "Changed differential or dispositions")
    require(lines[-1] == "Direct 1125   Reviewed 18   Intended 9   Open 0", "Unexpected approved totals")
if args.rows:
    require(digest(args.rows) == review["Replay"]["rows"], "Replay mismatch")
    lines = args.rows.read_text().splitlines()
    require(sum(line.startswith("OPEN ") for line in lines) == 9, "Unexpected unresolved count")
    require(lines[-1] == "Direct 1125   Reviewed 18   Open 9", "Unexpected totals")
if args.rows or args.resolved:
    print(lines[-1])
    coverage = lane / "garns/native/conformance/phase1/coverage/check.py"
    full = {line.split()[0] for line in lines if " positions=" in line}
    unresolved = {line.split()[1] for line in lines if line.startswith("OPEN ")}
    closed = {line.split()[1] for line in lines if line.startswith("OW-")}
    with (coverage.parents[2] / "phase4/dr12/links.tsv").open() as stream:
        origins = {row["capture"]: row["capture_step"] for row in csv.DictReader(stream, delimiter="\t")}
    require(closed == origins.keys() and len(closed) == 18, "Supplement linkage mismatch")
    intended = {line.split()[1] for line in lines if line.startswith("IC-")}
    if args.resolved:
        with (coverage.parents[2] / "phase4/intended/links.tsv").open() as stream:
            changes = {row["capture"]: row["capture_step"] for row in csv.DictReader(stream, delimiter="\t")}
        require(intended == changes.keys() and len(intended) == 9, "Owner decisions missing")
    seen = set()
    print("step  direct  closed  open  extra DR-12 companions  intended")
    for n in range(1, 21):
        label = f"4.{n}"
        output = subprocess.check_output([sys.executable, "-B", coverage, "--step", label], text=True)
        rows = [line.split("\t") for line in output.splitlines()]
        assigned = {row[0] for row in rows}
        require(assigned <= full and len(assigned) == len(rows), label)
        seen.update(assigned)
        require(assigned & closed == {k for k, v in origins.items() if v == label}, label)
        if args.resolved:
            require(assigned & intended == {k for k, v in changes.items() if v == label}, label)
        extra = len(closed) if any(row[1] == "DR-12" for row in rows) else 0
        print(f"{label:5} {len(assigned - closed - unresolved - intended):6} {len(assigned & closed):7}"
              f" {len(assigned & unresolved):5} {extra:6} {len(assigned & intended):22}")
    require(seen == full, "Missing step assignments")
print("Historical EngineGate HOLD at local base", defaults[1])
subject("approval", "991038d75ec7a15988f0f686be8dc4a096d6e7cdfcf396fa259e9ed3ff20267f",
        "OwnerApproval AcceptedResults UnionScope AdditionalPerformance ApprovedContinuation")
approved = verify("approval", "ApprovedContinuation")
require(approved["OwnerApproval"]["reviewed"] == snapshots["review"], "Changed reviewed decision basis")
if args.pairs:
    print("Combined measurements", check_pairs(*args.pairs))
subject("verification", "f4995dec5f90dbaa9f7d1e30b95b60b90c75d21d52b06ea4167401eda741a7fe",
        "VerificationTools AfterApproval Followups ValidationBoundary PostApprovalChecks")
checks = verify("verification", "PostApprovalChecks")
for name in ("replay.py", "receipts.py", "intended.rs", "unions.rs"):
    require(digest(HERE / name) == checks["VerificationTools"][Path(name).stem], name)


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


def verify_steps(record):
    import re
    previous = defaults
    for n in [*range(3, 17), 20, 17, 18, 19]:
        key = f"step{n}"
        workspace, member, lines = record[key].split()
        if n == 19:
            current = check_pair(lane, workspace + " " + member)
        else:
            # GWZ saw the remaining integrated tests while committing each subset.
            current = workspace, member
            lock = git(lane, "show", workspace + ":gwz.conf/gwz.lock.yml")
            require(re.findall(r"^    commit: (\w+)$", lock, re.M) == [member], key)
            require("    branch: resolver-redesign" in lock and "    dirty: true" in lock, key)

        for repo, head, parent in zip((lane, lane / "garns"), current, previous):
            require(git(repo, "rev-parse", head + "^{commit}") == head, head)
            require(git(repo, "show", "-s", "--format=%P", head) == parent, head)
        paths = git(lane, "diff", "--name-only", previous[0], workspace).splitlines()
        require(all(re.fullmatch(r"gwz\.conf/(gwz\.lock\.yml|markers/(conf-integrity\.yml|[a-f0-9-]+\.yaml))",
                                 path) for path in paths), paths)
        changes = git(lane / "garns", "diff", "--no-renames", "--numstat", previous[1], member)
        added = 0
        for change in changes.splitlines():
            plus, _, path = change.split("\t")
            require(re.fullmatch(r"native/((engine|conformance)/(src|tests)/.+\.rs|"
                                 r"decl/src/declarations/(collect|mod)\.rs|conformance/phase4/.+\.(json|py|tsv))",
                                 path), path)
            if path.endswith(".rs"):
                added += int(plus)
        require(added == int(lines), key)
        previous = current
    require(committed_manifests(previous[1]) == (record["release"], record["tested"]), "Different inputs")
    print("All twenty Phase 4 pairs, scope, counts and final manifests verified at", previous[1])


subject("steps", "702e91b5e26e4ffadd006a7a978e0fbc094215fbad0b05889d04a717ea0d6e82",
        "StepHistory StepEvidence StepBoundary PhaseFourSteps")
completed = verify("steps", "PhaseFourSteps")
verify_steps(completed["StepHistory"])


def interrupted_run(plan, measured, controls):
    """Match this one incomplete run without changing the full receipt check."""
    require(digest(plan) == "2377e8f3517c1bfdb2a334881151d945dc4f57ddf389a3f710452926a6d95b63", "Registry")
    sizes = {g["name"]: g["n"] for g in json.loads(plan.read_bytes())["generators"]}
    data = pair_rows(measured)
    missing = "probe_sources/shared_constructor"
    require(data.keys() == sizes.keys() - {missing} and len(data) == 101, "Interrupted inventory")
    compared = pair_rows(controls)
    require(len(compared) == 8 and all(data.get(k) == v for k, v in compared.items()), "Controls")
    over = []
    for name, row in data.items():
        require(sizes[name] == row["n"] and len(row["positions"]) == 2 and min(row["positions"]) > 0, name)
        require(len(row["correct"]) == 2 and all(v is True for v in row["correct"]), name)
        require(excess(*row["metrics"]) == row["failures"], name)
        if row["failures"]:
            over.append(name)
    require(len(over) == 32, "Expected 32 measured excesses")
    print("101 completed pairs, 32 over bounds, 8 cross-host controls, UNFINISHED", missing)
    return sha256(json.dumps(data, sort_keys=True).encode()).hexdigest()


subject("timing", "402ed461080fb792436afdc846932e937ba750ae0f153617571d0a57c7692900",
        "TimingInstruction TimeBudget InterruptedGrowth PhaseFourTiming")
timing = verify("timing", "PhaseFourTiming")
require(digest(HERE / "bounded.py") == timing["TimingInstruction"]["bounded"], "Changed benchmark wrapper")
if args.interrupted:
    require(interrupted_run(*args.interrupted) == timing["InterruptedGrowth"]["combined"], "Interrupted run")

subject("outcome", "2f0f4a545236b6fb2098ec6196c4f54d1e09218173e73a2b804deba803a6105e",
        "LastPairDecision EngineExit PhaseFourExit")
end = verify("outcome", "PhaseFourExit")
require(snapshots["timing"] in end["LastPairDecision"]["basis"], "Changed timing evidence")
print(end["EngineExit"]["ledger"])

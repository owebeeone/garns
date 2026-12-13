"""Verify the Phase 6 case decisions and optionally replay the Reviewed subset.

The original captured files remain inputs to the Phase 0 and Phase 4 checks.
Here the review table assigns status and rule to a new view of the same scripts.
A GAP is never promoted. Use --replay for the existing Rust runner on this view.
"""
import argparse
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
CONF = HERE.parent
CASES = CONF / "cases"
CAPTURE_DIGEST = "9173156cc4c385e0fb635bc7d5b7b6ccaf9c651e30a1b54a6ee04d318c663f4a"
RULE_DIGEST = "610da801b83cea1f5493da9f6dd3a0ca527d302a1ffc2fa1be79ccf3732e7276"


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def rows(path):
    with path.open(encoding="utf-8", newline="") as f:
        yield from csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)


def reviewed(table):
    index = CONF / "phase1/coverage/rules.tsv"
    require(sha256(index.read_bytes()).hexdigest() == RULE_DIGEST, "Rule index changed")
    rules = {r["id"] for r in rows(index)}
    # Additional source-backed requirements in the root Gyld capture.
    # The Phase 6 record checks these source identities separately.
    rules.update({
        "ExactValues", "Identity", "LanguageD7", "LanguageH2",
        "LanguageH2Part1", "NativeFacts", "OutputAndPending", "Privacy",
        "T-C20", "T-C24", "T-L034", "T-L060",
        "T-L108", "T-S18", "TransportSection5", "TransportSection6",
        "TransportSection7", "UnchangedVariadic",
    })
    changes = {}
    for category, digest in (
        ("dr12", "e4a01a4a312874248547b13a5ba73bb2d6e1883d4799bea29250a2a20d7fadec"),
        ("intended", "21f154b0154d3b013ffc40525665af06e1026601860d8c01ad606adbc236946b"),
    ):
        links = CONF / "phase4" / category / "links.tsv"
        require(sha256(links.read_bytes()).hexdigest() == digest, links)
        changes.update((row["capture"], row) for row in rows(links))
    originals = {p.relative_to(CASES).as_posix(): p for p in (CASES / "captured").rglob("*.json")}
    require(len(originals) == 986 and len(changes) == 27, "Unexpected baseline")
    reviewed_cases = {}
    seen = {}
    gaps = 0
    for row in rows(table):
        require(set(row) == {"path", "sha256", "decision", "rules", "reason"}
                and None not in row.values(), "Review columns")
        name = row["path"]
        require(name in originals and name not in seen, name)
        raw = originals[name].read_bytes()
        seen[name] = row["sha256"]
        require(sha256(raw).hexdigest() == row["sha256"], name)
        data = json.loads(raw)
        origin = data["provenance"]
        expected = f"captured/{Path(origin['file']).stem}/{origin['name']}__{origin['session']}.json"
        require(name == expected and data["format"] == 1 and data["script"], name)
        require(data["complete"] and data["status"] == "captured" and data["rule"] is None, name)
        ids = row["rules"].split()
        require(ids and (ids == ["-"] or set(ids) <= rules), (name, ids))
        require(row["reason"] and row["reason"].strip(), name)
        if name in changes:
            change = changes[name]
            require(row["sha256"] == change["capture_sha256"] and change["id"] in row["reason"], name)
            require(row["decision"] == "GAP", "Superseded expectation " + name)
        if row["decision"] == "GAP":
            gaps += 1
            continue
        require(row["decision"] == "CONFIRM" and ids != ["-"], name)
        # The format has one primary rule. The table keeps all supporting rules.
        reviewed_cases[name] = dict(data, status="reviewed", rule=ids[0])
    require(seen.keys() == originals.keys(), sorted(originals.keys() - seen.keys()))
    require(sha256(json.dumps(seen, sort_keys=True).encode()).hexdigest() == CAPTURE_DIGEST,
            "Captured inputs differ from the frozen baseline")
    print(f"Reviewed {len(reviewed_cases)}, gaps {gaps} including {len(changes)} superseded captures")
    return reviewed_cases


def replay(cases):
    require(cases, "No reviewed cases")
    native = CONF.parent
    target = Path(os.environ.get("CARGO_TARGET_DIR", native / "target")).resolve()
    cargo = ["cargo", "build", "--locked", "--offline", "--release", "--message-format=json",
             "--bin", "resolver_slice", "-p", "garns_conformance"]
    output = subprocess.check_output(cargo, cwd=native, env=dict(os.environ, CARGO_TARGET_DIR=str(target)))
    libs = {"garns_cases": set(), "garns_conformance": set(), "serde_json": set()}
    for line in output.splitlines():
        event = json.loads(line)
        if event.get("reason") == "compiler-artifact":
            name = event["target"]["name"]
            if name in libs:
                libs[name].update(p for p in event["filenames"] if p.endswith(".rlib"))
    with tempfile.TemporaryDirectory() as folder:
        base = Path(folder)
        for name, data in cases.items():
            require(data["status"] == "reviewed" and data["rule"], name)
            path = base / "cases" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(data), encoding="utf-8")
        # Change only the compile-time corpus root of the existing full runner.
        driver = base / ("reviewed.exe" if os.name == "nt" else "reviewed")
        cmd = ["rustc", "--edition=2024", "-O", "-L", f"dependency={target}/release/deps"]
        for name, paths in libs.items():
            require(len(paths) == 1, (name, paths))
            cmd.extend(["--extern", f"{name}={next(iter(paths))}"])
        subprocess.run([*cmd, CONF / "src/bin/resolver_slice.rs", "-o", driver],
                       cwd=native, env=dict(os.environ, CARGO_MANIFEST_DIR=str(base)), check=True)
        result = subprocess.check_output([driver, "full"], text=True, timeout=300)
        paths = []
        for line in result.splitlines():
            match = re.fullmatch(r"(.+) positions=(\d+) orders=(.+) failed=0", line)
            require(match, line)
            path = Path(match[1]).as_posix()
            require(len(cases[path]["script"]) == int(match[2]), line)
            paths.append(path)
        require(sorted(paths) == sorted(cases), "Reviewed replay coverage")
        print(f"Passed {len(paths)} reviewed cases under the recorded order classes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", action="store_true")
    args = parser.parse_args()
    cases = reviewed(HERE / "reviews.tsv")
    if args.replay:
        replay(cases)

"""Check the DR-9 baseline at af2e6a4. Optionally replay the observations.

Ledger paths are relative to resolver/src/templates/retained_selection. Captures
use zero-based script indices. Each synthetic probe queries alias A directly.
Probe columns and control term kinds describe the old resolver only. The source
inventory counts literal sites, including disabled branches. It cannot prove a
path unreachable or infer the emitting branch from an external diagnostic.
"""
import argparse
import csv
import json
import subprocess
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
NATIVE = HERE.parents[2]
CASES = NATIVE / "conformance/cases"
CODE = "E_SCHEDULER_UNSUPPORTED"
FILE = "/p/main.garns"


def require(condition, context):
    if not condition:
        raise ValueError(f"DR-9 check failed for {context}")


def rows(filename):
    with (HERE / filename).open(encoding="utf-8", newline="") as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            require(None not in row and all(row.values()), row)
            yield row


def inventory():
    src = NATIVE / "resolver/src"
    found = Counter()
    for path in src.rglob("*.rs"):
        for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if CODE in line:
                found[f"{path.relative_to(src)}:{n}"] += line.count(CODE)
    # The two consumer diagnostics in §1.3 are outside the template engine.
    expected = Counter(["application.rs:162", "application.rs:313"])
    ledger = list(rows("ledger.tsv"))
    require(len(ledger) == len({r["site"] for r in ledger}) == 15, "unique engine sites")
    for row in ledger:
        require(row["rule"] == "DR-9" and row["step"] in {f"4.{i}" for i in range(1, 21)}, row)
        require((row["reach"] == "by reading") == (row["classification"] == "apparent dead guard"), row)
        expected["templates/retained_selection/" + row["site"]] += 1
    require(found == expected, (found - expected, expected - found))
    require(Counter(r["classification"] for r in ledger) == {
        "restriction": 2, "compatibility gap": 7, "rule conflict": 3, "apparent dead guard": 3,
    }, "dispositions")
    return {r["site"]: r["reach"] for r in ledger}


def replay(oracle, case):
    request = json.dumps({"case": case, "order": "recorded"})
    result = subprocess.run([oracle], input=request, stdout=subprocess.PIPE, text=True, check=True)
    response = json.loads(result.stdout)
    require(set(response) == {"cold", "warm"}, response)
    for order, observations in response.items():
        require(len(observations) == len(case["script"]), (order, response))
        yield order, observations


def check_error(result, column, context):
    error = result["error"]
    location = error["code"], error["file"], error["line"], error["column"], error["related"]
    require(location == (CODE, FILE, 1, column, []), (context, error))


def captures(oracle):
    mapped = {}
    for row in rows("captures.tsv"):
        for i in row["step_indices"].split(","):
            key = row["scheduler_components_case"], int(i)
            require(key not in mapped, key)
            mapped[key] = row["site"], int(row["column"])
    seen = set()
    for path in CASES.rglob("*.json"):
        case = json.loads(path.read_text(encoding="utf-8"))
        indices = []
        for i, step in enumerate(case["script"]):
            result = step.get("expected", {}).get("result", {})
            if result.get("error", {}).get("code") != CODE:
                continue
            key = path.stem, i
            require(path.parent == CASES / "captured/scheduler_components" and key in mapped, key)
            require(case["complete"] and case["status"] == "captured" and case["order"] == "independent", path)
            source = case["provenance"]
            require(source["file"] == "tests/scheduler_components.rs" and
                    path.stem == f"{source['name']}__{source['session']}", source)
            check_error(result, mapped[key][1], key)
            indices.append(i)
            seen.add(key)
        if oracle and indices:
            for order, observations in replay(oracle, case):
                for i in indices:
                    key = path.stem, i
                    check_error(observations[i]["result"], mapped[key][1], (key, order))
    require(seen == mapped.keys() and len(seen) == 31 and len({f for f, i in seen}) == 11,
            ("captured observations", mapped.keys() - seen))
    return {site for site, column in mapped.values()}


def probe_case(program):
    # The replay protocol requires an expected field even for observation only.
    column = program.index("alias A=") + len("alias A=") + 1
    query = dict(file=FILE, line=1, column=column, alias="A")
    placeholder = {"result": {"stated": "observe"}, "class": 0, "equivalent_to": [], "dependent": False}
    return dict(format=1, documents=[dict(path=FILE, text=program)], complete=True,
                session=dict(max_depth=4096, verify_deferred_composition=False),
                script=[dict(step="query", query=query, environment=None, expected=placeholder)],
                provenance="authored", status="captured", rule="DR-9", order="unclassified")


def probes(oracle):
    tests = list(rows("probes.tsv"))
    require(len(tests) == len({r["probe"] for r in tests}) == 18, "probe names")
    sites = []
    for row in tests:
        expected = row["unsupported_column_or_control"]
        case = probe_case(row["program"])
        if expected.isdecimal():
            require(0 < int(expected) <= len(row["program"]), row)
            sites.append(row["site"])
        else:
            require(row["site"] == "source_uses/application.rs:454" and expected in {"Application", "Nominal"}, row)
        if oracle:
            for order, (observed,) in replay(oracle, case):
                where = row["probe"], order
                if expected.isdecimal():
                    check_error(observed["result"], int(expected), where)
                else:
                    require(not observed["dependent"] and observed["result"]["term"].startswith(expected + "("), where)
    require(len(sites) == 16, "unsupported probe count")
    return set(sites)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oracle", type=Path, help="Path to the frozen garns_oracle_replay binary")
    oracle = parser.parse_args().oracle
    ledger = inventory()
    for kind, sites in (("captured", captures(oracle)), ("probe", probes(oracle))):
        require(sites == {k for k, v in ledger.items() if v == kind}, kind)
    require(Counter(ledger.values()) == {"captured": 4, "probe": 8, "by reading": 3}, "coverage")
    print("DR-9 covers 15 engine sites, excluding 2 application sites.")
    print("31 captured steps in 11 sessions, 16 synthetic failures, 2 controls, 3 apparent dead guards.")
    print("Recorded cold and warm observations verified." if oracle else "Replay not requested.")


if __name__ == "__main__":
    main()

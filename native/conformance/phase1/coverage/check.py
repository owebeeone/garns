"""Check §3.11 evidence at the Phase 0 delivery, without running or editing the resolver.

Run with python3 -B check.py from this directory, or use the script's path.
--architecture points at the root member's dev-docs/architecture for optional
Gyld name checks. Never import or execute the authored records.
--step 4.N lists the §3.5 gate by case path, source or rule, OW ID and passes.

Numeric citations are inclusive source lines at af2e6a4. Gyld citations name
records in the root capture or December rulings. Rule examples are illustrative
links, not reclassification or claims of full coverage. Paths omit .json and
default to authoritative/. An unsuffixed name includes all its __N sessions.
Only the three probe families use a trailing *. A dash denotes no link.
Each captured file has a single assignment. Authoritative rule groups may count
at multiple steps. No Reviewed cases exist on this base. The gaps include wider
obligations and observations for follow-up. They limit the later claims named
there, do not block this inventory and confer no implementation authority.
"""
import argparse
import ast
import csv
import json
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
CONFORMANCE = HERE.parents[1]
DOCS = CONFORMANCE.parents[1] / "dev-docs"
STEPS = {f"4.{n}" for n in range(1, 21)}
SOURCES = {
    "Plan": "ResolverEngine-Redesign-DesignAndPlan-DRAFT.md",
    "Verdict": "ResolverEngine-Redesign-DesignAndPlan-Verdict.md",
    "Record": "ResolverEngine-Redesign-Phase0-Record.md",
    "Facts": "ResolverEngine-Redesign-evidence/dependence-rules-and-d9.md",
    "Pinned": "ResolverEngine-Redesign-evidence/pinned-cases.md",
    "Contract": "RustResolver-CausalContract.md",
    "Cells": "RustResolver-CausalContract-Cells.md",
    "Decisions": "RustResolver-DecisionRequests.md",
    "Log": "RustResolver-Continuation-Log.md",
}
CAPTURE = "current/capture"
PROPOSAL = "proposals/resolver-execution"
RECORDS = {
    f"{PROPOSAL}/decisions": "Reconciliation",
    f"{PROPOSAL}/rulings/december": "DependencyAtom DiagnosticCompatibility",
    f"{PROPOSAL}/rulings/structured": "MachineGuidance",
    f"{PROPOSAL}/rulings/comparison": "AliasEquivalence WallTime",
    f"{PROPOSAL}/rulings/depth": "DepthPolicy",
    f"{CAPTURE}/decisions/adopted": "SingleSchedulerDecision",
    f"{CAPTURE}/purpose/outcomes": "NativeCompletion SchemaUsability",
    f"{CAPTURE}/requirements/application": "NativeConsumers OutputAndPending OneFormat GoldenProduct",
    f"{CAPTURE}/requirements/causal_principle": "CausalPrinciple",
    f"{CAPTURE}/requirements/causal_l": "CausalTL001 CausalTL002 CausalTL003 CausalTL004 CausalTL005 CausalTL006",
    f"{CAPTURE}/requirements/causal_l_2": "CausalTL009",
    f"{CAPTURE}/requirements/causal_l_3": "CausalTL019 CausalTL020",
    f"{CAPTURE}/requirements/causal_l_5": "CausalTL035",
    f"{CAPTURE}/requirements/causal_l_7": "CausalTL043",
    f"{CAPTURE}/requirements/causal_l_12": "CausalTL078 CausalTL083",
    f"{CAPTURE}/requirements/causal_l_13": "CausalTL085",
    f"{CAPTURE}/requirements/causal_l_15": "CausalTL100 CausalTL105",
    f"{CAPTURE}/requirements/causal_l_17": "CausalTL114 CausalTL115",
    f"{CAPTURE}/requirements/causal_c": "CausalTC07",
    f"{CAPTURE}/requirements/causal_c_2": "CausalTC12 CausalTC14",
    f"{CAPTURE}/requirements/causal_s_3": "CausalTS16 CausalTS19 CausalTS21",
    f"{CAPTURE}/requirements/language_d2": "LanguageD2",
    f"{CAPTURE}/requirements/language_d3": "LanguageD3",
    f"{CAPTURE}/requirements/language_d4_2": "LanguageD4Part2",
    f"{CAPTURE}/requirements/language_h2": "LanguageH2Part1",
    f"{CAPTURE}/requirements/language_h3": "LanguageH3",
    f"{CAPTURE}/requirements/variadicexclusions": "VariadicExclusions",
    **{f"{CAPTURE}/requirements/quality_r{n}": f"QualityR{n}" for n in range(1, 9) if n != 3},
    f"{CAPTURE}/requirements/quality_r3": "QualityR3 QualityR3Part1",
    f"{CAPTURE}/requirements/quality_r3_2": "QualityR3Part2",
}


def require(ok, problem):
    if not ok:
        raise ValueError(problem)


def table(name, columns):
    with (HERE / f"{name}.tsv").open(encoding="utf-8", newline="") as file:
        rows = csv.DictReader(file, delimiter="\t")
        require(rows.fieldnames == columns.split(), f"{name}: wrong columns")
        result = {}
        for row in rows:
            key = row[rows.fieldnames[0]]
            require(None not in row and all(row.values()), f"{name}:{rows.line_num}: missing or extra field")
            require(key not in result, f"{name}: duplicate {key}")
            result[key] = row
        return result


def check_sources(architecture, rows):
    sizes = {name: len((DOCS / path).read_bytes().splitlines()) for name, path in SOURCES.items()}
    names = set()
    for path, subjects in RECORDS.items():
        names.update(subjects.split())
        if architecture:
            source = architecture / f"{path}.gyld.py"
            tree = ast.parse(source.read_bytes(), filename=str(source))
            found = {node.name for node in tree.body if isinstance(node, ast.ClassDef)}
            require(set(subjects.split()) <= found, f"{source}: expected {subjects}")
    for row in rows:
        for citation in row["source"].split():
            name, target = citation.split(":")
            if name == "Gyld":
                require(target in names, f"unknown subject {citation}")
            else:
                first, _, last = target.partition("-")
                require(0 < int(first) <= int(last or first) <= sizes[name], f"invalid lines {citation}")
    return names


def corpus(kind):
    cases = {}
    for path in sorted((CONFORMANCE / "cases" / kind).rglob("*.json")):
        case = json.loads(path.read_bytes())
        key = path.relative_to(CONFORMANCE / "cases").with_suffix("").as_posix()
        require(case["format"] == 1 and case["status"] == kind and case["complete"] and case["script"], key)
        if case["order"] == "oracle_order_dependent":
            agreeing = set(case["agreeing"])
            allowed = {f"{o}:{t}" for o in ("recorded", "reverse", "one_session_per_query") for t in ("cold", "warm")}
            require("recorded:cold" in agreeing and agreeing < allowed, f"{key}: invalid pass set")
        else:
            require(case["order"] == "independent" and not case.get("agreeing"), f"{key}: unexpected order")
        cases[key] = case
    return cases


def select(selector, cases):
    prefix = "" if selector.startswith("captured/") else "authoritative/"
    key = prefix + selector
    if selector in {"probes/f5_*", "probes/aa_*", "probes/bm4_*"}:
        selected = {path for path in cases if path.startswith(key[:-1])}
    else:
        selected = {path for path in cases if path == key or path.rsplit("__", 1)[0] == key}
    require(selected, f"no cases for {selector}")
    return selected


def check_rules(rules, cases, architecture):
    gaps = table("gaps", "subjects source observation follow_up")
    subjects = check_sources(architecture, [*rules.values(), *gaps.values()])
    required = {f"R{n}" for n in range(1, 22)} | {f"D-{n}" for n in range(9, 30)}
    required |= {f"DR-{n}" for n in range(1, 14)}
    required |= {f"T-{name[7:]}" for name in subjects if name.startswith("CausalT")}
    required.update("R1b R2b R3b R3c R4b C1 C2 BARRIER CYCLE LIMIT EFFECTS CC-7 T-L105".split())
    require(required <= rules.keys(), f"missing rules {required - rules.keys()}")
    listed = {item for key in gaps for item in key.split()}
    require(listed <= rules.keys() | subjects, f"unknown gaps {listed - rules.keys() - subjects}")
    required_gaps = {"DR-10", "DR-11", "DepthPolicy", "AliasEquivalence", *(f"QualityR{n}" for n in range(1, 9))}
    for key, row in rules.items():
        if row["examples"] == "-":
            required_gaps.add(key)
        else:
            for selector in row["examples"].split():
                select(selector, cases)
    require(required_gaps <= listed, f"unreported gaps {required_gaps - listed}")


def captured_steps(cases):
    files = table("captured", "source step cases order_dependent focus")
    total, restricted, assigned = Counter(), Counter(), {}
    for path, case in cases.items():
        p = case["provenance"]
        source = p["file"]
        require(path == f"captured/{Path(source).stem}/{p['name']}__{p['session']}", f"{path}: provenance")
        require(case["rule"] is None and source in files, f"{path}: unexpected rule or missing source")
        total[source] += 1
        restricted[source] += case["order"] == "oracle_order_dependent"
        assigned[path] = (source, {files[source]["step"]})
    for source, row in files.items():
        require((CONFORMANCE.parent / "oracle" / source).is_file(), f"{source}: missing frozen source")
        require(row["step"] in STEPS and total[source] > 0, f"{source}: bad step or no cases")
        require((total[source], restricted[source]) == (int(row["cases"]), int(row["order_dependent"])), source)
    require((len(files), len(cases), sum(restricted.values())) == (42, 986, 16), "captured baseline drift")
    dispositions = set()
    for line in (CONFORMANCE / "cases/replay-dispositions.txt").read_text().splitlines():
        if line and not line.startswith("#"):
            source, name, session, code, _ = line.split(maxsplit=4)
            require(source == "tests/application_graph.rs" and code == "E_REPLAY_ENVIRONMENT", line)
            dispositions.add(f"captured/application_graph/{name}__{session}")
    graph = {key for key, case in cases.items() if key.startswith("captured/application_graph/") and case.get("agreeing")}
    require(dispositions == graph and len(graph) == 10, "application replay dispositions")
    return assigned


def check_specs(authoritative, captured):
    expected, basis = {}, {}
    for path in sorted((CONFORMANCE / "authoring").glob("*.json")):
        group = json.loads(path.read_bytes())
        require(group["group"] == path.stem, f"{path}: unexpected group")
        for spec in group["cases"]:
            key = f"authoritative/{path.stem}/{spec['name']}"
            if "basis" in spec:
                basis[key] = spec["basis"]
            first, last = spec.get("sessions", [0, 0])
            for n in range(first, last + 1):
                case = f"{key}__{n}" if "from" in spec else key
                require(case not in expected, f"{case}: duplicate spec")
                expected[case] = spec["rule"]
                if "from" in spec:
                    origin = spec["from"].removeprefix("conformance/cases/")
                    provenance = captured[f"{origin}__{n}"]["provenance"]
                else:
                    provenance = spec.get("provenance", "authored")
                require(authoritative[case]["provenance"] == provenance, f"{case}: provenance")
    require(expected == {k: c["rule"] for k, c in authoritative.items()}, "spec and authoritative rules disagree")
    require(basis == {"authoritative/cycles_limits/completed_outcome_is_free": "oracle (§0 default)"}, "depth basis")
    rows = sum(len(c["script"]) for k, c in authoritative.items() if k.startswith("authoritative/rows/"))
    probes = {c["provenance"]["name"] for k, c in authoritative.items() if k.startswith("authoritative/probes/")}
    require((len(authoritative), rows, len(probes)) == (166, 140, 26), "authoritative baseline drift")


def authoritative_steps(cases, rules):
    groups = table("authoritative", "id frozen_rule steps cases families ledger")
    labels = {"CC-7": "contract line 7", "CYCLE": "plan §2.8 cycles", "LIMIT": "plan §2.8 limits"}
    assigned, owed = {}, {}
    for key, row in groups.items():
        steps = set(row["steps"].split())
        require(steps and steps <= STEPS and key in rules and row["frozen_rule"] == labels.get(key, key), f"{key}: group")
        count = 0
        for family in row["families"].split():
            for path in select(family, cases):
                require(path not in assigned and cases[path]["rule"] == row["frozen_rule"], f"{path}: rule")
                assigned[path] = (key, steps)
                count += 1
        require(count == int(row["cases"]), f"{key}: count")
        if row["ledger"] != "-":
            for entry in row["ledger"].split():
                require(entry not in owed, f"duplicate {entry}")
                owed[entry] = key
    require(assigned.keys() == cases.keys(), f"unassigned {cases.keys() - assigned.keys()}")
    require(set(owed) == {f"OW-{n:02}" for n in range(1, 20)}, "OW inventory")
    ledger = json.loads((CONFORMANCE / "ledger.json").read_bytes())
    links = {}
    for entry in ledger["entries"]:
        name = entry["id"]
        path = entry["case"].removesuffix(".json")
        require(entry["class"] == "oracle_wrong" and entry["state"] == "closed", f"{name}: baseline status")
        require(owed.pop(name) == assigned[path][0] and entry["rule"] == cases[path]["rule"], f"{name}: rule")
        require(entry["closed_by"] and path not in links, f"{name}: closure or duplicate case")
        links[path] = name
    require(not owed, f"missing OW entries {owed}")
    return assigned, links


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--architecture", type=Path)
    parser.add_argument("--step", choices=sorted(STEPS))
    args = parser.parse_args()
    rules = table("rules", "id source statement examples")
    captured, authoritative = corpus("captured"), corpus("authoritative")
    cases = {**captured, **authoritative}
    paths = {p.relative_to(CONFORMANCE / "cases").with_suffix("").as_posix() for p in (CONFORMANCE / "cases").rglob("*.json")}
    require(cases.keys() == paths, f"unindexed cases require review: {paths - cases.keys()}")
    check_rules(rules, cases, args.architecture)
    check_specs(authoritative, captured)
    assigned, ledger = authoritative_steps(authoritative, rules)
    assigned.update(captured_steps(captured))
    if args.step:
        for path, (source, steps) in sorted(assigned.items()):
            if args.step in steps:
                passes = " ".join(cases[path].get("agreeing", ["all"]))
                print(f"{path}.json", source, ledger.get(path, "-"), passes, sep="\t")
    else:
        print(f"{len(rules)} indexed rules, 42 files, 986 captures (970 independent order, 16 restricted)")
        print("166 authoritative (165 independent evidence, 1 oracle-based), 0 reviewed")
        print("140 rows, 26 probes, 19 closed OW")
        print("Root Gyld names checked." if args.architecture else "Root Gyld names not checked against files.")


if __name__ == "__main__":
    main()

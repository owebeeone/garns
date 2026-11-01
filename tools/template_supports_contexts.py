#!/usr/bin/env python3
"""Pinned supplementary supports-child comparison: four sources, 64 queries.

prepare BATCH.json; run template_parity; compare RESULTS.jsonl REPORT.json.
Exactly four pending-child/Open observations use D-20 and four closed-local/Hard
observations use D-9. Root and causal completion are separate; neither closes
the frozen historical 458. Missing causal support cannot complete the report.
"""
import argparse
import collections
import hashlib
import importlib
from pathlib import Path

if __package__:
    from . import template_primary_contexts as primary
else:
    import template_primary_contexts as primary


ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/fixtures/template_supports_cases.json"
FIXTURE_SHA = "4b0ebdfc26285eef2b32dbb9d4530fed818a5679fdf4280fbafc75c148391872"
REFERENCE = ROOT / "target/rust-takeover-01a19126/stage5-contextual/supports-child/reference"
PINS = {
    "reference-entry.jsonl": "cf4cc3e32e3786122b4412e323e8f155128ec5c57ecb3f661b9b427bf8b25283",
    "approved-expectations.json": "ac360cf67c044742193c54f7d78281c2855633e0bdea4023a42f3c03a8f0a300",
}
EXPECTED_COUNTS = {"match": 56, "D-20": 4, "D-9": 4}
CORE_COUNTERS = {"lookups", "provenance", "files_linked", "ancestry", "bindings", "pack_lookups", "specialization_nodes"}
encoded, require, loads, write_json = primary.encoded, primary.require, primary.loads, primary.write_json


class UnsupportedObservation(ValueError):
    """A projection outside the reviewed native observation representation."""


class UnavailableCausality(ValueError):
    """A known partial execution whose causal facts were not produced."""


def cases():
    raw = FIXTURES.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == FIXTURE_SHA, "fixed supports fixture was modified")
    result = loads(raw.decode("utf-8"))
    require(isinstance(result, list) and len(result) == 4, "wrong source population")
    return result


def decision(case, alias):
    if (case, alias) == ("pending-child-entry", "Open"):
        return "D-20"
    if (case, alias) == ("closed-local-after-true-entry", "Hard"):
        return "D-9"
    return None


def prepare():
    programs, requests = [], []
    for case in cases():
        for order_number, order in enumerate(case["orders"]):
            source = case["source"]
            file = f"<supports>/{case['name']}-{order_number}.garns"
            files = [{"path": file, "stable": file, "source": source}]
            queries = []
            for alias in order:
                query = {"index": len(requests), "file": file,
                         "entry_alias": f"{file}:{source.index('alias ' + alias)}:name_alias:{alias}"}
                requests.append({"query": query, "case": case["name"], "alias": alias,
                                 "program": len(programs), "files": files,
                                 "approved_difference": decision(case["name"], alias)})
                queries.append(query)
            programs.append({"files": files, "queries": queries})
    require(len(programs) == 8 and len(requests) == 64, "wrong request population")
    return {"observe_selection_decisions": True, "programs": programs}, requests


def read_results(path):
    rows = []
    with Path(path).open(encoding="utf-8-sig") as source:
        for number, line in enumerate(source, 1):
            if line.strip():
                try:
                    rows.append(loads(line))
                except (ValueError, RecursionError) as error:
                    rows.append({"invalid_line": number, "error": str(error), "raw": line.rstrip("\n")})
    return rows


def load_reference(directory=REFERENCE, *, pins=PINS):
    require(set(pins) == set(PINS), "reference pins must cover both evidence files")
    documents = {}
    for name, pin in pins.items():
        raw = (Path(directory) / name).read_bytes()
        require(hashlib.sha256(raw).hexdigest() == pin, f"{name}: reviewed reference pin differs")
        documents[name] = ([loads(line) for line in raw.decode("utf-8-sig").splitlines() if line.strip()]
                           if name.endswith(".jsonl") else loads(raw.decode("utf-8-sig")))
    raw = documents["reference-entry.jsonl"]
    require(isinstance(raw, list) and raw and isinstance(raw[0], dict), "missing reference metadata")
    metadata = raw[0]
    require(metadata.get("setup_mode") == "link-and-register-only", "wrong reference setup mode")
    requests, records, setup, cursor, index, session = prepare()[1], [], [], 1, 0, 0
    for case in cases():
        source = raw[cursor]
        cursor += 1
        require(source.get("case") == case["name"] and source.get("source") == case["source"] and
                source.get("source_sha256") == hashlib.sha256(case["source"].encode()).hexdigest() and
                source.get("rust_test") == case.get("rust_test"), "reference source differs from fixed fixture")
        for order in case["orders"]:
            entry = raw[cursor]
            cursor += 1
            require(type(entry.get("session")) is int and entry["session"] == session and
                    entry.get("case") == case["name"] and encoded(entry.get("order")) == encoded(order) and
                    "setup_exception" not in entry, "reference session/order differs")
            primary.diagnostics(entry["initial_diagnostics"])
            setup.append(entry)
            for alias in order:
                row = raw[cursor]
                cursor += 1
                require(type(row.get("index")) is int and row["index"] == index and
                        type(row.get("session")) is int and row["session"] == session and
                        row.get("case") == case["name"] and row.get("query") == alias and
                        "unavailable" not in row and "unsupported" not in row, "reference query population/order differs")
                primary.reference_outcome(row)
                primary.diagnostics(row["diagnostics_delta"])
                primary.diagnostics(row["diagnostics"])
                require(all(isinstance(row[key], list) for key in ("obligations", "selection_trace", "candidate_rejections")) and
                        type(row["new_obligations"]) is int and row["new_obligations"] >= 0, "invalid raw reference trace fields")
                records.append(row)
                index += 1
            session += 1
    require(cursor == len(raw) and index == 64 and session == 8, "reference denominator differs")
    approved = documents["approved-expectations.json"]
    require(type(approved.get("source_count")) is int and approved["source_count"] == 4 and
            type(approved.get("root_observations")) is int and approved["root_observations"] == 64 and
            approved.get("fixture_sha256") == FIXTURE_SHA and
            approved.get("reference_sha256") == pins["reference-entry.jsonl"] and
            encoded(approved.get("expected_counts")) == encoded(EXPECTED_COUNTS) and
            isinstance(approved.get("rows"), list) and len(approved["rows"]) == 64,
            "reviewed expectation population or provenance differs")
    counts = collections.Counter()
    for request, row, expectation in zip(requests, records, approved["rows"]):
        rule = request["approved_difference"]
        require(type(expectation.get("index")) is int and expectation["index"] == row["index"] and
                type(expectation.get("session")) is int and expectation["session"] == row["session"] and
                expectation.get("case") == request["case"] and expectation.get("alias") == request["alias"] and
                expectation.get("reference_file") == "reference-entry.jsonl" and expectation.get("decision") == rule,
                "reviewed expectation addresses a different request")
        actual = primary.reference_outcome(row)
        expected = ({"kind": "pending"} if rule == "D-20" else
                    {"kind": "hard", "codes": ["E_TEMPLATE_REQUIREMENT"]} if rule == "D-9" else actual)
        require(encoded(primary.compact_outcome(expectation["python_observed"])) == encoded(actual) and
                encoded(primary.compact_outcome(expectation["approved_rust_expected"])) == encoded(expected) and
                expectation.get("expected_comparison") == ("approved-difference" if rule else "match"),
                "reviewed expectation/reference disagreement")
        counts[rule or "match"] += 1
    require(dict(counts) == EXPECTED_COUNTS, "approved difference denominator differs")
    return {"metadata": metadata, "setup": setup, "rows": records,
            "expectations": approved["rows"], "evidence_sha256": dict(pins)}


def diagnostic_anchor(request):
    """Direct native source invariant, separate from Python positioned parity."""
    case, alias, source = request["case"], request["alias"], request["files"][0]["source"]
    if case == "shared-child-current-caller" and alias in ("Hard", "DirectA", "DirectB"):
        position = (source.index("supports(Child[-1])") + len("supports(") if alias == "Hard" else
                    source.index("[", source.index(f"alias {alias} = Child[-1]")))
    elif case == "child-independent-default" and alias in ("Open", "Yes"):
        position = source.index("MissingDefault")
    elif case == "closed-local-after-true-entry" and alias in ("Hard", "Direct"):
        position = (source.index("supports(Pick[X])") + len("supports(") if alias == "Hard" else
                    source.index("[", source.index("alias Direct = Pick[1]")))
    else:
        return None
    return {"line": source.count("\n", 0, position) + 1,
            "column": position - source.rfind("\n", 0, position)}


def pending_authored_identity(request):
    require((request["case"], request["alias"]) == ("pending-child-entry", "Open"),
            "no reviewed authored pending identity for this request")
    file, source = request["files"][0]["stable"], request["files"][0]["source"]
    uid = f"{file}:{source.index('alias Result = Parent[1].Result')}:name_alias:Result"
    return [uid, [], False, [], [], None]


def native_outcome(row, request):
    try:
        result = primary.native_outcome(row, request)
    except ValueError as error:
        if str(error) == "unsupported or concrete pending result identity":
            raise UnsupportedObservation(str(error)) from error
        raise
    if result["kind"] == "pending":
        require(encoded(row.get("result")) == encoded(pending_authored_identity(request)),
                "missing or invalid authored pending identity")
    elif "result" in row:
        require(any(encoded(row["result"]) == encoded(primary.builtin(name)) for name in ("Integer", "Text")) and
                encoded(row["result"]) == encoded(row["observation"]["outcome"]["resolved_identity"]),
                "unsupported or invalid authored success identity")
    core = row["observation"]["work"]["core"]
    require(isinstance(core, dict) and set(core) == CORE_COUNTERS and
            all(type(value) is int and value >= 0 for value in core.values()), "invalid observer core work counters")
    if result["kind"] == "hard":
        anchor = diagnostic_anchor(request)
        outcome = row["observation"]["outcome"]
        require(anchor is None or encoded({key: outcome[key] for key in anchor}) == encoded(anchor),
                "hard diagnostic lost its authored or current-caller source anchor")
    return result


def check_causality(request, observation):
    module_name = f"{__package__}.template_supports_invariants" if __package__ else "template_supports_invariants"
    try:
        module = importlib.import_module(module_name)
    except ModuleNotFoundError as error:
        if error.name != module_name:
            raise
        return "unsupported", ["supports-child causal producer is unavailable"]
    return module.check(request, observation)


def check_execution_complete(observation):
    applications = observation["retained"]["applications"]
    require(isinstance(applications, list) and applications and
            all(isinstance(app, dict) and type(app.get("execution_complete")) is bool for app in applications),
            "retained execution completeness is missing or malformed")
    if any(not app["execution_complete"] for app in applications):
        raise UnavailableCausality("retained execution is incomplete; partial causal facts are unavailable")


def compare(results, reference=None, *, reference_directory=REFERENCE, pins=PINS):
    trusted = load_reference(reference_directory, pins=pins)
    require(reference is None or encoded(reference) == encoded(trusted), "supplied reference bundle was modified")
    requests, actual, errors, setup = prepare()[1], {}, [], []
    for row in results:
        if isinstance(row, dict) and "setup" in row:
            setup.append(row)
        elif (not isinstance(row, dict) or type(row.get("index")) is not int or
              not 0 <= row["index"] < len(requests) or row["index"] in actual):
            errors.append({"error": "invalid, extra or duplicate observation", "actual": row})
        else:
            actual[row["index"]] = row
    roots, causal, differences, rows = collections.Counter(), collections.Counter(), collections.Counter(), []
    for index, request in enumerate(requests):
        row = actual.get(index)
        root_status, causal_status, problems = "missing", "missing", []
        expected = primary.compact_outcome(trusted["expectations"][index]["approved_rust_expected"])
        if row is not None:
            try:
                encoded(row)
                limitations = [key for key in ("unavailable", "unsupported") if key in row]
                if limitations:
                    require(len(limitations) == 1, "contradictory observation availability")
                    key = limitations[0]
                    require(isinstance(row[key], str) and row[key].strip(), "invalid observation availability reason")
                    root_status = causal_status = key
                    problems.append(row[key])
                else:
                    observed = native_outcome(row, request)
                    root_status = ("different" if encoded(observed) != encoded(expected) else
                                   "approved-difference" if request["approved_difference"] else "matched")
                    check_execution_complete(row["observation"])
                    causal_status, details = check_causality(request, row["observation"])
                    require(causal_status in {"matched", "unsupported", "unavailable"} and isinstance(details, list) and
                            all(isinstance(detail, str) for detail in details), "invalid causal-check response")
                    require((causal_status == "matched") == (not details), "causal status lacks a consistent explanation")
                    problems.extend(details)
            except primary.UnavailableObservation as error:
                root_status = causal_status = "unavailable"
                problems.append(str(error))
            except UnsupportedObservation as error:
                root_status = causal_status = "unsupported"
                problems.append(str(error))
            except UnavailableCausality as error:
                causal_status = "unavailable"
                problems.append(str(error))
            except (ValueError, TypeError, KeyError, IndexError, AttributeError, ImportError, RecursionError) as error:
                problems.append(str(error))
                if root_status == "missing":
                    root_status = "invalid"
                causal_status = "invalid"
        roots[root_status] += 1
        causal[causal_status] += 1
        if root_status == "approved-difference":
            differences[request["approved_difference"]] += 1
        rows.append({"index": index, "request": request, "reference": trusted["rows"][index],
                     "expected": trusted["expectations"][index], "actual": row,
                     "root_status": root_status, "causal_status": causal_status, "problems": problems})
    setup_failed = bool(setup) or any(row["initial_diagnostics"] for row in trusted["setup"])
    root_complete = not errors and not setup_failed and roots["matched"] + roots["approved-difference"] == 64
    causal_complete = not errors and not setup_failed and causal["matched"] == 64
    return {"schema": "garns-supports-child-differential-v1", "denominator": 64,
            "root_counts": dict(roots), "causal_denominator": 64, "causal_counts": dict(causal),
            "approved_difference_counts": dict(differences), "root_complete": root_complete,
            "causal_complete": causal_complete, "complete": root_complete and causal_complete,
            "scope": "4 authored supports-child sources; direct causal invariants are separate from Python root parity",
            "diagnostic_comparison": {"root_codes": True, "direct_source_anchors": True,
                                      "positioned_parity": False, "message_parity": False},
            "full_contextual_parity_complete": False, "historical_gate_a": {"denominator": 458, "newly_matched": 0},
            "fixture_sha256": FIXTURE_SHA, "reference_metadata": trusted["metadata"],
            "reference_setup": trusted["setup"], "reference_pins": trusted["evidence_sha256"],
            "native_setup": setup, "instrument_errors": errors, "rows": rows}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["prepare", "compare"])
    parser.add_argument("path")
    parser.add_argument("report", nargs="?")
    parser.add_argument("--reference-directory", default=REFERENCE)
    args = parser.parse_args(argv)
    try:
        if args.command == "prepare":
            write_json(args.path, prepare()[0])
            return 0
        if args.report is None:
            parser.error("compare requires RESULTS.jsonl REPORT.json")
        report = compare(read_results(args.path), reference_directory=args.reference_directory)
        write_json(args.report, report)
        print(f"64 supports-child entries: roots {report['root_counts']}; causes {report['causal_counts']}")
        return 0 if report["complete"] else 1
    except (OSError, ValueError, TypeError, KeyError, IndexError, AttributeError, RecursionError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    raise SystemExit(main())

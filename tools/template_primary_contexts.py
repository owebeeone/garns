#!/usr/bin/env python3
"""Pinned atomic-primary source comparison, supplementary to the frozen 458.

prepare BATCH.json; run template_parity; compare RESULTS.jsonl REPORT.json.
Root expectations are reviewed Python observations plus exactly 20 D-20 and
4 D-9 observations. Causal checks have their own 164-record denominator. Neither
result closes historical contextual parity. Raw setup and query diagnostics are
retained, including warm failures whose diagnostic delta is empty.
"""
import argparse
import collections
import hashlib
import json
import math
from pathlib import Path
import re

if __package__:
    from .template_pending_identity import projection as pending_projection
else:
    from template_pending_identity import projection as pending_projection


class UnavailableObservation(ValueError):
    """The old explicit placeholder supplies no verifiable receiver identity."""


ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/fixtures/template_primary_cases.json"
FIXTURE_SHA = "e5d6e669b623696ef0d35cd65dea76b336bfddd2827aeaa9c33ca70ce4c09e37"
REFERENCE = ROOT / "target/rust-takeover-01a19126/stage5-contextual/primary-reference-probe"
PINS = {
    "reference-entry.jsonl": "6b8df563f75cbbaf166f0dc789f8a7244dd98bc094d8888f9b170d1c1872cd01",
    "extension-reference-entry.jsonl": "6d13b26656ef15f715cfb759873968ff873edfea243ffd821de7ffc5fd898ec8",
    "completion-reference-entry.jsonl": "e8987b3588b21e51c3b2c2eed121c7d2f4b2d1e19fa813af303d8a10c587a223",
    "approved-expectations.json": "78d82b63843a441f49a836b735b5511ddd8d03fa3f2dd46dfec782f31230bf41",
}
GROUPS = [("reference-entry.jsonl", 0, 9),
          ("extension-reference-entry.jsonl", 9, 11),
          ("completion-reference-entry.jsonl", 11, 15)]
PENDING_CASES = {"unknown-entry-viable", "unknown-local-fallback", "unknown-entry-ambiguity",
                 "primary-only-local-pending", "unknown-entry-primary-local-true"}
EXPECTED_COUNTS = {"match": 140, "D-20": 20, "D-9": 4}


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def loads(text):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, f"duplicate JSON key: {key}")
            result[key] = value
        return result

    def constant(value):
        raise ValueError(f"nonfinite JSON number: {value}")

    def decimal(value):
        result = float(value)
        require(math.isfinite(result), "JSON number exceeds finite range")
        return result

    return json.loads(text, object_pairs_hook=pairs, parse_constant=constant, parse_float=decimal)


def read_results(path):
    rows = []
    with Path(path).open(encoding="utf-8-sig") as source:
        for number, line in enumerate(source, 1):
            if line.strip():
                try:
                    rows.append(loads(line))
                except ValueError as error:
                    rows.append({"invalid_line": number, "error": str(error), "raw": line.rstrip("\n")})
    return rows


def write_json(path, value):
    Path(path).write_text(json.dumps(value, indent=2, sort_keys=True, allow_nan=False) + "\n", encoding="utf-8")


def cases():
    raw = FIXTURES.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == FIXTURE_SHA, "fixed primary fixture was modified")
    result = loads(raw.decode("utf-8"))
    require(isinstance(result, list) and len(result) == 15, "wrong source population")
    return result


def decision(case, alias):
    if case in PENDING_CASES and alias == "Open":
        return "D-20"
    if case == "closed-local-after-true-entry" and alias == "Hard":
        return "D-9"
    return None


def prepare():
    programs, requests = [], []
    for case in cases():
        for order_number, order in enumerate(case["orders"]):
            source = case["source"]
            file = f"<primary>/{case['name']}-{order_number}.garns"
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
    require(len(programs) == 30 and len(requests) == 164, "wrong request population")
    return {"observe_selection_decisions": True, "programs": programs}, requests


def builtin(name):
    return [f"<builtin>:0:builtin_type:{name}", [], False, [], [], None]


def reference_identity(identity):
    for name in ("Integer", "Text"):
        if encoded(identity) == encoded(builtin(name)):
            return {"kind": "success", "builtin": name}
    require(isinstance(identity, list) and len(identity) == 6 and
            encoded(identity[1:]) == encoded([[], False, [], [], None]) and
            isinstance(identity[0], str), "invalid reference result identity")
    match = re.fullmatch(r"constant:\('integer', (0x[0-9a-f]+)\)", identity[0])
    require(match is not None, "unsupported reference result identity")
    return {"kind": "success", "integer": str(int(match[1], 16))}


def compact_outcome(outcome):
    require(isinstance(outcome, dict), "outcome must be an object")
    if outcome.get("kind") == "pending":
        require(set(outcome) == {"kind"}, "invalid pending expectation")
        return {"kind": "pending"}
    if outcome.get("kind") == "hard":
        codes = outcome.get("codes")
        require(set(outcome) == {"kind", "codes"} and isinstance(codes, list) and
                len(codes) == 1 and isinstance(codes[0], str) and codes[0].startswith("E_"),
                "invalid hard expectation")
        return {"kind": "hard", "codes": codes}
    require(outcome.get("kind") == "success" and set(outcome) == {"kind", "identity"},
            "unknown reference outcome")
    return reference_identity(outcome["identity"])


def reference_outcome(row):
    outcome = row["outcome"]
    if outcome["kind"] == "hard":
        require(outcome.get("exception") == "StopResolution", "unknown reference exception")
        return compact_outcome({"kind": "hard", "codes": outcome["reported_codes"]})
    require(outcome["kind"] == "success", "unsupported reference root outcome")
    return reference_identity(outcome["identity"])


def diagnostics(values):
    require(isinstance(values, list), "diagnostics must be a list")
    for value in values:
        require(isinstance(value, dict), "invalid diagnostic")
        require(all(isinstance(value.get(key), str) for key in ("code", "message", "file")) and
                all(type(value.get(key)) is int and value[key] > 0 for key in ("line", "column")),
                "invalid diagnostic fields")


def load_reference(directory=REFERENCE, *, pins=PINS):
    require(set(pins) == set(PINS), "reference pins must cover all four evidence files")
    documents = {}
    for name, pin in pins.items():
        raw = (Path(directory) / name).read_bytes()
        require(hashlib.sha256(raw).hexdigest() == pin, f"{name}: reviewed reference pin differs")
        documents[name] = ([loads(line) for line in raw.decode("utf-8-sig").splitlines() if line.strip()]
                           if name.endswith(".jsonl") else loads(raw.decode("utf-8-sig")))
    fixtures, requests = cases(), prepare()[1]
    records, record_files, setup, metadata, index, session = [], [], [], None, 0, 0
    for name, first, last in GROUPS:
        raw, cursor = documents[name], 1
        require(isinstance(raw, list) and raw and isinstance(raw[0], dict), "missing reference metadata")
        require(raw[0].get("setup_mode") == "link-and-register-only", "wrong reference setup mode")
        if metadata is None:
            metadata = raw[0]
        require(encoded(raw[0]) == encoded(metadata), "reference metadata changed between groups")
        for case in fixtures[first:last]:
            source = raw[cursor]
            cursor += 1
            require(source.get("case") == case["name"] and source.get("source") == case["source"] and
                    source.get("source_sha256") == hashlib.sha256(case["source"].encode()).hexdigest() and
                    source.get("rust_test") == case["rust_test"], "reference source differs from fixed fixture")
            for order in case["orders"]:
                entry = raw[cursor]
                cursor += 1
                require(type(entry.get("session")) is int and entry["session"] == session and
                        entry.get("case") == case["name"] and encoded(entry.get("order")) == encoded(order) and
                        "setup_exception" not in entry, "reference session/order differs")
                diagnostics(entry["initial_diagnostics"])
                setup.append(entry)
                for alias in order:
                    row = raw[cursor]
                    cursor += 1
                    require(type(row.get("index")) is int and row["index"] == index and
                            type(row.get("session")) is int and row["session"] == session and
                            row.get("case") == case["name"] and row.get("query") == alias and
                            "unavailable" not in row and "unsupported" not in row,
                            "reference query population/order differs")
                    reference_outcome(row)
                    diagnostics(row["diagnostics_delta"])
                    diagnostics(row["diagnostics"])
                    records.append(row)
                    record_files.append(name)
                    index += 1
                session += 1
        require(cursor == len(raw), "extra reference evidence rows")
    approved = documents["approved-expectations.json"]
    require(type(approved.get("source_count")) is int and approved["source_count"] == 15 and
            type(approved.get("root_observations")) is int and approved["root_observations"] == 164 and
            encoded(approved.get("expected_counts")) == encoded(EXPECTED_COUNTS) and
            isinstance(approved.get("rows"), list) and len(approved["rows"]) == len(requests),
            "reviewed expectation population differs")
    counts = collections.Counter()
    for request, row, expectation in zip(requests, records, approved["rows"]):
        rule = request["approved_difference"]
        require(type(expectation.get("index")) is int and expectation["index"] == row["index"] and
                type(expectation.get("session")) is int and expectation["session"] == row["session"] and
                expectation.get("case") == request["case"] and expectation.get("alias") == request["alias"] and
                expectation.get("reference_file") == record_files[row["index"]] and
                expectation.get("decision") == rule, "reviewed expectation addresses a different request")
        actual = reference_outcome(row)
        expected = ({"kind": "pending"} if rule == "D-20" else
                    {"kind": "hard", "codes": ["E_TEMPLATE_REQUIREMENT"]} if rule == "D-9" else actual)
        require(encoded(compact_outcome(expectation["python_observed"])) == encoded(actual) and
                encoded(compact_outcome(expectation["approved_rust_expected"])) == encoded(expected) and
                expectation.get("expected_comparison") == ("approved-difference" if rule else "match"),
                "reviewed expectation/reference disagreement")
        counts[rule or "match"] += 1
    require(dict(counts) == EXPECTED_COUNTS and len(records) == 164 and len(setup) == 30,
            "frozen comparison denominator differs")
    return {"metadata": metadata, "setup": setup, "rows": records,
            "expectations": approved["rows"], "evidence_sha256": dict(pins)}


def source_node(request):
    source, alias = request["files"][0]["source"], request["alias"]
    start = source.index("alias " + alias) + len("alias " + alias)
    assignment = re.match(r"\s*=\s*", source[start:])
    require(assignment is not None, "fixture alias is not an authored expression")
    start += assignment.end()
    end = min((source.find(mark, start) for mark in (";", "\n", "}") if source.find(mark, start) >= 0),
              default=len(source))
    end = len(source[:end].rstrip())
    return ["boolean_sequence", start, end]


def native_outcome(row, request):
    observation = row["observation"]
    source, context = observation["source"], observation["context"]
    require(observation["schema"] == "garns-source-selection-v1" and
            observation["execution"] == "authored-source-entry" and
            type(source["program"]) is int and source["program"] == request["program"] and
            source["entry_alias"] == request["query"]["entry_alias"] and
            source["file"] == request["query"]["file"] and source["scope"] is None and
            encoded(source["files"]) == encoded(request["files"]) and
            encoded(source["node"]) == encoded(source_node(request)), "wrong source request or executed files")
    require(encoded(context) == encoded({"initial_environment": "empty",
            "nested_binding_uses": "established-by-source-execution", "historical_context_replay": False}) and
            observation["observer_work_unchanged"] is True, "wrong context or observer changed work")
    outcome = observation["outcome"]
    require(isinstance(outcome, dict) and isinstance(outcome.get("kind"), str), "invalid native outcome")
    if outcome["kind"] == "hard":
        require(set(outcome) == {"kind", "code", "file", "line", "column"} and
                isinstance(outcome["code"], str) and outcome["code"].startswith("E_") and
                outcome["file"] == request["query"]["file"] and
                all(type(outcome[key]) is int and outcome[key] > 0 for key in ("line", "column")),
                "invalid native hard diagnostic")
        values = row["diagnostics"]
        lines = request["files"][0]["source"].splitlines()
        require(outcome["line"] <= len(lines) and outcome["column"] <= len(lines[outcome["line"] - 1]) + 1,
                "hard diagnostic is outside the executed source")
        require("result" not in row and "plain_identity_unavailable" not in row and
                row.get("raised") == "StopResolution" and isinstance(values, list) and len(values) == 1 and
                isinstance(values[0], list) and len(values[0]) == 5 and isinstance(values[0][1], str) and
                encoded([values[0][0], *values[0][2:]]) == encoded([outcome[key] for key in ("code", "file", "line", "column")]),
                "hard outcome and query diagnostic disagree")
        return {"kind": "hard", "codes": [outcome["code"]]}
    require(outcome["kind"] in {"success", "pending"} and
            set(outcome) <= {"kind", "identity", "resolved_identity"} and
            isinstance(outcome.get("resolved_identity"), (list, dict)) and "raised" not in row and
            ("diagnostics" not in row or encoded(row["diagnostics"]) == "[]"), "unknown or contradictory native outcome")
    require(("result" in row) == ("identity" in outcome), "authored result identity is missing")
    if "result" in row:
        require("plain_identity_unavailable" not in row and
                encoded(row["result"]) == encoded(outcome["identity"]), "authored result identities disagree")
    else:
        require(row.get("plain_identity_unavailable") is True, "missing plain identity must be explicit")
    if outcome["kind"] == "pending":
        projected = pending_projection(request)
        if "result" in row:
            require(encoded(row["result"]) == encoded(projected["authored_identity"]),
                    "pending authored alias identity differs from source")
        identity = outcome["resolved_identity"]
        legacy = {"member": projected["resolved_identity"]["member"], "receiver": {
            "unavailable": "term identity is outside the source adapter"}}
        if encoded(identity) == encoded(legacy):
            raise UnavailableObservation("pending receiver identity is explicitly unavailable")
        require(isinstance(identity, dict) and set(identity) == {"member", "receiver"} and
                isinstance(identity["receiver"], dict) and set(identity["receiver"]) == {"pending_application"},
                "unsupported or concrete pending result identity")
        require(encoded(identity) == encoded(projected["resolved_identity"]),
                "pending receiver/member/arguments differ from authored source")
        return {"kind": "pending"}
    identity = outcome["resolved_identity"]
    for name in ("Integer", "Text"):
        if encoded(identity) == encoded(builtin(name)):
            return {"kind": "success", "builtin": name}
    require(isinstance(identity, dict) and set(identity) == {"constant", "type"} and
            encoded(identity["type"]) == encoded(builtin("Integer")) and
            isinstance(identity["constant"], dict) and set(identity["constant"]) == {"kind", "value"} and
            identity["constant"]["kind"] == "integer" and isinstance(identity["constant"]["value"], str) and
            re.fullmatch(r"0|-?[1-9][0-9]*", identity["constant"]["value"]) is not None,
            "unsupported or incomplete native result identity")
    return {"kind": "success", "integer": identity["constant"]["value"]}


def check_causality(request, observation):
    if __package__:
        from .template_primary_invariants import check
    else:
        from template_primary_invariants import check
    return check(request, observation)


def compare(results, reference=None, *, reference_directory=REFERENCE, pins=PINS):
    trusted = load_reference(reference_directory, pins=pins)
    require(reference is None or encoded(reference) == encoded(trusted), "supplied reference bundle was modified")
    requests = prepare()[1]
    actual, errors, setup = {}, [], []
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
        expected = compact_outcome(trusted["expectations"][index]["approved_rust_expected"])
        if row is not None:
            try:
                encoded(row)
                # Either availability marker withholds the whole row; both together contradict.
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
                    causal_status, details = check_causality(request, row["observation"])
                    require(causal_status in {"matched", "unsupported"} and isinstance(details, list) and
                            all(isinstance(detail, str) for detail in details), "invalid causal-check response")
                    require(causal_status != "matched" or not details, "matched causal check contains failures")
                    problems.extend(details)
            except UnavailableObservation as error:
                root_status = causal_status = "unavailable"
                problems.append(str(error))
            except (ValueError, TypeError, KeyError, IndexError, AttributeError, ImportError) as error:
                problems.append(str(error))
                if root_status in {"missing", "unavailable", "unsupported"}:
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
    roots_complete = not errors and not setup_failed and roots["matched"] + roots["approved-difference"] == len(requests)
    causal_complete = not errors and not setup_failed and causal["matched"] == len(requests)
    return {"schema": "garns-primary-differential-v1", "denominator": len(requests),
            "root_counts": dict(roots), "causal_denominator": len(requests), "causal_counts": dict(causal),
            "approved_difference_counts": dict(differences),
            "root_differential_complete": roots_complete, "causal_complete": causal_complete,
            "complete": roots_complete and causal_complete, "full_contextual_parity_complete": False,
            "scope": "15 authored atomic-primary sources; causal invariants are separate from Python root parity",
            "diagnostic_comparison": {"root_codes": True, "source_bounds": True,
                                      "positioned_parity": False, "message_parity": False},
            "historical_gate_a": {"denominator": 458, "newly_matched": 0},
            "reference_metadata": trusted["metadata"], "reference_setup": trusted["setup"],
            "reference_pins": trusted["evidence_sha256"], "native_setup": setup,
            "instrument_errors": errors, "rows": rows}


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
        print(f"164 primary source entries: roots {report['root_counts']}; causes {report['causal_counts']}")
        return 0 if report["complete"] else 1
    except (OSError, ValueError, TypeError, KeyError, IndexError, AttributeError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    raise SystemExit(main())

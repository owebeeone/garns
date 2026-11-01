#!/usr/bin/env python3
"""Bounded D-28 source differential and independent retained-cause invariants.

The 32 source entries are supplementary to Gate A's frozen 458. Python supplies
root outcomes, source and diagnostic history; it does not supply a Rust recipe
DAG. Direct checks compare canonical input/facet leaves, default values and
unresolved obligations without requiring a particular join-tree representation.
Eight caller-boundary controls exercise the nonretained supports route; their
root outcomes are compared, but retained guard-cause parity is unsupported.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import re

if __package__:
    from .template_contextual import digest, encoded, read_rows, write_json
else:
    from template_contextual import digest, encoded, read_rows, write_json

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/fixtures/template_retained_cases.json"
REFERENCE = ROOT / "target/rust-takeover-01a19126/stage5-contextual/d28-reference-probe/reference-entry.jsonl"
REFERENCE_SHA = "23158263bc9504f3507a0950abc3412bd194e56d89d6183096fc847ca8beb29c"
FACETS = ["value", "kind", "type", "validity", "shape", "member"]


def prepare():
    programs, requests = [], []
    for case in json.loads(FIXTURES.read_text()):
        for order_number, order in enumerate(case["orders"]):
            source = case["source"]
            file = f"<synthetic>/{case['name']}-{order_number}.garns"
            files = [{"path": file, "stable": file, "source": source}]
            queries = []
            for alias in order:
                query = {"index": len(requests), "file": file,
                         "entry_alias": f"{file}:{source.index('alias ' + alias)}:name_alias:{alias}"}
                requests.append({"query": query, "case": case["name"], "alias": alias,
                                 "program": len(programs), "files": files,
                                 "approved_difference": "D-20" if alias == "Open" else None})
                queries.append(query)
            programs.append({"files": files, "queries": queries})
    return {"observe_selection_decisions": True, "programs": programs}, requests


def load_reference(path=REFERENCE):
    path = Path(path)
    if hashlib.sha256(path.read_bytes()).hexdigest() != REFERENCE_SHA:
        raise ValueError("reference evidence differs from the reviewed narrow capture")
    _, requests = prepare()
    records, setup, sources, metadata = [], [], {}, None
    for row in read_rows(path):
        if "reference_commit" in row:
            metadata = row
        elif "source" in row:
            sources[row["case"]] = row["source"]
        elif "order" in row:
            setup.append(row)
        elif "query" in row:
            records.append(row)
        else:
            raise ValueError("unrecognized reference evidence row")
    if len(records) != len(requests) or len(setup) != 6:
        raise ValueError("reference population or session setup differs")
    for request, row in zip(requests, records):
        if (row["case"] != request["case"] or row["query"] != request["alias"] or
                sources[row["case"]] != request["files"][0]["source"]):
            raise ValueError("reference source/query order differs from the fixture")
    return {"metadata": metadata, "setup": setup, "rows": records}


def reference_outcome(row):
    outcome = row["outcome"]
    if outcome["kind"] == "hard" and outcome["exception"] == "StopResolution":
        return {"kind": "hard"}
    identity = outcome["identity"]
    if outcome["kind"] != "success" or len(identity) != 6:
        raise ValueError("unsupported reference root outcome")
    match = re.fullmatch(r"constant:\('integer', (0x[0-9a-f]+)\)", identity[0])
    if match:
        return {"kind": "success", "integer": str(int(match[1], 16))}
    if identity == ["<builtin>:0:builtin_type:Integer", [], False, [], [], None]:
        return {"kind": "success", "builtin": "Integer"}
    raise ValueError("unsupported reference result identity")


def native_outcome(observation):
    outcome = observation["outcome"]
    if outcome["kind"] == "pending":
        return {"kind": "pending"}
    if outcome["kind"] == "hard":
        if outcome.get("code") != "E_MEMBER":
            raise ValueError("unexpected hard diagnostic code")
        return {"kind": "hard"}
    if outcome["kind"] != "success":
        raise ValueError("unknown native outcome kind")
    identity = outcome["resolved_identity"]
    integer = ["<builtin>:0:builtin_type:Integer", [], False, [], [], None]
    if encoded(identity) == encoded(integer):
        return {"kind": "success", "builtin": "Integer"}
    if (isinstance(identity, dict) and encoded(identity.get("type")) == encoded(integer) and
            identity.get("constant", {}).get("kind") == "integer" and
            re.fullmatch(r"-?[0-9]+", identity["constant"].get("value", ""))):
        return {"kind": "success", "integer": identity["constant"]["value"]}
    raise ValueError("missing or unsupported native result identity")


def scalar(value):
    return {"constant": {"kind": "integer", "value": str(value)},
            "type": ["<builtin>:0:builtin_type:Integer", [], False, [], [], None]}


def owned_layers(layers):
    """Keep lexical owner boundaries while ignoring ownerless layer splitting."""
    if not isinstance(layers, list) or not layers:
        raise ValueError("missing lexical environment layers")
    frames, bindings = [], {}
    for layer in layers:
        owner = layer["owner"]
        if owner is not None and not isinstance(owner, str):
            raise ValueError("invalid environment owner")
        if not isinstance(layer["bindings"], list):
            raise ValueError("invalid environment bindings")
        for symbol, value in layer["bindings"]:
            if not isinstance(symbol, str):
                raise ValueError("invalid binding symbol")
            bindings.setdefault(symbol, value)
        if owner is not None:
            frames.append({"owner": owner, "bindings": sorted(bindings.items())})
            bindings = {}
    frames.append({"owner": None, "bindings": sorted(bindings.items())})
    return frames


def leaves(nodes, root):
    if type(root) is not int or not 0 <= root < len(nodes):
        raise ValueError("invalid recipe root")
    found, visited, pending = set(), set(), [root]
    while pending:
        index = pending.pop()
        if index in visited:
            continue
        visited.add(index)
        node = nodes[index]
        if node["kind"] == "closed":
            continue
        if node["kind"] == "input":
            if node["facet"] not in FACETS or not isinstance(node["path"], list):
                raise ValueError("invalid recipe input")
            found.add(encoded([node["path"], node["facet"]]))
        elif node["kind"] == "join":
            for child in (node["left"], node["right"]):
                if type(child) is not int or not 0 <= child < index:
                    raise ValueError("recipe graph must reference earlier shared nodes")
                pending.append(child)
        else:
            raise ValueError("unknown recipe node")
    return found


def causal_checks(request, observation):
    if request["case"] == "caller-hard-soft":
        return "unsupported", ["supports guard route is outside this retained-cause comparison"]
    source, file = request["files"][0]["source"], request["files"][0]["stable"]
    snapshot = observation["retained"]
    if snapshot["facet_order"] != FACETS:
        raise ValueError("wrong facet ordering")
    nodes = snapshot["recipes"]
    for index in range(len(nodes)):
        leaves(nodes, index)
    wanted_flag = {"Open": None, "Yes": True, "No": False}[request["alias"]]
    applications = []
    for application in snapshot["applications"]:
        family = application["application"]["family"]
        if isinstance(family, list):
            flag, symbol = None, family[0]
        else:
            symbol = family["symbol"]
            flags = [value for name, value in family["environment"] if name.endswith(":parameter:Flag")]
            flag = flags[0]["constant"]["value"] if flags else None
        if symbol.endswith(":module:Pick") and type(flag) is type(wanted_flag) and flag == wanted_flag:
            applications.append(application)
    if len(applications) != 1:
        raise ValueError("missing or duplicate retained application for the source context")
    candidates = applications[0]["candidates"]
    if encoded(applications[0]["application"]["arguments"]) != encoded([scalar(1), scalar(2)]):
        raise ValueError("canonical application arguments differ")
    starts = [match.start() for match in re.finditer(r"specialize\[", source)]
    if len(candidates) != len(starts):
        raise ValueError("retained candidate population differs")

    def cause(name, facet):
        position = source.index("value " + name + ":")
        return encoded([[["root", f"{file}:{position}:parameter:{name}"]], facet])

    base = {cause("A", "kind"), cause("A", "type"), cause("A", "value"), cause("B", "value")}
    for ordinal, (candidate, start) in enumerate(zip(candidates, starts)):
        expected_uid = f"{file}:{start}:module:Pick"
        if candidate["candidate"] != expected_uid:
            raise ValueError("candidate registration order changed")
        accepted = wanted_flag if ordinal == 0 else not wanted_flag
        expected_outcome = "pending" if wanted_flag is None else "viable" if accepted else "rejected"
        if candidate["outcome"] != expected_outcome:
            raise ValueError("retained candidate outcome differs")
        expected_stage = "pending" if wanted_flag is None else "viable" if accepted else "guard"
        expected_reason = "unresolved" if wanted_flag is None else "accepted" if accepted else "guard-false"
        if (candidate["stage"], candidate["reason"], candidate["failure"]) != (expected_stage, expected_reason, None):
            raise ValueError("candidate stage/reason/failure contradict its outcome")
        if candidate["needed_for_choice"] is not True:
            raise ValueError("required candidate is not marked needed for choice")
        expected_cause = base if wanted_flag is None else base | {cause("Flag", "value")} if accepted else {cause("Flag", "value")}
        if leaves(nodes, candidate["cause"]) != expected_cause:
            raise ValueError("decisive cause facets differ")
        if not accepted and wanted_flag is not None and (candidate["stage"], candidate["reason"]) != ("guard", "guard-false"):
            raise ValueError("false guard stage/reason differs")
        if len(candidate["defaults"]) != 1:
            raise ValueError("missing captured default")
        default = candidate["defaults"][0]
        next_uid = f"{file}:{source.index('value Next:', start)}:parameter:Next"
        if default["formal"] != next_uid or encoded(default["value"]) != encoded(scalar(2)) or len(default["facets"]) != 6:
            raise ValueError("default value/facets differ")
        for index, recipe in enumerate(default["facets"]):
            expected = {cause("A", "value")} if index in (0, 4) else set()
            if leaves(nodes, recipe) != expected:
                raise ValueError("default facet cause differs")
        obligations = candidate["obligations"]
        if wanted_flag is None:
            if len(obligations) != 1 or obligations[0]["stage"] != "guard":
                raise ValueError("pending guard obligation is missing")
            obligation = obligations[0]
            anchor = obligation["source"]
            guard_start = source.index("requires ", start) + len("requires ")
            guard_text = source[guard_start:source.index("{", guard_start)].rstrip()
            if anchor != {"file": file, "node": ["boolean_sequence", guard_start, guard_start + len(guard_text)]}:
                raise ValueError("pending obligation source differs")
            k_uid = f"{file}:{source.index('value K:', start)}:parameter:K"
            a_uid = f"{file}:{source.index('value A:')}:parameter:A"
            b_uid = f"{file}:{source.index('value B:')}:parameter:B"
            primary_uid = f"{file}:{source.index('module Pick')}:module:Pick"
            outer_uid = f"{file}:0:module:Outer"
            expected_bindings = sorted([[k_uid, scalar(1)], [next_uid, scalar(2)], [a_uid, scalar(1)], [b_uid, scalar(2)]])
            if obligation["scope"]["owner"] != expected_uid or encoded(obligation["environment"]) != encoded(expected_bindings):
                raise ValueError("pending obligation lacks its authored binding context")
            expected_layers = [
                {"owner": expected_uid, "bindings": sorted([[k_uid, scalar(1)], [next_uid, scalar(2)]])},
                {"owner": primary_uid, "bindings": sorted([[a_uid, scalar(1)], [b_uid, scalar(2)]])},
                {"owner": outer_uid, "bindings": []}, {"owner": None, "bindings": []}]
            if obligation["environment_layer_order"] != "inner-to-outer" or encoded(owned_layers(obligation["environment_layers"])) != encoded(expected_layers):
                raise ValueError("pending lexical environment owner boundaries differ")
            lineage = obligation["scope"]["lineage"]
            if [(item["role"], item["owner"]) for item in lineage] != [("owned", expected_uid), ("owned", outer_uid), ("file", file), ("builtins", None)]:
                raise ValueError("pending lexical scope chain differs")
            result_uid = f"{file}:{source.index('alias Result', start)}:name_alias:Result"
            visible = sorted([k_uid, next_uid, result_uid])
            if obligation["scope"]["visible"] != visible or lineage[0]["visible"] != visible:
                raise ValueError("pending lexical scope bindings differ")
        elif obligations:
            raise ValueError("concrete guard unexpectedly has unresolved obligations")
    return "matched", []


def compare(results, reference):
    _, requests = prepare()
    if len(reference["rows"]) != len(requests):
        raise ValueError("reference population differs from the fixed source entries")
    actual, errors, setup = {}, [], []
    for row in results:
        if isinstance(row, dict) and "setup" in row:
            setup.append(row)
        elif not isinstance(row, dict) or type(row.get("index")) is not int or not 0 <= row["index"] < len(requests) or row["index"] in actual:
            errors.append({"error": "invalid, extra or duplicate observation", "actual": row})
        else:
            actual[row["index"]] = row
    counts, causes, rows = collections.Counter(), collections.Counter(), []
    for index, (request, baseline) in enumerate(zip(requests, reference["rows"])):
        row, problems, causal = actual.get(index), [], "missing"
        status = "missing"
        try:
            if row is not None:
                # Either availability marker withholds the whole row; both together contradict.
                limitations = [key for key in ("unavailable", "unsupported") if key in row]
                if limitations:
                    if len(limitations) != 1 or not isinstance(row[limitations[0]], str) or not row[limitations[0]].strip():
                        raise ValueError("contradictory or invalid observation availability")
                    status = limitations[0]
                    raise ValueError(f"source execution {status}; observation cannot override it")
                observation = row["observation"]
                source = observation["source"]
                if (observation["execution"] != "authored-source-entry" or
                        type(source["program"]) is not int or source["program"] != request["program"] or source["entry_alias"] != request["query"]["entry_alias"] or
                        digest(source["files"]) != digest(request["files"]) or
                        observation["context"]["historical_context_replay"] is not False or
                        observation["observer_work_unchanged"] is not True):
                    raise ValueError("wrong source/context or observer changed work counters")
                expected_reference = reference_outcome(baseline)
                expected = {"kind": "pending"} if request["approved_difference"] else expected_reference
                observed = native_outcome(observation)
                status = "different" if observed != expected else "approved-difference" if request["approved_difference"] else "matched"
                causal, details = causal_checks(request, observation)
                if causal != "unsupported":
                    problems.extend(details)
        except (KeyError, TypeError, ValueError, IndexError, AttributeError) as error:
            problems.append(str(error))
            if status == "missing":
                status = "invalid"
            causal = "invalid"
        counts[status] += 1
        causes[causal] += 1
        rows.append({"index": index, "request": request, "reference": baseline, "actual": row,
                     "root_status": status, "causal_status": causal, "problems": problems})
    return {"schema": "garns-retained-differential-v1", "denominator": len(requests),
            "root_counts": dict(counts), "causal_counts": dict(causes),
            "root_differential_complete": not errors and not setup and sum(counts[k] for k in ("matched", "approved-difference")) == len(requests),
            "full_contextual_parity_complete": False,
            "causal_scope": "direct invariant checks, not Python recipe-DAG equality; supports controls outside retained guard route",
            "historical_gate_a": {"denominator": 458, "newly_matched": 0},
            "reference_metadata": reference["metadata"], "reference_setup": reference["setup"],
            "native_setup": setup, "instrument_errors": errors, "rows": rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["prepare", "compare"])
    parser.add_argument("path")
    parser.add_argument("report", nargs="?")
    parser.add_argument("--reference", default=REFERENCE)
    args = parser.parse_args()
    if args.command == "prepare":
        write_json(args.path, prepare()[0])
        return 0
    if args.report is None:
        parser.error("compare requires RESULTS.jsonl REPORT.json")
    report = compare(read_rows(args.path, strict=False), load_reference(args.reference))
    write_json(args.report, report)
    print(f"{report['denominator']} retained source entries: roots {report['root_counts']}; causes {report['causal_counts']}")
    return 0 if report["root_differential_complete"] and report["causal_counts"] == {"matched": 24, "unsupported": 8} else 1


if __name__ == "__main__":
    raise SystemExit(main())

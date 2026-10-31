#!/usr/bin/env python3
"""Replay the source-proved creation-target subset of the frozen 458 requests.

The native adapter admits source shapes, never record IDs. It derives the target,
scope and inert instance frame from the original parsed create declaration. This
tool verifies those observations before computing a request digest. Missing or
unsupported records remain in the denominator. Component creation/body traversal
and speculative contexts are not implemented by this bounded operation harness.
"""
import argparse
import collections
import json
import re
from pathlib import Path

if __package__:
    from . import template_contextual as contextual
else:
    import template_contextual as contextual

ROOT = Path(__file__).resolve().parents[1]
CAPTURE = ROOT / "target/rust-takeover-01a19126/stage1-capture"


def same(left, right):
    return contextual.encoded(left) == contextual.encoded(right)


def source_path(path):
    """The frozen capture's explicit source roots, independent of request fields."""
    path = path.replace("\\", "/")
    for root, stable in [("/virtual/", "<virtual>/"),
                         ("D:/projects/limbo/garns-ref-capture/", "<root>/")]:
        if path.startswith(root):
            return stable + path[len(root):]
    raise ValueError("captured source root has no verified provenance alias")


def read_results(path):
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError(f"duplicate JSON key {key}")
            result[key] = value
        return result
    rows = []
    with Path(path).open(encoding="utf-8-sig") as source:
        for number, line in enumerate(source, 1):
            if not line.strip():
                continue
            try:
                rows.append(json.loads(line, object_pairs_hook=unique))
            except ValueError as error:
                rows.append({"invalid_line": number, "raw": line.rstrip("\n"), "error": str(error)})
    return rows


def preliminary(query):
    context, target = query["context"], query["target"]
    if context["speculating"] or context["opener"] is not None or context["openers"]:
        return "speculative operation/binding-use reconstruction unavailable"
    if context["env"]:
        return "bound enclosing operation reconstruction unavailable"
    if len(context["frames"]) != 1:
        return "enclosing frame-chain source execution unavailable"
    if target["scope"][0] != "file" or target["purpose"] != "instantiate":
        return "source operation is not a file-scope creation target"
    frame = context["frames"][0]
    if (not isinstance(frame, list) or len(frame) != 6 or not isinstance(frame[0], str)
            or ":instance:" not in frame[0]
            or not same(frame[1:], [[], False, [], [], None])):
        return "caller frame has binding, instance or access effects"
    record = query["reference"]["record"]
    if type(record["permission_events"]) is not int or record["permission_events"] != 0 or query["reference"]["events"]:
        return "actual permission-event observation unavailable"
    return None


def prepare(capture=CAPTURE):
    batch = contextual.prepare(capture)
    by_program = {program["index"]: program for program in batch["programs"]}
    programs, unavailable = [], {}
    for query in batch["queries"]:
        reason = preliminary(query)
        program = by_program[query["program"]]
        if not reason and len(program["files"]) != 1:
            reason = "multiple source files require unimplemented execution history"
        if reason:
            unavailable[query["index"]] = reason
            continue
        source = program["files"][0]
        # Paths are provenance aliases only. Native operation identity/scope/span
        # comes from the parsed source and collected declaration, not this query.
        programs.append({"files": [{**source, "stable": source_path(source["path"])}],
                         "queries": [{"index": query["index"],
                                      "entry_create": query["context"]["frames"][0][0]}]})
    return batch, {"observe_selection_decisions": True, "programs": programs}, unavailable


def require(condition, message):
    if not condition:
        raise ValueError(message)


def primary_formals(decision, planned):
    primary = decision["primary"]
    file, offset, kind, name = primary.rsplit(":", 3)
    require(kind == "module", "causal primary kind")
    source = planned["files"][0]["source"]
    header = re.match(r"module\s+" + re.escape(name) + r"\s*\[([^]]+)\]", source[int(offset):])
    require(header is not None, "causal primary header unavailable")
    start = int(offset) + header.start(1)
    formals = []
    for formal in re.finditer(r"\btype\s+([A-Za-z_][A-Za-z_0-9]*)", header[1]):
        formals.append(f"{file}:{start + formal.start()}:parameter:{formal[1]}")
    return formals


def causal_check(observation, planned):
    """Independent literal-pattern invariant for the admitted source grammar."""
    decision = observation["decisions"][0]
    formals = primary_formals(decision, planned)
    expected = [{"path": [["root", formal]], "facet": "value"} for formal in formals]
    candidate = decision["candidates"][0]
    require(same(sorted(expected, key=contextual.encoded), candidate["matching_causes"]), "literal-pattern matching cause differs")
    require(candidate["needed_for_choice"] is True, "selected candidate choice dependence")
    retained = observation["retained"]
    if not retained["applications"]:
        return {"matching": "matched", "retained": "unavailable", "reason": "nonretained type-default recipe"}
    require(len(retained["applications"]) == 1, "retained application count")
    application = retained["applications"][0]
    require(same(application["application"], decision["application"]), "retained/decision application identity differs")
    require(application["execution_complete"] is True, "retained execution incomplete")
    require(len(application["candidates"]) == 1, "retained candidate count")
    candidate = application["candidates"][0]
    require(candidate["outcome"] == "viable" and candidate["defaults"] == [] and candidate["obligations"] == [], "retained candidate effects")
    recipes, pending, leaves, visited, active = retained["recipes"], [(candidate["cause"], False)], [], set(), set()
    while pending:
        index, exiting = pending.pop()
        require(type(index) is int and 0 <= index < len(recipes), "recipe reference")
        if exiting:
            active.remove(index)
            visited.add(index)
            continue
        require(index not in active, "cyclic causal recipe")
        if index in visited:
            continue
        active.add(index)
        pending.append((index, True))
        require(len(visited) + len(active) <= 1000, "causal observer work bound")
        recipe = recipes[index]
        if recipe["kind"] == "input":
            leaves.append({"path": recipe["path"], "facet": recipe["facet"]})
        elif recipe["kind"] == "join":
            pending.extend((child, False) for child in [recipe["left"], recipe["right"]])
        else:
            require(recipe["kind"] == "closed", "unavailable recipe representation")
    require(same(sorted(leaves, key=contextual.encoded), sorted(expected, key=contextual.encoded)), "retained literal-pattern cause differs")
    return {"matching": "matched", "retained": "matched"}


def project(query, native, planned):
    """Normalize actual recorded decisions; never fill fields from expected data."""
    require(set(native) == {"index", "result", "diagnostics", "observation"}, "contradictory or incomplete native row")
    observation = native["observation"]
    operation = observation["historical_operation"]
    require(observation["schema"] == "garns-source-selection-v1"
            and observation["execution"] == "authored-source-entry", "source execution schema")
    require(same(observation["context"], {"initial_environment": "empty", "nested_binding_uses": "established-by-source-execution", "historical_context_replay": True}), "source execution context")
    require(operation["schema"] == "garns-historical-create-target-v1", "operation schema")
    require(operation["operation"] == "create-target", "operation kind")
    require(operation["executed"] == "authored-target-resolution-only", "operation execution")
    require(operation["frame_effect"] == "inert-top-level-instance-proved-by-admitted-source-shape", "frame proof")
    require(operation["history"] == "cold-registration-then-unique-create-target", "operation history")
    require(same(observation["source"]["files"], planned["files"]), "observed source files")
    require(observation["source"].get("entry_alias") is None, "conflicting alias entry")
    require(same({key: observation["source"][key] for key in ("file", "node", "scope")},
                 {key: operation["target"][key] for key in ("file", "node", "scope")}), "source entry contradicts operation")
    require(observation["observer_work_unchanged"] is True, "observer modified work counters")
    # Strict JSON equality distinguishes false from 0 and arrays from objects.
    require(same(operation["target"], query["target"]), "derived target/scope/purpose differs")
    require(same(operation["context"], query["context"]), "derived caller context differs")
    require(preliminary(query) is None, "request requires unobserved operation effects")
    require(type(observation["records_before"]) is int and observation["records_before"] == 0, "selection history is not cold")
    outcome = observation["outcome"]
    require(outcome["kind"] in {"success", "pending"}, "hard/soft permission disposition unavailable")
    require("result" in native and same(native["result"], outcome["identity"]), "result projection differs")
    records = observation["decisions"]
    require(len(records) == 1 and type(observation["records_after"]) is int and observation["records_after"] == 1, "selection trace cardinality unavailable")
    decision = records[0]
    require(decision["outcome"]["kind"] == "selected", "primary/ambiguous selection trace unavailable")
    require(len(decision["candidates"]) == 1, "multi-candidate historical trace unavailable")
    candidate = decision["candidates"][0]
    require(type(candidate["record_ordinal"]) is int and candidate["record_ordinal"] == 0 and candidate["status"] == "viable"
            and candidate["stage"] == "viable" and candidate["failure"] is None
            and candidate["matched"] is True and candidate["requires_replay"] is False
            and candidate["deferred"] == [] and candidate["captures"] == [],
            "candidate requires unobserved rejection or replay trace")
    require(candidate["candidate"] == decision["outcome"]["selected"], "selected candidate differs")
    require(same(decision["application"], outcome["resolved_identity"]), "decision/result semantic identity differs")
    require(same(native["result"], [candidate["candidate"], [], False, [], decision["application"][4], None]), "selected reference projection differs")
    arguments = decision["application"][4]
    require(all(same(argument[1:], [[], False, [], [], None]) for argument in arguments), "non-atomic arguments")
    formals = primary_formals(decision, planned)
    require(len(formals) == len(arguments), "primary argument/binding cardinality")
    bindings = sorted([[formal, argument] for formal, argument in zip(formals, arguments)])
    require(same(decision["application"], [candidate["candidate"], [], False, bindings, arguments, None]), "native primary body bindings differ from source/arguments")
    require(native["diagnostics"] == [], "unexpected target diagnostics")
    observed = {"outcome": {"kind": outcome["kind"], "identity": native["result"]},
                "diagnostics": [],
                "selections": [{"family": decision["primary"], "selected": candidate["candidate"],
                                "arguments": [argument[0] for argument in arguments]}],
                "rejections": [], "permissions": []}
    # The admitted target has no guard, rejected candidate or diagnostic. There
    # is therefore no error/permission operation to omit; a hard result above is
    # unavailable even if its caller has no speculative boundary.
    request = {key: value for key, value in query.items()
               if key not in {"request_sha256", "reference", "expected", "target", "context"}}
    request.update(target=operation["target"], context=operation["context"])
    return {"index": query["index"], "request_sha256": contextual.digest(request),
            "execution": "source-operation", "observed": observed,
            "causal_availability": {"matching_causes": candidate["matching_causes"],
                                    "retained_application_count": len(observation["retained"]["applications"]),
                                    "default_recipe": "unavailable for nonretained type-default route" if not observation["retained"]["applications"] else "no default in admitted source"}}


def compare(native_rows, capture=CAPTURE):
    batch, native_batch, unavailable = prepare(capture)
    planned = {program["queries"][0]["index"]: program for program in native_batch["programs"]}
    queries = {query["index"]: query for query in batch["queries"]}
    actual, errors, setup = {}, [], []
    for row in native_rows:
        if not isinstance(row, dict):
            errors.append({"error": "native row is not an object", "raw": row})
            continue
        if "setup" in row:
            if (set(row) != {"setup", "diagnostics"} or type(row["setup"]) is not int
                    or not 0 <= row["setup"] < len(native_batch["programs"])
                    or not isinstance(row["diagnostics"], list)):
                errors.append({"error": "invalid native setup observation", "raw": row})
            setup.append(row)
            continue
        index = row.get("index")
        if type(index) is not int or index not in planned or index in actual:
            errors.append({"index": index, "error": "unexpected or duplicate native index", "raw": row})
            continue
        actual[index] = row
    results, causal = [], []
    for index, query in queries.items():
        if index in unavailable:
            results.append({"index": index, "request_sha256": query["request_sha256"], "unavailable": unavailable[index]})
            continue
        if index not in actual:
            continue  # frozen comparator retains this request as missing
        row = actual[index]
        if set(row) == {"index", "unavailable"} and isinstance(row["unavailable"], str) and row["unavailable"].strip():
            results.append({"index": index, "request_sha256": query["request_sha256"], "unavailable": row["unavailable"]})
            continue
        try:
            results.append(project(query, row, planned[index]))
            try:
                causal.append({"index": index, **causal_check(row["observation"], planned[index])})
            except (KeyError, IndexError, TypeError, ValueError) as error:
                causal.append({"index": index, "matching": "different-or-unavailable", "retained": "different-or-unavailable", "reason": str(error)})
        except (KeyError, IndexError, TypeError, ValueError) as error:
            # Preserve invalid input and make the instrument failure visible;
            # never translate malformed observations into an accepted mismatch.
            errors.append({"index": index, "error": str(error), "raw": row})
            results.append({"index": index, "request_sha256": query["request_sha256"],
                            "execution": "invalid-native-observation"})
    report = contextual.compare(batch, results, [], capture=capture)
    report["instrument_errors"].extend(errors)
    report["native_setup"] = setup
    report["source_operation_attempts"] = len(planned)
    report["unavailable_reasons"] = dict(collections.Counter(row["unavailable"] for row in results if "unavailable" in row))
    report["scope"] = "original captured create-target operation; component creation/body traversal unexecuted"
    report["causal_scope"] = "actual matching records and available retained recipes; no Python DAG equality claim"
    report["causal_checks"] = causal
    report["causal_counts"] = {field: dict(collections.Counter(row[field] for row in causal)) for field in ("matching", "retained")}
    report["causal_errors"] = [row for row in causal if row["matching"] == "different-or-unavailable"]
    report["complete"] = report["complete"] and not errors and not setup and not report["causal_errors"]
    return results, report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["prepare", "compare"])
    parser.add_argument("path")
    parser.add_argument("report", nargs="?")
    parser.add_argument("--capture", default=CAPTURE)
    args = parser.parse_args()
    if args.command == "prepare":
        batch, native, unavailable = prepare(args.capture)
        contextual.write_json(args.path, native)
        print(f"{len(batch['queries'])} frozen requests; {len(native['programs'])} source-operation attempts; {len(unavailable)} unavailable before native admission")
        return
    results, report = compare(read_results(args.path), args.capture)
    contextual.write_json(args.report, report)
    print(f"{report['denominator']} frozen requests: {report['counts']}; {len(report['instrument_errors'])} instrument errors")
    if report["instrument_errors"] or report["causal_errors"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()

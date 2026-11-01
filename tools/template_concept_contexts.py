#!/usr/bin/env python3
"""Supplementary concept roots: 4 frozen sources, 8 sessions, 84 observations.

Python observations, normative native outcomes and causal evidence have separate
denominators. Disagreements are reported without approved-difference rules.
prepare BATCH.json; run template_parity; compare RESULTS.jsonl REPORT.json.
"""
import argparse
import collections
import hashlib
import importlib
from pathlib import Path
import re

if __package__:
    from . import template_primary_contexts as primary
    from .template_concept_model import Source
else:
    import template_primary_contexts as primary
    from template_concept_model import Source


ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/fixtures/template_concept_cases.json"
FIXTURE_SHA = "a852aa1416b5a028ed4c9c30d71a53201d7aa9b1a124ba7069424aef2d83e03a"
REFERENCE = ROOT / "target/rust-takeover-01a19126/stage5-contextual/concepts-i5"
PINS = {"reference-entry.jsonl": "6ff0217a595d8f5ae7d47e50f164510c3b5526c1bde9df31774943bf4d02f2a7"}
DENOMINATOR = 84
CORE_COUNTERS = {"lookups", "provenance", "files_linked", "ancestry", "bindings", "pack_lookups", "specialization_nodes"}
encoded, require, loads, write_json = primary.encoded, primary.require, primary.loads, primary.write_json
builtin = primary.builtin


class UnavailableObservation(ValueError):
    """An explicit unavailable projection cannot establish a root outcome."""


class UnavailableCausality(ValueError):
    """An incomplete trace cannot establish causal completion."""


def compact_outcome(outcome, *, normative=False):
    require(isinstance(outcome, dict), "outcome must be an object")
    kind = outcome.get("kind")
    if kind == "pending":
        require(set(outcome) == {"kind"}, "invalid pending expectation")
        return {"kind": "pending"}
    if kind == "hard":
        fields = {"kind", "codes"} | ({"source_line", "origin"} if normative else set())
        codes = outcome.get("codes")
        require(set(outcome) == fields and isinstance(codes, list) and len(codes) == 1 and
                isinstance(codes[0], str) and codes[0].startswith("E_"), "invalid hard expectation")
        if normative:
            require(type(outcome["source_line"]) is int and outcome["source_line"] > 0 and
                    outcome["origin"] in {"authored-body", "current-caller"}, "invalid normative diagnostic anchor")
        return {"kind": "hard", "codes": codes}
    require(kind == "success", "unknown root outcome")
    if "constant" in outcome:
        constant = outcome["constant"]
        require(set(outcome) == {"kind", "constant"} and isinstance(constant, dict) and
                set(constant) == {"kind", "value"} and constant["kind"] == "boolean" and
                type(constant["value"]) is bool, "invalid Boolean result")
        return {"kind": "success", "constant": constant}
    require(set(outcome) == {"kind", "builtin"} and outcome["builtin"] in {"Integer", "Text", "Boolean"}, "invalid builtin result")
    return dict(outcome)


def cases():
    raw = FIXTURES.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == FIXTURE_SHA, "fixed concept fixture was modified")
    result = loads(raw.decode("utf-8"))
    require(isinstance(result, list) and len(result) == 4, "wrong concept source population")
    for case in result:
        require(case["expectation_basis"] == "normative-native-acceptance-not-python-reference" and
                isinstance(case["direct_outcomes"], dict) and isinstance(case["orders"], list) and len(case["orders"]) == 2,
                "invalid normative fixture schema")
        first = case["orders"][0]
        require(isinstance(first, list) and len(first) % 2 == 0, "invalid warm query order")
        half = first[:len(first) // 2]
        require(len(half) == len(set(half)) and first == half * 2 and
                case["orders"][1] == list(reversed(half)) * 2 and set(half) == set(case["direct_outcomes"]),
                "fixture query coverage or repeated orders differ")
        for expected in case["direct_outcomes"].values():
            compact_outcome(expected, normative=True)
    return result


def alias_assignment(source, alias):
    matches = list(re.finditer(r"\balias " + re.escape(alias) + r"\s*=\s*", source))
    require(len(matches) == 1, "fixture alias must identify one authored assignment")
    return matches[0]


def source_node(request):
    source = request["files"][0]["source"]
    start = alias_assignment(source, request["alias"]).end()
    end = min((source.find(mark, start) for mark in (";", "\n", "}") if source.find(mark, start) >= 0), default=len(source))
    return ["boolean_sequence", start, len(source[:end].rstrip())]


def diagnostic_anchor(request):
    """Authored native failure sites, independent of Python diagnostic positions."""
    if request["direct_expected"]["kind"] != "hard":
        return None
    source, case, alias = request["files"][0]["source"], request["case"], request["alias"]
    if case == "truth-versus-validity-causes" and alias in ("EvalDirect", "ValidDirect"):
        _, start, end = source_node(request)
        position = source.index(".Missing", start, end)
    elif case == "truth-versus-validity-causes" and alias == "ValidConsumer":
        start = source.index("supports(ValidParent[K].Missing)")
        position = source.index(".Missing", start)
    elif case == "ambient-pending-body" and alias == "Yes":
        position = source.index("MissingBody")
    elif case == "authored-concept-body-error":
        position = source.index("N + 1 > 0")
    else:
        raise ValueError("hard outcome has no reviewed source anchor")
    anchor = {"line": source.count("\n", 0, position) + 1,
              "column": position - source.rfind("\n", 0, position)}
    require(anchor["line"] == request["direct_expected"]["source_line"], "normative failure line disagrees with authored source")
    return anchor


def prepare():
    programs, requests = [], []
    for case in cases():
        for order_number, order in enumerate(case["orders"]):
            source = case["source"]
            file = f"<concepts>/{case['name']}-{order_number}.garns"
            files = [{"path": file, "stable": file, "source": source}]
            queries = []
            for alias in order:
                query = {"index": len(requests), "file": file,
                         "entry_alias": f"{file}:{alias_assignment(source, alias).start()}:name_alias:{alias}"}
                requests.append({"query": query, "case": case["name"], "alias": alias,
                                 "program": len(programs), "files": files,
                                 "direct_expected": case["direct_outcomes"][alias]})
                queries.append(query)
            programs.append({"files": files, "queries": queries})
    require(len(programs) == 8 and len(requests) == DENOMINATOR, "wrong concept request population")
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


def canonical_identity(identity, depth=0):
    require(depth < 256 and isinstance(identity, list) and len(identity) == 6 and
            isinstance(identity[0], str) and identity[0] and isinstance(identity[1], list) and
            type(identity[2]) is bool and isinstance(identity[3], list) and isinstance(identity[4], list) and
            identity[5] is None, "invalid canonical result identity")
    require(identity[1] == [], "unsupported canonical projection path")
    names = []
    for binding in identity[3]:
        require(isinstance(binding, list) and len(binding) == 2 and isinstance(binding[0], str), "invalid canonical binding")
        names.append(binding[0])
        canonical_identity(binding[1], depth + 1)
    require(len(names) == len(set(names)), "duplicate canonical binding")
    for argument in identity[4]:
        canonical_identity(argument, depth + 1)


def reference_outcome(row):
    outcome = row["outcome"]
    require(isinstance(outcome, dict), "invalid Python root outcome")
    if outcome.get("kind") == "hard":
        require(outcome.get("exception") == "StopResolution", "unknown Python root exception")
        return compact_outcome({"kind": "hard", "codes": outcome["reported_codes"]})
    if outcome.get("kind") == "pending":
        canonical_identity(outcome["identity"])
        require(":dependent:" in outcome["identity"][0] and "constant" not in outcome,
                "Python pending result lacks explicit dependent identity")
        return {"kind": "pending"}
    require(outcome.get("kind") == "success", "unsupported Python root outcome")
    identity = outcome["identity"]
    canonical_identity(identity)
    if "constant" in outcome:
        result = compact_outcome({"kind": "success", "constant": outcome["constant"]})
        expected = [f"constant:('boolean', {result['constant']['value']})", [], False, [], [], None]
        require(encoded(identity) == encoded(expected), "Python Boolean constant and identity disagree")
        return result
    for name in ("Integer", "Text", "Boolean"):
        if encoded(identity) == encoded(builtin(name)):
            return {"kind": "success", "builtin": name}
    # A returned concept/alias reference is observed as such. Do not evaluate it
    # again or infer a Boolean/pending result from the normative expectations.
    return {"kind": "success", "identity": identity}


def load_reference(directory=REFERENCE, *, pins=PINS):
    require(set(pins) == set(PINS), "reference pins must cover the measured evidence file")
    pin = pins["reference-entry.jsonl"]
    require(isinstance(pin, str) and len(pin) == 64, "concept reference pin has not been measured")
    raw = (Path(directory) / "reference-entry.jsonl").read_bytes()
    require(hashlib.sha256(raw).hexdigest() == pin, "reviewed concept reference pin differs")
    rows = [loads(line) for line in raw.decode("utf-8-sig").splitlines() if line.strip()]
    require(rows and isinstance(rows[0], dict) and rows[0].get("setup_mode") == "link-and-register-only", "missing reference setup metadata")
    metadata, records, setup, cursor, index, session = rows[0], [], [], 1, 0, 0
    for case in cases():
        source = rows[cursor]
        cursor += 1
        require(source.get("case") == case["name"] and source.get("source") == case["source"] and
                source.get("source_sha256") == hashlib.sha256(case["source"].encode()).hexdigest() and
                source.get("rust_test") == case["rust_test"], "reference source differs from frozen fixture")
        for order in case["orders"]:
            entry = rows[cursor]
            cursor += 1
            require(type(entry.get("session")) is int and entry["session"] == session and
                    entry.get("case") == case["name"] and encoded(entry.get("order")) == encoded(order) and
                    "setup_exception" not in entry, "reference session/order differs")
            primary.diagnostics(entry["initial_diagnostics"])
            setup.append(entry)
            for alias in order:
                row = rows[cursor]
                cursor += 1
                require(type(row.get("index")) is int and row["index"] == index and
                        type(row.get("session")) is int and row["session"] == session and
                        row.get("case") == case["name"] and row.get("query") == alias and
                        "unavailable" not in row and "unsupported" not in row, "reference query population/order differs")
                reference_outcome(row)
                primary.diagnostics(row["diagnostics_delta"])
                primary.diagnostics(row["diagnostics"])
                require(all(isinstance(row[key], list) for key in ("obligations", "selection_trace", "candidate_rejections")) and
                        type(row["new_obligations"]) is int and row["new_obligations"] >= 0, "invalid reference trace fields")
                records.append(row)
                index += 1
            session += 1
    require(cursor == len(rows) and index == DENOMINATOR and session == 8, "reference denominator differs")
    return {"metadata": metadata, "setup": setup, "rows": records, "evidence_sha256": dict(pins)}


def unavailable_projection(value):
    if isinstance(value, dict):
        if "unavailable" in value:
            require(set(value) == {"unavailable"} and isinstance(value["unavailable"], str) and value["unavailable"].strip(), "invalid unavailable projection")
            return True
        return any(unavailable_projection(item) for item in value.values())
    return isinstance(value, list) and any(unavailable_projection(item) for item in value)


def pending_identity(identity, request, authored):
    if unavailable_projection(identity):
        raise UnavailableObservation("pending concept result identity is explicitly unavailable")
    alias_name = {"OpenValue": "Value", "Open": "Result"}.get(request["alias"])
    if request["case"] != "ambient-pending-body" or alias_name is None or not isinstance(identity, dict):
        raise UnavailableObservation("pending concept result lacks a reviewed explicit dependent identity")
    recognized = "pending_value" in identity if alias_name == "Value" else bool({"member", "receiver"} & set(identity))
    if not recognized:
        raise UnavailableObservation("pending concept result lacks a reviewed explicit dependent identity")
    model = Source(request)
    aliases = [alias for alias in model.aliases[alias_name] if alias["parent"] is model.primary["Outer"]]
    require(len(aliases) == 1, "pending result has no unique authored outer alias")
    alias = aliases[0]
    require(encoded(authored) == encoded([alias["uid"], [], False, [], [], None]), "pending authored alias identity differs")
    _, start, end = alias["source"]["node"]
    expression = model.text[start:end]
    pattern = r"Mid\[(\d+)\]" if alias_name == "Value" else r"Parent\[(\d+)\]\.Result"
    match = re.fullmatch(pattern, expression)
    require(match is not None, "pending source expression is outside the reviewed scalar form")
    argument = int(match[1])
    if alias_name == "Result":
        expected = {"member": "Result", "receiver": {"pending_application": {
            "family": model.application("Parent", argument)["family"], "segments": [{"known": [model.scalar(argument)]}]}}}
        require(encoded(identity) == encoded(expected), "pending application member, family or segments differ")
        return
    require(set(identity) == {"pending_value"}, "invalid pending value fields")
    context = identity["pending_value"]
    require(isinstance(context, dict) and set(context) == {"source", "scope", "environment", "environment_layers", "environment_layer_order"}, "invalid pending operation context")
    opening = model.text.index("[", start, end)
    anchor = model.anchor(opening, model.text.index("]", opening, end) + 1, "postfix_part")
    require(encoded(context["source"]) == encoded(anchor), "pending operation syntax differs")
    require(encoded(context["environment"]) == encoded(model.bindings("Mid", argument)) and
            encoded(context["environment_layers"]) == encoded(model.frames("Mid", argument)) and
            context["environment_layer_order"] == "inner-to-outer", "pending operation bindings or lexical layers differ")
    scope = context["scope"]
    require(isinstance(scope, dict) and set(scope) == {"owner", "visible", "lineage"} and
            scope["owner"] == alias["uid"] and encoded(scope["visible"]) == "[]", "pending authored scope differs")
    lineage = model.lineage({**alias, "visible": []})
    actual = scope["lineage"]
    require(isinstance(actual, list) and len(actual) == len(lineage), "pending scope lineage differs")
    for layer, expected in zip(actual, lineage):
        require(isinstance(layer, dict) and set(layer) == {"role", "owner", "visible"}, "invalid pending scope layer")
        if expected["visible"] is None:
            names = layer["visible"]
            require(isinstance(names, list) and all(isinstance(name, str) and name.startswith("<builtin>:") for name in names) and
                    names == sorted(set(names)), "invalid builtin scope inventory")
            expected = {**expected, "visible": names}
        require(encoded(layer) == encoded(expected), "pending scope owners or visible symbols differ")


def native_outcome(row, request):
    observation = row["observation"]
    source = observation["source"]
    require(observation["schema"] == "garns-source-selection-v1" and observation["execution"] == "authored-source-entry" and
            type(source["program"]) is int and source["program"] == request["program"] and
            source["entry_alias"] == request["query"]["entry_alias"] and source["file"] == request["query"]["file"] and
            source["scope"] is None and encoded(source["files"]) == encoded(request["files"]) and
            encoded(source["node"]) == encoded(source_node(request)), "wrong authored source request")
    require(encoded(observation["context"]) == encoded({"initial_environment": "empty", "nested_binding_uses": "established-by-source-execution", "historical_context_replay": False}) and
            observation["observer_work_unchanged"] is True, "wrong context or observer changed work")
    core = observation["work"]["core"]
    require(isinstance(core, dict) and set(core) == CORE_COUNTERS and all(type(value) is int and value >= 0 for value in core.values()), "invalid Core work counters")
    require(all(type(observation.get(key)) is int and observation[key] >= 0 for key in ("records_before", "records_after")) and
            observation["records_before"] <= observation["records_after"], "invalid retained record counters")
    outcome = observation["outcome"]
    require(isinstance(outcome, dict), "invalid native root outcome")
    if outcome.get("kind") == "hard":
        require(set(outcome) == {"kind", "code", "file", "line", "column"} and
                isinstance(outcome["code"], str) and outcome["code"].startswith("E_") and
                outcome["file"] == request["query"]["file"] and
                all(type(outcome[key]) is int and outcome[key] > 0 for key in ("line", "column")), "invalid native hard diagnostic")
        lines, values = request["files"][0]["source"].splitlines(), row["diagnostics"]
        require(outcome["line"] <= len(lines) and outcome["column"] <= len(lines[outcome["line"] - 1]) + 1, "hard diagnostic is outside the executed source")
        require("result" not in row and "plain_identity_unavailable" not in row and row.get("raised") == "StopResolution" and
                isinstance(values, list) and len(values) == 1 and isinstance(values[0], list) and len(values[0]) == 5 and isinstance(values[0][1], str) and
                encoded([values[0][0], *values[0][2:]]) == encoded([outcome[key] for key in ("code", "file", "line", "column")]), "hard outcome and query diagnostic disagree")
        return {"kind": "hard", "codes": [outcome["code"]]}
    require(outcome.get("kind") in {"success", "pending"} and set(outcome) <= {"kind", "identity", "resolved_identity"} and
            "raised" not in row and ("diagnostics" not in row or encoded(row["diagnostics"]) == "[]"), "unknown or contradictory native result")
    require(("result" in row) == ("identity" in outcome), "authored identity is missing")
    if "result" in row:
        require("plain_identity_unavailable" not in row and encoded(row["result"]) == encoded(outcome["identity"]), "authored result identities disagree")
        canonical_identity(row["result"])
    else:
        require(row.get("plain_identity_unavailable") is True, "missing plain identity must be explicit")
    if "resolved_identity" not in outcome:
        raise UnavailableObservation("resolved concept identity is missing")
    identity = outcome["resolved_identity"]
    if unavailable_projection(identity):
        raise UnavailableObservation("resolved concept identity is explicitly unavailable")
    if outcome["kind"] == "pending":
        pending_identity(identity, request, row.get("result"))
        return {"kind": "pending"}
    for name in ("Integer", "Text", "Boolean"):
        if encoded(identity) == encoded(builtin(name)):
            require("result" not in row or encoded(row["result"]) == encoded(identity), "authored builtin identity disagrees")
            return {"kind": "success", "builtin": name}
    require(isinstance(identity, dict) and set(identity) == {"constant", "type"} and encoded(identity["type"]) == encoded(builtin("Boolean")), "unsupported or malformed concept result identity")
    result = compact_outcome({"kind": "success", "constant": identity["constant"]})
    expected = [f"constant:('boolean', {result['constant']['value']})", [], False, [], [], None]
    require("result" not in row or encoded(row["result"]) == encoded(expected), "authored Boolean identity disagrees")
    return result


def check_causality(request, observation):
    module_name = f"{__package__}.template_concept_invariants" if __package__ else "template_concept_invariants"
    try:
        module = importlib.import_module(module_name)
    except ModuleNotFoundError as error:
        if error.name != module_name:
            raise
        return "unsupported", ["concept causal producer is unavailable"]
    return module.check(request, observation)


def warm_indices(requests):
    groups = collections.defaultdict(list)
    for request in requests:
        groups[request["program"]].append(request["query"]["index"])
    return [index for program in sorted(groups) for index in groups[program][len(groups[program]) // 2:]]


def check_reuse(requests, actual):
    module_name = f"{__package__}.template_concept_invariants" if __package__ else "template_concept_invariants"
    try:
        module = importlib.import_module(module_name)
    except ModuleNotFoundError as error:
        if error.name != module_name:
            raise
        module = None
    producer = getattr(module, "check_reuse", None)
    if producer is None:
        return {"denominator": 42, "matched": 0, "scope": "concept warm reuse is unsupported without its causal producer",
                "rows": [{"index": index, "status": "unsupported", "reason": "concept warm reuse producer is unavailable"} for index in warm_indices(requests)]}
    require(callable(producer), "invalid concept warm reuse producer")
    return producer(requests, actual)


def reuse_report(requests, actual):
    indices = warm_indices(requests)
    try:
        result = check_reuse(requests, actual)
        require(isinstance(result, dict) and set(result) == {"denominator", "matched", "scope", "rows"} and
                type(result["denominator"]) is int and result["denominator"] == len(indices) == 42 and
                type(result["matched"]) is int and 0 <= result["matched"] <= 42 and
                isinstance(result["scope"], str) and result["scope"].strip() and
                isinstance(result["rows"], list) and len(result["rows"]) == 42, "invalid warm reuse result")
        for row, index in zip(result["rows"], indices):
            require(isinstance(row, dict) and set(row) == {"index", "status", "reason"} and
                    type(row["index"]) is int and row["index"] == index and
                    row["status"] in {"matched", "different-or-unavailable", "unsupported"} and
                    (row["reason"] is None if row["status"] == "matched" else isinstance(row["reason"], str) and bool(row["reason"].strip())),
                    "invalid warm reuse row or query population")
        require(result["matched"] == sum(row["status"] == "matched" for row in result["rows"]), "warm reuse match count contradicts its rows")
        return {**result, "errors": []}
    except (ValueError, TypeError, KeyError, IndexError, AttributeError, ImportError, RecursionError) as error:
        return {"denominator": 42, "matched": 0, "scope": "warm reuse validation failed", "errors": [str(error)],
                "rows": [{"index": index, "status": "invalid", "reason": str(error)} for index in indices]}


def check_execution_complete(observation):
    applications = observation["retained"]["applications"]
    require(isinstance(applications, list) and all(isinstance(app, dict) and type(app.get("execution_complete")) is bool for app in applications), "retained execution completeness is missing or malformed")
    if any(not app["execution_complete"] for app in applications):
        raise UnavailableCausality("retained execution is incomplete; partial causal facts are unavailable")


def compare(results, reference=None, *, reference_directory=REFERENCE, pins=PINS):
    trusted = load_reference(reference_directory, pins=pins)
    require(reference is None or encoded(reference) == encoded(trusted), "supplied reference bundle was modified")
    requests, actual, errors, setup = prepare()[1], {}, [], []
    for row in results:
        if isinstance(row, dict) and "setup" in row:
            setup.append(row)
        elif not isinstance(row, dict) or type(row.get("index")) is not int or not 0 <= row["index"] < DENOMINATOR or row["index"] in actual:
            errors.append({"error": "invalid, extra or duplicate observation", "actual": row})
        else:
            actual[row["index"]] = row
    roots, direct, causal, rows = collections.Counter(), collections.Counter(), collections.Counter(), []
    for index, request in enumerate(requests):
        row, problems = actual.get(index), []
        root_status = direct_status = causal_status = "missing"
        observed = None
        python = reference_outcome(trusted["rows"][index])
        normative = compact_outcome(request["direct_expected"], normative=True)
        direct_anchor = diagnostic_anchor(request)
        if row is not None:
            try:
                encoded(row)
                limitations = [key for key in ("unavailable", "unsupported") if key in row]
                if limitations:
                    require(len(limitations) == 1, "contradictory observation availability")
                    key = limitations[0]
                    require(isinstance(row[key], str) and row[key].strip(), "invalid observation availability reason")
                    root_status = direct_status = causal_status = key
                    problems.append(row[key])
                else:
                    observed = native_outcome(row, request)
                    root_status = "matched" if encoded(observed) == encoded(python) else "different"
                    direct_match = encoded(observed) == encoded(normative)
                    if direct_match and normative["kind"] == "hard":
                        outcome = row["observation"]["outcome"]
                        direct_match = encoded({key: outcome[key] for key in direct_anchor}) == encoded(direct_anchor)
                    direct_status = "matched" if direct_match else "different"
                    check_execution_complete(row["observation"])
                    causal_status, details = check_causality(request, row["observation"])
                    require(causal_status in {"matched", "unsupported", "unavailable"} and isinstance(details, list) and all(isinstance(detail, str) and detail for detail in details) and
                            (causal_status == "matched") == (not details), "invalid causal-check response")
                    problems.extend(details)
            except UnavailableObservation as error:
                root_status = direct_status = causal_status = "unavailable"
                problems.append(str(error))
            except UnavailableCausality as error:
                causal_status = "unavailable"
                problems.append(str(error))
            except (ValueError, TypeError, KeyError, IndexError, AttributeError, ImportError, RecursionError) as error:
                problems.append(str(error))
                if root_status == "missing":
                    root_status = direct_status = "invalid"
                causal_status = "invalid"
        roots[root_status] += 1
        direct[direct_status] += 1
        causal[causal_status] += 1
        rows.append({"index": index, "request": request, "reference": trusted["rows"][index], "python_observed": python,
                     "direct_expected": request["direct_expected"], "direct_anchor": direct_anchor, "observed": observed, "actual": row,
                     "root_status": root_status, "direct_status": direct_status, "causal_status": causal_status, "problems": problems})
    clean = not errors and not setup and not any(row["initial_diagnostics"] for row in trusted["setup"])
    root_complete, direct_complete, causal_complete = (clean and counts["matched"] == DENOMINATOR for counts in (roots, direct, causal))
    reuse = reuse_report(requests, actual)
    causal_complete = causal_complete and not reuse["errors"] and reuse["matched"] == reuse["denominator"] == 42
    return {"schema": "garns-concept-differential-v1", "denominator": DENOMINATOR, "root_counts": dict(roots),
            "direct_denominator": DENOMINATOR, "direct_counts": dict(direct), "causal_denominator": DENOMINATOR, "causal_counts": dict(causal),
            "reuse": reuse,
            "root_complete": root_complete, "direct_complete": direct_complete, "causal_complete": causal_complete,
            "complete": root_complete and direct_complete and causal_complete, "approved_differences": [],
            "scope": "4 authored concept sources; exact value/interface separation, typed validity and hard body boundaries; all six facet graphs structurally validated; untyped Add validity precision not claimed; Python roots, normative outcomes and causality remain separate",
            "diagnostic_comparison": {"root_codes": True, "normative_source_lines": True, "normative_source_columns": True, "positioned_parity": False, "native_origin_field": False, "message_parity": False},
            "full_contextual_parity_complete": False, "historical_gate_a": {"denominator": 458, "newly_matched": 0},
            "fixture_sha256": FIXTURE_SHA, "reference_metadata": trusted["metadata"], "reference_setup": trusted["setup"],
            "reference_pins": trusted["evidence_sha256"], "native_setup": setup, "instrument_errors": errors, "rows": rows}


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
        print(f"84 concept entries: Python roots {report['root_counts']}; normative {report['direct_counts']}; causes {report['causal_counts']}")
        return 0 if report["complete"] else 1
    except (OSError, ValueError, TypeError, KeyError, IndexError, AttributeError, RecursionError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    raise SystemExit(main())

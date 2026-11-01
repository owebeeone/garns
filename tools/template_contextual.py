#!/usr/bin/env python3
"""Pinned Stage 5 requests and comparison; this module does not reconstruct probes.

The Rust producer must execute a source operation which establishes the target's
bindings, per-use evidence and boundaries, then observe that operation in context.
Calling a captured node with an empty or term-only environment is not contextual
replay. Until the producer exists, absent observations remain missing, not matches.

    python tools/template_contextual.py prepare CAPTURE_DIR BATCH.json
    python tools/template_contextual.py compare BATCH.json RESULTS.jsonl REPORT.json

RESULTS contains one row per capture index: index, request_sha256, execution
("source-operation"), and observed (the normalized expected shape in the batch).
An unavailable row has index, request_sha256 and a nonempty unavailable reason.
The request digest identifies the *observed* target/context; a producer must not
echo it without checking that context. Setup diagnostics use program + setup.
Duplicate, unexpected and stale observations are instrument errors. Missing,
unsupported and malformed observations remain in the frozen denominator.
Comparison reloads the pinned capture (--capture overrides its usual evidence
directory) so an edited batch cannot remove requests or rewrite reference truth.

Reference observations and normative expectations are separate. Explicit reviewed
expectation/deferral files may be supplied with --decisions; there is no bless mode.
Diagnostic wording stays in reference evidence; this comparison checks diagnostic
codes and source anchors, and candidate stages and reason categories (R2 Stage 5).
"""
import argparse
import collections
import csv
import hashlib
import json
from pathlib import Path


# Checkpoint 1's population and the capture it addresses. The associated program
# and event files were verified beside that capture before preparing this tool.
PINS = {
    "gate-a-population.tsv": "47a4033342000495ee1dfc00df7b4d411378573ca5e97007db5f09e999ebe814",
    "capture-records.jsonl": "b6efa8aa5ecccb03129863e76aa7338de0248492e3eb5a97d3203680067fe09a",
    "capture-programs.json": "3391e3055b548dc621aea6b10b0b69c885f3eb98729fd6b663bc24060eeef38a",
    "capture-events.jsonl": "e9b9ba2231a8eb1cdb9137ca76ad456b95ca959fb02b852515b6f62f6be2619a",
}
SCHEMA = "garns.template-contextual.v1"
DIFFERENCE_DECISIONS = {"D-9", "D-14", "D-15", "D-20", "D-21"}
DEFERRALS = {"inherited-ambiguity": (5, {"P3-203"}),
             "component-admission": (5, {"P3-211"}),
             "projection-admission": (5, {"P3-211"}),
             "callable-signature": (4, {"P3-162", "P3-215", "T-S16"})}
CONTEXT_FIELDS = ("env", "frames", "speculating", "opener", "openers")
TARGET_FIELDS = ("file", "node", "scope", "purpose")


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def digest(value):
    return hashlib.sha256(encoded(value).encode()).hexdigest()


def read_rows(path, *, strict=True):
    with open(path, encoding="utf-8-sig") as source:
        rows = []
        for number, line in enumerate(source, 1):
            if not line.strip():
                continue
            try:
                rows.append(json.loads(line))
            except json.JSONDecodeError:
                if strict:
                    raise
                rows.append({"invalid_line": number})
        return rows


def write_json(path, value):
    Path(path).write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def distinct(rows):
    """Memoized selection facts are sets; permission decisions remain sequences."""
    return [json.loads(row) for row in sorted({encoded(row) for row in rows})]


def dependent(identity):
    """The reference's specialization.dependent over its serialized Ref identity.

    Only the symbol kind, args and env participate, exactly as in the reference;
    surface, instance and role-owner identity do not create dependence. Recursive
    markers correspond to an already visited reference and terminate that branch.
    """
    if identity is None:
        return False
    if not isinstance(identity, list) or not identity:
        raise ValueError("invalid captured Ref identity")
    if identity[0] == "recursive":
        if (len(identity) != 4 or not isinstance(identity[1], str)
                or not isinstance(identity[2], list) or type(identity[3]) is not bool):
            raise ValueError("invalid recursive Ref identity")
        return False
    if (len(identity) != 6 or not isinstance(identity[0], str)
            or not isinstance(identity[1], list) or type(identity[2]) is not bool
            or not isinstance(identity[3], list) or not isinstance(identity[4], list)):
        raise ValueError("invalid captured Ref identity")
    kind = "constant" if identity[0].startswith("constant:") else identity[0].rsplit(":", 2)[-2] if ":" in identity[0] else ""
    return (kind in {"parameter", "dependent"}
            or any(dependent(value) for _, value in identity[3])
            or any(dependent(value) for value in identity[4]))


def rejection(entry, events):
    kind, reason = entry["kind"], entry["reason"]
    categories = {
        "specialization pattern does not match": ("pattern", "pattern-mismatch"),
        "candidate requirement is false": ("guard", "requirement-false"),
        "substituted candidate requirement does not match": ("substitution", "requirement-mismatch"),
        "primary requirement is false": ("primary-requirement", "requirement-false"),
    }
    # The capture's substitution messages do not identify admission vs replay.
    # Keep that category explicitly coarser; never infer a stage from English text.
    stage, category = categories.get(reason, (kind, "failure"))
    codes = sorted({event["code"] for event in events
                    if event.get("candidate") and event["candidate"][1] == entry.get("candidate")
                    and event.get("code")})
    return {"family": entry["family"], "candidate": entry.get("candidate"),
            "arguments": entry.get("arguments", []), "instance": entry.get("instance", []),
            "stage": stage, "reason": category, "failure_codes": codes}


def permission(event):
    frames = event["frames"]
    # The reference encodes body() exactly like interface(dependent=False).
    # Capture proves permission, not which of those two constructs opened it.
    boundary = "none" if not frames else "permitting" if frames[-1][0] else "non-permitting"
    # The complete token labels are retained. Sorting removes set iteration order,
    # not caller distinctions such as current vs outer-1 or inactive.
    dependence = event["dependence"]
    if isinstance(dependence, list):
        dependence = sorted(dependence)
    candidate = event.get("candidate")
    return {"decision": event["decision"], "code": event["code"], "failure": event["failure"],
            "boundary": boundary, "dependence": dependence, "frames": frames,
            "tokens": event["tokens"], "speculating": event["speculating"],
            "candidate": candidate[1] if candidate else None, "openers": event["openers"]}


def normalize(record, events):
    raised = record.get("raised")
    if raised:
        kinds = {"StopResolution": "hard", "SubstitutionFailure": "soft"}
        outcome = {"kind": kinds.get(raised, "exception"), "exception": raised}
    else:
        identity = record["result"]
        outcome = {"kind": "unobserved" if identity is None else "pending" if dependent(identity) else "success",
                   "identity": identity}
    return {"outcome": outcome,
            "diagnostics": [{"code": row[0], "file": row[2], "line": row[3], "column": row[4]}
                            for row in record["diagnostics"]],
            "selections": distinct({key: entry[key] for key in ("family", "selected", "arguments")}
                                   for entry in record["selection_trace"]),
            "rejections": distinct(rejection(entry, events) for entry in record["candidate_rejections"]),
            "permissions": [permission(event) for event in events]}


def prepare(capture, pins=PINS):
    capture = Path(capture)
    for name, expected in pins.items():
        actual = hashlib.sha256((capture / name).read_bytes()).hexdigest()
        if actual != expected:
            raise ValueError(f"{name}: capture hash differs from its accepted pin")
    with (capture / "gate-a-population.tsv").open(encoding="utf-8", newline="") as source:
        manifest = list(csv.DictReader(source, delimiter="\t"))
    selected_lines = {int(row["line"]) - 1 for row in manifest}
    # The frozen JSONL is 178 MB. Preserve physical line indices while retaining
    # only requested rows; every request still comes from the pinned population.
    records, record_count = {}, 0
    with (capture / "capture-records.jsonl").open(encoding="utf-8-sig") as source:
        for index, line in enumerate(source):
            record_count = index + 1
            if index in selected_lines:
                records[index] = json.loads(line)
    programs = json.loads((capture / "capture-programs.json").read_text(encoding="utf-8"))["programs"]
    by_program = {program["index"]: program for program in programs}
    if len(by_program) != len(programs):
        raise ValueError("duplicate captured program index")
    grouped = collections.defaultdict(list)
    for event in read_rows(capture / "capture-events.jsonl"):
        grouped[event["record"]].append(event)
    queries, seen = [], set()
    for row in manifest:
        # The frozen manifest uses physical, one-based JSONL line numbers. Capture
        # permission events and native result indices use zero-based record indices.
        index = int(row["line"]) - 1
        if index in seen or not 0 <= index < record_count:
            raise ValueError(f"duplicate or out-of-range manifest line {index + 1}")
        seen.add(index)
        record = records[index]
        if row["test"] != record["test"] or row["part"] not in {"1", "3", "4"}:
            raise ValueError(f"manifest identity or part differs at line {index + 1}")
        if record["program"] not in by_program:
            raise ValueError(f"missing source program for record {index}")
        events = grouped[index]
        if record["permission_events"] != len(events):
            raise ValueError(f"permission-event count differs for record {index}")
        request = {"index": index, "line": index + 1, "part": int(row["part"]),
                   "test": row["test"], "program": record["program"],
                   "program_sha256": digest(by_program[record["program"]]),
                   "target": {key: record[key] for key in TARGET_FIELDS},
                   "context": {key: record[key] for key in CONTEXT_FIELDS}}
        queries.append({**request, "request_sha256": digest(request),
                        "reference": {"record": record, "events": events},
                        "expected": normalize(record, events)})
    queries.sort(key=lambda query: query["index"])
    selected = {query["program"] for query in queries}
    return {"schema": SCHEMA, "evidence_sha256": pins,
            "programs": [by_program[index] for index in sorted(selected)], "queries": queries}


def decisions(batch, amendments):
    queries = {query["index"]: query for query in batch["queries"]}
    changed = {}
    for amendment in amendments:
        index = amendment["index"]
        if index not in queries or index in changed:
            raise ValueError(f"unexpected or duplicate decision index {index}")
        if amendment.get("request_sha256") != queries[index]["request_sha256"]:
            raise ValueError(f"decision addresses a different request at {index}")
        if not amendment.get("evidence") or not amendment.get("reason"):
            raise ValueError(f"decision {index} lacks evidence or reason")
        if "deferred" in amendment:
            deferred = amendment["deferred"]
            phase, rows = DEFERRALS.get(deferred.get("service"), (None, set()))
            if (amendment["decision"] != "D-26" or deferred.get("phase") != phase
                    or deferred.get("row") not in rows or "expected" in amendment):
                raise ValueError(f"invalid later-phase decision at {index}")
        elif amendment.get("decision") not in DIFFERENCE_DECISIONS or "expected" not in amendment:
            raise ValueError(f"invalid expected-difference decision at {index}")
        elif set(amendment["expected"]) != set(queries[index]["expected"]):
            raise ValueError(f"decision {index} omits an observation category")
        elif observation_errors(amendment["expected"]):
            raise ValueError(f"decision {index} has invalid expected observations")
        changed[index] = amendment
    return changed


def observation_errors(observed):
    if not isinstance(observed, dict):
        return ["observed must be an object"]
    errors = []
    outcome = observed.get("outcome")
    if (not isinstance(outcome, dict) or not isinstance(outcome.get("kind"), str)
            or outcome["kind"] not in {"success", "pending", "hard", "soft"}):
        errors.append("outcome")
    elif outcome["kind"] in {"success", "pending"}:
        try:
            if outcome["identity"] is None or outcome["identity"][0] == "recursive":
                raise ValueError("missing identity")
            dependent(outcome["identity"])
        except (KeyError, ValueError, TypeError, IndexError):
            errors.append("outcome.identity")
    elif outcome.get("exception") != {"hard": "StopResolution", "soft": "SubstitutionFailure"}[outcome["kind"]]:
        errors.append("outcome.exception")
    fields = {"diagnostics": {"code", "file", "line", "column"},
              "selections": {"family", "selected", "arguments"},
              "rejections": {"family", "candidate", "arguments", "instance", "stage", "reason", "failure_codes"},
              "permissions": {"decision", "code", "failure", "boundary", "dependence", "frames", "tokens", "speculating", "candidate", "openers"}}
    for key, required in fields.items():
        values = observed.get(key)
        if not isinstance(values, list) or any(not isinstance(value, dict) or not required <= value.keys() for value in values):
            errors.append(key)
            continue
        for value in values:
            if key == "diagnostics" and (not isinstance(value["code"], str) or not isinstance(value["file"], str)
                                         or type(value["line"]) is not int or type(value["column"]) is not int):
                errors.append(key)
            elif key == "selections" and (not isinstance(value["family"], str) or not isinstance(value["selected"], str)
                                           or not isinstance(value["arguments"], list)):
                errors.append(key)
            elif key == "rejections" and (not isinstance(value["family"], str) or not isinstance(value["stage"], str)
                                           or not isinstance(value["reason"], str)
                                           or any(not isinstance(value[k], list) for k in ("arguments", "instance", "failure_codes"))):
                errors.append(key)
            elif key == "permissions" and (type(value["decision"]) is not bool or type(value["tokens"]) is not int
                                            or not isinstance(value["frames"], list)
                                            or not isinstance(value["boundary"], str)
                                            or value["boundary"] not in {"none", "permitting", "non-permitting"}):
                errors.append(key)
    return errors


def compare(batch, results, amendments=(), *, capture, pins=PINS):
    # Reload authoritative inputs instead of trusting self-consistent hashes in a
    # mutable batch. This pins population, source, context AND reference outcomes.
    if encoded(batch) != encoded(prepare(capture, pins)):
        raise ValueError("batch source, request, population or expectation was modified")
    if batch.get("schema") != SCHEMA:
        raise ValueError("not a contextual batch")
    queries = {query["index"]: query for query in batch["queries"]}
    if len(queries) != len(batch["queries"]):
        raise ValueError("duplicate batch query index")
    programs = {program["index"]: program for program in batch["programs"]}
    if len(programs) != len(batch["programs"]):
        raise ValueError("duplicate batch program index")
    for index, query in queries.items():
        request = {key: value for key, value in query.items()
                   if key not in {"request_sha256", "reference", "expected"}}
        reference = query["reference"]
        if (digest(request) != query["request_sha256"]
                or query["program_sha256"] != digest(programs[query["program"]])
                or query["expected"] != normalize(reference["record"], reference["events"])):
            raise ValueError(f"batch source, request or expectation was modified at {index}")
    changes = decisions(batch, amendments)
    actual, setup, instrument, setup_programs = {}, [], [], set()
    for result in results:
        if not isinstance(result, dict):
            instrument.append({"error": "result is not an object"})
            continue
        if "setup" in result:
            program = result.get("program")
            if type(program) is not int or program not in programs or program in setup_programs:
                instrument.append({"error": "unexpected or duplicate setup program"})
            else:
                setup_programs.add(program)
            setup.append(result)
            continue
        index = result.get("index")
        if type(index) is not int or index not in queries or index in actual:
            instrument.append({"index": index, "error": "unexpected or duplicate result"})
            continue
        actual[index] = result
    counts, rows = collections.Counter(), []
    for index, query in sorted(queries.items()):
        result, amendment = actual.get(index), changes.get(index, {})
        expected = amendment.get("expected", query["expected"])
        problems = []
        if result is None:
            status = "missing"
        elif result.get("request_sha256") != query["request_sha256"]:
            status, problems = "invalid", ["request_sha256"]
        elif "unavailable" in result and (not isinstance(result["unavailable"], str)
                                          or not result["unavailable"].strip() or "observed" in result):
            status, problems = "invalid", ["invalid unavailable result"]
        elif result.get("unavailable"):
            status = "unavailable"
        elif result.get("execution") != "source-operation":
            status, problems = "invalid", ["execution is not a source operation"]
        elif observation_errors(result.get("observed")):
            status, problems = "invalid", observation_errors(result.get("observed"))
        else:
            observed = result["observed"]
            problems = sorted(key for key in set(expected) | set(observed)
                              if key not in expected or key not in observed or encoded(expected[key]) != encoded(observed[key]))
            status = "different" if problems else "approved-difference" if amendment else "matched"
        # A deferred record keeps both its actual result and its comparison status;
        # it never disappears from the denominator or becomes a successful match.
        deferred = amendment.get("deferred")
        if status == "invalid":
            instrument.append({"index": index, "error": "invalid observation", "fields": problems})
        counts["deferred" if deferred else status] += 1
        rows.append({"index": index, "line": query["line"], "part": query["part"],
                     "test": query["test"], "status": status, "differences": problems,
                     "decision": amendment or None, "expected": expected, "actual": result})
    unresolved = sum(counts[key] for key in ("missing", "invalid", "unavailable", "different"))
    return {"schema": "garns.template-contextual-comparison.v1", "denominator": len(queries),
            "counts": dict(sorted(counts.items())), "instrument_errors": instrument,
            "setup_diagnostics": setup, "rows": rows,
            "complete": not unresolved and not instrument,
            "setup_acceptance": "separate; these diagnostics have not been waived"}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    prepare_parser = sub.add_parser("prepare")
    prepare_parser.add_argument("capture")
    prepare_parser.add_argument("batch")
    compare_parser = sub.add_parser("compare")
    compare_parser.add_argument("batch")
    compare_parser.add_argument("results")
    compare_parser.add_argument("report")
    compare_parser.add_argument("--decisions")
    compare_parser.add_argument("--capture", default=Path(__file__).resolve().parents[1] /
                                "target/rust-takeover-01a19126/stage1-capture")
    args = parser.parse_args(argv)
    if args.command == "prepare":
        batch = prepare(args.capture)
        write_json(args.batch, batch)
        print(f"prepared {len(batch['queries'])} pinned contextual requests in {len(batch['programs'])} programs")
        return 0
    batch = json.loads(Path(args.batch).read_text(encoding="utf-8"))
    amendments = json.loads(Path(args.decisions).read_text(encoding="utf-8")) if args.decisions else []
    report = compare(batch, read_rows(args.results, strict=False), amendments, capture=args.capture)
    write_json(args.report, report)
    print(f"{report['denominator']} contextual requests: {report['counts']}; "
          f"{len(report['instrument_errors'])} instrument errors; "
          f"{len(report['setup_diagnostics'])} separately retained setup rows")
    return 0 if report["complete"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

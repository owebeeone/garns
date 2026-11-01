#!/usr/bin/env python3
"""Synthetic source-entry evidence, separate from the frozen 458 contextual rows.

prepare BATCH.json; run the native template_parity example with that batch; then
compare RESULTS.jsonl REPORT.json. Expected root outcomes come from the approved
closure cases, not from a captured Rust output. A successful comparison covers
only these authored entries. Retained snapshots expose stages/reasons/matching
causes; they are cumulative semantic records, not per-use permission events.

D-9's dominated-candidate case is supplementary sizing evidence. It does not add
records to, or subtract records from, Gate A's frozen population.
"""
import argparse
import collections
import json
if __package__:
    from .template_contextual import digest, encoded, read_rows, write_json
else:
    from template_contextual import digest, encoded, read_rows, write_json


def prepare():
    programs, expectations = [], []

    def case(name, source, entries, decision=None):
        file = f"<synthetic>/{name}.garns"
        files = [{"path": file, "stable": file, "source": source}]
        queries = []
        for alias, kind, value in entries:
            index = len(expectations)
            # These authored fixtures deliberately use unique alias names. The
            # production parser validates the UID's actual owner before execution.
            position = source.index(f"alias {alias}")
            query = {"index": index, "file": file,
                     "entry_alias": f"{file}:{position}:name_alias:{alias}"}
            queries.append(query)
            expectations.append({"index": index, "case": name, "alias": alias,
                                 "program": len(programs), "program_files_sha256": digest(files),
                                 "query": query, "kind": kind, "value": value,
                                 "decision": decision})
        programs.append({"files": files, "queries": queries})

    selection = ("module Pick[type T] {public alias R=Integer}\n"
                 "specialize module Pick[Text] {public alias R=Boolean}\n"
                 "module Test {public alias A=Pick[Integer].R; public alias B=Pick[Text].R}")
    case("fallback-selected-warm", selection,
         [("A", "success", "Integer"), ("A", "success", "Integer"), ("B", "success", "Boolean")])
    boundaries = ("module Sel[type X,type Y] {}\n"
                  "specialize[type Y] module Sel[Integer,Y] {}\n"
                  "specialize[type Y] module Sel[Text,Y] {}\n"
                  "module Choose[type M] {public alias R=Integer}\n"
                  "specialize[type M] module Choose[M] requires supports(Sel[M,Integer].Key) {public alias R=Text}\n"
                  "module Test {public alias Soft=Choose[Boolean].R;public alias Hard=Sel[Boolean,Integer].Key}")
    for order in [("Soft", "Hard"), ("Hard", "Soft")]:
        case("boundary-" + order[0].lower(), boundaries,
             [(name, "success" if name == "Soft" else "hard", "Integer" if name == "Soft" else "E_MEMBER")
              for name in order * 2])
    ambiguous = ["specialize[module Y] module Pick[Present,Y] {}\n",
                 "specialize[module X] module Pick[X,Present] {}\n"]
    for number, candidates in enumerate([ambiguous, ambiguous[::-1]]):
        case(f"ambiguity-{number}", "module Present {} module Pick[module X,module Y] {}\n" +
             "".join(candidates) + "module Test {public alias A=Pick[Present,Present]}",
             [("A", "hard", "E_SPECIALIZATION_AMBIGUOUS")])
    case("primary-no-implementation", "module Plain[type T] {public alias R=Integer}\n"
         "module Missing[type T]; specialize module Missing[Text] {}\n"
         "module Test {public alias A=Plain[Text].R;public alias B=Missing[Integer]}",
         [("A", "success", "Integer"), ("B", "hard", "E_NO_SPECIALIZATION")])
    first = "specialize[module Head,...Tail] module Selected[Head,Tail...] {}\n"
    second = "specialize[value Head:Integer,...Tail] module Selected[Head,Tail...] {}\n"
    for number, candidates in enumerate([[first], [first, second], [second, first]]):
        case(f"unused-argument-{number}", "module One {} module Two {} module Selected[...Xs] {}\n" +
             "".join(candidates) + "module Choose[module M] {public alias R=Integer}\n"
             "specialize[module M] module Choose[M] requires supports(Selected[Integer,M].Key) {public alias R=Text}\n"
             "module Test {public alias A=Choose[One].R;public alias B=Choose[Two].R}",
             [("A", "hard", "E_MEMBER"), ("B", "hard", "E_MEMBER")], "D-9")
    general = "specialize[type T,value N:Integer] module Sel[T,N] requires evaluate(N == 1) {}\n"
    exact = "specialize[value N:Integer] module Sel[Integer,N] {}\n"
    for number, candidates in enumerate([[exact], [general, exact], [exact, general]]):
        case(f"dominated-candidate-{number}", "module Sel[type T,value N:Integer] {}\n" +
             "".join(candidates) + "module Choose[value N:Integer] {public alias R=Integer}\n"
             "specialize[value N:Integer] module Choose[N] requires supports(Sel[Integer,N].Key) {public alias R=Text}\n"
             "module Test {public alias A=Choose[0].R;public alias B=Choose[1].R}",
             [("A", "hard", "E_MEMBER"), ("B", "hard", "E_MEMBER")], "D-9")
    return {"observe_selection_decisions": True, "programs": programs}, expectations


def compare(results):
    _, expectations = prepare()
    expected = {row["index"]: row for row in expectations}
    actual, errors, setup = {}, [], []
    for row in results:
        if isinstance(row, dict) and "setup" in row:
            setup.append(row)
            continue
        if not isinstance(row, dict) or type(row.get("index")) is not int or row["index"] not in expected:
            errors.append({"error": "invalid or unexpected observation", "actual": row})
            continue
        if row["index"] in actual:
            errors.append({"error": "duplicate observation", "actual": row})
            continue
        actual[row["index"]] = row
    matched, snapshots, rows = 0, 0, []
    snapshot_counts = collections.Counter({"record_entries": 0, "candidate_entries": 0,
                                          "unavailable_application_identities": 0,
                                          "unavailable_candidate_reasons": 0})
    for index, request in expected.items():
        row = actual.get(index)
        problem = []
        if row is None:
            problem.append("missing")
        elif row.get("unavailable"):
            problem.append("unavailable")
        else:
            observation = row.get("observation")
            if not isinstance(observation, dict):
                problem.append("invalid observation")
            else:
                source = observation.get("source", {})
                context = observation.get("context", {})
                outcome = observation.get("outcome", {})
                if not all(isinstance(part, dict) for part in (source, context, outcome)):
                    problem.append("invalid observation shape")
                    source, context, outcome = {}, {}, {}
                if (observation.get("schema") != "garns-source-selection-v1" or
                        observation.get("execution") != "authored-source-entry" or
                        source.get("program") != request["program"] or
                        source.get("entry_alias") != request["query"]["entry_alias"] or
                        source.get("file") != request["query"]["file"] or
                        digest(source.get("files")) != request["program_files_sha256"] or
                        context.get("historical_context_replay") is not False):
                    problem.append("wrong source or context")
                if outcome.get("kind") != request["kind"]:
                    problem.append("outcome kind")
                if request["kind"] == "hard":
                    if outcome.get("code") != request["value"]:
                        problem.append("diagnostic code")
                else:
                    identity = outcome.get("resolved_identity")
                    if encoded(identity) != encoded([f"<builtin>:0:builtin_type:{request['value']}", [], False, [], [], None]):
                        problem.append("resolved identity")
                if isinstance(observation.get("decisions"), list):
                    snapshots += 1
                    for decision in observation["decisions"]:
                        snapshot_counts["record_entries"] += 1
                        if not isinstance(decision, dict):
                            problem.append("invalid decision snapshot")
                            continue
                        if projection_unavailable(decision.get("application")):
                            snapshot_counts["unavailable_application_identities"] += 1
                        candidates = decision.get("candidates")
                        if not isinstance(candidates, list):
                            problem.append("invalid candidate snapshot")
                            continue
                        for candidate in candidates:
                            snapshot_counts["candidate_entries"] += 1
                            if not isinstance(candidate, dict):
                                problem.append("invalid candidate snapshot")
                            elif candidate.get("reason_available") is not True:
                                snapshot_counts["unavailable_candidate_reasons"] += 1
                else:
                    problem.append("missing decision snapshot")
        matched += not problem
        rows.append({"index": index, "expected": request, "matched": not problem,
                     "problems": problem, "actual": row})
    return {"schema": "garns-source-context-comparison-v1", "denominator": len(expected),
            "matched": matched, "snapshots_present": snapshots,
            "complete_for_root_outcomes": matched == len(expected) and not errors and not setup,
            "scope": "synthetic source-entry root outcomes; retained matching snapshots separately tested",
            "snapshot_counts": {"scope": "cumulative snapshots; repeated records counted again",
                                **dict(snapshot_counts)},
            "historical_gate_a": {"denominator": 458, "newly_matched_by_this_run": 0},
            "unimplemented": ["historical per-use context reconstruction",
                              "complete guard and later-stage causal recipe export",
                              "complete term identity projection (including pending references and list constants)",
                              "full cross-language candidate/permission comparison"],
            "instrument_errors": errors, "setup_diagnostics": setup, "rows": rows}


def projection_unavailable(value):
    if isinstance(value, dict):
        return "unavailable" in value or any(projection_unavailable(item) for item in value.values())
    if isinstance(value, list):
        return any(projection_unavailable(item) for item in value)
    return False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["prepare", "compare"])
    parser.add_argument("path")
    parser.add_argument("report", nargs="?")
    args = parser.parse_args()
    if args.command == "prepare":
        batch, expected = prepare()
        write_json(args.path, batch)
        print(f"prepared {len(expected)} synthetic entries in {len(batch['programs'])} programs")
        return 0
    if args.report is None:
        parser.error("compare requires RESULTS.jsonl REPORT.json")
    report = compare(read_rows(args.path, strict=False))
    write_json(args.report, report)
    print(f"{report['matched']}/{report['denominator']} synthetic source-entry root outcomes matched; "
          "historical Gate A coverage unchanged")
    return 0 if report["complete_for_root_outcomes"] else 1


if __name__ == "__main__":
    raise SystemExit(main())

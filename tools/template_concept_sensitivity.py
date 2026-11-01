#!/usr/bin/env python3
"""Mutate actual I5 concept observations and measure rejection, without masks.

Usage: template_concept_sensitivity.py RESULTS.jsonl REPORT.json
The original evidence must pass direct/causal/reuse checks. Python disagreements
remain reported differences. Mutations never overwrite the input or its oracle.
"""
import argparse
import collections
import copy
from dataclasses import dataclass
import hashlib

if __package__:
    from . import template_concept_contexts as contexts
    from .template_concept_model import Source
else:
    import template_concept_contexts as contexts
    from template_concept_model import Source


def request_index(requests, case, alias, occurrence=0):
    contexts.require(type(occurrence) is int and occurrence >= 0, "invalid query occurrence")
    matches = sorted(request["query"]["index"] for request in requests if request["case"] == case and request["alias"] == alias)
    contexts.require(occurrence < len(matches), "mutation query is missing")
    return matches[occurrence]


def one(values, message):
    contexts.require(len(values) == 1, message)
    return values[0]


class View:
    """Locate canonical records using independently source-derived identities."""

    def __init__(self, rows, requests, index):
        self.rows, self.index = rows, index
        self.request = one([request for request in requests if request["query"]["index"] == index], "mutation request is ambiguous")
        self.model = Source(self.request)

    @property
    def row(self):
        return one([row for row in self.rows if isinstance(row, dict) and row.get("index") == self.index], "mutation observation missing or duplicated")

    @property
    def observation(self):
        return self.row["observation"]

    @property
    def snapshot(self):
        return self.observation["retained"]

    def find(self, values, name, argument, flag=None):
        identity = contexts.encoded(self.model.application(name, argument, flag))
        return one([value for value in values if contexts.encoded(value["application"]) == identity], "mutation canonical application missing or duplicated")

    def concept(self, name, argument=1, flag=None):
        return self.find(self.snapshot["concepts"], name, argument, flag)

    def selection(self, name, argument=1, flag=None):
        return self.find(self.snapshot["applications"], name, argument, flag)

    def decision(self, name, argument=1, flag=None):
        return self.find(self.observation["decisions"], name, argument, flag)

    def candidate(self, name, argument=1, flag=None):
        return one(self.selection(name, argument, flag)["candidates"], "mutation needs one candidate")

    def recipe(self, node):
        nodes = self.snapshot["recipes"]
        nodes.append(node)
        return len(nodes) - 1

    def input(self, name, formal, facet="value"):
        return self.recipe({"kind": "input", "path": [["root", self.model.primary[name]["parameters"][formal]]], "facet": facet})

    def closed(self):
        return self.recipe({"kind": "closed"})


@dataclass(frozen=True)
class Mutation:
    name: str
    case: str
    alias: str
    gate: str
    change: object
    occurrence: int = 0


def mutations():
    nested, ambient, causes, hard = ("nested-values-and-validity", "ambient-pending-body",
                                    "truth-versus-validity-causes", "authored-concept-body-error")
    checks = []

    def add(name, case, alias, change, gate="causal", occurrence=0):
        checks.append(Mutation(name, case, alias, gate, change, occurrence))

    add("constant-value-flipped", nested, "Positive", lambda v: v.concept("Leaf")["value"]["constant"].update(value=False))
    add("value-dependence-erased", nested, "Positive", lambda v: v.concept("Leaf")["value"]["facets"].__setitem__(0, v.closed()))
    add("typed-validity-borrows-truth", nested, "Positive", lambda v: v.concept("Leaf")["value"]["facets"].__setitem__(3, v.concept("Leaf")["value"]["facets"][0]))
    add("interface-borrows-truth", nested, "Positive", lambda v: v.concept("Leaf").update(interface_cause=v.concept("Leaf")["value"]["facets"][0]))
    add("body-source-displaced", nested, "Positive", lambda v: v.concept("Leaf")["body"]["context"]["source"]["node"].__setitem__(1, 1))
    add("body-binding-erased", nested, "Positive", lambda v: v.concept("Leaf")["body"]["context"].update(environment=[]))
    add("body-layer-owner-swapped", nested, "Positive", lambda v: v.concept("Leaf")["body"]["context"]["environment_layers"][0].update(owner=v.model.primary["Mid"]["uid"]))
    add("body-scope-swapped", nested, "Positive", lambda v: v.concept("Leaf")["body"]["context"]["scope"].update(owner=v.model.primary["Mid"]["uid"]))
    add("body-not-reached", nested, "Positive", lambda v: v.concept("Leaf")["body"].update(reached=False))
    add("first-demand-scope-erased", nested, "Positive", lambda v: v.concept("Leaf")["first_demand"].update(scope_lineage=[]))

    def redirect_demand(v, alias_name):
        alias = one(v.model.aliases[alias_name], "redirected demand alias is ambiguous")
        _, start, end = alias["source"]["node"]
        opening = v.model.text.index("[", start, end)
        anchor = v.model.anchor(opening, v.model.text.index("]", opening, end) + 1, "postfix_part")
        v.concept("Choose")["first_demand"].update(source=anchor, scope_lineage=v.model.lineage({**alias, "visible": []}))

    add("first-demand-wrong-argument", nested, "Positive", lambda v: redirect_demand(v, "Negative"))
    add("first-demand-later-cached-application", nested, "Positive", lambda v: redirect_demand(v, "Default"), occurrence=1)
    add("selected-literal-declaration-swapped", nested, "SelectedFalse", lambda v: v.concept("Choose", 2).update(selected_symbol=v.model.primary["Choose"]["uid"]))
    add("selected-literal-choice-swapped", nested, "SelectedFalse", lambda v: v.decision("Choose", 2).update(outcome={"kind": "primary", "selected": v.model.primary["Choose"]["uid"]}))
    add("selected-literal-reason-swapped", nested, "SelectedFalse", lambda v: v.candidate("Choose", 2).update(reason="guard-false"))
    add("literal-capture-invented", nested, "SelectedFalse", lambda v: v.decision("Choose", 2)["candidates"][0].update(captures=[{"formal": v.model.primary["Choose"]["parameters"]["N"], "path": [["root", v.model.primary["Choose"]["parameters"]["N"]]]}]))
    add("literal-interface-cause-erased", nested, "SelectedFalse", lambda v: v.candidate("Choose", 2).update(cause=v.closed()))
    add("ambient-parent-obligation-erased", ambient, "Open", lambda v: v.candidate("Parent").update(obligations=[]))
    add("ambient-parent-invents-flag-value", ambient, "Open", lambda v: v.candidate("Parent").update(cause=v.recipe({"kind": "join", "left": v.candidate("Parent")["cause"], "right": v.input("Outer", "Flag")})))
    add("ambient-parent-decision-selected", ambient, "Open", lambda v: v.decision("Parent").update(outcome={"kind": "selected", "selected": v.model.special["Parent"]["uid"]}))
    add("ambient-capture-erased", ambient, "Open", lambda v: v.decision("Parent")["candidates"][0].update(captures=[]))
    add("pending-concept-invents-constant", ambient, "OpenValue", lambda v: v.concept("Leaf")["value"].update(constant={"kind": "boolean", "value": False}))
    add("pending-concept-operation-erased", ambient, "OpenValue", lambda v: v.concept("Leaf")["value"].update(obligations=[]))
    add("evaluate-parent-loses-value-cause", causes, "EvalConsumer", lambda v: v.candidate("EvalParent").update(cause=v.recipe({"kind": "join", "left": v.input("EvalParent", "N", "kind"), "right": v.input("EvalParent", "N", "type")})))
    add("validity-parent-borrows-value-cause", causes, "ValidConsumer", lambda v: v.candidate("ValidParent").update(cause=v.recipe({"kind": "join", "left": v.candidate("ValidParent")["cause"], "right": v.input("ValidParent", "N")})))
    add("canonical-concept-missing", nested, "Positive", lambda v: v.snapshot["concepts"].remove(v.concept("Leaf")))
    add("canonical-concept-duplicated", nested, "Positive", lambda v: v.snapshot["concepts"].append(copy.deepcopy(v.concept("Leaf"))))
    add("recipe-cycle", nested, "Positive", lambda v: v.recipe({"kind": "join", "left": len(v.snapshot["recipes"]), "right": len(v.snapshot["recipes"])}))
    for label, path in (("empty", []), ("foreign", [["root", "wrong:parameter:N"]]), ("malformed", [{"root": "wrong"}])):
        add("recipe-input-path-" + label, nested, "Positive", lambda v, path=path:
            v.concept("Leaf")["value"]["facets"].__setitem__(1, v.recipe({"kind": "input", "facet": "type", "path": path})))
    add("facet-array-replaced-by-object", nested, "Positive", lambda v: v.concept("Leaf")["value"].update(facets={}))
    add("body-failure-origin-swapped", hard, "Direct", lambda v: v.concept("Add", False)["value"]["failure"].update(origin="current-caller"))
    add("hard-body-leaks-value-cause", hard, "Direct", lambda v: v.concept("Add", False)["value"]["facets"].__setitem__(0, v.input("Add", "N")))

    def caller_swap(v):
        source = v.model.text
        start = contexts.alias_assignment(source, "ValidDirect").end()
        position = source.index(".Missing", start)
        column = position - source.rfind("\n", 0, position)
        v.observation["outcome"]["column"] = column
        v.row["diagnostics"][0][4] = column

    add("current-caller-anchor-swapped", causes, "EvalDirect", caller_swap, "direct")
    add("pending-root-context-erased", ambient, "OpenValue", lambda v: v.observation["outcome"]["resolved_identity"]["pending_value"].update(environment=[]), "direct")
    add("pending-root-layer-owner-swapped", ambient, "OpenValue", lambda v: v.observation["outcome"]["resolved_identity"]["pending_value"]["environment_layers"][0].update(owner=v.model.primary["Leaf"]["uid"]), "direct")
    add("pending-root-member-swapped", ambient, "Open", lambda v: v.observation["outcome"]["resolved_identity"].update(member="Missing"), "direct")
    add("warm-concept-work-increased", nested, "Positive", lambda v: v.observation["work"]["concepts"].update(bodies=v.observation["work"]["concepts"]["bodies"] + 1), "reuse", 1)
    add("warm-canonical-record-erased", nested, "Positive", lambda v: v.snapshot["concepts"].remove(v.concept("Leaf")), "reuse", 1)
    add("warm-selection-count-increased", nested, "Positive", lambda v: v.observation.update(records_after=v.observation["records_after"] + 1), "reuse", 1)
    add("warm-observation-removed", nested, "Positive", lambda v: v.rows.remove(v.row), "reuse", 1)

    def omit_all_retained_runs(v):
        for row in v.rows:
            del row["observation"]["work"]["retained_runs"]

    add("all-rows-retained-runs-missing", nested, "Positive", omit_all_retained_runs, "causal+reuse")
    add("warm-scheduler-field-missing", nested, "Positive", lambda v: v.observation["work"]["scheduler"].pop("notifications"), "causal+reuse", 1)
    add("warm-work-counter-is-boolean", nested, "Positive", lambda v: v.observation["work"].update(tasks=True), "causal+reuse", 1)
    add("warm-set-counters-disagree", nested, "Positive", lambda v: v.observation["work"]["retained_set_counters"].update(lookups=v.observation["work"]["recipe_sets"]["lookups"] + 1), "causal+reuse", 1)
    return checks


def summarize(report):
    for denominator in ("denominator", "direct_denominator", "causal_denominator"):
        contexts.require(type(report[denominator]) is int and report[denominator] == 84, "observation denominator changed")
    contexts.require(isinstance(report["rows"], list) and len(report["rows"]) == 84, "observation report population changed")
    summary = {"denominator": 84, "direct_denominator": 84, "causal_denominator": 84}
    for gate, key in (("root", "root_counts"), ("direct", "direct_counts"), ("causal", "causal_counts")):
        counts = report[key]
        contexts.require(isinstance(counts, dict) and all(type(count) is int and count >= 0 for count in counts.values()) and sum(counts.values()) == 84, "observation counts lost rows")
        summary[key] = counts
        summary[gate + "_pass"] = counts.get("matched", 0) == 84
        summary[gate + "_failures"] = [{"index": row["index"], "status": row[gate + "_status"], "problems": row["problems"]}
                                      for row in report["rows"] if row[gate + "_status"] != "matched"]
    reuse = report["reuse"]
    contexts.require(type(reuse["denominator"]) is int and reuse["denominator"] == 42 and
                     type(reuse["matched"]) is int and 0 <= reuse["matched"] <= 42 and
                     isinstance(reuse["rows"], list) and len(reuse["rows"]) == 42, "warm reuse denominator changed")
    summary.update(reuse_denominator=42, reuse_matched=reuse["matched"], reuse_pass=reuse["matched"] == 42 and not reuse["errors"],
                   reuse_failures=[row for row in reuse["rows"] if row["status"] != "matched"], reuse_errors=reuse["errors"],
                   direct_complete=report["direct_complete"], causal_complete=report["causal_complete"], complete=report["complete"],
                   instrument_error_count=len(report["instrument_errors"]))
    return summary


def digest(rows):
    return hashlib.sha256(contexts.encoded(rows).encode()).hexdigest()


def run(results, mutations=None, *, reference_directory=contexts.REFERENCE):
    report = {"schema": "garns-concept-sensitivity-v1", "baseline": None, "baseline_valid": False,
              "mutation_count": 0, "detected": 0, "complete": False, "errors": [], "mutations": [],
              "python_differences_approved": False,
              "scope": "bounded observation corruption checks; direct, per-row causal and warm reuse rejection remain separate"}
    try:
        baseline = summarize(contexts.compare(results, reference_directory=reference_directory))
        report["baseline"] = baseline
        contexts.require(baseline["direct_complete"] is True and baseline["causal_complete"] is True and baseline["direct_pass"] and
                         baseline["causal_pass"] and baseline["reuse_pass"] and not baseline["instrument_error_count"], "baseline direct, causal and reuse checks must pass before mutation")
        requests = contexts.prepare()[1]
        original = digest(results)
        report.update(baseline_valid=True, baseline_input_sha256=original)
    except (ValueError, TypeError, KeyError, IndexError, AttributeError, ImportError) as error:
        report["errors"].append(str(error))
        return report
    plan = globals()["mutations"]() if mutations is None else mutations
    report["mutation_count"] = len(plan)
    for mutation in plan:
        entry = {"name": mutation.name, "case": mutation.case, "alias": mutation.alias, "gate": mutation.gate,
                 "index": None, "changed": False, "detected": False, "failed_gates": [], "result": None,
                 "observation_sha256_before": original, "observation_sha256_after": None, "errors": []}
        try:
            gates = mutation.gate.split("+")
            contexts.require(gates and len(set(gates)) == len(gates) and all(gate in {"direct", "causal", "reuse"} for gate in gates), "unknown mutation target gate")
            index = request_index(requests, mutation.case, mutation.alias, mutation.occurrence)
            entry["index"] = index
            changed = copy.deepcopy(results)
            mutation.change(View(changed, requests, index))
            after = digest(changed)
            entry.update(changed=after != original, observation_sha256_after=after)
            contexts.require(entry["changed"], "mutation did not change the observation bytes")
            result = summarize(contexts.compare(changed, reference_directory=reference_directory))
            failed = [gate for gate in ("direct", "causal", "reuse") if not result[gate + "_pass"]]
            entry.update(result=result, failed_gates=failed, detected=all(gate in failed for gate in gates))
            if not entry["detected"]:
                entry["errors"].append("targeted corruption was not rejected by its designated check")
        except (ValueError, TypeError, KeyError, IndexError, AttributeError, ImportError) as error:
            entry["errors"].append(str(error))
        report["mutations"].append(entry)
    report["detected"] = sum(entry["detected"] for entry in report["mutations"])
    report["complete"] = bool(plan) and report["detected"] == len(plan) and not any(entry["errors"] for entry in report["mutations"])
    report["failure_counts"] = dict(collections.Counter(gate for entry in report["mutations"] for gate in entry["failed_gates"]))
    contexts.require(digest(results) == original, "sensitivity runner changed the original observations")
    return report


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results")
    parser.add_argument("report")
    parser.add_argument("--reference-directory", default=contexts.REFERENCE)
    args = parser.parse_args(argv)
    try:
        report = run(contexts.read_results(args.results), reference_directory=args.reference_directory)
        contexts.write_json(args.report, report)
        print(f"concept sensitivity: {report['detected']}/{report['mutation_count']} targeted corruptions rejected; Python differences remain unapproved")
        return 0 if report["complete"] else 1
    except (OSError, ValueError, TypeError, KeyError, IndexError, AttributeError, ImportError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    raise SystemExit(main())

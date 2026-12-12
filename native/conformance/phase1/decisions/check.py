"""Read-only §1.1 checks for the Phase 0 delivery. Print matched case paths with --list.

Run python3 -B check.py [--list]. No corpus edits or replay.
Groups overlap. A selector identifies evidence or controls, never promotion to a rule.
"""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
member = Path(__file__).resolve().parents[4]
parser.add_argument("--list", action="store_true")
args = parser.parse_args()
base = member / "native/conformance"
cases = base / "cases"


def read(path):
    return json.loads(path.read_bytes())


def check(label, actual, expected):
    if actual != expected:
        raise ValueError(f"{label} expected {expected!r}, found {actual!r}")


seen = set()


def group(label, paths, count):
    seen.update(word for word in label.split() if word.startswith("DR-"))
    paths = set(paths)
    check(label, len(paths), count)
    check(label + " missing", paths - docs.keys(), set())
    print(f"{label}\t{len(paths)}")
    if args.list:
        for path in sorted(paths):
            print(f"  {path}")
    return paths


def results(path):
    return [s["expected"]["result"] for s in docs[path]["script"] if "expected" in s]


def by_rule(rule):
    return {path for path in auth if docs[path]["rule"] == rule}


def matching(root, pattern):
    return {str(path.relative_to(cases)) for path in (cases / root).glob(pattern + ".json")}


def named(*names):
    return {path for name in names for path in matching("captured", name + "__*")}


def sources(paths):
    linked = set()
    for path in paths:
        prov = docs[path]["provenance"]
        if isinstance(prov, dict):
            origin = f"captured/{Path(prov['file']).stem}/{prov['name']}__{prov['session']}.json"
            for field in ("documents", "session", "provenance"):
                check(path + " " + field, docs[path][field], docs[origin][field])
            def ops(p):
                return [{k: v for k, v in s.items() if k != "expected"} for s in docs[p]["script"]]
            check(path + " script", ops(path), ops(origin))
            linked.add(origin)
    return linked


def counts(label, paths, predicate, files, observations):
    counts = Counter(p for p in paths for obs in results(p) if predicate(obs))
    check(label + " positions", sum(counts.values()), observations)
    return group(label + f" ({observations} positions)", counts, files)


docs = {str(path.relative_to(cases)): read(path) for kind in ("authoritative", "captured")
        for path in (cases / kind).rglob("*.json")}
auth = group("authoritative", (p for p in docs if p.startswith("authoritative/")), 166)
caps = group("captured", (p for p in docs if p.startswith("captured/")), 986)
for paths, status, dependent in [(auth, "authoritative", 3), (caps, "captured", 16)]:
    check(status, {(docs[p]["status"], docs[p]["complete"]) for p in paths}, {(status, True)})
    check(status + " orders", Counter(docs[p]["order"] for p in paths),
          Counter(independent=len(paths) - dependent, oracle_order_dependent=dependent))
check("captured provenance retained", {docs[p]["rule"] for p in caps}, {None})

# §2.5–7. Project written and inherited inputs by facet. The 98 source sessions
# share the script inputs with derivations, not a separate independent expectation.
derivations = group("DR-1 DR-2 derivations", matching("authoritative", "derivations/*"), 103)
group("DR-1 DR-2 captured sources", sources(derivations), 98)
rows = group("DR-1 DR-2 related row fixtures", matching("authoritative", "rows/*"), 10)
check("row queries", sum(len(results(p)) for p in rows), 140)
check("D-9 program to zero-based file",
      matching("authoritative", "derivations/d9_row__*"),
      {f"authoritative/derivations/d9_row__{i}.json" for i in range(20)})
group("DR-2 pack projections", named(
    "g6au_retained_packs/pack_callee_of_a_support_guard_is_composed_on_the_retained_route",
    "g6au_retained_packs/nested_constructor_patterns_use_the_retained_route",
    "scheduler_review_regressions/transparent_aliases_retain_genuine_candidate_zip_permission"), 5)
group("DR-2 fixed zip witnesses", by_rule("C2"), 2)

# §2.8, as amended in the exit verdict. A free completed answer is separate from
# initial root cost. Only this one authoritative case has an oracle-derived basis.
limits = group("DR-3 limits", by_rule("plan §2.8 limits"), 5)
group("DR-3 captured sources", sources(limits), 4)
cycles = group("DR-3 cycle controls", matching("authoritative", "cycles_limits/*") - limits, 18)
check("all authoritative partitions", auth,
      derivations | rows | cycles | limits | matching("authoritative", "probes/*"))
limit_codes = {"E_ALIAS_LIMIT", "E_CONCEPT_LIMIT"}
observed_limits = counts("DR-3 recorded diagnostics", caps,
                         lambda r: r.get("error", {}).get("code") in limit_codes, 20, 33)


def test_id(p):
    prov = docs[p]["provenance"]
    return prov["file"], prov["name"]


families = {test_id(p) for p in observed_limits}
group("DR-3 include all sessions of those tests", (p for p in caps if test_id(p) in families), 28)
basis = [(spec.stem, item["name"], item["basis"])
         for spec in (base / "authoring").glob("*.json")
         for item in read(spec)["cases"] if "basis" in item]
check("root depth basis", basis, [("cycles_limits", "completed_outcome_is_free", "oracle (§0 default)")])
depth = "authoritative/cycles_limits/completed_outcome_is_free.json"
check("depth", docs[depth]["session"]["max_depth"], 64)
check("depth agreement", docs[depth]["agreeing"], ["recorded:cold"])
check("depth script", [(s["query"]["alias"], s["expected"]["result"]["stated"]) for s in docs[depth]["script"]],
      [("Shallow", "Loop[48, true]"), ("Edge", "error E_ALIAS_LIMIT"), ("Deeper", "Loop[107, true]")])

# DR-4 and DR-5 govern structure and provenance, not program outcomes.
for rule in ("DR-4", "DR-5"):
    group(rule + " structural only", [], 0)
group("DR-6 operator controls", named(
    "template_sources/source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing",
    "g6au_retained_concept_permissions/concept_results_do_not_lend_input_type_permission_to_arithmetic"), 5)
group("DR-6 operator derivations", by_rule("R12"), 4)

# The 26 probe functions produced 30 scripts. Match failing and passing controls.
ledger = read(base / "ledger.json")["entries"]
check("ledger", {e["id"] for e in ledger}, {f"OW-{i:02}" for i in range(1, 20)})
check("ledger unique", len(ledger), 19)
for e in ledger:
    check(e["id"], (e["rule"], e["class"], e["state"]), (docs[e["case"]]["rule"], "oracle_wrong", "closed"))
for prefix, rule, functions, files, first, last in [
    ("bm4", "DR-13", 7, 10, 1, 6), ("aa", "DR-13", 9, 9, 11, 16), ("f5", "DR-7", 10, 11, 7, 10)
]:
    selected = group(rule + " " + prefix, matching("authoritative", f"probes/{prefix}_*"), files)
    check(prefix + " functions", len({test_id(p) for p in selected}), functions)
    check(prefix + " rule", {docs[p]["rule"] for p in selected}, {rule})
    check(prefix + " ledger", {e["id"] for e in ledger if e["case"] in selected},
          {f"OW-{i:02}" for i in range(first, last + 1)})
check("derivation ledger", {e["id"]: Path(e["case"]).stem for e in ledger if e["case"] in derivations},
      {"OW-17": "closed_member_probe", "OW-18": "inherited_binding_at_candidate_probe",
       "OW-19": "mandatory_boolean_operand"})

# DiagnosticCompatibility supersedes §3.5's related-note order exception.
# Statements only assert specified fields. Captured observations retain raw diagnostics.
stated = counts("DR-8 stated errors", auth, lambda r: r["stated"].startswith("error "), 127, 356)
historical = {entry["case"] for entry in ledger}
group("DR-8 stated errors or historical differences", stated | historical, 135)
check("DR-8 additional historical errors",
      {entry["id"] for entry in ledger if entry["case"] not in stated},
      {f"OW-{i:02}" for i in [1, 2, 3, 4, 5, 6, 15, 16]})
shape = Counter(tuple(r["stated"].split()[2::2]) for p in stated for r in results(p)
                if r["stated"].startswith("error "))
check("code, +line, +column", shape, {(): 198, ("line",): 100, ("line", "column"): 58})
historical = {e["case"] for e in ledger}
group("DR-8 stated errors or historical ledger differences", stated | historical, 135)
check("historical lost successes", {e["id"] for e in ledger if e["case"] not in stated},
      {"OW-01", "OW-02", "OW-03", "OW-04", "OW-05", "OW-06", "OW-15", "OW-16"})
captured_errors = counts("DR-8 diagnostic views", caps, lambda r: "error" in r, 579, 1710)
notes = counts("DR-8 related locations", captured_errors,
               lambda r: bool(r.get("error", {}).get("related")), 5, 8)
related = [r["error"]["related"] for p in notes for r in results(p) if r.get("error", {}).get("related")]
check("note shape", {len(x) for x in related}, {2})
check("related cases", {r["error"]["code"] for p in notes for r in results(p)
                        if r.get("error", {}).get("related")}, {"E_DUPLICATE_SPECIALIZATION"})
check("duplicate note coverage", sum(x[0] == x[1] for x in related), 0)
counts("DR-9 unsupported observations", caps,
       lambda r: r.get("error", {}).get("code") == "E_SCHEDULER_UNSUPPORTED", 11, 31)

# Token identity controls. T-S19 remains a gap. E_CONSTANT_UNSUPPORTED also
# covers other causes, so that code alone cannot identify the requires branch.
group("DR-10 guard registration and formal constraints", named(
    "template_sources/duplicate_guard_renaming_uses_pattern_order_instead_of_formal_declaration_order",
    "g6au_decisions/p3_124_family_duplicate_registration_distinguishes_guard_identity",
    "template_sources/family_constraint_proof_uses_exact_tokens_instead_of_resolved_alias_identity"), 5)

# Sources for the historical 20 observations, with controls in the neutral corpus.
# The original Python comparison is not reproduced by these matching sessions.
fixture = member / "tests/fixtures/template_concept_cases.json"
check("DR-11 fixture", sha256(fixture.read_bytes()).hexdigest(),
      "a852aa1416b5a028ed4c9c30d71a53201d7aa9b1a124ba7069424aef2d83e03a")
check("DR-11 contextual observations", sum(len(order) for f in read(fixture) for order in f["orders"]), 84)
for item in read(fixture):
    name = item["name"]
    if name == "nested-values-and-validity":
        continue
    split = name == "truth-versus-validity-causes"
    paths = group("DR-11 " + name, named("g6au_retained_concepts/" + item["rust_test"]), 8 if split else 2)
    for p in paths:
        check(name + " fixture text shared", docs[p]["documents"][0]["text"] == item["source"], not split)
        if not split:
            number = docs[p]["provenance"]["session"]
            check(p + " with extra control", [s["query"]["alias"] for s in docs[p]["script"]],
                  ["Expected", *item["orders"][number]])

group("DR-12 ordinary and zip", by_rule("DR-12"), 25)
group("DR-12 instance and outer reprojection", matching("authoritative", "derivations/enclosing_binding_worked_example__*")
      | {"authoritative/derivations/d9_row__12.json"}, 3)
group("DR-12 distinguish defaults", named(
    "g6au_nested_supports/captured_local_default_literal_and_child_default_keep_distinct_permissions",
    "g6au_retained_concept_permissions/failed_concept_requirements_keep_evaluate_and_supports_permissions_separate"), 4)

# A wrapper hit identifies a comparison input only. It does not strip a term,
# claim equal identity, or close any actual difference.
counts("AliasEquivalence root wrappers", caps, lambda r: r.get("term", "").startswith("Alias("), 471, 2251)
group("AliasEquivalence direct, member, template, chain and negative controls", named(
    "template_sources/alias_queries_keep_authored_references_and_binding_consumes_their_targets",
    "scheduler_aliases/authored_alias_calls_share_one_body_per_semantic_binding",
    "scheduler_variadics/constructed_replay_and_nested_family_forwarding_preserve_causes",
    "template_sources/declared_type_references_preserve_names_while_matching_underlying_types"), 5)


# The table explains the selectors and bounds their interpretation.
table = Path(__file__).with_name("map.tsv").read_text(encoding="utf-8").splitlines()
check("header", table[0].split("\t"), ["id", "basis", "cases_and_controls", "qualification"])
rows = [row.split("\t") for row in table[1:]]
check("fields", {len(row) for row in rows if all(row)}, {4})
check("empty cells", any(not all(row) for row in rows), False)
check("decisions", [row[0] for row in rows], [f"DR-{n}" for n in range(1, 14)])
check("selector coverage", seen, {row[0] for row in rows})

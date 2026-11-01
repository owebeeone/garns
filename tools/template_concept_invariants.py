"""Direct source invariants for the pinned I5 scalar concept observations.

Exact semantic checks cover value/interface separation, typed validity, selected
false values, pending operations, and hard body boundaries. All six facet graphs
are validated structurally; this does not claim complete facet precision for
untyped arithmetic or equality with the Python resolver's proof representation.
"""

if __package__:
    from .template_concept_model import Source, unkey
    from .template_primary_contexts import encoded, require
    from .template_retained_contexts import FACETS, leaves, owned_layers
else:
    from template_concept_model import Source, unkey
    from template_primary_contexts import encoded, require
    from template_retained_contexts import FACETS, leaves, owned_layers


PENDING = "known-prerequisites; unresolved operations are separate obligations"
CONCEPT_COUNTERS = {"bodies", "requests", "expression_tasks", "scalar_operators",
                    "scalar_source_visits", "boolean_operands", "operator_nodes", "operator_lookups"}
# These established caller/member paths may project cached facts and retry an
# unsupported retained preflight; they do not rerun a retained concept producer.
CALLER_WORK = {"core", "causes", "matching", "projections", "recipe_instantiations", "retained_preflight_requests"}
WORK_SCALARS = set("tasks polls defaults admissions replays guards entry_requirements fallback_requirements "
    "markers bindings matching causes paths projections causal_nodes environment_steps retained_runs "
    "retained_plan_entries retained_plan_lookups retained_preflight_requests retained_preflight_headers "
    "retained_preflight_nodes retained_preflight_edges retained_preflight_propagations retained_failure_recipe_visits "
    "retained_context_limits retained_max_depth retained_child_requests retained_supports retained_publication_rows "
    "recipe_abstractions recipe_instantiations support_formation_slots support_rebase_slots support_interface_visits".split())
WORK_GROUPS = {
    "concepts": CONCEPT_COUNTERS,
    "core": set("lookups provenance files_linked ancestry bindings pack_lookups specialization_nodes".split()),
    "scheduler": set("requests join_slots notifications stall_passes stall_graph_visits peak_live_tasks".split()),
    "recipe_sets": set("node_visits nodes_allocated unions lookups iteration_visits recipe_conversions".split()),
    "retained_set_counters": set("node_visits nodes_allocated unions lookups iteration_visits recipe_conversions".split()),
}


def equal(actual, expected, message):
    require(encoded(actual) == encoded(expected), message)


def array(value, message):
    require(isinstance(value, list), message)
    return value


def facet(uid, name="value"):
    return encoded([[["root", uid]], name])


def work_schema(work):
    require(isinstance(work, dict) and set(work) == WORK_SCALARS | set(WORK_GROUPS), "retained work counter inventory differs")
    require(all(type(work[key]) is int and work[key] >= 0 for key in WORK_SCALARS), "invalid retained work counter")
    for key, fields in WORK_GROUPS.items():
        group = work[key]
        require(isinstance(group, dict) and set(group) == fields
                and all(type(value) is int and value >= 0 for value in group.values()), "invalid grouped work counter")
    equal(work["recipe_sets"], work["retained_set_counters"], "published set counters differ from actual recipe-set work")


def lineage(actual, expected):
    require(isinstance(actual, list) and len(actual) == len(expected), "scope lineage length differs")
    for layer, wanted in zip(actual, expected):
        require(isinstance(layer, dict) and set(layer) == {"role", "owner", "visible"}, "invalid scope lineage")
        equal([layer["role"], layer["owner"]], [wanted["role"], wanted["owner"]], "scope owner differs")
        names = array(layer["visible"], "visible names must be an array")
        require(all(isinstance(name, str) for name in names) and names == sorted(set(names)), "invalid visible names")
        if wanted["visible"] is not None:
            equal(names, wanted["visible"], "authored lexical bindings differ")
        else:
            require(all(name.startswith("<builtin>:") for name in names), "nonbuiltin in builtin scope")


def context(model, actual, name, argument, flag, anchor, *, obligation=False, candidate=False, primary=False):
    fields = {"source", "scope", "environment", "environment_layers", "environment_layer_order"}
    require(isinstance(actual, dict) and set(actual) == fields | ({"stage"} if obligation else set()), "invalid body/obligation context")
    equal(actual["source"], anchor, "authored body/operation source differs")
    if obligation:
        require(actual["stage"] == "guard", "pending concept operation stage differs")
    frames = model.frames(name, argument, flag, candidate)
    selected = model.special[name] if candidate else model.selected(name, argument)
    if primary:
        selected = model.primary[name]
        frames = [frame for frame in frames if frame["owner"] != model.special.get(name, {}).get("uid", "")]
    equal(actual["environment"], sorted(binding for frame in frames for binding in frame["bindings"]), "selected body bindings differ")
    require(actual["environment_layer_order"] == "inner-to-outer", "environment layer order differs")
    seen = set()
    for layer in array(actual["environment_layers"], "environment layers missing"):
        require(isinstance(layer, dict) and set(layer) == {"owner", "bindings"}, "invalid environment layer")
        for binding in array(layer["bindings"], "binding layer is not an array"):
            require(isinstance(binding, list) and len(binding) == 2 and isinstance(binding[0], str)
                    and binding[0] not in seen, "duplicate or malformed environment binding")
            seen.add(binding[0])
    equal(owned_layers(actual["environment_layers"]), frames, "lexical body environment differs")
    scope = actual["scope"]
    require(isinstance(scope, dict) and set(scope) == {"owner", "visible", "lineage"}, "invalid body lexical scope")
    equal(scope["owner"], selected["uid"], "body scope owner differs")
    equal(scope["visible"], selected["visible"], "body visible names differ")
    lineage(scope["lineage"], model.lineage(selected))


def first_demand(model, actual, name, argument, flag):
    require(isinstance(actual, dict) and set(actual) == {"source", "scope_lineage", "scope"}
            and actual["scope"] == "first-demand coordinates; current caller diagnostics are projected separately", "invalid first-demand coordinates")
    expected = model.first_demand(name, argument, flag)
    equal(actual["source"], expected["source"], "first demand source differs from the executed query prefix")
    lineage(actual["scope_lineage"], expected["scope_lineage"])


def expected_causes(model, name, argument, flag, expected):
    interface = set()
    if name == "Choose":
        interface = {facet(model.primary[name]["parameters"]["N"])}
    if expected["outcome"] in {"hard", "pending"} or name == "Bare":
        return interface, set()
    symbol = (model.primary["Outer"]["parameters"]["Flag"] if model.case == "ambient-pending-body"
              else model.primary[name]["parameters"]["N"])
    return interface, {facet(symbol)}


def selection_records(model, observation, name, argument, flag):
    application = model.application(name, argument, flag)
    def one(rows):
        found = [row for row in rows if encoded(row["application"]) == encoded(application)]
        require(len(found) == 1, "selection observation missing or duplicated")
        return found[0]
    retained = one(observation["retained"]["applications"])
    decision = one(observation["decisions"])
    require(retained["execution_complete"] is True and retained["reusable"] is True
            and retained["contextual_limit"] is False, "selection execution incomplete/contextual")
    equal(retained["failure_cause"], {"kind": "closed"}, "successful/pending selection borrowed a failure cause")
    equal(decision["primary"], model.primary[name]["uid"], "selection primary differs")
    require(set(retained["requirements"]) == {"entry", "fallback"}, "requirement phases missing")
    for phase, row in retained["requirements"].items():
        equal({key: value for key, value in row.items() if key != "context"}, {
            "phase": phase, "outcome": "absent", "reached": False, "cause": None,
            "cause_scope": "retained-requirement-cause", "failure": None, "obligations": []},
            "absent requirement invented execution or dependence")
        context(model, row["context"], name, argument, flag, None, primary=True)
    return retained, decision


def candidate(model, observation, name, argument, flag, status, stage, reason, causes, *, literal=False):
    retained, decision = selection_records(model, observation, name, argument, flag)
    require(len(retained["candidates"]) == len(decision["candidates"]) == 1, "candidate audit population differs")
    row, matched = retained["candidates"][0], decision["candidates"][0]
    uid, formal = model.special[name]["uid"], model.primary[name]["parameters"]["N"]
    equal({key: value for key, value in row.items() if key not in {"cause", "obligations"}}, {
        "candidate": uid, "outcome": status, "stage": stage, "reason": reason,
        "needed_for_choice": True, "defaults": [], "failure": None, "supports": [],
        "cause_scope": PENDING if status == "pending" else "retained-final-cause"}, "candidate stage or result differs")
    require(leaves(observation["retained"]["recipes"], row["cause"]) == causes, "candidate borrowed or lost decisive causes")
    rejected_pattern = literal and status == "rejected"
    equal(matched, {"candidate": uid, "captures": [] if literal else [
        {"formal": model.special[name]["parameters"]["K"], "path": [["root", formal]]}],
        "deferred": [], "failure": None, "match_reason": "value" if rejected_pattern else None,
        "matched": not rejected_pattern, "matching_causes": [{"facet": "value" if literal else "kind", "path": [["root", formal]]}],
        "needed_for_choice": True, "reason_available": status == "viable" or rejected_pattern,
        "record_ordinal": 0, "requires_replay": False,
        "stage": "pending-stage-unavailable" if status == "pending" else stage, "status": status},
        "authoritative matching/capture record differs")
    outcome = {"kind": "pending"} if status == "pending" else {
        "kind": "selected" if status == "viable" else "primary",
        "selected": uid if status == "viable" else model.primary[name]["uid"]}
    equal(decision["outcome"], outcome, "candidate choice differs")
    if status == "pending":
        require(len(row["obligations"]) == 1, "pending parent lost its actual guard operation")
        expression = "evaluate(Mid[K])"
        position = model.text.index(expression, model.special[name]["header_end"])
        context(model, row["obligations"][0], name, argument, flag,
                model.anchor(position, position + len(expression)), obligation=True, candidate=True)
    else:
        equal(row["obligations"], [], "completed candidate invented a pending operation")


def parent_controls(model, observation):
    aliases = set(model.query_prefix())
    if model.case == "ambient-pending-body":
        primary = model.primary["Parent"]["parameters"]["N"]
        prerequisites = {facet(primary, f) for f in ("kind", "type")}
        value = {facet(model.primary["Outer"]["parameters"]["Flag"])}
        for alias, flag in (("Open", None), ("Yes", True), ("No", False)):
            if alias in aliases:
                status, stage, reason = (("pending", "pending", "unresolved") if flag is None else
                    ("viable", "viable", "accepted") if flag else ("rejected", "guard", "guard-false"))
                causes = prerequisites if flag is None else prerequisites | value if flag else value
                candidate(model, observation, "Parent", 1, flag, status, stage, reason, causes)
    elif model.case == "truth-versus-validity-causes":
        for prefix in ("Eval", "Valid"):
            if any(alias.startswith(prefix) for alias in aliases):
                name = prefix + "Parent"
                formal = model.primary[name]["parameters"]["N"]
                causes = {facet(formal, f) for f in ("kind", "type")}
                if prefix == "Eval":
                    causes.add(facet(formal))
                candidate(model, observation, name, 1, None, "viable", "viable", "accepted", causes)


def concept(model, row, name, argument, flag, observation):
    fields = {"application", "primary", "selected_symbol", "selection_outcome", "selection_index",
              "selection_availability", "selected_environment", "first_demand", "body", "interface_cause", "value"}
    require(isinstance(row, dict) and set(row) == fields, "invalid canonical concept record")
    selected, expected = model.selected(name, argument), model.expected(name, argument, flag)
    equal(row["primary"], model.primary[name]["uid"], "concept primary differs")
    equal(row["selected_symbol"], selected["uid"], "concept selected declaration differs")
    equal(row["selected_environment"], model.bindings(name, argument, flag), "concept environment differs")
    first_demand(model, row["first_demand"], name, argument, flag)
    require(row["body"]["reached"] is True and set(row["body"]) == {"reached", "context"}, "selected concept body reachability differs")
    context(model, row["body"]["context"], name, argument, flag, model.body(name, argument))
    selection_kind = "selected" if selected["candidate"] else "primary"
    require(row["selection_outcome"] == selection_kind and row["selection_availability"] == "retained", "concept selection is unavailable or changed")
    applications = observation["retained"]["applications"]
    ordinal = row["selection_index"]
    require(type(ordinal) is int and 0 <= ordinal < len(applications), "invalid concept selection edge")
    selection = applications[ordinal]
    equal(selection["application"], row["application"], "concept edge points to another selection")
    require(selection["execution_complete"] is True and selection["reusable"] is True
            and selection["contextual_limit"] is False, "concept selection is incomplete or contextual")
    decisions = [d for d in observation["decisions"] if encoded(d["application"]) == encoded(row["application"])]
    require(len(decisions) == 1, "concept choice record missing or duplicated")
    equal(decisions[0]["outcome"], {"kind": selection_kind, "selected": selected["uid"]}, "concept choice differs")
    if name == "Choose":
        accepted = type(argument) is int and argument == 2
        candidate(model, observation, name, argument, flag,
                  "viable" if accepted else "rejected", "viable" if accepted else "pattern",
                  "accepted" if accepted else "Value", {facet(model.primary[name]["parameters"]["N"])}, literal=True)
    else:
        retained, decision = selection_records(model, observation, name, argument, flag)
        equal([retained["candidates"], decision["candidates"]], [[], []], "primary-only concept acquired a candidate")
    value = row["value"]
    require(isinstance(value, dict) and set(value) == {"outcome", "constant", "type", "facets", "failure", "execution_complete", "reusable", "contextual_limit", "contextual_cycle", "obligations", "cause_scope"}, "invalid retained value fields")
    require(value["execution_complete"] is True and value["reusable"] is True
            and value["contextual_limit"] is False and value["contextual_cycle"] is False, "concept value execution incomplete/contextual")
    equal([value["outcome"], value["constant"]], [expected["outcome"], expected["constant"]], "canonical concept value differs")
    # An unresolved value may retain an unknown type description. A pending
    # result does not establish that type inference completed successfully.
    if expected["outcome"] == "pending":
        require(encoded(value["type"]) in {encoded({"lists": 0, "leaf": leaf}) for leaf in (None, "boolean")}, "pending concept invented a concrete non-Boolean type")
    else:
        equal(value["type"], {"lists": 0, "leaf": None if expected["outcome"] == "hard" else "boolean"}, "concept value type differs")
    facets = array(value["facets"], "concept facet recipes missing")
    require(len(facets) == 6, "concept facet population differs")
    nodes = observation["retained"]["recipes"]
    proofs = [leaves(nodes, root) for root in facets]
    interface, truth = expected_causes(model, name, argument, flag, expected)
    require(leaves(nodes, row["interface_cause"]) == interface, "concept interface borrowed value dependence")
    require(proofs[0] == truth, "concept Boolean value dependence differs")
    if name != "Add":
        require(proofs[3] == interface, "typed concept validity borrowed Boolean value dependence")
    if expected["outcome"] == "hard":
        require(not any(proofs), "hard concept body failure leaked a rejection cause")
        position = model.text.index("N + 1 > 0")
        equal(value["failure"], {"code": expected["code"], "origin": "authored", "file": model.file,
              "line": model.text.count("\n", 0, position) + 1, "column": position - model.text.rfind("\n", 0, position),
              "source": model.anchor(position, position + len("N + 1 > 0"), "comparison")}, "concept body failure attribution differs")
    else:
        equal(value["failure"], None, "successful/pending concept invented a failure")
    require(value["cause_scope"] == (PENDING if expected["outcome"] == "pending" else "retained-concept-value-facets"), "concept causal availability differs")
    if expected["outcome"] == "pending":
        obligations = array(value["obligations"], "pending obligations missing")
        require(len(obligations) == 1, "pending concept operation missing or duplicated")
        expression = "Flag" if name == "Leaf" else "[N]"
        start = model.text.index(expression, model.body(name, argument)["node"][1])
        kind = "path" if name == "Leaf" else "postfix_part"
        context(model, obligations[0], name, argument, flag, model.anchor(start, start + len(expression), kind), obligation=True)
    else:
        equal(value["obligations"], [], "completed concept invented pending operations")


def check(request, observation):
    model, snapshot = Source(request), observation["retained"]
    work_schema(observation["work"])
    if "concepts" not in snapshot:
        return "unsupported", ["canonical concept observer is unavailable"]
    records = array(snapshot["concepts"], "concept records must be an array")
    if any(isinstance(row, dict) and isinstance(row.get("value"), dict) and row["value"].get("execution_complete") is False for row in records):
        return "unavailable", ["canonical concept execution is incomplete"]
    equal(snapshot["facet_order"], FACETS, "wrong concept facet order")
    nodes = array(snapshot["recipes"], "recipe DAG missing")
    for index, node in enumerate(nodes):
        require(isinstance(node, dict) and node.get("kind") in {"closed", "input", "join"}, "invalid recipe node")
        fields = {"closed": {"kind"}, "input": {"kind", "path", "facet"}, "join": {"kind", "left", "right"}}[node["kind"]]
        require(set(node) == fields, "invalid recipe node fields")
        if node["kind"] == "input":
            path = node["path"]
            require(isinstance(path, list) and len(path) == 1 and isinstance(path[0], list)
                    and len(path[0]) == 2 and path[0][0] == "root" and isinstance(path[0][1], str)
                    and path[0][1] in model.symbols, "recipe input is not an authored formal path")
        leaves(nodes, index)
    expected = {encoded(model.application(*unkey(key))): unkey(key) for key in model.cumulative()}
    require(len(records) == len(expected), "canonical concept demand population differs")
    for row in records:
        identity = encoded(row["application"])
        require(identity in expected, "unexpected or duplicate canonical concept application")
        name, argument, flag = expected.pop(identity)
        concept(model, row, name, argument, flag, observation)
    require(not expected, "demanded concept is missing")
    parent_controls(model, observation)
    counters = observation["work"]["concepts"]
    require(isinstance(counters, dict) and set(counters) == CONCEPT_COUNTERS
            and all(type(value) is int and value >= 0 for value in counters.values()), "invalid concept work counters")
    require(counters["bodies"] == len(records), "concept bodies were omitted or reevaluated")
    return "matched", []


def check_reuse(requests, actual):
    """Compare every warm query with its session's completed cold prefix."""
    rows = []
    for program in sorted({request["program"] for request in requests}):
        group = [r for r in requests if r["program"] == program]
        half = len(group) // 2
        baseline = actual.get(group[half - 1]["query"]["index"], {}).get("observation")
        for request in group[half:]:
            index = request["query"]["index"]
            observation = actual.get(index, {}).get("observation")
            status, reason = "matched", None
            try:
                require(isinstance(baseline, dict) and isinstance(observation, dict), "warm or cold observation missing")
                work_schema(baseline["work"])
                work_schema(observation["work"])
                equal({k: v for k, v in observation["work"].items() if k not in CALLER_WORK},
                      {k: v for k, v in baseline["work"].items() if k not in CALLER_WORK}, "warm query reran retained semantic work")
                equal(observation["retained"]["concepts"], baseline["retained"]["concepts"], "warm query changed canonical concept records")
                equal([observation["records_before"], observation["records_after"]],
                      [baseline["records_after"]] * 2, "warm selection population changed")
            except (KeyError, TypeError, ValueError) as error:
                status, reason = "different-or-unavailable", str(error)
            rows.append({"index": index, "status": status, "reason": reason})
    return {"denominator": len(rows), "matched": sum(r["status"] == "matched" for r in rows),
            "scope": "retained producer work and canonical records; existing caller projection/preflight counters excluded explicitly",
            "rows": rows}

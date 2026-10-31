"""Direct causal checks for the fixed atomic primary-requirement source cases.

These are semantic input/facet and reachability checks, not Python DAG equality.
Ownerless environment layer splitting and recipe join-tree shape are irrelevant;
lexical owners, actual bindings, reached states and decisive input facets are not.
"""
import re

if __package__:
    from .template_contextual import encoded
    from .template_retained_contexts import leaves, owned_layers, scalar
else:
    from template_contextual import encoded
    from template_retained_contexts import leaves, owned_layers, scalar


def builtin(name):
    return [f"<builtin>:0:builtin_type:{name}", [], False, [], [], None]


def boolean(value):
    return {"constant": {"kind": "boolean", "value": value}, "type": builtin("Boolean")}


def expected_states(case, alias):
    flag = {"Open": "pending", "Yes": "true", "No": "false"}.get(alias)
    if case == "exhausted-primary-false":
        return "absent", "false", "exhaustion-plus-primary", 1
    if case == "primary-only-false":
        return "absent", "false", "primary-requirement", 0
    if case == "declaration-only-exhausted":
        return "absent", "unreached", "exhaustion", 1
    if case == "unknown-entry-hard-default":
        return flag, "absent", "entry-requirement" if alias == "No" else "candidate", 0 if alias == "No" else 1
    if case == "unknown-entry-viable":
        return flag, "unreached", "entry-requirement" if alias == "No" else "closed", 0 if alias == "No" else 1
    if case == "selected-skips-local":
        return "absent", "unreached", "closed", 1
    if case == "unknown-local-fallback":
        return "absent", flag, "exhaustion-plus-primary" if alias == "No" else "closed", 1
    if case == "closed-local-after-true-entry":
        return ("false", "unreached", "entry-requirement", 0) if alias == "Soft" else ("true", "false", "primary-requirement", 0)
    if case == "hard-default-after-true-entry":
        return "true", "absent", "candidate", 1
    if case == "unknown-entry-ambiguity":
        return flag, "absent", "entry-requirement" if alias == "No" else "closed", 0 if alias == "No" else 2
    if case == "exhaustion-two-causes":
        return "absent", "false", "exhaustion-plus-primary", 1
    if case == "primary-only-local-pending":
        return "absent", flag, "primary-requirement" if alias == "No" else "closed", 0
    if case == "unknown-entry-hard-local":
        return flag, "unreached" if alias == "No" else "failure", "entry-requirement" if alias == "No" else "primary-requirement", 0
    if case == "unknown-entry-exhausted-local-false":
        return flag, "unreached" if alias == "No" else "false", "entry-requirement" if alias == "No" else "exhaustion-plus-primary", 0 if alias == "No" else 1
    if case == "unknown-entry-primary-local-true":
        return flag, "unreached" if alias == "No" else "true", "entry-requirement" if alias == "No" else "closed", 0
    raise ValueError("source case has no reviewed requirement invariants")


def model(request):
    source, file = request["files"][0]["source"], request["files"][0]["stable"]
    head = re.search(r"module Pick\[([^]]+)\]", source)
    owner = f"{file}:{head.start()}:module:Pick"
    end = min(position for position in [source.find("{", head.end()), source.find(";", head.end())] if position >= 0)
    clauses = {}
    for match in re.finditer(r"requires(?P<all> all)? (?P<expr>evaluate\((?P<value>[^)]*)\))", source[head.end():end]):
        start = head.end() + match.start("expr")
        clauses["entry" if match["all"] else "fallback"] = {
            "expression": match["value"], "source": {"file": file, "node": ["boolean_sequence", start, start + len(match["expr"])]}}
    formals, inputs = {}, []
    primary = []
    nonzero = {"unknown-entry-hard-default", "unknown-entry-viable", "hard-default-after-true-entry", "closed-local-after-true-entry"}
    for formal in re.finditer(r"(value|type) (\w+)", head[1]):
        name, position = formal[2], head.start(1) + formal.start()
        uid = f"{file}:{position}:parameter:{name}"
        formals[name] = uid
        if formal[1] == "type":
            value = builtin("Integer")
        else:
            number = 1 if request["case"] in nonzero else 0
            if request["case"] == "closed-local-after-true-entry" and request["alias"] == "Soft":
                number = -1
            value = scalar(number)
        inputs.append(value)
        primary.append([uid, value])
    environment = list(primary)
    outer_bindings = []
    layers = [{"owner": owner, "bindings": sorted(primary)}]
    scope_owners = [("owned", owner)]
    if source.startswith("module Outer"):
        outer = f"{file}:0:module:Outer"
        flag = f"{file}:{source.index('value Flag:')}:parameter:Flag"
        formals["Flag"] = flag
        binding = [[flag, boolean(request["alias"] == "Yes")]] if request["alias"] in ("Yes", "No") else []
        outer_bindings = binding
        environment.extend(binding)
        layers.append({"owner": outer, "bindings": binding})
        scope_owners.append(("owned", outer))
    layers.append({"owner": None, "bindings": []})
    scope_owners.extend([("file", file), ("builtins", None)])
    visible = [uid for name, uid in formals.items() if name != "Flag"]
    if source[end] == "{":
        body_end = source.index("}", end)
        for alias in re.finditer(r"alias (\w+)", source[end:body_end]):
            visible.append(f"{file}:{end + alias.start()}:name_alias:{alias[1]}")
    candidates = []
    for candidate in re.finditer(r"specialize\[([^]]*)\]\s+module Pick", source):
        parameters = {formal[2]: f"{file}:{candidate.start(1) + formal.start()}:parameter:{formal[2]}"
                      for formal in re.finditer(r"(value|type) (\w+)", candidate[1])}
        candidates.append({"uid": f"{file}:{candidate.start()}:module:Pick", "parameters": parameters,
                           "start": candidate.start()})
    family = ({"symbol": owner, "environment": outer_bindings} if outer_bindings
              else [owner, [], False, [], [], None])
    return {"source": source, "file": file, "owner": owner, "clauses": clauses, "candidates": candidates,
            "family": family, "primary_bindings": sorted(primary), "case": request["case"],
            "formals": formals, "inputs": inputs, "environment": sorted(environment),
            "layers": layers, "scope_owners": scope_owners, "visible": sorted(visible)}


def check_context(context, expected_source, expected):
    if context["source"] != expected_source:
        raise ValueError("requirement source anchor differs")
    if encoded(context["environment"]) != encoded(expected["environment"]):
        raise ValueError("requirement semantic bindings differ")
    if context["environment_layer_order"] != "inner-to-outer" or encoded(owned_layers(context["environment_layers"])) != encoded(expected["layers"]):
        raise ValueError("requirement lexical owner boundaries differ")
    scope = context["scope"]
    if scope["owner"] != expected["owner"] or scope["visible"] != expected["visible"]:
        raise ValueError("requirement authored scope differs")
    lineage = scope["lineage"]
    if [(item["role"], item["owner"]) for item in lineage] != expected["scope_owners"] or lineage[0]["visible"] != expected["visible"]:
        raise ValueError("requirement lexical scope chain differs")


def cause(expected, formal, facet="value"):
    return encoded([[["root", expected["formals"][formal]]], facet])


def check_application(application, expected):
    legacy = (expected["case"] == "selected-skips-local" or
              (expected["case"] == "unknown-entry-ambiguity" and isinstance(expected["family"], list)))
    if legacy:
        # The legacy identity projects a resolved type-only application onto its
        # selected implementation. Scalar arguments use the structured form.
        symbol, environment = expected["owner"], list(expected["primary_bindings"])
        if expected["case"] == "selected-skips-local":
            selected = expected["candidates"][0]
            symbol = selected["uid"]
            environment.append([selected["parameters"]["T"], builtin("Integer")])
        wanted = [symbol, [], False, sorted(environment), expected["inputs"], None]
    else:
        wanted = {"family": expected["family"], "arguments": expected["inputs"]}
    if encoded(application) != encoded(wanted):
        raise ValueError("canonical primary application family, bindings or inputs differ")


def authored_failure(expected, token, start):
    position = expected["source"].index(token, start)
    return {"code": "E_NAME", "origin": "authored", "file": expected["file"],
            "line": expected["source"].count("\n", 0, position) + 1,
            "column": position - expected["source"].rfind("\n", 0, position)}


def check_candidates(candidates, count, nodes, expected):
    if not isinstance(candidates, list) or len(candidates) != count:
        raise ValueError("entry requirement did not preserve candidate reachability")
    wanted_candidates = expected["candidates"][:count]
    if [item["candidate"] for item in candidates] != [item["uid"] for item in wanted_candidates]:
        raise ValueError("candidate identity or registration order differs")
    for candidate, declaration in zip(candidates, wanted_candidates):
        actual_cause = leaves(nodes, candidate["cause"])
        case = expected["case"]
        wanted_failure, defaults = None, []
        if case in ("unknown-entry-hard-default", "hard-default-after-true-entry"):
            status, wanted_cause = ("hard", "admission-or-default", "E_NAME"), set()
            wanted_failure = authored_failure(expected, "MissingDefault", declaration["start"])
        elif case in ("unknown-entry-viable", "selected-skips-local", "unknown-entry-ambiguity"):
            status = ("viable", "viable", "accepted")
            formal = "N" if case == "unknown-entry-viable" else "T"
            wanted_cause = {cause(expected, formal, "kind")}
            if case == "unknown-entry-viable":
                wanted_cause.add(cause(expected, "N", "type"))
                defaults = [(declaration["parameters"]["Next"], scalar(2),
                             [{cause(expected, "N")}, set(), set(), set(), {cause(expected, "N")}, set()])]
        else:
            status = ("rejected", "guard", "guard-false")
            wanted_cause = {cause(expected, "A" if case == "exhaustion-two-causes" else "N")}
        if (candidate["outcome"], candidate["stage"], candidate["reason"]) != status or actual_cause != wanted_cause:
            raise ValueError("candidate outcome, stage, reason or decisive cause differs")
        if encoded(candidate["failure"]) != encoded(wanted_failure):
            raise ValueError("candidate authored failure origin differs")
        if candidate["needed_for_choice"] is not True or encoded(candidate["obligations"]) != "[]":
            raise ValueError("candidate choice relevance or pending obligations differ")
        if candidate["cause_scope"] != "retained-final-cause":
            raise ValueError("candidate final cause availability differs")
        if not isinstance(candidate["defaults"], list) or len(candidate["defaults"]) != len(defaults):
            raise ValueError("candidate default evidence differs")
        for actual, (formal, value, facets) in zip(candidate["defaults"], defaults):
            if actual["formal"] != formal or encoded(actual["value"]) != encoded(value) or not isinstance(actual["facets"], list) or len(actual["facets"]) != 6:
                raise ValueError("candidate default binding differs")
            if [leaves(nodes, facet) for facet in actual["facets"]] != facets:
                raise ValueError("candidate default facets differ")


def check_requirement(record, phase, state, nodes, expected):
    reached = state not in ("absent", "unreached")
    if not isinstance(record["obligations"], list):
        raise ValueError("requirement obligations must be an array")
    if record["phase"] != phase or record["outcome"] != state or record["reached"] is not reached:
        raise ValueError("requirement reached/outcome/phase differs")
    scope = ("known-prerequisites; unresolved operations are separate obligations" if state == "pending"
             else "retained-requirement-cause")
    if record["cause_scope"] != scope:
        raise ValueError("requirement cause availability differs")
    clause = expected["clauses"].get(phase)
    check_context(record["context"], clause["source"] if clause else None, expected)
    if not reached:
        if record["cause"] is not None or record["failure"] is not None or record["obligations"]:
            raise ValueError("unexecuted requirement invented a cause or outcome")
        return
    expression = clause["expression"]
    wanted = set()
    if expression == "Flag" and state != "pending":
        wanted.add(cause(expected, "Flag"))
    elif expression in ("N > 0", "B > 0"):
        wanted.add(cause(expected, expression[0]))
    elif expression not in ("true", "false", "Flag", "MissingLocal"):
        raise ValueError("requirement expression has no reviewed cause rule")
    if leaves(nodes, record["cause"]) != wanted:
        raise ValueError("requirement decisive cause facets differ")
    if state == "failure":
        wanted_failure = authored_failure(expected, "MissingLocal", clause["source"]["node"][1])
        if encoded(record["failure"]) != encoded(wanted_failure):
            raise ValueError("requirement failure origin differs")
    elif record["failure"] is not None:
        raise ValueError("non-failing requirement has a diagnostic")
    if state == "pending":
        if len(record["obligations"]) != 1 or record["obligations"][0]["stage"] != "guard":
            raise ValueError("pending requirement lost its actual obligation")
        obligation = dict(record["obligations"][0])
        obligation.pop("stage")
        if encoded(obligation) != encoded(record["context"]):
            raise ValueError("pending requirement obligation lost its exact context")
    elif record["obligations"]:
        raise ValueError("resolved requirement has an unresolved obligation")


def check(request, observation):
    expected = model(request)
    snapshot = observation["retained"]
    nodes = snapshot["recipes"]
    for index in range(len(nodes)):
        leaves(nodes, index)
    for application in snapshot["applications"]:
        for phase in ("entry", "fallback"):
            record = application["requirements"][phase]
            state = record["outcome"]
            if state not in ("absent", "unreached", "true", "false", "pending", "failure"):
                raise ValueError("unknown requirement outcome")
            reached = state not in ("absent", "unreached")
            if not isinstance(record["obligations"], list):
                raise ValueError("requirement obligations must be an array")
            if record["phase"] != phase or record["reached"] is not reached:
                raise ValueError("inconsistent retained requirement status")
            if (record["context"]["source"] is None) != (state == "absent"):
                raise ValueError("requirement source presence contradicts its status")
            if reached:
                leaves(nodes, record["cause"])
            elif record["cause"] is not None or record["failure"] is not None or record["obligations"]:
                raise ValueError("unexecuted requirement invented work")
    applications = [app for app in snapshot["applications"]
                    if app["requirements"]["entry"]["context"]["scope"]["owner"] == expected["owner"]
                    and encoded(app["requirements"]["entry"]["context"]["environment"]) == encoded(expected["environment"])]
    if len(applications) != 1:
        raise ValueError("missing or duplicate retained primary for this source context")
    app = applications[0]
    check_application(app["application"], expected)
    entry, fallback, failure, candidate_count = expected_states(request["case"], request["alias"])
    for phase, state in [("entry", entry), ("fallback", fallback)]:
        check_requirement(app["requirements"][phase], phase, state, nodes, expected)
    if app["failure_cause"]["kind"] != failure:
        raise ValueError("selection borrowed the wrong failure cause")
    candidates = app["candidates"]
    check_candidates(candidates, candidate_count, nodes, expected)
    if failure == "candidate":
        candidate = candidates[0]
        if app["failure_cause"]["candidate"] != candidate["candidate"]:
            raise ValueError("independent hard candidate borrowed a successful entry cause")
    for phase in ("entry", "fallback"):
        count = sum(app["requirements"][phase]["reached"] for app in snapshot["applications"])
        work = observation["work"][phase + "_requirements"]
        if type(work) is not int or work != count:
            raise ValueError("requirement evaluation count does not match one retained result per application")
    if observation["observer_work_unchanged"] is not True:
        raise ValueError("observer changed resolver work")
    core = observation["work"]["core"]
    if set(core) != {"lookups", "provenance", "files_linked", "ancestry", "bindings", "pack_lookups", "specialization_nodes"} or any(type(value) is not int or value < 0 for value in core.values()):
        raise ValueError("observer omits or misrepresents Core work counters")
    return "matched", []

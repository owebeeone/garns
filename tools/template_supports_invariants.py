"""Direct causal/context checks for the four frozen scalar supports sources.

Expectations come from authored declarations and the reviewed scalar rules, not
captured JSON. Recipe tree shape and ownerless environment splitting may vary.
This checks each snapshot; cross-query reuse/work deltas belong to the caller.
"""
import re

if __package__:
    from .template_primary_contexts import encoded, require
    from .template_primary_invariants import boolean
    from .template_retained_contexts import FACETS, leaves, owned_layers, scalar
    from .template_supports_contexts import CORE_COUNTERS, cases
else:
    from template_primary_contexts import encoded, require
    from template_primary_invariants import boolean
    from template_retained_contexts import FACETS, leaves, owned_layers, scalar
    from template_supports_contexts import CORE_COUNTERS, cases


PENDING = "known-prerequisites; unresolved operations are separate obligations"
SUPPORT_PENDING = "known-prerequisites; unresolved operation is in candidate obligations"
FAILURE_SCOPE = "actual preparation or child diagnostic before support classification"


def equal(actual, expected, message):
    require(encoded(actual) == encoded(expected), message)


def array(value, message):
    require(isinstance(value, list), message)
    return value


def unavailable(value):
    return (isinstance(value, dict) and set(value) == {"unavailable"} and
            isinstance(value["unavailable"], str) and bool(value["unavailable"].strip()))


def diagnostic(value, file, *, incomplete=False):
    fields = {"code", "file", "line", "column", "source"} | ({"origin"} if incomplete else set())
    require(isinstance(value, dict) and set(value) == fields and isinstance(value["code"], str) and value["code"].startswith("E_"), "invalid actual diagnostic fields")
    if incomplete and value["origin"] == "current-caller":
        equal([value["file"], value["line"], value["column"], value["source"]], ["", 0, 0, None], "canonical caller failure retained stale coordinates")
        require(type(value["line"]) is int and type(value["column"]) is int, "invalid canonical caller coordinates")
        return
    require(not incomplete or value["origin"] == "authored", "invalid failure origin")
    require(value["file"] == file and all(type(value[key]) is int and value[key] > 0 for key in ("line", "column")), "invalid authored failure coordinates")
    anchor = value["source"]
    if anchor is not None and not unavailable(anchor):
        require(isinstance(anchor, dict) and set(anchor) == {"file", "node"} and anchor["file"] == file, "invalid diagnostic source")
        node = anchor["node"]
        require(isinstance(node, list) and len(node) == 3 and isinstance(node[0], str) and all(type(offset) is int and offset >= 0 for offset in node[1:]) and node[1] <= node[2], "invalid diagnostic source span")


class Source:
    """Small source model limited to the pinned declarations, with exact offsets."""

    def __init__(self, request):
        self.text, self.file = request["files"][0]["source"], request["files"][0]["stable"]
        self.case, self.declarations = request["case"], []
        pattern = r"(?:(?P<special>specialize)\[(?P<captures>[^]]*)\]\s+)?module (?P<name>\w+)(?:\[(?P<parameters>[^]]*)\])?"
        for match in re.finditer(pattern, self.text):
            opening = self.text.index("{", match.end())
            depth, end = 1, opening + 1
            while depth:
                depth += (self.text[end] == "{") - (self.text[end] == "}")
                end += 1
            group = "captures" if match["special"] else "parameters"
            parameters = {}
            for formal in re.finditer(r"value (\w+):", match[group] or ""):
                parameters[formal[1]] = self.uid(match.start(group) + formal.start(), "parameter", formal[1])
            declaration = {"name": match["name"], "candidate": bool(match["special"]),
                           "uid": self.uid(match.start(), "module", match["name"]),
                           "parameters": parameters, "opening": opening, "end": end,
                           "start": match.start(), "header_end": match.end(), "visible": list(parameters.values())}
            declaration["parent"] = self.owner(match.start())
            self.declarations.append(declaration)
        for declaration in self.declarations:
            if not declaration["candidate"]:
                owner = declaration["parent"]
                if owner is not None:
                    owner["visible"].append(declaration["uid"])
        for alias in re.finditer(r"alias (\w+)", self.text):
            owner = self.owner(alias.start())
            if owner is not None:
                owner["visible"].append(self.uid(alias.start(), "name_alias", alias[1]))
        for declaration in self.declarations:
            declaration["visible"].sort()
        self.primary = {d["name"]: d for d in self.declarations if not d["candidate"]}
        self.special = {d["name"]: d for d in self.declarations if d["candidate"]}
        self.file_visible = sorted(d["uid"] for d in self.declarations if not d["candidate"] and d["parent"] is None)
        self.symbols = {uid for d in self.declarations for uid in d["parameters"].values()}

    def uid(self, position, kind, name):
        return f"{self.file}:{position}:{kind}:{name}"

    def owner(self, position):
        owners = [d for d in self.declarations if d["opening"] < position < d["end"]]
        return max(owners, key=lambda d: d["opening"]) if owners else None

    def anchor(self, start, end, kind="boolean_sequence"):
        return {"file": self.file, "node": [kind, start, end]}

    def clause(self, declaration, phase):
        header = self.text[declaration["header_end"]:declaration["opening"]]
        pattern = r"requires(?P<all> all)? (?P<expression>evaluate\([^)]*\))"
        for match in re.finditer(pattern, header):
            if ("entry" if match["all"] else "fallback") == phase:
                start = declaration["header_end"] + match.start("expression")
                return self.anchor(start, start + len(match["expression"]))
        return None

    def operand(self, declaration):
        match = re.search(r"supports\(([^)]+)\)", self.text[declaration["header_end"]:declaration["opening"]])
        require(match is not None, "candidate has no reviewed support operation")
        start = declaration["header_end"] + match.start(1)
        return self.anchor(start, start + len(match[1]))

    def outer(self, flag):
        if "Outer" not in self.primary or flag is None:
            return []
        return [[self.primary["Outer"]["parameters"]["Flag"], boolean(flag)]]

    def application(self, name, values, flag=None):
        declaration, outer = self.primary[name], self.outer(flag)
        family = ({"symbol": declaration["uid"], "environment": outer} if outer else
                  [declaration["uid"], [], False, [], [], None])
        return {"family": family, "arguments": [scalar(value) for value in values]}

    def frames(self, name, values, flag, candidate=False):
        primary = self.primary[name]
        frames = [{"owner": primary["uid"], "bindings": sorted([[uid, scalar(value)] for uid, value in zip(primary["parameters"].values(), values)])}]
        if candidate:
            declaration = self.special[name]
            bindings = [[uid, scalar(value)] for uid, value in zip(declaration["parameters"].values(), values)]
            frames.insert(0, {"owner": declaration["uid"], "bindings": sorted(bindings)})
        if "Outer" in self.primary:
            frames.append({"owner": self.primary["Outer"]["uid"], "bindings": self.outer(flag)})
        return frames + [{"owner": None, "bindings": []}]

    def context(self, actual, name, values, flag, anchor, candidate=False):
        require(isinstance(actual, dict) and set(actual) == {"source", "scope", "environment", "environment_layers", "environment_layer_order"}, "invalid operation context fields")
        equal(actual["source"], anchor, "operation source anchor differs")
        frames = self.frames(name, values, flag, candidate)
        bindings = sorted(binding for frame in frames for binding in frame["bindings"])
        equal(actual["environment"], bindings, "semantic bindings differ")
        seen = set()
        for layer in array(actual["environment_layers"], "environment layers must be an array"):
            require(isinstance(layer, dict) and set(layer) == {"owner", "bindings"}, "invalid environment layer")
            for binding in array(layer["bindings"], "layer bindings must be an array"):
                require(isinstance(binding, list) and len(binding) == 2 and isinstance(binding[0], str) and binding[0] not in seen, "duplicate or malformed layer binding")
                seen.add(binding[0])
        require(actual["environment_layer_order"] == "inner-to-outer", "wrong environment layer order")
        equal(owned_layers(actual["environment_layers"]), frames, "lexical environment owners differ")
        declaration = self.special[name] if candidate else self.primary[name]
        scope = actual["scope"]
        require(isinstance(scope, dict) and set(scope) == {"owner", "visible", "lineage"}, "invalid authored scope")
        equal(scope["owner"], declaration["uid"], "authored scope owner differs")
        equal(scope["visible"], declaration["visible"], "authored visible symbols differ")
        expected = []
        while declaration is not None:
            expected.append(("owned", declaration["uid"], declaration["visible"]))
            declaration = declaration["parent"]
        expected.extend([("file", self.file, self.file_visible), ("builtins", None, None)])
        lineage = array(scope["lineage"], "scope lineage must be an array")
        require(len(lineage) == len(expected), "scope lineage length differs")
        for layer, (role, owner, visible) in zip(lineage, expected):
            require(isinstance(layer, dict) and set(layer) == {"role", "owner", "visible"}, "invalid scope lineage layer")
            equal([layer["role"], layer["owner"]], [role, owner], "scope lineage owner differs")
            names = array(layer["visible"], "visible names must be an array")
            require(all(isinstance(name, str) for name in names) and names == sorted(set(names)), "invalid visible names")
            if visible is not None:
                equal(names, visible, "ancestor visible symbols differ")

    def failure(self, code, anchor, origin=False):
        # Canonical support diagnostics belong to the stored operand operation;
        # the root comparator separately checks the current caller's bracket.
        position = anchor["node"][1]
        result = {"code": code, "file": self.file, "line": self.text.count("\n", 0, position) + 1,
                  "column": position - self.text.rfind("\n", 0, position)}
        result.update({"origin": "authored"} if origin else {"source": anchor})
        return result


def facet(uid, name="value"):
    return encoded([[["root", uid]], name])


def universe(model):
    if model.case == "shared-child-current-caller":
        return [("Parent", [x, tag], None) for x in (-1, 1) for tag in (0, 1)] + [("Literal", [1], None)] + [("Child", [x], None) for x in (-1, 1)]
    if model.case == "closed-local-after-true-entry":
        return [(name, [x], None) for name in ("Choose", "Pick") for x in (-1, 1)]
    return [(name, [1], flag) for name in ("Parent", "Child") for flag in (None, False, True)]


def target(request):
    case, alias = request["case"], request["alias"]
    if case == "shared-child-current-caller":
        if alias.startswith("Direct"):
            return "Child", [-1], None
        if alias == "Hard":
            return "Literal", [1], None
        return "Parent", [1 if alias.startswith("Yes") else -1, int(alias.endswith("Peer"))], None
    if case == "closed-local-after-true-entry":
        return ("Pick" if alias == "Direct" else "Choose"), [-1 if alias == "Soft" else 1], None
    return "Parent", [1], {"Open": None, "Yes": True, "No": False}[alias]


def requirement(model, record, name, values, flag, phase, state, nodes):
    require(isinstance(record, dict), "requirement must be an object")
    reached = state not in ("absent", "unreached")
    equal([record["phase"], record["outcome"]], [phase, state], "requirement phase/outcome differs")
    require(record["reached"] is reached, "requirement reachability differs")
    require(record["cause_scope"] == (PENDING if state == "pending" else "retained-requirement-cause"), "requirement cause availability differs")
    anchor = model.clause(model.primary[name], phase)
    model.context(record["context"], name, values, flag, anchor)
    equal(record["failure"], None, "atomic requirement invented a failure")
    expected = set()
    if reached and phase == "entry" and state != "pending":
        uid = model.primary["Outer"]["parameters"]["Flag"] if "Outer" in model.primary else model.primary[name]["parameters"]["N"]
        expected = {facet(uid)}
    if reached:
        require(leaves(nodes, record["cause"]) == expected, "requirement decisive facets differ")
    else:
        equal(record["cause"], None, "unexecuted requirement invented a cause")
    wanted = [{**record["context"], "stage": "guard"}] if state == "pending" else []
    equal(record["obligations"], wanted, "requirement unresolved operation differs")


def candidate(model, actual, name, values, flag, nodes, applications, identities):
    require(isinstance(actual, dict) and set(actual) == {"candidate", "stage", "outcome", "reason", "failure", "cause", "defaults", "needed_for_choice", "obligations", "supports", "cause_scope"}, "invalid candidate fields")
    declaration = model.special[name]
    equal(actual["candidate"], declaration["uid"], "candidate identity or order differs")
    require(actual["needed_for_choice"] is True, "candidate choice relevance differs")
    equal(actual["defaults"], [], "unexpected captured defaults")
    if name == "Child":
        start = model.text.index("MissingDefault")
        anchor = model.anchor(start, start + len("MissingDefault"), "name")
        equal([actual["outcome"], actual["stage"], actual["reason"]], ["hard", "admission-or-default", "E_NAME"], "independent default failure differs")
        equal(actual["failure"], model.failure("E_NAME", anchor, True), "default failure attribution differs")
        equal(actual["supports"], [], "unreached child support invented")
        equal(actual["obligations"], [], "hard default invented obligations")
        require(not leaves(nodes, actual["cause"]) and actual["cause_scope"] == "retained-final-cause", "hard default borrowed a cause")
        return 0, None
    support = array(actual["supports"], "supports must be an array")
    require(len(support) == 1, "actual support operation missing or duplicated")
    support = support[0]
    require(isinstance(support, dict) and set(support) == {"operation_ordinal", "outcome", "context", "child", "child_failure", "cause", "cause_scope", "failure_scope"}, "invalid support fields")
    require(type(support["operation_ordinal"]) is int and support["operation_ordinal"] == 0, "support operation order differs")
    anchor = model.operand(declaration)
    model.context(support["context"], name, values, flag, anchor, candidate=True)
    if support["child"] is None:
        require(support["outcome"] in ("true", "false", "pending", "hard"), "unknown support outcome")
        leaves(nodes, support["cause"])
        require(support["failure_scope"] == FAILURE_SCOPE, "support diagnostic availability differs")
        if support["child_failure"] is not None:
            diagnostic(support["child_failure"], model.file)
        return 1, "support preparation without a child is outside the four-source causal rules"
    child_name = "Pick" if name == "Choose" else "Child"
    child_values = [-1] if name == "Literal" else values[:1]
    child_identity = model.application(child_name, child_values, flag)
    child = support["child"]
    require(isinstance(child, dict) and set(child) == {"application", "primary", "environment", "selection_index", "selection_availability"}, "invalid child edge fields")
    equal(child["application"], child_identity, "child family or inputs differ")
    equal(child["primary"], model.primary[child_name]["uid"], "child primary differs")
    equal(child["environment"], sorted(binding for frame in model.frames(child_name, child_values, flag) for binding in frame["bindings"]), "child environment differs")
    index = child["selection_index"]
    require(type(index) is int and 0 <= index < len(applications), "missing or invalid child selection edge")
    require(child["selection_availability"] == "retained" and identities[index] == encoded(child_identity), "child edge points to a different selection")
    if applications[index]["execution_complete"] is False:
        require(support["outcome"] in ("true", "false", "pending", "hard"), "unknown support outcome")
        leaves(nodes, support["cause"])
        if support["child_failure"] is not None:
            diagnostic(support["child_failure"], model.file)
        return 1, "support child execution aborted before a complete retained trace"
    if model.case == "pending-child-entry":
        outcome = "pending" if flag is None else "true" if flag else "false"
    elif model.case == "child-independent-default":
        outcome = "false" if flag is False else "hard"
    else:
        outcome = "hard" if name == "Literal" or (name == "Choose" and values[0] > 0) else "true" if values[0] > 0 else "false"
    require(support["outcome"] == outcome, "support outcome differs")
    cause = set()
    if outcome in ("true", "false"):
        uid = model.primary["Outer"]["parameters"]["Flag"] if "Outer" in model.primary else model.primary[name]["parameters"]["X"]
        cause = {facet(uid)}
    require(leaves(nodes, support["cause"]) == cause, "support decisive facets differ")
    require(support["cause_scope"] == (SUPPORT_PENDING if outcome == "pending" else "retained-support-cause") and support["failure_scope"] == FAILURE_SCOPE, "support cause/failure availability differs")
    code = "E_NAME" if model.case == "child-independent-default" and outcome == "hard" else "E_TEMPLATE_REQUIREMENT"
    failure_anchor = anchor
    if code == "E_NAME":
        start = model.text.index("MissingDefault")
        failure_anchor = model.anchor(start, start + len("MissingDefault"), "name")
    equal(support["child_failure"], model.failure(code, failure_anchor) if outcome in ("false", "hard") else None, "child diagnostic attribution differs")
    statuses = {"true": ["viable", "viable", "accepted"], "false": ["rejected", "guard", "guard-false"], "pending": ["pending", "pending", "unresolved"], "hard": ["hard", "guard", code]}
    equal([actual["outcome"], actual["stage"], actual["reason"]], statuses[outcome], "parent candidate status differs")
    equal(actual["failure"], model.failure(code, failure_anchor, True) if outcome == "hard" else None, "parent failure attribution differs")
    equal(actual["obligations"], [{**support["context"], "stage": "guard"}] if outcome == "pending" else [], "parent unresolved support obligation differs")
    if outcome in ("true", "pending"):
        cause |= {facet(uid, kind) for uid in model.primary[name]["parameters"].values() for kind in ("kind", "type")}
    require(leaves(nodes, actual["cause"]) == cause, "parent candidate decisive facets differ")
    require(actual["cause_scope"] == (PENDING if outcome == "pending" else "retained-final-cause"), "parent cause availability differs")
    return 1, None


def _check(request, observation):
    fixtures = {case["name"]: case for case in cases()}
    if request["case"] not in fixtures:
        return "unsupported", ["source is outside the four reviewed supports cases"]
    fixture = fixtures[request["case"]]
    equal(request["files"][0]["source"], fixture["source"], "supports source differs from frozen fixture")
    require(request["alias"] in fixture["orders"][0], "unreviewed source query")
    model = Source(request)
    snapshot = observation["retained"]
    equal(snapshot["facet_order"], FACETS, "recipe facet ordering differs")
    nodes = array(snapshot["recipes"], "recipe nodes must be an array")
    for index, node in enumerate(nodes):
        require(isinstance(node, dict), "recipe node must be an object")
        kind = node["kind"]
        fields = {"closed": {"kind"}, "input": {"kind", "path", "facet"}, "join": {"kind", "left", "right"}}
        require(kind in fields and set(node) == fields[kind], "invalid recipe node fields")
        if kind == "input":
            path = node["path"]
            require(isinstance(path, list) and len(path) == 1 and isinstance(path[0], list) and len(path[0]) == 2 and path[0][0] == "root" and isinstance(path[0][1], str) and path[0][1] in model.symbols, "recipe input is outside the authored scalar roots")
        leaves(nodes, index)
    applications = array(snapshot["applications"], "retained applications must be an array")
    allowed = {encoded(model.application(*descriptor)): descriptor for descriptor in universe(model)}
    identities = [encoded(application["application"]) for application in applications]
    require(len(set(identities)) == len(identities), "duplicate canonical child or parent selection")
    require(all(identity in allowed for identity in identities), "application family, inputs or outer bindings differ")
    require(encoded(model.application(*target(request))) in identities, "current query retained application missing")
    counts, support_count, unsupported = {"entry": 0, "fallback": 0}, 0, []
    for application, identity in zip(applications, identities):
        complete = application["execution_complete"]
        require(type(complete) is bool, "execution completeness must be Boolean")
        if not complete:
            require(unavailable(application["candidates"]) and unavailable(application["requirements"]), "incomplete execution invented candidate or requirement reachability")
            equal(application["failure_cause"], {"kind": "unavailable"}, "incomplete execution invented a failure cause")
            diagnostic(application["failure"], model.file, incomplete=True)
            unsupported.append("execution aborted before a complete retained trace")
            continue
        name, values, flag = allowed[identity]
        entry, fallback, failure, wanted_candidates = "absent", "absent", {"kind": "closed"}, []
        if name in ("Child", "Pick"):
            entry = ("pending" if flag is None else "true" if flag else "false") if "Outer" in model.primary else "true" if values[0] > 0 else "false"
            if entry == "false":
                failure = {"kind": "entry-requirement"}
            if name == "Pick":
                fallback = "unreached" if entry == "false" else "false"
                if entry == "true":
                    failure = {"kind": "primary-requirement"}
            if model.case == "child-independent-default" and entry != "false":
                wanted_candidates = [model.special[name]["uid"]]
                failure = {"kind": "candidate", "candidate": wanted_candidates[0]}
        else:
            wanted_candidates = [model.special[name]["uid"]]
            hard = name == "Literal" or (name == "Choose" and values[0] > 0) or (model.case == "child-independent-default" and flag is not False)
            if hard:
                failure = {"kind": "candidate", "candidate": wanted_candidates[0]}
        requirements = application["requirements"]
        require(isinstance(requirements, dict) and set(requirements) == {"entry", "fallback"}, "missing or invalid requirement records")
        for phase, state in (("entry", entry), ("fallback", fallback)):
            requirement(model, requirements[phase], name, values, flag, phase, state, nodes)
            counts[phase] += int(state not in ("absent", "unreached"))
        equal(application["failure_cause"], failure, "selection failure cause differs")
        candidates = array(application["candidates"], "candidate records must be an array")
        equal([item["candidate"] for item in candidates], wanted_candidates, "candidate reachability or authoritative order differs")
        for actual in candidates:
            count, uncovered = candidate(model, actual, name, values, flag, nodes, applications, identities)
            support_count += count
            if uncovered:
                unsupported.append(uncovered)
    work = observation["work"]
    require(observation["observer_work_unchanged"] is True, "observer changed resolver work")
    core = work["core"]
    require(isinstance(core, dict) and set(core) == CORE_COUNTERS and all(type(value) is int and value >= 0 for value in core.values()), "invalid observer Core counters")
    for key, count in [("retained_supports", support_count)] + [(phase + "_requirements", count) for phase, count in counts.items()]:
        require(type(work[key]) is int and work[key] >= 0, "invalid retained work counter")
        if not unsupported:
            require(work[key] == count, "retained work does not match one evaluation per canonical record")
    return ("unsupported", sorted(set(unsupported))) if unsupported else ("matched", [])


def check(request, observation):
    try:
        return _check(request, observation)
    except (KeyError, IndexError, TypeError, AttributeError) as error:
        raise ValueError(f"malformed supports observation: {error}") from error

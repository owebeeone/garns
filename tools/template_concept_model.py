"""Independent identities and demand sets for four pinned concept sources.

No native snapshot or Python reference observation is an input. This models the
authored fixture subset and its normative acceptance assertions; it is not a
general evaluator, an approval mask, or a claim about reference behavior.
"""
import hashlib
import json
from pathlib import Path
import re


FIXTURES = Path(__file__).resolve().parents[1] / "tests/fixtures/template_concept_cases.json"
FIXTURE_SHA = "a852aa1416b5a028ed4c9c30d71a53201d7aa9b1a124ba7069424aef2d83e03a"
DECLARATION = re.compile(r"\b(?:(?P<special>specialize)(?:\[(?P<captures>[^]]*)\])?\s+)?"
                         r"(?P<kind>concept|module)\s+(?P<name>\w+)(?:\[(?P<header>[^]]*)\])?")
FORMAL = re.compile(r"\bvalue\s+(?P<name>\w+)(?:\s*:\s*(?P<type>Integer|Boolean))?"
                    r"(?:\s*=\s*(?P<default>true|false|-?\d+))?")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def builtin(name):
    return [f"<builtin>:0:builtin_type:{name}", [], False, [], [], None]


def scalar(value):
    if type(value) is bool:
        return {"constant": {"kind": "boolean", "value": value}, "type": builtin("Boolean")}
    require(type(value) is int, "expected a literal Boolean or Integer")
    return {"constant": {"kind": "integer", "value": str(value)}, "type": builtin("Integer")}


def key(name, argument, flag=None):
    """Typed hashable demand key: Python bool/int equality must not merge apps."""
    require(isinstance(name, str) and name, "missing concept name")
    require(flag is None or type(flag) is bool, "ambient Flag must be Boolean or open")
    value = scalar(argument)["constant"]
    return name, (value["kind"], value["value"]), flag


def unkey(value):
    require(isinstance(value, tuple) and len(value) == 3, "invalid demand key")
    name, typed, flag = value
    require(isinstance(typed, tuple) and len(typed) == 2, "invalid typed argument")
    if typed[0] == "boolean":
        require(type(typed[1]) is bool, "Boolean key is not a Boolean")
        argument = typed[1]
    else:
        require(typed[0] == "integer" and isinstance(typed[1], str), "invalid Integer key")
        require(re.fullmatch(r"0|-?[1-9][0-9]*", typed[1]) is not None, "noncanonical Integer key")
        argument = int(typed[1])
    require(key(name, argument, flag) == value, "noncanonical demand key")
    return name, argument, flag


def _literal(text):
    return {"true": True, "false": False}[text] if text in {"true", "false"} else int(text)


class Source:
    """Pinned source ownership, selected body context, and demanded population."""

    scalar, key, unkey = staticmethod(scalar), staticmethod(key), staticmethod(unkey)

    def __init__(self, request):
        raw = FIXTURES.read_bytes()
        require(hashlib.sha256(raw).hexdigest() == FIXTURE_SHA, "concept source fixture pin differs")
        fixtures = json.loads(raw)
        require(isinstance(request, dict) and isinstance(request.get("files"), list)
                and len(request["files"]) == 1, "one authored source is required")
        self.request, self.case = request, request["case"]
        matching = [(i, case) for i, case in enumerate(fixtures) if case["name"] == self.case]
        require(len(matching) == 1, "unknown concept fixture case")
        self.case_index, self.fixture = matching[0]
        self.text, self.file = request["files"][0]["source"], request["files"][0]["stable"]
        require(self.text == self.fixture["source"] and isinstance(self.file, str) and self.file,
                "source differs from the pinned authored fixture")
        self.base_index = sum(len(order) for case in fixtures[:self.case_index] for order in case["orders"])
        self.declarations, self.aliases = [], {}
        for match in DECLARATION.finditer(self.text):
            group = "captures" if match["special"] else "header"
            parameters, defaults, types = {}, {}, {}
            for formal in FORMAL.finditer(match[group] or ""):
                name = formal["name"]
                parameters[name] = self.uid(match.start(group) + formal.start(), "parameter", name)
                types[name] = formal["type"]
                if formal["default"] is not None:
                    defaults[name] = _literal(formal["default"])
            if match["kind"] == "module":
                opening = self.text.index("{", match.end())
                depth, end = 1, opening + 1
                while depth:
                    require(end < len(self.text), "unclosed authored module")
                    depth += (self.text[end] == "{") - (self.text[end] == "}")
                    end += 1
                body = None
            else:
                assignment = re.match(r"\s*=\s*", self.text[match.end():])
                require(assignment is not None, "concept has no authored body")
                opening = match.end() + assignment.end()
                end = self.text.find("\n", opening)
                end = len(self.text) if end < 0 else end
                end = len(self.text[:end].rstrip().rstrip(";"))
                body = self.anchor(opening, end)
            self.declarations.append({"name": match["name"], "kind": match["kind"],
                "candidate": bool(match["special"]), "uid": self.uid(match.start(), match["kind"], match["name"]),
                "start": match.start(), "header_end": match.end(), "opening": opening, "end": end,
                "parameters": parameters, "defaults": defaults, "parameter_types": types,
                "pattern": match["header"] if match["special"] else None,
                "body": body, "visible": list(parameters.values())})
        for declaration in self.declarations:
            declaration["parent"] = self.owner(declaration["start"])
            if not declaration["candidate"] and declaration["parent"] is not None:
                declaration["parent"]["visible"].append(declaration["uid"])
        for match in re.finditer(r"\balias\s+(\w+)\s*=\s*", self.text):
            end = min((p for marker in (";", "\n", "}") if (p := self.text.find(marker, match.end())) >= 0),
                      default=len(self.text))
            end = len(self.text[:end].rstrip())
            owner = self.owner(match.start())
            declaration = {"uid": self.uid(match.start(), "name_alias", match[1]), "name": match[1],
                           "start": match.start(), "parent": owner, "source": self.anchor(match.end(), end)}
            self.aliases.setdefault(match[1], []).append(declaration)
            if owner is not None:
                owner["visible"].append(declaration["uid"])
        for declaration in self.declarations:
            declaration["visible"].sort()
        self.primary = {d["name"]: d for d in self.declarations if not d["candidate"]}
        self.special = {d["name"]: d for d in self.declarations if d["candidate"]}
        self.file_visible = sorted(d["uid"] for d in self.declarations if d["parent"] is None and not d["candidate"])
        self.symbols = {uid for d in self.declarations for uid in d["parameters"].values()}

    def uid(self, position, kind, name):
        return f"{self.file}:{position}:{kind}:{name}"

    def anchor(self, start, end, kind="boolean_sequence"):
        return {"file": self.file, "node": [kind, start, end]}

    def owner(self, position):
        owners = [d for d in self.declarations if d["kind"] == "module" and d["opening"] < position < d["end"]]
        return max(owners, key=lambda d: d["opening"]) if owners else None

    def selected(self, name, argument):
        primary = self.primary[name]
        scalar(argument)
        if primary["kind"] == "concept" and name in self.special:
            candidate = self.special[name]
            require(candidate["pattern"] == "2" and not candidate["parameters"], "unknown concept specialization")
            if type(argument) is int and argument == 2:
                return candidate
        return primary

    def body(self, name, argument):
        declaration = self.selected(name, argument)
        require(declaration["kind"] == "concept", "only concepts have modeled condition bodies")
        return declaration["body"]

    def lineage(self, declaration):
        result = []
        while declaration is not None:
            result.append({"role": "owned", "owner": declaration["uid"], "visible": declaration["visible"]})
            declaration = declaration["parent"]
        return result + [{"role": "file", "owner": self.file, "visible": self.file_visible},
                         {"role": "builtins", "owner": None, "visible": None}]

    def outer(self, name, flag):
        require(flag is None or type(flag) is bool, "ambient Flag must be Boolean or open")
        owner = self.primary[name]["parent"]
        if owner is None:
            require(flag is None, "top-level application cannot acquire an ambient Flag")
            return []
        require(owner["name"] == "Outer", "unmodeled lexical owner")
        return [] if flag is None else [[owner["parameters"]["Flag"], scalar(flag)]]

    def application(self, name, argument, flag=None):
        declaration, outer = self.primary[name], self.outer(name, flag)
        family = ({"symbol": declaration["uid"], "environment": outer} if outer else
                  [declaration["uid"], [], False, [], [], None])
        return {"family": family, "arguments": [scalar(argument)]}

    def frames(self, name, argument, flag=None, candidate=False):
        primary = self.primary[name]
        outer = self.outer(name, flag)
        require(len(primary["parameters"]) == 1, "expected one primary scalar argument")
        result = [{"owner": primary["uid"], "bindings": [[next(iter(primary["parameters"].values())), scalar(argument)]]}]
        selected = self.special[name] if candidate else self.selected(name, argument)
        if selected is not primary:
            bindings = [[uid, scalar(argument)] for uid in selected["parameters"].values()]
            result.insert(0, {"owner": selected["uid"], "bindings": sorted(bindings)})
        if primary["parent"] is not None:
            result.append({"owner": primary["parent"]["uid"], "bindings": outer})
        return result + [{"owner": None, "bindings": []}]

    def bindings(self, name, argument, flag=None, candidate=False):
        return sorted(binding for frame in self.frames(name, argument, flag, candidate) for binding in frame["bindings"])

    def demanded(self, alias):
        require(alias in self.fixture["direct_outcomes"], "unknown authored query alias")
        if self.case == "nested-values-and-validity":
            chains = lambda n: {key(name, n) for name in ("Choose", "Mid", "Leaf")}
            return {"Positive": chains(1), "Negative": chains(0), "SelectedFalse": {key("Choose", 2)},
                    "Default": chains(self.primary["Choose"]["defaults"]["N"]),
                    "Implicit": {key("Bare", 99)} | chains(self.primary["Choose"]["defaults"]["N"]),
                    "ValidFalse": {key("Valid", 2), key("Choose", 2)}}[alias]
        if self.case == "ambient-pending-body":
            flag = {"OpenValue": None, "Open": None, "YesValue": True, "Yes": True, "NoValue": False, "No": False}[alias]
            return {key("Mid", 1, flag), key("Leaf", 1, flag)}
        if self.case == "truth-versus-validity-causes":
            return {key("Leaf", 1)}
        require(self.case == "authored-concept-body-error", "unknown normative demand case")
        return {key("Add", 1 if alias == "Good" else False)}

    def prefix_demands(self, aliases):
        require(isinstance(aliases, (list, tuple)), "query prefix must be an ordered sequence")
        result = set()
        for alias in aliases:
            result.update(self.demanded(alias))
        return result

    def query_prefix(self):
        """The validated ordered session prefix, including repeated warm calls."""
        program, index = self.request.get("program"), self.request.get("query", {}).get("index")
        require(type(program) is int and type(index) is int, "query prefix requires program and observation index")
        order_number = program - self.case_index * 2
        require(order_number in (0, 1), "program does not belong to the source case")
        order = self.fixture["orders"][order_number]
        position = index - self.base_index - sum(map(len, self.fixture["orders"][:order_number]))
        require(0 <= position < len(order) and order[position] == self.request.get("alias"), "query prefix/order differs")
        return order[:position + 1]

    def cumulative(self):
        return self.prefix_demands(self.query_prefix())

    def first_demand(self, name, argument, flag=None):
        """Exact first call and lexical scope from the pinned query prefix.

        Every explicit application points to its final bracket; an implicit
        default call points to its bare path. Repeated callers of a cached typed
        application cannot replace its first site.
        No resolver observation or captured reference supplies these locations.
        """
        demand = key(name, argument, flag)
        first = next((alias for alias in self.query_prefix() if demand in self.demanded(alias)), None)
        require(first is not None, "concept has not been demanded in this query prefix")

        def alias_owner(alias, parent="Test"):
            choices = [declaration for declaration in self.aliases[alias]
                       if declaration["parent"] is self.primary[parent]]
            require(len(choices) == 1, "first demand has no unique authored alias")
            return {**choices[0], "visible": []}

        def result(owner, start, end, kind):
            return {"source": self.anchor(start, end, kind), "scope_lineage": self.lineage(owner)}

        def bracket(owner):
            start, end = owner["source"]["node"][1:]
            expression = self.text[start:end]
            require(re.fullmatch(re.escape(name) + r"\[(?:-?\d+|true|false)?\]", expression) is not None,
                    "first alias demand is not the reviewed concept application")
            return result(owner, self.text.index("[", start, end), end, "postfix_part")

        def condition(owner, expression, mode="evaluate"):
            start = owner["body"]["node"][1] if owner["body"] else owner["header_end"]
            end = owner["body"]["node"][2] if owner["body"] else owner["opening"]
            matches = list(re.finditer(re.escape(mode) + r"\(\s*(" + re.escape(expression) + r")\s*\)",
                                       self.text[start:end]))
            require(len(matches) == 1, "first demand has no unique authored condition operand")
            call = matches[0]
            opening = expression.find("[")
            if opening >= 0:
                require(expression.endswith("]"), "explicit concept demand has no final bracket")
                return result(owner, start + call.start(1) + opening, start + call.end(1), "postfix_part")
            return result(owner, start + call.start(1), start + call.end(1), "path")

        if self.case == "nested-values-and-validity":
            if name == "Leaf":
                return condition(self.primary["Mid"], "Leaf[N]")
            if name == "Mid":
                return condition(self.primary["Choose"], "Mid[N]")
            if name == "Choose" and first == "Implicit":
                return condition(self.primary["Bare"], "Choose")
            if name == "Choose" and first == "ValidFalse":
                return condition(self.primary["Valid"], "Choose[N]", "supports")
            return bracket(alias_owner(first))
        if self.case == "ambient-pending-body":
            if name == "Leaf":
                return condition(self.primary["Mid"], "Leaf[N]")
            require(name == "Mid", "unmodeled ambient first demand")
            if first.endswith("Value"):
                return bracket(alias_owner("Value", "Outer"))
            return condition(self.special["Parent"], "Mid[K]")
        if self.case == "truth-versus-validity-causes":
            require(name == "Leaf", "unmodeled causal first demand")
            owner = "EvalParent" if first.startswith("Eval") else "ValidParent"
            return condition(self.special[owner], "Leaf[K]", "evaluate" if owner == "EvalParent" else "supports")
        require(self.case == "authored-concept-body-error" and name == "Add", "unmodeled error first demand")
        if first == "Direct":
            return bracket(alias_owner(first))
        owner = {"Evaluated": "Evaluate", "Good": "Evaluate", "Probed": "Probe", "Literal": "Closed"}[first]
        expression = "Add[false]" if owner == "Closed" else "Add[K]"
        return condition(self.special[owner], expression, "evaluate" if owner == "Evaluate" else "supports")

    def expected(self, name, argument, flag=None):
        """Normative concept result, not measured reference truth or cause data."""
        require(self.primary[name]["kind"] == "concept", "expected concept application")
        self.outer(name, flag)
        scalar(argument)
        if self.case == "ambient-pending-body":
            require(name in {"Mid", "Leaf"}, "unmodeled ambient concept")
            if flag is None:
                return {"outcome": "pending", "constant": None}
            value = flag
        elif self.case == "authored-concept-body-error":
            require(name == "Add", "unmodeled error concept")
            if type(argument) is bool:
                return {"outcome": "hard", "constant": None, "code": "E_CONSTANT_OPERAND_TYPE"}
            value = argument + 1 > 0
        else:
            require(type(argument) is int, "reviewed concept argument must be Integer")
            if self.case == "truth-versus-validity-causes":
                require(name == "Leaf", "unmodeled causal concept")
                value = argument > 0
            else:
                require(self.case == "nested-values-and-validity", "unknown normative result case")
                value = True if name in {"Bare", "Valid"} else False if name == "Choose" and argument == 2 else argument > 0
        return {"outcome": "constant", "constant": {"kind": "boolean", "value": value}}

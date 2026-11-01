"""Independent source model for the bounded historical pure-type create route.

This is an admission and structural-matching oracle, not a Garns parser or a
specialization ordering engine. It accepts one file with flat module headers,
type-only formals, builtin type trees, inert type aliases, and one creation. It
does not read reference results, native records, or historical record IDs.
"""
from dataclasses import dataclass
import json
import re


ATOMS = frozenset({"Integer", "Boolean", "Float64", "ExactNumber", "Text", "Bytes", "Unit"})
CONSTRUCTORS = frozenset({"list", "optional"})
# Admission forbids shadowing the entire builtin namespace, including names
# whose operations this deliberately smaller type-expression model cannot use.
BINDING_BUILTINS = ATOMS | frozenset({
    "identity", "list", "set", "object", "optional", "Patch", "resource",
    "row", "context", "IdentityRoleTarget", "length", "trim", "matches",
    "present", "absent", "revision", "transaction_time", "pack_length",
    "pack_element", "all_authorized", "key_ascending", "declared_mutable_fields",
})
KEYWORDS = frozenset({"module", "specialize", "create", "as", "export", "public", "type"})
MAX_DEPTH = 32
MAX_SOURCE = 262_144
MAX_TOKENS = 16_384
MAX_FORMALS = 256
TOKEN = re.compile(r"\s+|[A-Za-z_][A-Za-z_0-9]*|[\[\]{},;=]")
NAME = re.compile(r"[A-Za-z_][A-Za-z_0-9]*\Z")


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


@dataclass(frozen=True)
class _Token:
    text: str
    start: int
    end: int


def _uid(file, offset, kind, name):
    return f"{file}:{offset}:{kind}:{name}"


def _literal(name):
    return {"kind": "literal", "name": name}


def _identity(shape):
    name = shape["name"]
    args = [_identity(argument) for argument in shape.get("arguments", [])]
    bindings = [[f"<builtin>:0:parameter:T{index}", value] for index, value in enumerate(args)]
    return [f"<builtin>:0:builtin_type:{name}", [], False, bindings, args, None]


class _Parser:
    def __init__(self, source, file):
        if not isinstance(source, str) or not source.isascii() or len(source) > MAX_SOURCE:
            raise ValueError("source must be bounded ASCII text for verified span offsets")
        if not isinstance(file, str) or not file:
            raise ValueError("missing stable source file")
        self.file, self.tokens, self.cursor = file, [], 0
        offset = 0
        while offset < len(source):
            match = TOKEN.match(source, offset)
            if match is None:
                raise ValueError(f"unsupported source token at {offset}")
            text = match.group()
            if not text.isspace():
                self.tokens.append(_Token(text, offset, match.end()))
                if len(self.tokens) > MAX_TOKENS:
                    raise ValueError("source token budget exceeded")
            offset = match.end()

    def peek(self, text=None):
        current = self.tokens[self.cursor].text if self.cursor < len(self.tokens) else None
        return current if text is None else current == text

    def take(self, text=None):
        if self.cursor == len(self.tokens):
            raise ValueError(f"unexpected end of source; expected {text or 'token'}")
        token = self.tokens[self.cursor]
        if text is not None and token.text != text:
            raise ValueError(f"expected {text} at {token.start}, found {token.text}")
        self.cursor += 1
        return token

    def accept(self, text):
        if self.peek(text):
            self.take(text)
            return True
        return False

    def name(self):
        token = self.take()
        if not NAME.fullmatch(token.text) or token.text in KEYWORDS:
            raise ValueError(f"expected name at {token.start}")
        return token

    def declared_name(self):
        token = self.name()
        if token.text in BINDING_BUILTINS:
            raise ValueError("builtin shadowing is outside the admitted source language")
        return token

    def formals(self, defaults):
        result, names, default_seen = [], set(), False
        if not self.accept("["):
            return result
        if self.peek("]"):
            raise ValueError("empty formal list")
        while True:
            start = self.take("type").start
            name = self.declared_name().text
            if name in names:
                raise ValueError("duplicate formal")
            names.add(name)
            default = None
            if self.accept("="):
                if not defaults:
                    raise ValueError("candidate capture defaults are outside the source language")
                atom = self.take().text
                if atom not in ATOMS:
                    raise ValueError("primary default must be one builtin atom")
                default, default_seen = _literal(atom), True
            elif default_seen:
                raise ValueError("required formal follows a default")
            result.append({"uid": _uid(self.file, start, "parameter", name), "name": name, "default": default})
            if len(result) > MAX_FORMALS:
                raise ValueError("formal budget exceeded")
            if self.accept("]"):
                return result
            self.take(",")

    def type_tree(self, captures, depth=0):
        if depth > MAX_DEPTH:
            raise ValueError("type nesting budget exceeded")
        name = self.name().text
        if name in captures:
            return {"kind": "capture", "formal": captures[name]}
        if name in ATOMS:
            return _literal(name)
        if name not in CONSTRUCTORS:
            raise ValueError(f"unrecognized type {name}")
        self.take("[")
        argument = self.type_tree(captures, depth + 1)
        self.take("]")
        return {"kind": "application", "name": name, "arguments": [argument]}

    def type_list(self, captures):
        self.take("[")
        result = [self.type_tree(captures)]
        while self.accept(","):
            result.append(self.type_tree(captures))
            if len(result) > MAX_FORMALS:
                raise ValueError("argument budget exceeded")
        self.take("]")
        return result

    def body(self, formals, declaration_only):
        if declaration_only and self.accept(";"):
            return
        self.take("{")
        names = {formal["name"] for formal in formals}
        aliases = set()
        while not self.accept("}"):
            self.accept("public")
            self.take("type")
            name = self.declared_name().text
            if name in names or name in aliases:
                raise ValueError("body alias shadows a formal or another alias")
            aliases.add(name)
            self.take("=")
            rhs = self.name().text
            if rhs not in names | ATOMS:
                raise ValueError("body alias must name its own formal or a builtin atom")
            self.accept(";")

    def parse(self):
        primaries, candidates, creations = {}, [], []
        while self.peek() is not None:
            exported = self.accept("export")
            token = self.take()
            if exported and token.text not in {"module", "create"}:
                raise ValueError("only module/create exports belong to this source language")
            if token.text == "module":
                name = self.declared_name().text
                if name in primaries:
                    raise ValueError("duplicate primary module")
                formals = self.formals(defaults=True)
                self.body(formals, declaration_only=True)
                primaries[name] = {"uid": _uid(self.file, token.start, "module", name), "formals": formals}
            elif token.text == "specialize":
                formals = self.formals(defaults=False)
                self.take("module")
                name = self.declared_name().text
                captures = {formal["name"]: formal["uid"] for formal in formals}
                patterns = self.type_list(captures)
                self.body(formals, declaration_only=False)
                candidates.append({"uid": _uid(self.file, token.start, "module", name), "name": name,
                                   "formals": formals, "patterns": patterns})
                self.accept(";")
            elif token.text == "create":
                target = self.declared_name()
                arguments = self.type_list({}) if self.peek("[") else []
                end = self.tokens[self.cursor - 1].end
                self.take("as")
                name = self.declared_name().text
                creations.append({"uid": _uid(self.file, token.start, "instance", name),
                                  "family": target.text, "arguments": arguments,
                                  "target_node": ["type_ref", target.start, end]})
            else:
                raise ValueError(f"unexecuted declaration service {token.text}")
        if len(creations) != 1:
            raise ValueError("expected exactly one authored creation")
        for candidate in candidates:
            primary = primaries.get(candidate["name"])
            if primary is None or len(candidate["patterns"]) != len(primary["formals"]):
                raise ValueError("specialization does not match a primary header")
            used, pending = set(), list(candidate["patterns"])
            while pending:
                pattern = pending.pop()
                if pattern["kind"] == "capture":
                    used.add(pattern["formal"])
                pending.extend(pattern.get("arguments", []))
            if used != {formal["uid"] for formal in candidate["formals"]}:
                raise ValueError("candidate contains an undeduced capture")
        return primaries, candidates, creations[0]


def _matching(patterns, arguments, formals):
    """Structural witness rules, independent of native traversal/memo machinery."""
    captures, causes = {}, []

    def witness(path, facet):
        return {"path": path, "facet": facet}

    def compare(pattern, actual, path):
        kind = pattern["kind"]
        if kind == "capture":
            formal = pattern["formal"]
            value = _identity(actual)
            if formal not in captures:
                captures[formal] = {"formal": formal, "path": path, "value": value}
                causes.append(witness(path, "kind"))
                return None
            first = captures[formal]
            equality = [witness(first["path"], "value"), witness(path, "value")]
            if first["value"] != value:
                return "repeated-capture", equality
            causes.extend(equality)
            return None
        if kind == "application" and actual["kind"] == "application":
            family = witness(path + [["family"]], "value")
            if pattern["name"] != actual["name"]:
                return "value", [family]
            causes.append(family)
            return compare(pattern["arguments"][0], actual["arguments"][0], path + [["argument", 0]])
        value = witness(path, "value")
        if pattern != actual:
            return "value", [value]
        causes.append(value)
        return None

    failure = None
    for pattern, argument, formal in zip(patterns, arguments, formals):
        failure = compare(pattern, argument, [["root", formal["uid"]]])
        if failure is not None:
            break
    if failure is not None:
        reason, causes = failure
        captures = {}
    else:
        reason = None
    unique_causes = {encoded(cause): cause for cause in causes}
    return {"matched": failure is None, "reason": reason,
            "captures": sorted(captures.values(), key=encoded),
            "matching_causes": [unique_causes[key] for key in sorted(unique_causes)]}


def inspect(source, file, target_node):
    """Return source-derived identities and candidate witnesses or raise ValueError.

    Candidate array order is registration order. Other witness collections are
    canonical JSON order. Captures include the first binding path and actual
    value; a failed match has no captures and only its rejecting witness. No
    winner, retained execution, caller boundary, or body execution is inferred.
    """
    primaries, candidates, creation = _Parser(source, file).parse()
    if (not isinstance(target_node, list) or len(target_node) != 3
            or target_node[0] != "type_ref" or any(type(x) is not int for x in target_node[1:])
            or target_node != creation["target_node"]):
        raise ValueError("target node differs from the authored creation target")
    primary = primaries.get(creation["family"])
    if primary is None:
        raise ValueError("creation family is not a declared module")
    arguments = list(creation["arguments"])
    if len(arguments) > len(primary["formals"]):
        raise ValueError("creation has too many arguments")
    for formal in primary["formals"][len(arguments):]:
        if formal["default"] is None:
            raise ValueError("creation omits a required type argument")
        arguments.append(formal["default"])
    rows = []
    for candidate in candidates:
        if candidate["name"] == creation["family"]:
            rows.append({"uid": candidate["uid"], "record_ordinal": len(rows),
                         "formals": [{"uid": f["uid"], "name": f["name"]} for f in candidate["formals"]],
                         "patterns": candidate["patterns"],
                         **_matching(candidate["patterns"], arguments, primary["formals"])})
    return {"schema": "garns-historical-pure-types-v1", "primary": primary["uid"],
            "formals": [{"uid": f["uid"], "name": f["name"],
                         "default": _identity(f["default"]) if f["default"] else None}
                        for f in primary["formals"]],
            "arguments": [_identity(argument) for argument in arguments],
            "creation": {key: creation[key] for key in ("uid", "target_node")}, "candidates": rows}

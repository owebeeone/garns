"""Source proof for the open Outer.alias -> Family[literal].member fixtures.

This helper observes no resolver output and evaluates no guards. It derives only
the unresolved receiver/member identity for the existing primary/supports source
shape. Bound outer applications and other expressions remain outside its scope.
"""
import re


MODULE = re.compile(r"\b(?:(?P<special>specialize)(?:\[[^]]*\])?\s+)?module\s+"
                    r"(?P<name>\w+)(?:\[[^]]*\])?")
ATOMS = {"Integer", "Boolean", "Float64", "ExactNumber", "Text", "Bytes", "Unit"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def builtin(name):
    return [f"<builtin>:0:builtin_type:{name}", [], False, [], [], None]


def projection(request):
    require(len(request["files"]) == 1, "pending source proof requires one file")
    source, file = request["files"][0]["source"], request["files"][0]["stable"]
    require(isinstance(source, str) and source.isascii(), "pending source offsets require ASCII source")
    modules = []
    for match in MODULE.finditer(source):
        opening = source.find("{", match.end())
        require(opening >= 0 and ";" not in source[match.end():opening], "unmodeled module header")
        depth, end = 1, opening + 1
        while depth:
            require(end < len(source), "unclosed pending-source module")
            depth += (source[end] == "{") - (source[end] == "}")
            end += 1
        modules.append({"name": match["name"], "start": match.start(), "opening": opening,
                        "end": end, "candidate": bool(match["special"])})

    def owner(position):
        owners = [m for m in modules if m["opening"] < position < m["end"]]
        return max(owners, key=lambda m: m["opening"]) if owners else None

    def alias(name, owning=None):
        matches = [m for m in re.finditer(r"\balias\s+" + re.escape(name) + r"\s*=\s*", source)
                   if owning is None or owner(m.start()) is owning]
        require(len(matches) == 1, "pending source alias is ambiguous or absent")
        match = matches[0]
        end = min((p for mark in (";", "\n", "}") if (p := source.find(mark, match.end())) >= 0),
                  default=len(source))
        return match, source[match.end():end].strip()

    _, root = alias(request["alias"])
    access = re.fullmatch(r"(?P<outer>\w+)\.(?P<alias>\w+)", root)
    require(access is not None, "pending source query is not an open lexical member")
    outers = [m for m in modules if m["name"] == access["outer"] and not m["candidate"] and owner(m["start"]) is None]
    require(len(outers) == 1, "pending source lexical owner is ambiguous or absent")
    outer = outers[0]
    authored, target = alias(access["alias"], outer)
    operation = re.fullmatch(r"(?P<family>\w+)\[(?P<argument>[^][,]+)\]\.(?P<member>\w+)", target)
    require(operation is not None, "pending source target is not one literal family application/member")
    families = [m for m in modules if m["name"] == operation["family"] and not m["candidate"] and owner(m["start"]) is outer]
    require(len(families) == 1, "pending source family is not uniquely owned by the open module")
    family = families[0]
    argument = operation["argument"].strip()
    if argument in ATOMS:
        actual = builtin(argument)
    elif argument in {"true", "false"}:
        actual = {"constant": {"kind": "boolean", "value": argument == "true"}, "type": builtin("Boolean")}
    else:
        require(re.fullmatch(r"0|-?[1-9][0-9]*", argument) is not None, "pending source argument is not a reviewed literal")
        actual = {"constant": {"kind": "integer", "value": argument}, "type": builtin("Integer")}
    uid = f"{file}:{family['start']}:module:{family['name']}"
    return {"resolved_identity": {"member": operation["member"], "receiver": {"pending_application": {
                "family": [uid, [], False, [], [], None], "segments": [{"known": [actual]}]}}},
            "authored_identity": [f"{file}:{authored.start()}:name_alias:{access['alias']}", [], False, [], [], None]}

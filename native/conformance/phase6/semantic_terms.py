"""Small constructors for hand-derived expectations, using native/cases/RENDERING.md.

These operate only on the frozen synthetic examples. No language frontend,
captured observations or implementation symbols are used to construct terms.
"""
import json
from dataclasses import dataclass
from assessment import location
from review import require


def sym(path, kind, at="builtin"):
    return f'Sym(path="{path}",kind={kind},at={at})'


def nominal(symbol, category="module"):
    return f"Nominal(symbol={symbol},category={category})"


def bound(symbol, env, category="module"):
    return f"Bound(symbol={symbol},environment={env},category={category})"


def builtin(name):
    return nominal(sym(name, "builtin_type"), "type")


INT, TEXT, BOOL = map(builtin, ("Integer", "Text", "Boolean"))
EMPTY = "Context(owner=none,instance=none,bindings={},parent=none)"
TYPE = "{intent,record,type}"


def constant(value):
    ty = BOOL if isinstance(value, bool) else INT
    return f"Constant(value={json.dumps(value)},type={ty})"


def context(owner, *pairs, instance="none", parent=EMPTY):
    bindings = ",".join(f"Bind(formal={k},value={v})" for k, v in pairs)
    return f"Context(owner={owner},instance={instance},bindings={{{bindings}}},parent={parent})"


def instance(owner, env, sites, parent="none"):
    return (f"Instance(declaration={owner},environment={env},creation=[{','.join(sites)}],"
            f"surface=false,role_owner={parent})")


def signature(param=None, domain=TYPE, constraint="none"):
    slot = (f"Fixed(symbol={param},domain={domain},constraint={constraint},default=none,family=none)"
            if param else "")
    return f"Signature(formals=[{slot}])"


def family(owner, sig):
    return f"Family(symbol={owner},environment={EMPTY},signature={sig})"


def apply(owner, sig=signature(), arg="", selected=None, category="module"):
    return (f"Application(family={family(owner, sig)},arguments=[{arg}],category={category},"
            f"selected={selected or owner})")


@dataclass(frozen=True)
class Value:
    term: str
    identity: str
    pending: bool = False
    equivalent: str = ""


def alias(symbol, env, target, pending=False, equivalent=""):
    return Value(f"Alias(reference={bound(symbol, env)},target={target})", target, pending, equivalent)


def component(owner, env, sites, definition, parent="none"):
    key = instance(owner, env, sites, parent)
    return key, f"Component(instance={key},definition={definition})"


class Source:
    def __init__(self, doc):
        self.doc = doc

    def pos(self, anchor):
        file, line, column = location(self.doc, anchor)
        return f"Pos(file={json.dumps(file)},line={line},column={column})"

    def symbol(self, path, anchor=None, kind="module"):
        return sym(path, kind, self.pos(anchor or "|module " + path.split(".")[-1]))

    def param(self, path, anchor):
        return self.symbol(path, anchor, "parameter")

    def name(self, path, anchor=None):
        return self.symbol(path, anchor or "|alias " + path.split(".")[-1], "name_alias")

    def error(self, code, anchor):
        file, line, column = location(self.doc, anchor)
        return dict(code="E_" + code, file=file, line=line, column=column, related=[])


def compare(script, answers):
    """Allocate equality classes by first occurrence, independently of query order."""
    identities = {}
    equivalents = {}
    views = []
    if isinstance(answers, dict):
        names = [step["query"]["alias"] for step in script]
        require(set(names) == answers.keys(), names)
        answers = [answers[name] for name in names]
    for answer in answers:
        if isinstance(answer, dict):
            views.append(dict(result={"error": answer}, dependent=False, equivalent_to=[], **{"class": 0}))
            continue
        item = answer if isinstance(answer, Value) else Value(answer, answer)
        label = identities.setdefault(item.identity, len(identities))
        if item.equivalent:
            equivalents[label] = item.equivalent
        views.append({"result": {"term": item.term}, "class": label,
                      "dependent": item.pending, "equivalent_to": []})
    for j, (step, expected) in enumerate(zip(script, views, strict=True)):
        label = expected["class"]
        if "term" in expected["result"] and label in equivalents:
            expected["equivalent_to"] = sorted(k for k, v in equivalents.items()
                                               if k != label and v == equivalents[label])
        observed = step["expected"].copy()
        if "error" in observed["result"]:
            error = observed["result"]["error"].copy()
            require(error.pop("message").strip(), j)
            observed["result"] = {"error": error}
        if observed != expected:
            a, b = map(str, (observed["result"], expected["result"]))
            n = next((k for k, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
            raise ValueError((j, n, a[n:n+90], b[n:n+90], expected["class"], observed["class"]))

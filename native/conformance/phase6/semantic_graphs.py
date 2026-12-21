"""Consumer, library and graph cases. Model exactly the requested script steps."""
from semantic_terms import (INT, TEXT, Source, Value, alias, apply, bound, component,
                            constant, context, family, nominal, signature, sym)
from review import require


def application(i, src, script):
    world = src.symbol("App", "|world App", "world")
    creation = src.symbol("app", "|create App", "instance")
    args = []
    if i == 4:
        args = [(src.param("App.T", "world App[|type T"), TEXT)]
    env = context(world, *args)
    definition = apply(world, signature(args[0][0]), TEXT) if args else apply(world)
    root, app = component(world, env, [creation], definition)
    world_view = context(world, instance=root, parent=env)
    result = []
    roles = ["deployment"] if i in (12, 13, 14) else ["build"]
    if i in (8, 17):
        roles.append("deployment")
    for role in roles:
        name = "main" + role.title()
        owner = src.symbol(name, "|" + role + " " + name, role)
        start = len(result)
        call = script[start+1]
        require(call["step"] == "apply" and call["receiver"] == start, i)
        result.extend([nominal(owner), apply(owner), app])
    if i in (4, 8):
        data = src.symbol("Data")
        formal = src.param("Data.T", "module Data[|type T")
        env = context(data, (formal, TEXT))
        views = []
        for child in ("left", "right"):
            argument = "T" if i == 4 else "Text"
            site = src.symbol("App." + child, f"|create Data[{argument}] as {child}", "instance")
            key, value = component(data, env, [creation, site], apply(data, signature(formal), TEXT), root)
            result.append(value)
            views.append(context(data, instance=key, parent=env))
        for view in views:
            result.append(TEXT)
            if i == 4:
                result.append(TEXT)
            else:
                for name in ("Key", "Key", "Row"):
                    record = src.symbol("Data." + name, "|record " + name, "record")
                    result.append(bound(record, view, "record"))
    if i in (3, 7, 18):
        result.append(INT)
    for name in {3: ["Key", "Key", "Row"], 6: ["Node"], 7: ["Row"]}.get(i, []):
        record = src.symbol("App." + name, "|record " + name, "record")
        result.append(bound(record, world_view, "record"))
    if i in (11, 14, 15):
        result.append(src.error("NAME", "|Missing"))
    return result


def family_views(src):
    box = family(src.symbol("Box"), signature(src.param("Box.T", "Box[|type T")))
    primary = src.symbol("Pick", "|module Pick[value")
    flag = src.param("Pick.Flag", "|value Flag")
    supplied = src.param("Pick.F", "Integer,|module F")
    answers = {}
    for key, n in zip("AB", (1, 2)):
        suffix = f" module Pick[{n},F]"
        owner = src.symbol("Pick", "|specialize[module F[type T]]" + suffix)
        param = src.param("Pick.F", "specialize[|module F[type T]]" + suffix)
        sig = signature(src.param("Pick.F.T", "specialize[module F[|type T]]" + suffix))
        result = src.name("Pick.Result", suffix + " {public |alias Result")
        outer = context(primary, (supplied, box), (flag, constant(n)))
        local = context(owner, (param, box), parent=outer)
        target = f"FamilyView(family={box},formal={param},signature={sig},environment={local})"
        answers[key] = alias(result, local, target, equivalent=box)
    return answers


def graph(i, src, docs):
    if i == 332:
        common = src.symbol("Common")
        ref = alias(src.name("Common.T"), context(common), INT)
        return [nominal(common), INT, nominal(Source(docs[1]).symbol("Use")), ref]
    if i == 335:
        return [nominal(src.symbol("Data")), INT, src.error("NAME", "|Missing"), TEXT]
    if i == 426:
        return [INT, Source(docs[1]).error("NAME", "|Missing"), TEXT]
    if i == 447:
        return family_views(src)
    result = []
    if i != 452:
        result.append(nominal(src.symbol("Data.Row", "|record Row", "record"), "record"))
    if i == 438:
        result.append(src.error("NAME", "|Missing"))
    elif i == 451:
        ref = nominal(src.symbol("Data.Named", "|type Named", "type"), "type")
        result.append(f"Declared(reference={ref},target={INT},transparent=true)")
    else:
        result.append(apply(sym("list", "builtin_type"), signature(sym("T0", "parameter")),
                            INT, "none", "type"))
    return result

"""Independent judgments for the fixed alias queries in the Switch audit."""
from semantic_terms import (INT, TEXT, TYPE, Value, alias, apply, bound, component, constant,
                            context, family, instance, nominal, signature)


def concepts(i, s):
    yes, no = constant(True), constant(False)
    if i in (132, 133):
        return dict(B=yes, E=s.error("ARITY", "supports(Generic|[])"),
                    V=s.error("ARITY", "evaluate(|Generic)"), Z=yes)
    if i in (162, 163):
        boolean_equality = s.error("CONSTANT_OPERAND_TYPE", "evaluate(|(N>0")
        return dict(A=s.error("CONSTANT_UNSUPPORTED", "|evaluate(evaluate("),
                    B=s.error("CONSTANT_UNSUPPORTED", "|evaluate(supports("),
                    C=boolean_equality, D=boolean_equality)
    if i in (182, 183):
        def choose(n=1):
            return constant(n > 0 and n != 2)
        return dict(Positive=choose(1), Negative=choose(0), SelectedFalse=choose(2),
                    Default=choose(), Implicit=choose(), ValidFalse=yes)
    out = dict(A=no, O=yes, I=yes, N=no,
               InvalidMode=s.error("CONSTANT_INVALID_VALUE", "|evaluate(true) or true"))
    outer = s.symbol("Outer")
    flag = s.param("Outer.Flag", "|value Flag")
    for name, operation in (("And", lambda f: f and False), ("Or", lambda f: f or True),
                            ("Implies", lambda f: not f or False)):
        key = name[0]
        symbol = s.name("Outer." + key, f"|alias {key}={name}")
        for prefix, f in (("Yes", True), ("No", False)):
            env = context(outer, (flag, constant(f)))
            out[prefix + key] = alias(symbol, env, constant(operation(f)))
        # A still unknown left operand can change which expressions must run.
        base = context(outer)
        child = s.symbol("Outer." + name, "|concept " + name + "[", "concept")
        n = s.param(f"Outer.{name}.N", f"concept {name}[|value N")
        env = context(child, (n, constant(1)), parent=base)
        at = s.pos(f"alias {key}={name}|[1]")
        out["Open" + key] = alias(symbol, base, f"PendingValue(at={at},environment={env})", True)
    return out


def requirements(s):
    # No viable candidate at N=0. False entry bypasses fallback entirely.
    entry = s.error("TEMPLATE_REQUIREMENT", "Pick|[0].Result")
    local = entry
    if "MissingLocal" in s.doc["text"]:
        local = s.error("NAME", "|MissingLocal")
    elif "specialize" in s.doc["text"]:
        local = s.error("NO_SPECIALIZATION", "Pick|[0].Result")
    return dict(Expected=INT, No=entry, Yes=local, Open=local)


def children(s):
    outer, inner = s.symbol("Outer"), s.symbol("Outer.Inner")
    t = s.param("Outer.T", "|type T")
    child = s.symbol("Outer.child", "|create Inner", "instance")
    out = dict(Open=s.error("SCHEDULER_UNSUPPORTED", "|create Inner"), TextType=TEXT, IntegerType=INT)
    for key, name, term in (("T", "Text", TEXT), ("I", "Integer", INT)):
        site = s.symbol(name.lower(), f"|create Outer[{name}]", "instance")
        env = context(outer, (t, term))
        parent = instance(outer, env, [site])
        view = context(outer, instance=parent, parent=env)
        local = context(inner, instance=parent, parent=view)
        nested = instance(inner, local, [site, child], parent)
        env = context(inner, instance=nested, parent=local)
        out[key] = alias(s.name("Outer.Inner.Item"), env, term)
    u = s.param("Forward.U", "|type U")
    variable = f"Variable(symbol={u},domain={TYPE})"
    pending = f"PendingApplication(family={family(outer, signature(t))},segments=[Known(elements=[{variable}])])"
    out["Forwarded"] = alias(s.name("Forward.Child"), context(s.symbol("Forward")),
                             f'Member(receiver={pending},name="child")', True)
    return out


def components(i, s):
    if i == 657:
        return children(s)
    if i == 665:
        provider = s.symbol("Provider")
        site = s.symbol("provider", "|create Provider", "instance")
        _, value = component(provider, context(provider), [site], apply(provider))
        primary = s.symbol("Pick", "|module Pick[component")
        env = context(primary, (s.param("Pick.C", "Pick[|component C"), value))
        chosen = s.symbol("chosen", "|create Pick", "instance")
        view = context(primary, instance=instance(primary, env, [chosen]), parent=env)
        return dict(A=alias(s.name("Pick.Item", "|alias Item=Integer"), view, INT), I=INT)
    if i in (682, 683):
        outer = context(s.symbol("Outer"), (s.param("Outer.T", "|type T"), TEXT))
        inner = bound(s.symbol("Outer.Inner"), outer)
        use = s.symbol("Use")
        env = context(use, (s.param("Use.M", "|module M"), inner))
        good = s.symbol("good", "|create Use[Outer[Text]", "instance")
        view = context(use, instance=instance(use, env, [good]), parent=env)
        return dict(Healthy=TEXT, Good=alias(s.name("Use.Item", "|alias Item=M.Item"), view, TEXT),
                    Bad=s.error("SCHEDULER_UNSUPPORTED", "|create Use[Outer.Inner]"),
                    Dependent=s.error("SCHEDULER_UNSUPPORTED", "|create Use[Outer[U]"))
    code, at = {
        650: ("SCHEDULER_UNSUPPORTED", "|create Use"),
        653: ("CREATE_DEFINITION", "|create Integer"),
        654: ("CREATE_DEFINITION", "|create good"),
        659: ("WORLD_DEPENDENCY", "|create App"),
        660: ("CONSUMER_CREATION", "|create App"),
        661: ("CONFIGURATION_KIND", "|create App"),
        662: ("INSTANCE_CYCLE", "|create Box as child"),
        672: ("SCHEDULER_UNSUPPORTED", "|create Use"),
        675: ("SCHEDULER_UNSUPPORTED", "|create Use"),
    }[i]
    result = dict(A=s.error(code, at))
    if i != 675:
        result["Good"] = TEXT
    return result


def templates(i, s):
    if i in (917, 929):
        good = s.symbol("Good")
        sig = signature(s.param("Good.T", "Good[|type T"))
        if i == 917:
            return dict(A=apply(good, sig, INT), B=s.error("CONSTANT_INVALID_VALUE", "|evaluate(true) or true"))
        return dict(A=apply(good, sig, TEXT), B=s.error("CONSTANT_OPERAND_TYPE", "supports(|Integer"),
                    C=s.error("CONSTANT_OPERAND_TYPE", "supports(|1 +"),
                    D=s.error("CONSTANT_UNSUPPORTED", "evaluate(|1 /"))
    if i == 933:
        env = context(s.symbol("Box"), (s.param("Box.T", "|type T"), INT))
        value = alias(s.name("Box.Item"), env, INT)
        return dict(A=value, B=value)
    if i == 936:
        owner = s.symbol("Contract")
        ref = bound(s.symbol("Contract.Visible", "|type Visible", "type"), context(owner), "type")
        declared = f"Declared(reference={ref},target={INT},transparent=true)"
        return dict(A=f"Surface(term={nominal(owner)})", B=nominal(owner),
                    C=Value(declared, declared, equivalent=INT), D=Value(INT, INT, equivalent=INT),
                    E=s.error("MEMBER", "Surface|.Hidden"))
    if i == 937:
        primary = s.symbol("Family", "|module Family[type")
        selected = s.symbol("Family", "|specialize")
        value = apply(primary, signature(s.param("Family.T", "|type T")), INT, selected)
        return dict(A=s.error("FAMILY_SURFACE", "Family|.Surface"), B=f"Surface(term={value})")
    if i == 939:
        def result(ty):
            env = context(s.symbol("Outer"), (s.param("Outer.T", "|type T"), ty))
            child = context(s.symbol("Outer.Child"), parent=env)
            return alias(s.name("Outer.Child.Result"), child, ty)
        return dict(A=result(INT), B=INT, C=result(TEXT), D=TEXT)
    if i != 962:
        raise ValueError(i)
    formal = s.param("Provider.enabled", "|public value enabled")
    sig = signature(formal, "{value}", 'Spelling(tokens=["Integer"])')
    actual = apply(s.symbol("Provider"), sig, constant(1))
    slot = s.param("Choose.M", "Choose[|module M")
    primary = context(s.symbol("Choose", "|module Choose[module"), (slot, actual))
    result = alias(s.name("Choose.Result", "|alias Result = Integer"), primary, INT)
    refine = signature(s.param("Refine.M", "Refine[|module M"), "{module}")
    return dict(A=result, B=INT, C=apply(s.symbol("Refine"), refine, actual))

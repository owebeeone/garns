"""Representation-independent template binding and selection algorithms.

Adapters describe declarations/references and report diagnostics. They must not
reimplement traversal, capture consistency, default scheduling or ordering.
"""

TYPE_KINDS = {'primitive', 'type', 'intent', 'enum', 'value_type', 'format',
              'record', 'trait', 'context', 'signature', 'builtin_type', 'type_expression'}


def accepts_kind(formal, actual):
    domains = {
        'type': TYPE_KINDS, 'module': {'module', 'instance'},
        'component': {'component'}, 'family': {'module', 'family'},
        'policy': {'policy', 'predicate'}, 'role': {'role', 'field'},
        'value': {'value', 'local', 'enum_variant'},
    }
    return actual == 'dependent' or actual in domains.get(formal, {formal})


def bind_formals(formals, actuals, default_for, bind_one, missing, extra, *, actual_for=None,
                 failure_types=(), recover=None, inspect_extra=None):
    """Own positional arity/default scheduling; bind_one updates adapter state."""
    excess = len(actuals) > len(formals)
    if excess and recover is None:
        extra()
    results, failures = [], []
    for index, formal in enumerate(formals):
        supplied, syntax = False, None
        try:
            supplied, syntax = (actual_for(formal, index) if actual_for else
                                (index < len(actuals), actuals[index] if index < len(actuals) else None))
            if not supplied:
                syntax = default_for(formal)
            if syntax is None:
                missing(formal)
            results.append(bind_one(formal, syntax, supplied, index))
        except failure_types as error:
            if recover is None:
                raise
            # The adapter verifies permission and installs a dependent binding.
            # Completing the pass lets independent later errors remain hard.
            results.append(recover(error, formal, syntax, supplied, index))
            failures.append(error)
    if excess and recover is not None:
        # Excess explicit syntax also has independent validity obligations.
        if inspect_extra is not None:
            for index in range(len(formals), len(actuals)):
                try:
                    inspect_extra(actuals[index], index)
                except failure_types as error:
                    recover(error, None, actuals[index], True, index)
                    failures.append(error)
        try:
            extra()
        except failure_types as error:
            failures.append(error)
    if failures:
        raise failures[0]
    return tuple(results)


def bind_call_arguments(formals, arguments, formal_name, argument_name, error):
    """Map named/positional call arguments once, without evaluating operands.

    Adapters supply syntax/category details. error(message, argument_or_none)
    reports in the active semantic context and must raise.
    """
    by_name = {formal_name(formal): formal for formal in formals}
    bound, bindings, positional = set(), [], 0
    for argument in arguments:
        name = argument_name(argument)
        if name is not None:
            formal = by_name.get(name)
            if formal is None:
                error('unknown call argument '+name, argument)
        else:
            if positional >= len(formals):
                error('too many call arguments', argument)
            formal = formals[positional]
            positional += 1
            name = formal_name(formal)
        if name in bound:
            error('duplicate call argument '+name, argument)
        bound.add(name)
        bindings.append((argument, formal))
    missing = set(by_name)-bound
    if missing:
        error('missing call arguments '+', '.join(sorted(missing)), None)
    return tuple(bindings)


def match_pattern(pattern, actual, captures, describe, equal, variable_allowed=None,
                  special=None):
    """Describe returns ('variable', key, domain) or ('node', key, children)."""
    if special is not None:
        handled = special(pattern, actual)
        if handled is not None:
            return handled
    tag, key, detail = describe(pattern)
    if tag == 'variable':
        if variable_allowed is not None and not variable_allowed(pattern, actual):
            return False
        if key in captures:
            return equal(captures[key], actual)
        captures[key] = actual
        return True
    other_tag, other_key, other_children = describe(actual)
    return (other_tag == 'node' and key == other_key and len(detail) == len(other_children)
            and all(match_pattern(p, a, captures, describe, equal, variable_allowed, special)
                    for p, a in zip(detail, other_children)))


def most_specific(candidates, subsumes, patterns=lambda candidate: candidate[0]):
    """Return undominated candidates. Callers report zero/multiple outcomes."""
    return [candidate for candidate in candidates if not any(
        other is not candidate and subsumes(patterns(candidate), patterns(other))
        and not subsumes(patterns(other), patterns(candidate)) for other in candidates)]


def substitute_tree(node, bindings, describe, rebuild):
    """Replace captured variables through an adapter-described immutable tree."""
    variable, children = describe(node)
    if variable is not None:
        return bindings.get(variable, node)
    return rebuild(node, tuple(substitute_tree(child, bindings, describe, rebuild)
                               for child in children))


def syntax_identity(node, formal_names=()):
    """Position-independent syntax identity, alpha-normalizing reference roots.

    Adapters order formal names by their canonical pattern occurrence. Member
    names and call argument labels are retained, even when spelled like formals.
    """
    formals = {name: index for index, name in enumerate(formal_names)}

    def identity(item, reference=False):
        if 'token' in item:
            text = item['text']
            if reference and text in formals:
                return ('formal', formals[text])
            return ('token', item['token'], text)
        kind = item.get('node')
        parts = item.get('children', ())
        if kind in {'identifier', 'path', 'callable_path'}:
            # Only the lexical root is a binding reference; dotted tails name members.
            return ('node', kind, tuple(identity(part, index == 0)
                                         for index, part in enumerate(parts)))
        if kind == 'type_ref':
            first_segment = True
            result = []
            for part in parts:
                if part.get('node') == 'type_segment':
                    result.append(identity(part, first_segment))
                    first_segment = False
                else:
                    result.append(identity(part))
            return ('node', kind, tuple(result))
        if reference and kind in {'name', 'type_segment'}:
            return ('node', kind, tuple(identity(part, index == 0)
                                         for index, part in enumerate(parts)))
        return ('node', kind, tuple(identity(part) for part in parts))

    return identity(node)

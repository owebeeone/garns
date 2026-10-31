"""Declared numeric/time domain admission. Codec behavior remains a separate obligation."""
from dataclasses import dataclass, replace
from fractions import Fraction
import json
import math

from .model import Ref, children, first, tokens
from ..cst import scalar, boolean_chain, static_names, after_token

UNITS = {'second': Fraction(1), 'millisecond': Fraction(1, 1000),
         'microsecond': Fraction(1, 1000000), 'nanosecond': Fraction(1, 1000000000)}


@dataclass(frozen=True)
class Domain:
    minimum: Fraction
    maximum: Fraction
    quantum: Fraction
    epoch: str


def literal(node):
    try:
        return Fraction(''.join(tokens(node)))
    except (ValueError, ZeroDivisionError):
        return None


def interval(node, name, quantum):
    node = scalar(node)
    parts = children(node)
    chain = boolean_chain(node)
    if chain is not None:
        if any(op != 'and' for op in chain[1]):
            return None
        ranges = [interval(child, name, quantum) for child in chain[0]]
        if any(x is None for x in ranges):
            return None
        return (max(x[0] for x in ranges), min(x[1] for x in ranges))
    if node['node'] == 'plain_and':
        ranges = [interval(child, name, quantum) for child in parts]
        if any(x is None for x in ranges):
            return None
        return (max(x[0] for x in ranges), min(x[1] for x in ranges))
    if node['node'] == 'comparison' and len(parts) == 2:
        values = [c['text'] for c in node['children'] if c.get('text') in {'<','<=','>','>=','==','!='}]
        if len(values) != 1:
            return None
        op = values[0]
        constant = literal(parts[1])
        variable = tokens(parts[0]) == [name]
        if not variable:
            constant = literal(parts[0])
            variable = tokens(parts[1]) == [name]
            op = {'<': '>', '>': '<', '<=': '>=', '>=': '<=', '==': '=='}.get(op)
        if variable and constant is not None and op:
            lower = math.ceil(constant) if op == '>=' else math.floor(constant) + 1
            upper = math.floor(constant) if op == '<=' else math.ceil(constant) - 1
            if op == '==' and constant.denominator != 1:
                return (quantum, Fraction(0))
            value = constant * quantum
            infinity = Fraction(10**100)
            return {'>=': (lower * quantum, infinity), '>': (lower * quantum, infinity),
                    '<=': (-infinity, upper * quantum), '<': (-infinity, upper * quantum),
                    '==': (value, value)}.get(op)
    if len(parts) == 1:
        return interval(parts[0], name, quantum)
    return None


def domain(r, ref, scope, node, seen=None, declarations=None, revisits=0):
    seen = set() if seen is None else seen
    declarations = set() if declarations is None else declarations
    ref = r.dereference(ref, scope, node)
    symbol = ref.symbol
    # Instance identity, as in templates.canonical: the same declaration with other
    # bindings is a further step, not a cycle. Only steps that revisit a declaration
    # already on this chain count toward the alias-expansion limit.
    key, declaration = ref.identity(), symbol.uid
    if declaration in declarations:
        revisits += 1
    if key in seen or revisits >= r.alias_expansion.limit:
        r.error('E_REPRESENTATION_DOMAIN', 'cyclic or unproved numeric domain', node, scope, [ref])
    seen.add(key)
    declarations.add(declaration)
    if symbol.kind in {'type', 'intent', 'format'} and symbol.declared_type:
        base = r.value_type(ref, scope, node)
        result = domain(r, base, scope, node, seen, declarations, revisits)
        predicate = after_token(symbol.node, 'requires')
        if predicate is not None:
            names = static_names(predicate)
            if names is not None:
                function = r.resolve_path(names, symbol.members, ref.env, predicate)
                params = first(function.symbol.node, 'parameters')
                if not params or len(children(params)) != 1:
                    r.error('E_UNPROVEN_DOMAIN', 'domain predicate is not unary', node, scope, [ref])
                parameter = tokens(first(children(params)[0], 'name'))[0]
                bounds = interval(children(function.symbol.node)[-1], parameter, result.quantum)
            else:
                bounds = interval(predicate, '$', result.quantum)
            if bounds is None:
                r.error('E_UNPROVEN_DOMAIN', 'numeric predicate requires a separate proof',
                        node, scope, [ref])
            result = replace(result, minimum=max(result.minimum, bounds[0]),
                             maximum=min(result.maximum, bounds[1]))
        if result.minimum > result.maximum:
            r.error('E_REPRESENTATION_DOMAIN', 'numeric domain is empty', node, scope, [ref])
        return result
    if symbol.kind != 'primitive':
        r.error('E_UNPROVEN_DOMAIN', 'no declared numeric domain for '+symbol.name, node, scope, [ref])
    properties = {tokens(prop)[0]: tokens(prop)[1:]
                  for prop in children(symbol.node, 'primitive_property')}
    try:
        quantum = UNITS[properties['unit'][0]]
        low = Fraction(''.join(properties['minimum'])) * quantum
        high = Fraction(''.join(properties['maximum'])) * quantum
        epoch = ''.join(properties['epoch'])
    except (KeyError, ValueError):
        r.error('E_UNPROVEN_DOMAIN', 'numeric carrier needs epoch/unit/minimum/maximum facts',
                node, scope, [ref])
    if properties.get('precision') != ['exact']:
        r.error('E_UNPROVEN_DOMAIN', 'numeric domain needs declared exact precision',
                node, scope, [ref])
    if low % quantum != 0 or high % quantum != 0:
        r.error('E_UNPROVEN_DOMAIN', 'numeric bounds must align with the declared unit',
                node, scope, [ref])
    if low > high:
        r.error('E_REPRESENTATION_DOMAIN', 'numeric domain is empty', node, scope, [ref])
    return Domain(low, high, quantum, epoch)


def check_mapping(r, logical, implementation, backend, scope, node):
    from .templates import compatible
    implementation = r.dereference(implementation, scope, node)
    carrier = implementation
    if implementation.symbol.kind == 'module':
        declared = r.member(implementation, 'Logical', scope, node)
        promised = r.value_type(declared, scope, node)
        if not compatible(r, logical, promised, scope, node):
            r.error('E_REPRESENTATION_TYPE', 'support logical type does not cover selected type',
                    node, scope, [logical, declared])
        carrier = r.value_type(r.member(implementation, 'Carrier', scope, node), scope, node)
        tag = r.value_type(r.member(implementation, 'Backend', scope, node), scope, node)
        tag_field = r.member(tag, 'backend_name', scope, node)
        defaults = [c for c in children(tag_field.symbol.node, 'field_modifier')
                    if tokens(c)[:1] == ['default']]
        if not defaults or len(tokens(defaults[0])) != 2:
            r.error('E_REPRESENTATION_BACKEND', 'backend tag needs a declared literal backend_name',
                    node, scope, [tag])
        try:
            tag_name = json.loads(tokens(defaults[0])[1])
        except (ValueError, TypeError):
            tag_name = None
        if not isinstance(tag_name, str):
            r.error('E_REPRESENTATION_BACKEND', 'backend_name must be a literal string',
                    node, scope, [tag])
        if tag_name != backend:
            r.error('E_REPRESENTATION_BACKEND', 'support backend '+tag_name+
                    ' does not match placement '+backend, node, scope, [implementation, tag])
    wanted = domain(r, logical, scope, node)
    offered = domain(r, carrier, scope, node)
    if wanted.epoch != offered.epoch:
        r.error('E_REPRESENTATION_EPOCH', 'different epochs require an explicit codec proof',
                node, scope, [logical, carrier])
    if wanted.minimum < offered.minimum or wanted.maximum > offered.maximum:
        r.error('E_REPRESENTATION_RANGE', 'carrier does not cover the logical range',
                node, scope, [logical, carrier])
    aligned = wanted.minimum % offered.quantum == 0
    precise = wanted.quantum % offered.quantum == 0 or wanted.minimum == wanted.maximum
    if not aligned or not precise:
        r.error('E_REPRESENTATION_PRECISION', 'carrier quantum loses logical values',
                node, scope, [logical, carrier])
    result = dict(file=str(r.scope_file(scope)), line=node['span']['line'],
                  logical=logical.symbol.uid, implementation=implementation.symbol.uid,
                  carrier=carrier.symbol.uid, backend=backend,
                  logical_range=[str(wanted.minimum), str(wanted.maximum)],
                  carrier_range=[str(offered.minimum), str(offered.maximum)],
                  logical_quantum=str(wanted.quantum), carrier_quantum=str(offered.quantum),
                  admitted_numeric_domain=True, codec_laws_proved=False)
    if result not in r.representation_checks:
        r.representation_checks.append(result)


def catalogue(r, ref):
    from .semantics import expression
    scope = ref.symbol.members
    for backend in children(ref.symbol.node, 'backend_decl'):
        name = '.'.join(r.static_path(first(backend, 'path'), scope, 'backend name'))
        for mapping in children(backend, 'representation_default'):
            logical = r.resolve_type(first(mapping, 'type_ref'), scope, ref.env, 'type')
            call = first(mapping, 'expr_call')
            if call:
                expression(r, call, scope, ref.env)
                continue
            implementation = expression(r, first(mapping, 'path'), scope, ref.env)
            check_mapping(r, logical, implementation, name, scope, mapping)


def overlay(r, ref, node):
    from .semantics import expression
    scope = ref.symbol.members
    paths = children(node, 'path')
    if 'at' in tokens(node):
        r.error('E_UNSUPPORTED_LEAF_OVERLAY', 'leaf override needs resolved field-domain '
                'projection before representation admission', node, scope)
    store = expression(r, paths[0], scope, ref.env)
    if store.symbol.kind != 'store':
        r.error('E_REPRESENTATION_STORE', 'overlay needs a selected store', node, scope, [store])
    constructor = first(store.symbol.node, 'backend_constructor')
    backend = json.loads(next(c['text'] for c in constructor['children']
                              if c.get('token') == 'STRING'))
    # Each represent clause has a type followed by an implementation path in the CST.
    current_type = None
    for child in children(node):
        if child['node'] == 'type_ref':
            current_type = r.resolve_type(child, scope, ref.env, 'type')
        elif child['node'] == 'path' and child not in paths[:1]:
            if current_type is None:
                r.error('E_UNSUPPORTED_LEAF_OVERLAY', 'leaf override needs resolved field-domain '
                        'projection before representation admission', child, scope)
            implementation = expression(r, child, scope, ref.env)
            check_mapping(r, current_type, implementation, backend, scope, child)
            current_type = None

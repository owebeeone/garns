"""Readable validation expressions from reviewed facts, without executing source code.

Input validators are callable predicates, not unconditional stored-row invariants.
Unresolved rules return a reason instead of manufacturing a Boolean host callback.
"""
from __future__ import annotations

import ast
import hashlib
import json
from functools import lru_cache

from build_inventory import ROOTS

REVIEWED_FILES = {}


def scalar(fact):
    if not isinstance(fact, dict):
        raise ValueError('Not a normalized constant')
    kind = fact.get('kind')
    if kind == 'literal':
        return fact['value']
    if kind == 'unary' and fact['operator'] in {'USub', 'UAdd'}:
        value = scalar(fact['value'])
        if type(value) in {int, float}:
            return -value if fact['operator'] == 'USub' else value
    if kind == 'binary' and fact['operator'] in {'Add', 'Sub', 'Mult'}:
        left, right = scalar(fact['left']), scalar(fact['right'])
        if type(left) in {int, float} and type(right) in {int, float}:
            return {'Add': lambda: left + right, 'Sub': lambda: left - right,
                    'Mult': lambda: left * right}[fact['operator']]()
    if kind in {'list', 'tuple'}:
        return [scalar(item) for item in fact['items']]
    raise ValueError('Nonliteral source expression')


@lru_cache(maxsize=None)
def source_tree(repository, path):
    content = (ROOTS[repository] / path).read_bytes()
    REVIEWED_FILES[(repository, path)] = {
        'repository': repository, 'path': path,
        'sha256': hashlib.sha256(content).hexdigest(),
    }
    return ast.parse(content)


def local_choices(constraint):
    """Read local choice tuples; never execute a function or comprehension."""
    semantics = constraint['semantics']
    if semantics.get('kind') != 'symbol' or '.' in semantics['name']:
        return None
    evidence = constraint['evidence'][0]
    tree = source_tree(evidence['repository'], evidence['path'])
    scopes = [tree]
    scopes.extend(node for node in ast.walk(tree) if isinstance(node, ast.ClassDef)
                  and node.lineno <= evidence['line'] <= node.end_lineno)
    assignments = {}
    for scope in scopes:
        for node in scope.body:
            if isinstance(node, ast.Assign):
                for target in node.targets:
                    if isinstance(target, ast.Name):
                        if isinstance(node.value, ast.Name) and node.value.id == target.id:
                            continue  # Class-local X = X refers to its enclosing binding.
                        assignments[target.id] = node.value

    def value(node, seen=frozenset()):
        if isinstance(node, ast.Name) and node.id in assignments and node.id not in seen:
            return value(assignments[node.id], seen | {node.id})
        return ast.literal_eval(node)

    node = assignments.get(semantics['name'])
    if not isinstance(node, (ast.Tuple, ast.List)) or not node.elts:
        return None
    try:
        # Labels may be translated; only the first component is a stored choice.
        if not all(isinstance(item, (ast.Tuple, ast.List)) and len(item.elts) == 2
                   for item in node.elts):
            return None
        return [value(item.elts[0]) for item in node.elts]
    except (ValueError, TypeError):
        return None


def choices(constraint, enums):
    semantics = constraint['semantics']
    name = semantics.get('name', semantics.get('function', ''))
    if name.endswith(('.choices', '.int_field_choices', '.char_field_choices')):
        enum_name, accessor = name.rsplit('.', 1)
        candidates = [item for item in enums if item['name'] == enum_name]
        if len(candidates) == 1:
            enum = candidates[0]
            try:
                if accessor == 'char_field_choices' and 'ModerationEnum' in enum['bases']:
                    return [member['name'].lower() for member in enum['members']]
                values = [scalar(member['value']) for member in enum['members']]
                return [item[0] if isinstance(item, list) else item for item in values]
            except ValueError:
                return None
        if accessor in {'int_field_choices', 'char_field_choices'}:
            tree = source_tree('osf.io', 'osf/utils/workflows.py')
            declarations = [node for node in tree.body if isinstance(node, ast.ClassDef)
                            and node.name == enum_name
                            and any(isinstance(base, ast.Name) and base.id == 'ModerationEnum'
                                    for base in node.bases)]
            if len(declarations) == 1:
                pairs = [(target.id, ast.literal_eval(node.value))
                         for node in declarations[0].body if isinstance(node, ast.Assign)
                         for target in node.targets if isinstance(target, ast.Name)]
                return [name.lower() if accessor == 'char_field_choices' else number
                        for name, number in pairs]
        # ChoiceEnum classes are built from these literal lists in workflows.py.
        definitions = {
            'DefaultStates': ('DEFAULT_STATES',),
            'ReviewStates': ('DEFAULT_STATES', 'REVIEW_STATES'),
            'DefaultTriggers': ('DEFAULT_TRIGGERS',),
            'ReviewTriggers': ('DEFAULT_TRIGGERS', 'REVIEW_TRIGGERS'),
            'ChronosSubmissionStatus': ('CHRONOS_STATUS_STATES',),
        }
        if enum_name in definitions:
            tree = source_tree('osf.io', 'osf/utils/workflows.py')
            assignments = {target.id: node.value for node in tree.body
                           if isinstance(node, ast.Assign) for target in node.targets
                           if isinstance(target, ast.Name)}
            values = []
            for variable in definitions[enum_name]:
                node = assignments[variable]
                node = node.right if isinstance(node, ast.BinOp) else node
                values.extend(item[1] for item in ast.literal_eval(node))
            return values
    return local_choices(constraint)


def expression(constraint, enums):
    """Return (expression, reason); value is a present, nonempty input value."""
    kind, semantics = constraint['kind'], constraint['semantics']
    operators = {
        'length': ('length(value)', '<='),
        'json-schema-minLength': ('length(value)', '>='),
        'json-schema-maxLength': ('length(value)', '<='),
        'json-schema-maxItems': ('length(value)', '<='),
        'json-schema-minItems': ('length(value)', '>='),
        'json-schema-minimum': ('value', '>='),
        'json-schema-maximum': ('value', '<='),
    }
    if kind in operators:
        try:
            bound = scalar(semantics)
            if type(bound) not in {int, float}:
                raise ValueError('Not a numeric bound')
            operand, operator = operators[kind]
            return f'{operand} {operator} {json.dumps(bound)}', None
        except ValueError:
            return None, 'Bound depends on runtime configuration; no fixed limit is asserted.'
    if kind in {'domain', 'json-schema-enum'}:
        values = scalar(semantics) if kind == 'json-schema-enum' else choices(constraint, enums)
        if values and all(item is None or type(item) in {str, int, bool} for item in values):
            return ' or '.join('value == ' + json.dumps(item) for item in values), None
        return None, 'Dynamic or unresolved choice domain; exact source expression remains in inventory.'
    if kind == 'validation':
        clauses = []
        for item in semantics.get('items', []):
            function = item.get('function', '').split('.')[-1]
            if function not in {'MinValueValidator', 'MaxValueValidator'}:
                return None, None
            try:
                bound = scalar(item['arguments'][0])
            except (ValueError, KeyError, IndexError):
                return None, 'Validator bound depends on runtime configuration.'
            operator = '>=' if function == 'MinValueValidator' else '<='
            clauses.append('value ' + operator + ' ' + json.dumps(bound))
        if clauses:
            return ' and '.join(clauses), None
    return None, None

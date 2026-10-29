"""Source/CST model. Definitions and selected resource instances have distinct identities."""
from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path


def children(node, kind=None):
    return [n for n in node.get('children', []) if 'node' in n and
            (kind is None or n['node'] == kind)]


def tokens(node):
    if 'token' in node:
        return [node['text']]
    return [token for n in node.get('children', []) for token in tokens(n)]


def first(node, kind):
    return next(iter(children(node, kind)), None)


def spelling(node):
    named = first(node, 'name')
    if named:
        return tokens(named)[0]
    path = first(node, 'path')
    if path:
        from ..cst import static_names
        return '.'.join(static_names(path) or ())
    return ''


def walk(node):
    yield node
    for child in children(node):
        yield from walk(child)


@dataclass
class Diagnostic:
    code: str
    message: str
    file: str
    line: int
    column: int
    related: list = field(default_factory=list)


class StopResolution(Exception):
    pass


@dataclass(eq=False)
class Scope:
    parent: Scope | None
    owner: Symbol | None = None
    names: dict = field(default_factory=dict)


@dataclass(eq=False)
class Symbol:
    name: str
    kind: str
    node: dict
    file: Path
    scope: Scope
    visibility: str = 'public'
    flags: set = field(default_factory=set)
    members: Scope | None = None
    formals: list = field(default_factory=list)
    constraint: dict | None = None
    default: dict | None = None
    constraint_scope: Scope | None = None
    declared_type: dict | None = None
    alias: Ref | None = None
    state: str = ''
    family: Symbol | None = None
    specializations: list = field(default_factory=list)
    patterns: tuple = ()
    pattern_nodes: tuple = ()
    declaration_only: bool = False
    constant: object = None

    @property
    def uid(self):
        if self.constant is not None:
            def render(key):
                if type(key) is int:
                    return hex(key)
                if isinstance(key, tuple):
                    parts = ', '.join(render(item) for item in key)
                    return '(' + parts + (',' if len(key) == 1 else '') + ')'
                return repr(key)
            # Canonical keys keep their original values/equality. Only opaque
            # in-graph UID text uses unbounded hexadecimal integer rendering.
            return 'constant:' + render(self.constant.canonical_key)
        return f'{self.file}:{self.node.get("span", {}).get("start", 0)}:{self.kind}:{self.name}'


@dataclass(frozen=True)
class ArgumentSite:
    file: Path
    node: dict
    label: str
    formal: Symbol


@dataclass(eq=False)
class Ref:
    symbol: Symbol
    env: dict = field(default_factory=dict)
    instance: tuple = ()
    args: tuple = ()
    surface: bool = False
    role_owner: Ref | None = None
    family_contracts: tuple = ()
    provenance: tuple = ()
    substituted: frozenset = frozenset()

    def identity(self, active=None):
        active = set() if active is None else active
        if id(self) in active:
            return ('recursive', self.symbol.uid, self.instance, self.surface)
        active = active | {id(self)}
        return (self.symbol.uid, self.instance, self.surface,
                tuple((key, val.identity(active)) for key, val in sorted(self.env.items())),
                tuple(arg.identity(active) for arg in self.args),
                self.role_owner.identity(active) if self.role_owner else None)



DEFINITIONS = {
    'module_decl': 'module', 'concept_decl': 'concept',
    'create_decl': 'instance', 'alias_template_decl': 'name_alias', 'name_alias_decl': 'name_alias',
    'world_decl': 'world', 'build_decl': 'build', 'deployment_decl': 'deployment',
    'renamer_decl': 'renamer',
    'primitive_decl': 'primitive', 'alias_decl': 'type', 'intent_decl': 'intent',
    'enum_decl': 'enum', 'value_decl': 'value_type', 'format_decl': 'format',
    'record_decl': 'record', 'trait_decl': 'trait', 'context_decl': 'context',
    'resource_decl': 'target', 'policy_decl': 'policy', 'predicate_decl': 'predicate',
    'source_decl': 'source', 'view_decl': 'view',
    'contextual_decl': 'function', 'derived_decl': 'derived', 'member_decl': 'member',
    'signature_decl': 'signature', 'operation_decl': 'operation', 'query_decl': 'query',
    'question_decl': 'question', 'recipe_decl': 'recipe', 'profile_decl': 'profile',
    'workflow_decl': 'workflow', 'coordination_decl': 'coordination',
    'representation_catalogue': 'representation_catalogue',
    'field_decl': 'field', 'relationship_decl': 'field', 'use_field': 'field',
    'host_requirement': 'host', 'profile_member': 'derived_operation', 'signature_member': 'method', 'context_use': 'context_alias',
    'shared_inherit': 'shared', 'catalogue_decl': 'catalogue', 'store_decl': 'store',
    'projection_decl': 'projection', 'replica_decl': 'replica',
}
TYPE_KINDS = {'primitive', 'type', 'intent', 'enum', 'value_type', 'format', 'record',
              'trait', 'context', 'signature', 'builtin_type', 'type_expression'}
CALLABLE_KINDS = {'policy', 'predicate', 'function', 'operation', 'query', 'question',
                  'method', 'host', 'recipe', 'builtin_function', 'derived'}

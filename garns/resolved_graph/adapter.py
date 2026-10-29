"""Direct frontend graph views. No copied IR or physical naming policy."""
from types import MappingProxyType
from .api import (TargetAttachment, Declaration, Field, Type, Resource, World, ResolvedGraph, Callable,
                  Expression, NameExpression, CallExpression, LiteralExpression, ValidationInputExpression)
from ..frontend.model import Ref, children, first, tokens, TYPE_KINDS, CALLABLE_KINDS
from ..frontend.collections import frames
from ..frontend.analysis import analyze_resolved


class GraphError(ValueError):
    pass


class _TargetAttachment(TargetAttachment):
    def __init__(self, graph, ref, owner_path, symbol, kind):
        self._module = graph._view(ref)
        self._owner_path = owner_path
        clause = first(symbol.node, kind)
        self._origin = MappingProxyType(dict(file=str(symbol.file), **clause.get('span', {})))
    @property
    def module(self):
        return self._module
    @property
    def owner_path(self):
        return self._owner_path
    @property
    def origin(self):
        return self._origin


class _Declaration(Declaration):
    def __init__(self, graph, ref):
        self._graph, self._ref = graph, ref
    @property
    def identity(self):
        return self._ref.identity()
    @property
    def name(self):
        return self._ref.symbol.name
    @property
    def kind(self):
        return self._ref.symbol.kind
    @property
    def path(self):
        symbols = {s.uid: s for s in self._graph._resolver.symbols}
        prefix = tuple(symbols[uid].name for uid in self._ref.instance)
        owners = []
        scope = self._ref.symbol.scope
        while scope and scope.owner:
            if scope.owner.kind not in {'module', 'world', 'build', 'deployment'}:
                owners.append(scope.owner.name)
            scope = scope.parent
        return prefix + tuple(reversed(owners)) + (self.name,)
    @property
    def bindings(self):
        symbols = self._graph._binding_symbols
        return tuple((self._graph._view(Ref(symbols[key])), self._graph._view(value))
                     for key, value in self._ref.env.items() if key in symbols)
    @property
    def target_scopes(self):
        r = self._graph._resolver
        symbols = self._graph._binding_symbols
        result = []
        for length in range(1, len(self._ref.instance) + 1):
            instance = self._ref.instance[:length]
            if instance in r.target_scopes:
                ref, symbol = r.target_scopes[instance]
                path = tuple(symbols[uid].name for uid in instance)
                result.append(_TargetAttachment(self._graph, ref, path, symbol, 'target_scope_clause'))
        return tuple(result)
    @property
    def arguments(self):
        return tuple(self._graph._view(value) for value in self._ref.args)
    @property
    def constant_value(self):
        return self._ref.symbol.constant
    @property
    def alias_target(self):
        if self.kind != 'name_alias' or any(
                formal.uid not in self._ref.env for formal in self._ref.symbol.formals):
            return None
        r = self._graph._resolver
        with frames(r, self._ref):
            return self._graph._view(r.dereference(self._ref, self._ref.symbol.scope,
                                                  self._ref.symbol.node))
    @property
    def origin(self):
        return MappingProxyType(dict(file=str(self._ref.symbol.file),
                                     **self._ref.symbol.node.get('span', {})))


class _Field(_Declaration, Field):
    @property
    def declared_type(self):
        r = self._graph._resolver
        return self._graph._view(r.declaration_type(self._ref, self._ref.symbol.declared_type))


class _Type(_Declaration, Type):
    @property
    def base_type(self):
        typed = self._ref.symbol.declared_type
        return self._graph._view(self._graph._resolver.declaration_type(self._ref, typed)) if typed else None
    @property
    def requires(self):
        from ..frontend.semantics import TYPE_NODES
        excluded = {'name', 'template_parameters', 'existence_block'} | TYPE_NODES
        nodes = [n for n in children(self._ref.symbol.node)
                 if n['node'] not in excluded and n['node'] not in {'type_ref', 'record_body'}]
        return tuple(_expression_view(self._graph, self._ref, n) for n in nodes)
    def fields(self):
        return self._graph._fields(self._ref)


class _Resource(_Declaration, Resource):
    @property
    def target_name(self):
        ref = self._graph._resolver.target_names.get(self.identity)
        return (_TargetAttachment(self._graph, ref, self.path, self._ref.symbol, 'target_name_clause')
                if ref is not None else None)

    @property
    def row_type(self):
        typed = first(self._ref.symbol.node, 'type_ref')
        return self._graph._view(self._graph._resolver.declaration_type(self._ref, typed)) if typed else None
    def fields(self):
        row = self.row_type
        return row.fields() if row else ()
    @property
    def identity_paths(self):
        clause = first(self._ref.symbol.node, 'identity_clause')
        paths = first(clause, 'path_list') if clause else None
        return tuple(tuple(tokens(p)[::2]) for p in children(paths)) if paths else None
    def constraints(self):
        nodes = children(self._ref.symbol.node)
        if any(n['node'] in {'unique_clause', 'rule_decl', 'relationship_decl', 'use_field'} for n in nodes):
            raise NotImplementedError('resource constraint views are not connected yet')
        return ()


class _World(_Declaration, World):
    def declarations(self):
        r = self._graph._resolver
        components = r.world_components[self.identity]
        found = {}
        for component in components:
            pending = [component]
            visited = set()
            while pending:
                owner = pending.pop()
                if owner.identity() in visited:
                    continue
                visited.add(owner.identity())
                scope = owner.symbol.members
                if not scope:
                    continue
                for member in scope.names.values():
                    kind = member.symbol.kind
                    if kind in {'instance', 'shared', 'module', 'world', 'parameter'}:
                        continue
                    ref = Ref(member.symbol, owner.env, owner.instance,
                              provenance=owner.provenance)
                    found[ref.identity()] = self._graph._view(ref)
                    if kind in {'record', 'trait', 'context', 'value_type'}:
                        pending.append(ref)
        return tuple(found.values())
    def find(self, path_components):
        if isinstance(path_components, str) or not path_components:
            raise TypeError('lookup requires nonempty name components')
        r = self._graph._resolver
        with frames(r, self._ref):
            ref = r.resolve_path(tuple(path_components), self._ref.symbol.members,
                                 self._ref.env, self._ref.symbol.node)
            return self._graph._view(r.dereference(ref, self._ref.symbol.members, self._ref.symbol.node))


class _Graph(ResolvedGraph):
    def __init__(self, resolver, worlds):
        self._resolver, self._worlds = resolver, worlds
        # Formals live on their declarations, not in Resolver.symbols. Retain
        # their actual declaration objects rather than dropping bound values.
        self._binding_symbols = {}
        pending = list(resolver.symbols)
        while pending:
            symbol = pending.pop()
            if symbol.uid in self._binding_symbols:
                continue
            self._binding_symbols[symbol.uid] = symbol
            pending.extend(symbol.formals)
    def worlds(self):
        return tuple(_World(self, ref) for ref in self._worlds)
    def _view(self, ref):
        if ref is None:
            return None
        cls = _Resource if ref.symbol.kind == 'target' else (
            _Field if ref.symbol.kind == 'field' else _Type if ref.symbol.kind in TYPE_KINDS else
            _Callable if ref.symbol.kind in CALLABLE_KINDS else _Declaration)
        return cls(self, ref)
    def _fields(self, ref):
        scope = ref.symbol.members
        if not scope:
            return ()
        with frames(self._resolver, ref):
            return tuple(self._view(self._resolver.member(ref, name, scope, value.symbol.node))
                         for name, value in scope.names.items() if value.symbol.kind == 'field')


def from_documents(documents, entry):
    r, report, worlds = analyze_resolved(documents, entry)
    if report['diagnostics'] or not report['complete']:
        raise GraphError(str(report['diagnostics'] or report['dependent_obligations']))
    return _Graph(r, worlds)


def resolve_garns(entry):
    from ..frontend.loader import load
    documents, errors = load([entry])
    if errors:
        raise GraphError(str(errors))
    return from_documents(documents, entry)


class _Callable(_Declaration, Callable):
    @property
    def implementation_kind(self):
        if self.kind == 'builtin_function':
            return 'builtin'
        return 'external' if self._ref.symbol.node.get('node') == 'host_requirement' else 'garns'
    @property
    def parameters(self):
        from ..frontend.semantics import callable_scope
        scope = callable_scope(self._graph._resolver, self._ref)
        return tuple(self._graph._view(Ref(ref.symbol, ref.env, self._ref.instance))
                     for name, ref in scope.names.items() if name != 'input')
    @property
    def body(self):
        if self.implementation_kind != 'garns':
            return None
        from ..frontend.semantics import TYPE_NODES
        nodes = [n for n in children(self._ref.symbol.node)
                 if n['node'] not in TYPE_NODES | {'name', 'parameters', 'template_parameters', 'path'}]
        if len(nodes) != 1:
            raise NotImplementedError('callable needs a single body syntax node')
        return _expression_view(self._graph, self._ref, nodes[0])


def _expression_view(graph, owner, node):
    from ..frontend.semantics import expression, callable_scope, local
    from ..frontend.model import Scope
    r = graph._resolver
    facts, callees = {}, {}
    def observe(event, syntax, ref, scope, env):
        (callees if event == 'call' else facts)[id(syntax)] = ref
    previous = getattr(r, 'graph_observer', None)
    r.graph_observer = observe
    try:
        with frames(r, owner):
            if owner.symbol.kind in {'type', 'intent'}:
                scope = Scope(owner.symbol.scope, owner.symbol)
                base = r.declaration_type(owner, owner.symbol.declared_type)
                local(scope, '$', owner.symbol.node, base)
            else:
                scope = callable_scope(r, owner)
            expression(r, node, scope, owner.env)
    finally:
        r.graph_observer = previous
    def view(syntax):
        cls = _Call if id(syntax) in callees else (
            _Name if syntax['node'] in {'identifier', 'path', 'callable_path'} and id(syntax) in facts else
            _Literal if syntax['node'] in {'number', 'string', 'true', 'false', 'null'} else
            _Input if syntax['node'] == 'validation_input' else _Expression)
        return cls(graph, owner, syntax, facts, callees, view)
    return view(node)


def _readonly(value):
    if isinstance(value, dict):
        return MappingProxyType({k: _readonly(v) for k, v in value.items()})
    if isinstance(value, list):
        return tuple(_readonly(v) for v in value)
    return value


class _Expression(Expression):
    def __init__(self, graph, owner, node, facts, callees, view):
        self._graph, self._owner, self._node = graph, owner, node
        self._facts, self._callees, self._view = facts, callees, view
    @property
    def syntax_kind(self):
        return self._node['node']
    @property
    def syntax(self):
        return _readonly(self._node)
    @property
    def children(self):
        return tuple(self._view(n) for n in children(self._node))
    @property
    def result_type(self):
        ref = self._facts.get(id(self._node))
        if ref is None:
            return None
        r = self._graph._resolver
        typed = r.value_type(ref, ref.symbol.scope, self._node) or ref
        return self._graph._view(typed)


class _Name(_Expression, NameExpression):
    @property
    def referenced_declaration(self):
        return self._graph._view(self._facts[id(self._node)])


class _Call(_Expression, CallExpression):
    @property
    def callee(self):
        return self._graph._view(self._callees[id(self._node)])
    @property
    def arguments(self):
        result = []
        for n in children(self._node):
            if n['node'] == 'argument':
                label = first(n, 'name')
                result.append((tokens(label)[0] if label else None, self._view(children(n)[-1])))
        return tuple(result)


class _Literal(_Expression, LiteralExpression):
    @property
    def value(self):
        import json
        from decimal import Decimal
        kind = self.syntax_kind
        if kind == 'number':
            return Decimal(tokens(self._node)[0])
        if kind == 'string':
            return json.loads(tokens(self._node)[0])
        return {'true': True, 'false': False, 'null': None}[kind]


class _Input(_Expression, ValidationInputExpression):
    @property
    def validation_owner(self):
        return self._graph._view(self._owner)

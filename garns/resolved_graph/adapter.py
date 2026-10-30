"""Direct frontend graph views. No copied IR or physical naming policy."""
from types import MappingProxyType
from collections.abc import Mapping
from .api import (TargetAttachment, Declaration, Concept, Requirement, Field, Type, Resource, World, ResolvedGraph, Callable,
                  Expression, NameExpression, CallExpression, ConceptApplicationExpression, LiteralExpression, ValidationInputExpression)
from ..frontend.model import Ref, children, first, tokens, TYPE_KINDS, CALLABLE_KINDS
from ..cst import declared_syntax, after_token, declaration_body, declaration_clause, reference_spine, static_names, call_arguments, scalar
from ..frontend.conditions import FAMILY, LOCAL, GUARDS
from ..frontend.collections import frames
from ..frontend.analysis import analyze_resolved


class GraphError(ValueError):
    pass


class _TargetAttachment(TargetAttachment):
    def __init__(self, graph, ref, owner_path, symbol, kind):
        self._module = graph._view(ref)
        self._owner_path = owner_path
        clause = declaration_clause(symbol.node, kind)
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
    def template_requirements(self):
        ref = self._ref
        primary = ref.symbol.family or ref.symbol
        if ref.symbol.family is not None:
            # Candidate formals differ from the primary family formals. The
            # selected arguments retain the original family argument order.
            candidate_formals = {formal.uid for formal in ref.symbol.formals}
            environment = {key: value for key, value in ref.env.items() if key not in candidate_formals}
            environment.update((formal.uid, actual) for formal, actual in zip(primary.formals, ref.args))
            family_ref = Ref(primary, environment, ref.instance, ref.args,
                             provenance=ref.provenance, substituted=ref.substituted)
        else:
            family_ref = ref
        return tuple(_Requirement(self._graph, family_ref, clause, 'family')
                     for clause in children(primary.node, FAMILY)) + tuple(
                     _Requirement(self._graph, ref, clause, 'local')
                     for clause in children(ref.symbol.node, LOCAL))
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


class _Requirement(Requirement):
    def __init__(self, graph, owner, clause, role):
        self._graph, self._owner, self._clause, self._role = graph, owner, clause, role
    @property
    def role(self):
        return self._role
    @property
    def expression(self):
        return _expression_view(self._graph, self._owner, children(self._clause)[0], condition=True)
    @property
    def origin(self):
        return MappingProxyType(dict(file=str(self._owner.symbol.file), **self._clause.get('span', {})))


class _Concept(_Declaration, Concept):
    @property
    def condition(self):
        from ..frontend.conditions import condition_body
        return _expression_view(self._graph, self._ref, condition_body(self._ref.symbol.node), condition=True)
    @property
    def constant_value(self):
        from ..frontend.concepts import application_value, probe_effects
        from ..frontend.specialization import dependent
        ref = self._ref
        required = list(ref.symbol.formals)
        scope = ref.symbol.scope
        while scope:
            if scope.owner:
                required.extend(scope.owner.formals)
            scope = scope.parent
        if any(formal.uid not in ref.env for formal in required) or dependent(ref):
            return None
        r = self._graph._resolver
        rollback = probe_effects(r)
        previous = r.condition_observer
        r.condition_observer = None
        try:
            with frames(r, ref):
                result = application_value(r, ref, ref.symbol.members, ref.symbol.node, bind_defaults=False)
                return result.symbol.constant
        finally:
            r.condition_observer = previous
            rollback()


class _Field(_Declaration, Field):
    @property
    def declared_type(self):
        r = self._graph._resolver
        typed = declared_syntax(self._ref.symbol.node) or self._ref.symbol.declared_type
        return self._graph._view(r.declaration_type(self._ref, typed))


class _Type(_Declaration, Type):
    @property
    def base_type(self):
        typed = declared_syntax(self._ref.symbol.node) or self._ref.symbol.declared_type
        return self._graph._view(self._graph._resolver.declaration_type(self._ref, typed)) if typed else None
    @property
    def requires(self):
        runtime = after_token(self._ref.symbol.node, 'requires')
        return (_expression_view(self._graph, self._ref, runtime),) if runtime is not None else ()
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
        typed = after_token(self._ref.symbol.node, 'of')
        return self._graph._view(self._graph._resolver.declaration_type(self._ref, typed)) if typed else None
    def fields(self):
        row = self.row_type
        return row.fields() if row else ()
    @property
    def identity_paths(self):
        clause = first(declaration_body(self._ref.symbol.node), 'identity_clause')
        paths = first(clause, 'path_list') if clause else None
        if paths is None:
            return None
        names = tuple(static_names(path) for path in children(paths))
        return names if all(path is not None for path in names) else None
    def constraints(self):
        nodes = children(declaration_body(self._ref.symbol.node))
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
            _Field if ref.symbol.kind == 'field' else _Concept if ref.symbol.kind == 'concept' else _Type if ref.symbol.kind in TYPE_KINDS else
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
        node = self._ref.symbol.node
        body = after_token(node, '=')
        if body is None:
            owned = declaration_body(node)
            body = owned if owned is not node else None
        if body is None:
            declared = declared_syntax(node)
            nodes = [child for child in children(node) if child is not declared and
                     child['node'] not in GUARDS | {'name', 'parameters', 'template_parameters', 'path', 'type_ref'}]
            if len(nodes) != 1:
                raise NotImplementedError('callable needs a single body syntax node')
            body = nodes[0]
        return _expression_view(self._graph, self._ref, body)



def _expression_view(graph, owner, node, *, condition=False):
    from ..frontend.semantics import expression, callable_scope, local
    from ..frontend.model import Scope
    r = graph._resolver
    facts, callees, applications, references = {}, {}, {}, set()
    def observe(event, syntax, ref, scope, env):
        if event in {'call', 'condition_call'}:
            callees[id(syntax)] = ref
        elif event == 'concept_application':
            applications[id(syntax)] = ref
        elif event in {'expression', 'condition_reference', 'condition'}:
            facts[id(syntax)] = ref
            if event == 'condition_reference':
                references.add(id(syntax))
    previous = getattr(r, 'graph_observer', None)
    previous_condition = r.condition_observer
    r.graph_observer = observe
    r.condition_observer = observe
    try:
        with frames(r, owner):
            if condition:
                from ..frontend.concepts import evaluate, probe_effects
                rollback = probe_effects(r)
                try:
                    evaluate(r, node, owner.symbol.members or owner.symbol.scope, owner.env)
                finally:
                    rollback()
                scope = None
            elif owner.symbol.kind in {'type', 'intent'}:
                scope = Scope(owner.symbol.members or owner.symbol.scope, owner.symbol)
                base = r.declaration_type(owner, owner.symbol.declared_type)
                local(scope, '$', owner.symbol.node, base)
            else:
                scope = callable_scope(r, owner)
            if not condition:
                expression(r, node, scope, owner.env)
    finally:
        r.graph_observer = previous
        r.condition_observer = previous_condition
    # Associate an authored terminal call step with its complete native path.
    # Raw children remain untouched; the same call is not dispatched twice.
    owned_calls = set()
    pending = [node]
    while pending:
        syntax = pending.pop()
        pending.extend(children(syntax))
        if syntax['node'] not in {'path', 'postfix'}:
            continue
        spine = reference_spine(syntax)
        if spine is not None and spine.steps and spine.steps[-1].kind == 'call':
            call = spine.steps[-1].syntax
            if id(call) in callees:
                callees[id(syntax)] = callees[id(call)]
                owned_calls.add(id(call))

    def view(syntax):
        kind = syntax['node']
        reference = reference_spine(syntax) if kind in {'path', 'postfix', 'identifier', 'type_ref'} else None
        named = reference is not None and reference.name is not None and not any(
            step.kind in {'call', 'index'} for step in reference.steps)
        resolved = facts.get(id(syntax))
        if resolved is not None and resolved.symbol.name == '<index>':
            named = False
        condition_reference = id(syntax) in references and named
        if kind != 'type_segment' and id(syntax) in applications:
            cls = _ConceptApplication
        elif id(syntax) in callees and id(syntax) not in owned_calls:
            cls = _Call
        elif (kind == 'callable_path' or named) and id(syntax) in facts or condition_reference:
            # A call's resolved result is a type, not a name occurrence.
            cls = _Name
        elif kind in {'number', 'string', 'true', 'false', 'null'}:
            cls = _Literal
        elif kind == 'validation_input':
            cls = _Input
        else:
            cls = _Expression
        return cls(graph, owner, syntax, facts, callees, view, applications)
    return view(node)


def _readonly(value):
    if isinstance(value, Mapping):
        return MappingProxyType({k: _readonly(v) for k, v in value.items()})
    if isinstance(value, (list, tuple)):
        return tuple(_readonly(v) for v in value)
    return value


class _Expression(Expression):
    def __init__(self, graph, owner, node, facts, callees, view, applications):
        self._graph, self._owner, self._node = graph, owner, node
        self._facts, self._callees, self._view = facts, callees, view
        self._applications = applications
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
            ref = self._facts.get(id(scalar(self._node)))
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
        spine = reference_spine(self._node)
        call = spine.steps[-1] if spine is not None and spine.steps and spine.steps[-1].kind == 'call' else self._node
        return tuple((argument.name, self._view(argument.value)) for argument in call_arguments(call))



class _ConceptApplication(_Expression, ConceptApplicationExpression):
    @property
    def concept(self):
        return self._graph._view(self._applications[id(self._node)])
    @property
    def arguments(self):
        return self.concept.arguments
    @property
    def result_type(self):
        return self._graph._view(self._graph._resolver.builtins.names['Boolean'])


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

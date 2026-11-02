"""Closed package/module scopes, declaration origins, specialization and visibility."""
from __future__ import annotations

from dataclasses import asdict, replace
from pathlib import Path
import json

from .import_paths import import_path_error
from .model import (CALLABLE_KINDS, DEFINITIONS, TYPE_KINDS, ArgumentSite, Diagnostic, Ref, Scope,
                    StopResolution, Symbol, children, first, spelling, tokens, walk)
from ..cst import (declaration_body, declared_syntax, parameter_kind, after_token,
                   declaration_clause, conformance_types, require_static_names,
                   static_path_uses, CSTError)


PACK_ROLES = ('pack_parameter', 'pack_expansion', 'pack_index')


def reject_pack_syntax(r):
    """Fail closed on variadic pack syntax (D1) until the Rust resolver replaces this frontend.

    The shared grammar accepts pack formals, expansions and pack indexing; this frontend
    implements none of them. Each such node gets one positioned
    E_UNSUPPORTED_REFERENCE_CONTEXT naming its role, so no pack form is silently dropped
    or misread. Called after linking, so the linked state is unchanged.
    """
    for path, scope in r.files.items():
        for node in walk(r.documents[path]['root']):
            if node['node'] in PACK_ROLES:
                r.attempt(r.error, 'E_UNSUPPORTED_REFERENCE_CONTEXT',
                          'reference semantics not implemented for '+node['node'], node, scope)


class Resolver:
    def __init__(self, documents):
        self.documents = {Path(p).resolve(): d for p, d in documents.items()}
        self.files = {}
        self.exports = {}
        self.file_state = {}
        self.symbols = []
        self.pending_specializations = []
        self.selection_trace = []
        self.candidate_rejections = []
        self.representation_checks = []
        self.relation_checks = []
        self.renamer_requests = {}
        self.renamer_proposals = []
        self.relation_references = {}
        self.read_dependencies = []
        self.collection_cache = {}
        self.collection_active = set()
        self.dependency_captures = []
        self.diagnostics = []
        self.obligations = []
        self.resolutions = []
        self.applications = []
        self.external_bindings = []
        self.stack = []
        self.active_refs = []
        self.components = {}
        self.target_scopes = {}
        self.target_names = {}
        self.owner_contexts = {}
        self.inherited_components = set()
        self.checking = set()
        self.checked = set()
        self.builtins = Scope(None)
        self.surface_mismatch = None
        from .substitution_context import SubstitutionContext, ExpansionGuard
        self.substitution = SubstitutionContext()
        self.alias_expansion = ExpansionGuard()
        self.concept_expansion = ExpansionGuard()
        self.supports_probe = False
        self.condition_observer = None
        self._bootstrap()
        for path, doc in self.documents.items():
            scope = Scope(self.builtins)
            self.files[path] = scope
            for syntax, role in static_path_uses(doc['root']):
                self.attempt(self.static_path, syntax, scope, role)
            self._collect(doc['root'], scope, path)

    def static_path(self, node, scope, role='static reference', code='E_STATIC_PATH'):
        """Reject unsupported shape independently of generic substitution."""
        try:
            return require_static_names(node)
        except CSTError as error:
            self.error(code, role+' '+str(error), error.syntax, scope, dependent=False)

    def _bootstrap(self):
        for name in ['Integer', 'Boolean', 'Float64', 'ExactNumber', 'Text', 'Bytes', 'Unit']:
            self._builtin(name, 'builtin_type')
        for name, arity in [('identity', 1), ('list', 1), ('set', 1), ('object', 2),
                            ('optional', 1), ('Patch', 1)]:
            symbol = self._builtin(name, 'builtin_type')
            for index in range(arity):
                formal = Symbol(f'T{index}', 'parameter', symbol.node, symbol.file,
                                self.builtins, flags={'target' if name == 'identity' else
                                       'fields' if name == 'Patch' else 'type'})
                symbol.formals.append(formal)
        self._builtin('resource', 'resource_kind')
        for name in ['row', 'context', 'IdentityRoleTarget']:
            self._builtin(name, 'constraint_constructor')
        for name in ['length', 'trim', 'matches', 'present', 'absent', 'revision',
                     'transaction_time']:
            self._builtin(name, 'builtin_function')
        for name, kind in [('all_authorized', 'projection'), ('key_ascending', 'order'),
                           ('declared_mutable_fields', 'fields')]:
            self._builtin(name, kind)

    def _builtin(self, name, kind):
        symbol = Symbol(name, kind, {'span': {'start': 0, 'line': 1, 'column': 1}},
                        Path('<builtin>'), self.builtins)
        self.builtins.names[name] = Ref(symbol)
        return symbol

    def scope_file(self, scope):
        current = scope
        while current:
            if current.owner:
                return current.owner.file
            for path, root in self.files.items():
                if root is current:
                    return path
            current = current.parent
        return Path('<input>')

    def error(self, code, message, node, scope, related=(), primary=None, *, dependent=None):
        if code in {'E_NAME', 'E_MEMBER', 'E_VISIBILITY', 'E_ARITY', 'E_ARGUMENT_KIND',
                    'E_CONSTRAINT', 'E_NO_SPECIALIZATION', 'E_CONSTANT_OPERAND_TYPE',
                    'E_CONSTANT_INVALID_VALUE', 'E_CONSTANT_RUNTIME', 'E_TEMPLATE_REQUIREMENT'}:
            from .creation_arguments import SubstitutionFailure, SubstitutionFailureKind
            self.substitution.reject(SubstitutionFailure(
                SubstitutionFailureKind.INVALID_TYPE, message, node, related), dependent=dependent)
        path = primary.file if primary else self.scope_file(scope)
        span = (primary.node if primary else node).get('span', {})
        notes = []
        for item in [*related, *self.stack]:
            if isinstance(item, ArgumentSite):
                position = item.node.get('span', {})
                note = dict(file=str(item.file), line=position.get('line', 1),
                            column=position.get('column', 1), declaration=item.label)
                if note not in notes:
                    notes.append(note)
                item = item.formal
            symbol = item.symbol if isinstance(item, Ref) else item
            if isinstance(symbol, Symbol):
                pos = symbol.node.get('span', {})
                note = dict(file=str(symbol.file), line=pos.get('line', 1),
                            column=pos.get('column', 1), declaration=symbol.name)
                if note not in notes:
                    notes.append(note)
        diagnostic = Diagnostic(code, message, str(path), span.get('line', 1),
                                span.get('column', 1), notes)
        key = (code, message, str(path), diagnostic.line, diagnostic.column)
        existing = next((d for d in self.diagnostics if
                         (d.code, d.message, d.file, d.line, d.column) == key), None)
        if existing is None:
            self.diagnostics.append(diagnostic)
        else:
            # Definition-time errors retain later instantiation provenance as well.
            for note in notes:
                if note not in existing.related:
                    existing.related.append(note)
        raise StopResolution(message)

    def attempt(self, function, *args, **kwargs):
        try:
            return function(*args, **kwargs)
        except StopResolution:
            return None

    def _insert(self, scope, symbol):
        if symbol.name in scope.names:
            self.attempt(self.error, 'E_DUPLICATE', f'duplicate declaration {symbol.name}',
                         symbol.node, scope, [scope.names[symbol.name]])
            return
        scope.names[symbol.name] = Ref(symbol)
        self.symbols.append(symbol)

    def _collect(self, node, scope, path, visibility='public', flags=None):
        kind = node.get('node')
        flags = set(flags or ())
        if kind == 'specialization_decl':
            self.pending_specializations.append((node, scope, path))
            return
        if kind == 'declaration':
            visibility = tokens(first(node, 'visibility'))[0] if first(node, 'visibility') else 'private'
            flags |= {tokens(n)[0] for n in children(node, 'declaration_modifier')}
        if kind == 'signature_member' and first(node, 'field_decl'):
            self._collect(first(node, 'field_decl'), scope, path)
            return
        if kind == 'shared_inherit' and first(node, 'name') is None:
            return  # Direct sharing contributes members, without declaring a second local name.
        if kind == 'shared_inherit':
            visibility = tokens(first(node, 'visibility'))[0] if first(node, 'visibility') else 'private'
        if kind in DEFINITIONS:
            name = spelling(node)
            if not name:
                return
            symbol = Symbol(name, DEFINITIONS[kind], node, path, scope, visibility, flags)
            if kind == 'view_decl' and tokens(node)[:1] == ['contextual']:
                symbol.flags.add('contextual')
            if kind == 'host_requirement' and tokens(node)[:2] == ['requires', 'value']:
                symbol.kind = 'value'
            elif kind == 'host_requirement' and tokens(node)[:2] == ['requires', 'task']:
                symbol.kind = 'task'
            if kind == 'signature_member' and tokens(node)[:1] == ['associated']:
                symbol.kind = 'target'
                symbol.flags |= {'associated', 'extern'}
            symbol.members = Scope(scope, symbol)
            self._insert(scope, symbol)
            formals = first(node, 'template_parameters')
            prefix = Scope(scope, symbol)
            if formals:
                for formal_node in children(formals, 'template_parameter'):
                    formal = self.make_formal(formal_node, symbol.members, prefix, path)
                    if formal.name in symbol.members.names:
                        self.attempt(self.error, 'E_DUPLICATE', 'duplicate formal '+formal.name,
                                     formal_node, symbol.members)
                    symbol.formals.append(formal)
                    symbol.members.names[formal.name] = Ref(formal)
                    prefix = Scope(prefix, symbol, {formal.name: Ref(formal)})
            from .conditions import validate_clauses
            self.attempt(validate_clauses, node, specialization=False,
                error=lambda message, syntax: self.error('E_TEMPLATE_REQUIREMENT', message, syntax, scope))
            symbol.declaration_only = kind in {'module_decl', 'world_decl'} and first(node, 'module_body') is None
            # Register ordinary children only, never descendant definitions from another scope.
            body = declaration_body(node)
            if body is not node:
                for child in children(body):
                    self._collect(child, symbol.members, path)
            elif kind in {'resource_decl', 'signature_decl', 'enum_decl',
                           'world_decl', 'build_decl', 'deployment_decl', 'profile_decl'}:
                for child in children(node):
                    if child.get('node') not in {'name', 'template_parameters'}:
                        self._collect(child, symbol.members, path)
            if kind == 'enum_decl':
                for variant in children(node, 'enum_name'):
                    variant_name = ''.join(tokens(variant))
                    self._insert(symbol.members, Symbol(variant_name, 'enum_variant', variant,
                                                        path, symbol.members))
            symbol.declared_type = (None if kind == 'policy_decl' else after_token(node, ':'))
            if symbol.kind in {'source', 'view', 'target'}:
                symbol.declared_type = symbol.declared_type or after_token(node, 'of')
            if kind == 'use_field':
                symbol.declared_type = children(node)[0]
            if symbol.kind in {'type', 'intent', 'value_type', 'format'}:
                symbol.declared_type = symbol.declared_type or after_token(node, '=')
            if kind == 'signature_member' and first(node, 'field_decl'):
                # Wrapped signature fields have their actual name/type in the field node.
                self._collect(first(node, 'field_decl'), scope, path)
            return
        if kind not in {'parameters', 'template_parameters', 'type_ref', 'import_decl',
                        'export_decl', 'export_item', 'name', 'base_spec', 'rule_decl',
                        'conformance', 'unique_clause', 'identity_clause', 'adopt_decl'}:
            for child in children(node):
                self._collect(child, scope, path, visibility, flags)

    def make_formal(self, node, scope, prefix, path):
        nested = first(node, 'template_parameters')
        category = parameter_kind(node)
        family = category == 'module_family'
        kind = 'family' if family else category
        parts = children(node)
        marks = [c.get('text') for c in node['children']]
        constraint = None
        if ':' in marks:
            start = next(i for i, c in enumerate(node['children']) if c.get('text') == ':')
            constraint = next(c for c in node['children'][start + 1:] if 'node' in c)
        default = parts[-1] if '=' in marks else None
        formal = Symbol(spelling(node), 'parameter', node, path, scope,
                        visibility='public' if tokens(node)[:1] == ['public'] else 'private', flags={kind},
                        constraint=constraint, default=default, constraint_scope=prefix)
        if family:
            formal.members = Scope(prefix, formal)
            inner_prefix = Scope(prefix, formal)
            for child in children(nested, 'template_parameter'):
                item = self.make_formal(child, formal.members, inner_prefix, path)
                formal.formals.append(item)
                formal.members.names[item.name] = Ref(item)
                inner_prefix = Scope(inner_prefix, formal, {item.name: Ref(item)})
            formal.constraint_scope = inner_prefix
        return formal

    def link_file(self, path, chain=()):
        state = self.file_state.get(path)
        if state == 'done':
            return
        scope = self.files[path]
        if state == 'busy':
            self.error('E_IMPORT_CYCLE', 'import cycle: '+ ' -> '.join(p.name for p in chain+(path,)),
                       self.documents[path]['root'], scope)
        self.file_state[path] = 'busy'
        exports = self.exports.setdefault(path, {})
        root = self.documents[path]['root']
        for node in children(root, 'import_decl'):
            self.link_import(node, path, scope, chain, exports)
        for member in list(scope.names.values()):
            symbol = member.symbol
            if symbol.kind == 'deployment' and symbol.scope is scope:
                for node in children(symbol.node, 'import_decl'):
                    self.link_import(node, path, symbol.members, chain)
        for node in children(root):
            if node['node'] == 'exported_decl':
                declaration = next(n for n in children(node) if n['node'] in DEFINITIONS)
                name = spelling(declaration)
                if name in scope.names:
                    self.export_alias(exports, name, scope.names[name], node, scope)
            elif node['node'] == 'export_decl':
                for item in children(node, 'export_item'):
                    parts = tokens(first(item, 'export_path'))
                    names = [p for p in parts if p != '.']
                    if 'builtin' in tokens(item):
                        found = self.builtins.names.get(names[0])
                        if found is None:
                            self.attempt(self.error, 'E_NAME', 'unknown intrinsic '+names[0], item, scope)
                    else:
                        found = self.attempt(self.resolve_path, names, scope, {}, item)
                    if found:
                        alias = spelling(item) or names[-1]
                        self.export_alias(exports, alias, found, item, scope)
        self.file_state[path] = 'done'

    def link_import(self, node, path, scope, chain, exports=None):
        literal = next(c['text'] for c in node['children'] if c.get('token') == 'STRING')
        imported_path = json.loads(literal)
        message = import_path_error(imported_path)
        if message:
            self.attempt(self.error, 'E_IMPORT_PATH', message, node, scope)
            return
        target = (path.parent / imported_path).resolve()
        if target not in self.files:
            self.attempt(self.error, 'E_IMPORT_MISSING', 'missing import '+literal, node, scope)
            return
        self.attempt(self.link_file, target, chain+(path,))
        if self.file_state.get(target) != 'done':
            return
        package = Symbol(spelling(node), 'package', node, path, scope)
        package.members = Scope(self.files[target], package, self.exports[target])
        self._insert(scope, package)
        for selection in children(node, 'selection'):
            names = [tokens(n)[0] for n in children(selection, 'name')]
            found = self.exports[target].get(names[0])
            if not found:
                self.attempt(self.error, 'E_NOT_EXPORTED',
                             f'{target.name} does not export {names[0]}', selection, scope,
                             [self.files[target].names[names[0]]]
                             if names[0] in self.files[target].names else [])
                continue
            self.bind_alias(scope, names[-1], found, selection)
            if 'export' in tokens(selection):
                if exports is None:
                    self.attempt(self.error, 'E_IMPORT_SCOPE_EXPORT',
                                 'file re-exports belong at file scope', selection, scope)
                else:
                    self.export_alias(exports, names[-1], found, selection, scope)

    def deployment_renamers(self, ref):
        """Discover selected renamer members, never an import's package namespace."""
        found = {}
        for member in ref.symbol.members.names.values():
            if member.symbol.kind not in {'renamer', 'name_alias'}:
                continue
            candidate = self.attempt(self.dereference, member, ref.symbol.members,
                                     ref.symbol.node)
            if candidate and candidate.symbol.kind == 'renamer':
                found[candidate.identity()] = candidate
        return list(found.values())

    def bind_alias(self, scope, name, ref, node):
        if name in scope.names:
            self.attempt(self.error, 'E_DUPLICATE', 'colliding alias '+name, node,
                         scope, [scope.names[name]])
        else:
            scope.names[name] = ref

    def export_alias(self, exports, name, ref, node, scope):
        if name in exports:
            self.attempt(self.error, 'E_DUPLICATE_EXPORT', 'duplicate export '+name,
                         node, scope, [exports[name]])
        else:
            exports[name] = ref

    def lookup(self, name, scope, env, node):
        current = scope
        rows = []
        while current:
            if getattr(current, 'implicit_row', None):
                rows.append(current.implicit_row)
            if name in current.names:
                found = current.names[name]
                if found.symbol.kind == 'parameter' and found.symbol.uid in env:
                    actual = env[found.symbol.uid]
                    if 'family' in found.symbol.flags:
                        return Ref(actual.symbol, actual.env, actual.instance, actual.args,
                                   actual.surface, actual.role_owner, actual.family_contracts +
                                   ((found.symbol, dict(env)),), actual.provenance,
                                   substituted=actual.substituted)
                    return actual
                instance = found.instance
                for frame in reversed(self.active_refs):
                    if frame.symbol is found.symbol.scope.owner:
                        instance = instance or frame.instance
                        break
                allowed = {f.uid for f in found.symbol.formals}
                lexical = found.symbol.scope
                while lexical:
                    if lexical.owner:
                        allowed.update(f.uid for f in lexical.owner.formals)
                    lexical = lexical.parent
                specialized = {k: v for k, v in {**found.env, **env}.items() if k in allowed}
                return Ref(found.symbol, specialized, instance, found.args,
                           found.surface, found.role_owner, found.family_contracts, found.provenance,
                           substituted=found.substituted.union(*(v.substituted for v in specialized.values())))
            if (current.owner and current is current.owner.members and
                    current.owner.kind in {'module', 'world', 'context', 'target', 'record', 'trait', 'deployment'} and
                    ('bases', current.owner.uid) not in self.checking):
                selected_instance = next((frame.instance for frame in reversed(self.active_refs)
                                          if frame.symbol is current.owner), ())
                inherited = self.members(Ref(current.owner, env, selected_instance), name, scope, node,
                                         include_own=False)
                if inherited:
                    return inherited
            current = current.parent
        for row in rows:
            from .templates import canonical
            visited = set()
            while row and row.identity() not in visited:
                visited.add(row.identity())
                if row.symbol.kind in {'field', 'local', 'member', 'derived', 'value'}:
                    row = self.value_type(row, scope, node)
                    continue
                row = canonical(self, row)
                if row.symbol.name in {'identity', 'optional'} and len(row.args) == 1:
                    row = row.args[0]
                    continue
                break
            found = self.members(row, name, scope, node) if row else None
            if found is None and row and row.symbol.kind == 'target':
                from .associations import inverse_member
                found = inverse_member(self, row, name, scope, node)
            if found:
                if row.symbol.kind in {'target', 'source', 'view'} and found.symbol.kind == 'field':
                    found.role_owner = row
                return found
        current = scope
        while current:
            if name == 'value' and '$' in current.names:
                self.error('E_NAME', 'unresolved identifier value; use $ for the validation input', node, scope)
            current = current.parent
        self.error('E_NAME', 'unresolved identifier '+name, node, scope, dependent=False)

    def resolve_path(self, parts, scope, env, node):
        if not parts:
            self.error('E_STATIC_PATH', 'missing static name path', node, scope, dependent=False)
        ref = self.lookup(parts[0], scope, env, node)
        for part in parts[1:]:
            ref = self.member(ref, part, scope, node)
        self.resolutions.append((str(ref.symbol.file), ref.symbol.name))
        return ref

    def dereference(self, ref, scope, node):
        symbol = ref.symbol
        if symbol.kind == 'parameter' and symbol.uid in ref.env:
            result = self.dereference(ref.env[symbol.uid], scope, node)
            return replace(result, substituted=result.substituted | ref.substituted)
        if symbol.kind == 'instance':
            from .composition import create, world_access
            result = create(self, ref, scope, node)
            world_access(self, result, scope, node)
            return result
        if symbol.kind == 'name_alias':
            from .composition import alias
            return alias(self, ref, scope, node)
        if symbol.kind in {'context_alias', 'shared'}:
            path = first(symbol.node, 'path')
            if symbol.kind == 'shared':
                # Direct sharing names an existing selected component.
                target = self.resolve_path(self.static_path(path, symbol.scope, 'shared/context reference'), symbol.scope, ref.env, node)
            else:
                target = self.resolve_path(self.static_path(path, symbol.scope, 'shared/context reference'), symbol.scope, ref.env, node)
            return self.dereference(target, scope, node)
        from .composition import world_access
        world_access(self, ref, scope, node)
        return ref

    def deferred(self, ref, name, node, scope):
        from .composition import completing_world
        if completing_world(self):
            self.error('E_WORLD_INCOMPLETE', 'world still has an unresolved dependency '+name,
                       node, scope, [ref])
        origin = ref.symbol
        entry = dict(file=str(scope.owner.file if scope.owner else origin.file),
                     line=node.get('span', {}).get('line', 1),
                     parameter=origin.name, member=name,
                     reason='dependent member must be checked with actual template bindings')
        if entry not in self.obligations:
            self.obligations.append(entry)
        return Ref(Symbol(name, 'dependent', node, origin.file, scope, alias=ref), ref.env,
                   ref.instance, provenance=ref.provenance)

    def member(self, ref, name, scope, node):
        ref = self.dereference(ref, scope, node)
        symbol = ref.symbol
        if symbol.kind == 'parameter':
            if name == 'IdentityRole' and 'target' in symbol.flags:
                return Ref(Symbol('IdentityRole', 'role_constraint', node, symbol.file, scope,
                                  alias=ref), ref.env, ref.instance)
            if symbol.constraint:
                constrained = self.resolve_type(symbol.constraint, symbol.constraint_scope,
                                                ref.env, purpose='constraint')
                if constrained.surface:
                    constrained = Ref(constrained.symbol, constrained.env, ref.instance,
                                      provenance=ref.provenance)
                if constrained.symbol.kind not in {'resource_kind', 'type_expression',
                                                    'constraint_constructor'}:
                    return self.member(constrained, name, scope, node)
            return self.deferred(ref, name, node, scope)
        if symbol.kind == 'dependent':
            if symbol.alias:
                known = self.members(symbol.alias, name, scope, node)
                if known:
                    return known
            return self.deferred(ref, name, node, scope)
        if name == 'Surface' and symbol.kind in {'module'}:
            if symbol.specializations and not all(f.uid in ref.env for f in symbol.formals):
                self.error('E_FAMILY_SURFACE', 'unspecialized family has no implicit common '
                           'surface; require an explicit interface', node, scope, [symbol])
            return Ref(symbol, ref.env, ref.instance, ref.args, True, provenance=ref.provenance,
                       substituted=ref.substituted)
        if name == 'IdentityRole' and symbol.kind in {'target', 'resource_kind'}:
            return Ref(Symbol('IdentityRole', 'role_constraint', node, symbol.file, scope,
                              alias=ref), ref.env, ref.instance)
        if symbol.kind == 'package':
            found = symbol.members.names.get(name)
            if found:
                return found
            hidden = symbol.members.parent.names.get(name) if symbol.members.parent else None
            self.error('E_NOT_EXPORTED', 'package does not export '+name, node, scope,
                       [hidden] if hidden else [symbol])
        if symbol.kind == 'type_expression' and symbol.name == 'type_union':
            alternatives = [self.member(a, name, scope, node) for a in ref.args]
            if alternatives:
                return Ref(Symbol('type_union', 'type_expression', node, symbol.file, scope),
                           args=tuple(alternatives), substituted=ref.substituted.union(
                               *(alternative.substituted for alternative in alternatives)))
        found = self.members(ref, name, scope, node)
        if found:
            if symbol.kind in {'target', 'source', 'view'} and found.symbol.kind == 'field':
                found.role_owner = ref
            return found
        if symbol.kind == 'target':
            from .associations import inverse_member
            inverse = inverse_member(self, ref, name, scope, node)
            if inverse:
                return inverse
        if symbol.kind == 'target' and name == 'identity':
            from .semantics import member_path
            clause = declaration_clause(symbol.node, 'identity_clause')
            paths = first(clause, 'path_list') if clause else None
            if paths:
                fields = [member_path(self, ref, path, scope) for path in children(paths)]
                if len(fields) == 1:
                    return fields[0]
                aggregate = Symbol('<composite key>', 'type_expression', clause, symbol.file, scope)
                return Ref(aggregate, args=tuple(fields))
        if symbol.kind == 'derived' and not symbol.declared_type:
            from .semantics import call_result
            inferred = call_result(self, ref, scope, ref.env, node)
            if inferred:
                return self.member(inferred, name, scope, node)
        if symbol.kind in {'member', 'field', 'local', 'method', 'host', 'derived', 'value'}:
            target = self.value_type(ref, scope, node)
            if target:
                result = self.member(replace(target, substituted=target.substituted | ref.substituted), name, scope, node)
                result = replace(result, substituted=result.substituted | ref.substituted)
                if (getattr(self, 'references', None) and symbol.kind == 'host' and
                        result.symbol.kind == 'method'):
                    self.references.receiver(result, ref)
                return result
        if symbol.kind in {'type', 'intent', 'format', 'value_type'} and symbol.declared_type:
            target = self.value_type(ref, scope, node)
            if target.symbol is not symbol:
                return self.member(replace(target, substituted=target.substituted | ref.substituted), name, scope, node)
        if symbol.name == 'identity' and ref.args:
            return self.member(ref.args[0], name, scope, node)
        if symbol.name in {'list', 'set', 'optional'} and ref.args:
            member = self.member(ref.args[0], name, scope, node)
            return Ref(symbol, args=(member,), substituted=ref.substituted | member.substituted)
        if symbol.kind == 'type_expression':
            candidates = [self.attempt(self.member, arg, name, scope, node) for arg in ref.args
                          if arg.symbol.kind != 'null']
            candidates = [x for x in candidates if x]
            if candidates and len({x.identity() for x in candidates}) == 1:
                return candidates[0]
        self.error('E_MEMBER', f'{symbol.name} has no resolvable member {name}', node, scope,
                   [symbol], dependent=ref.substituted)

    def accessible(self, candidate, scope):
        symbol = candidate.symbol
        if symbol.visibility == 'public':
            return True
        current = scope
        while current:
            if current is symbol.scope or current.owner is symbol.scope.owner:
                return True
            if symbol.visibility == 'protected' and current.owner:
                if self.derives(current.owner, symbol.scope.owner, set()):
                    return True
            current = current.parent
        return False

    def derives(self, actual, expected, seen):
        if actual is expected:
            return True
        if not actual or actual in seen:
            return False
        seen.add(actual)
        base_nodes = children(actual.node, 'base_spec')
        body = first(actual.node, 'module_body') or actual.node
        base_nodes += children(body, 'shared_inherit')
        env = next((frame.env for frame in reversed(self.active_refs)
                    if frame.symbol is actual), {})
        for base in base_nodes:
            typed = first(base, 'type_ref')
            if typed:
                ref = self.attempt(self.resolve_type, typed, actual.members, env,
                                   purpose='constraint')
            else:
                path = first(base, 'path')
                ref = self.attempt(self.resolve_path, self.static_path(path, actual.members, 'shared base'), actual.members, env, path)
                ref = self.attempt(self.dereference, ref, actual.members, path) if ref else None
                if ref and ref.symbol.kind == 'parameter' and ref.symbol.constraint:
                    ref = self.attempt(self.resolve_type, ref.symbol.constraint,
                                       ref.symbol.constraint_scope, ref.env, purpose='constraint')
            if ref and self.derives(ref.symbol, expected, seen):
                return True
        return False

    def bases(self, ref, scope, node):
        return [base for _, base in self.base_entries(ref, scope, node)]

    def base_entries(self, ref, scope, node):
        symbol = ref.symbol
        key = ('bases', symbol.uid)
        if key in self.checking:
            self.error('E_INHERITANCE_CYCLE', 'cyclic inheritance '+symbol.name, node, scope,
                       [symbol])
        self.checking.add(key)
        try:
            result = []
            for base in children(symbol.node, 'base_spec'):
                value = self.resolve_type(first(base, 'type_ref'), symbol.members, ref.env,
                                          purpose='inherit')
                if value.symbol.kind == 'dependent':
                    self.deferred(value, '<base>', base, symbol.members)
                    if value.symbol.alias:
                        value = value.symbol.alias
                    else:
                        continue
                if value.symbol.kind == 'parameter' and 'module' in value.symbol.flags:
                    self.deferred(value, '<base>', base, symbol.members)
                    if value.symbol.constraint:
                        value = self.resolve_type(value.symbol.constraint,
                            value.symbol.constraint_scope, value.env, purpose='constraint')
                    else:
                        continue
                expected_kind = 'module' if symbol.kind == 'world' else symbol.kind
                if value.symbol.kind != expected_kind:
                    self.error('E_PARENT_KIND', 'inheritance requires a '+expected_kind, base,
                               symbol.members, [value])
                result.append((base, Ref(value.symbol, value.env, ref.instance, value.args,
                                  provenance=ref.provenance or value.provenance,
                                  substituted=ref.substituted | value.substituted)))
            if symbol.kind == 'deployment':
                inherited = first(symbol.node, 'path')
                if inherited:
                    result.append((inherited, self.resolve_path(self.static_path(inherited, symbol.scope, 'deployment base'), symbol.scope,
                                                    ref.env, inherited)))
            if symbol.kind == 'context':
                context_base = first(symbol.node, 'type_ref')
                if context_base:
                    result.append((context_base, self.resolve_type(context_base, symbol.scope, ref.env,
                                                    purpose='inherit')))
            return result
        finally:
            self.checking.discard(key)

    def members(self, ref, name, scope, node, include_own=True, seen=None, public_only=False,
                inherited_only=False):
        symbol = ref.symbol
        if symbol.kind == 'projection_row' and symbol.alias:
            if symbol.members and name in symbol.members.names:
                found = symbol.members.names[name]
                return replace(found, substituted=found.substituted | ref.substituted)
            return self.members(symbol.alias, name, scope, node, seen=seen, public_only=public_only)
        if symbol.kind == 'type_expression' and symbol.name == 'type_union':
            found = [self.members(a, name, scope, node, seen=seen, public_only=public_only)
                     for a in ref.args]
            if found and all(found):
                return Ref(Symbol('type_union', 'type_expression', node, symbol.file, scope),
                           args=tuple(found), substituted=ref.substituted.union(
                               *(item.substituted for item in found)))
            return None
        seen = set() if seen is None else seen
        key = (symbol.uid, name, ref.instance)
        if key in seen:
            self.error('E_INHERITANCE_CYCLE', 'cyclic member lookup '+name, node, scope, [symbol])
        seen.add(key)
        if include_own and symbol.members and name in symbol.members.names:
            found = symbol.members.names[name]
            if inherited_only and found.symbol.visibility == 'private':
                return None
            if public_only and found.symbol.visibility != 'public':
                return None
            candidate = Ref(found.symbol, {**found.env, **ref.env}, ref.instance,
                            provenance=found.provenance or ref.provenance,
                            substituted=found.substituted | ref.substituted)
            if not self.accessible(candidate, scope):
                self.error('E_VISIBILITY', f'{name} is {found.symbol.visibility}', node, scope,
                           [found], dependent=candidate.substituted)
            return candidate
        from .inheritance import named_base
        alias = named_base(self, ref, name, scope, node)
        if alias is not None:
            return replace(alias, substituted=alias.substituted | ref.substituted)
        found = []
        for base in self.bases(ref, scope, node):
            candidate = self.members(base, name, scope, node, seen=seen.copy(),
                                     public_only=public_only, inherited_only=inherited_only)
            if candidate:
                found.append(candidate)
        if symbol.kind in {'module', 'world'} and ('bases', symbol.uid) not in self.checking:
            from .composition import shared_bases
            key = ('bases', symbol.uid)
            self.checking.add(key)
            try:
                shared = shared_bases(self, ref, scope, node)
            finally:
                self.checking.discard(key)
            for base, visibility in shared:
                if visibility != 'public' and not self.accessible(
                        Ref(Symbol('<shared>', 'shared', node, symbol.file,
                                   symbol.members, visibility)), scope):
                    continue
                candidate = (self.member(base, name, scope, node)
                             if base.symbol.kind in {'parameter', 'dependent'} else
                             self.members(base, name, scope, node, seen=seen.copy(),
                                          public_only=public_only, inherited_only=True))
                if candidate:
                    found.append(candidate)
        for typed_conformance in conformance_types(symbol.node):
            inherited = self.resolve_type(typed_conformance, symbol.scope, ref.env,
                                          purpose='type')
            if inherited.symbol.kind != 'trait':
                continue
            candidate = self.members(inherited, name, scope, node, seen=seen.copy(),
                                     public_only=public_only)
            if candidate:
                found.append(candidate)
        if symbol.kind == 'target' and name == 'key':
            clause = declaration_clause(symbol.node, 'identity_clause')
            key_type = first(clause, 'type_ref') if clause else None
            if key_type:
                field = Symbol('key', 'field', clause, symbol.file, symbol.members,
                               declared_type=key_type)
                return Ref(field, ref.env, ref.instance)
        if symbol.kind in {'target', 'source', 'view'}:
            shape = first(symbol.node, 'type_ref')
            if shape:
                from .collections import frames
                with frames(self, ref):
                    value = self.resolve_type(shape, symbol.scope, ref.env, purpose='constraint')
                if value.symbol.kind in {'parameter', 'dependent'}:
                    return self.member(value, name, scope, node)
                candidate = self.members(value, name, scope, node, seen=seen.copy(),
                                         public_only=public_only)
                if candidate:
                    found.append(candidate)
        unique = {candidate.identity(): candidate for candidate in found}
        if len(unique) > 1:
            self.error('E_AMBIGUOUS', 'ambiguous inherited member '+name, node, scope,
                       list(unique.values()))
        return next(iter(unique.values()), None)

    def declaration_type(self, ref, typed, purpose='type'):
        from .composition import owner_instance
        frames = [ref]
        lexical = ref.symbol.scope
        while lexical:
            if lexical.owner:
                frames.append(Ref(lexical.owner, ref.env, owner_instance(self, ref, lexical.owner)))
            lexical = lexical.parent
        self.active_refs.extend(reversed(frames))
        try:
            return self.resolve_type(typed, ref.symbol.members or ref.symbol.scope,
                                     ref.env, purpose)
        finally:
            del self.active_refs[-len(frames):]

    def value_type(self, ref, scope, node):
        from .composition import owner_instance
        symbol = ref.symbol
        if symbol.alias:
            return replace(symbol.alias, substituted=symbol.alias.substituted | ref.substituted)
        if symbol.declared_type:
            frames = []
            lexical = symbol.scope
            while lexical:
                if lexical.owner:
                    frames.append(Ref(lexical.owner, ref.env, owner_instance(self, ref, lexical.owner)))
                lexical = lexical.parent
            self.active_refs.extend(reversed(frames))
            try:
                from contextlib import nullcontext
                boundary = (self.substitution.body() if symbol.kind in {
                    'type', 'intent', 'format', 'value_type'} else nullcontext())
                with boundary:
                    resolved = self.resolve_type(symbol.declared_type,
                        symbol.members or symbol.scope, ref.env, purpose='type')
                modifiers = list(symbol.node.get('children', []))
                block = first(symbol.node, 'field_block')
                if block:
                    modifiers += block.get('children', [])
                if symbol.kind == 'field' and any(n.get('token') == 'KW_OPTIONAL'
                                                  for n in modifiers):
                    optional = Symbol('optional', 'type_expression', symbol.node,
                                      symbol.file, symbol.scope)
                    return Ref(optional, args=(resolved,), substituted=resolved.substituted | ref.substituted)
                return replace(resolved, substituted=resolved.substituted | ref.substituted)
            finally:
                if frames:
                    del self.active_refs[-len(frames):]
        return None

    def resolve_type(self, node, scope, env, purpose='type'):
        from .templates import resolve_type
        return resolve_type(self, node, scope, env, purpose)

    def run(self):
        for path in self.files:
            self.attempt(self.link_file, path)
        reject_pack_syntax(self)
        from .specialization import register_specializations
        register_specializations(self)
        from .semantics import check_symbol, surface_cycles
        self.attempt(surface_cycles, self)
        for symbol in list(self.symbols):
            self.attempt(check_symbol, self, Ref(symbol))
        from .renamers import process
        process(self, check_orphans=True)
        return self.report()

    def report(self):
        diagnostics = sorted(self.diagnostics, key=lambda d: (d.file, d.line, d.column, d.code,
                                                              d.message))
        return dict(schema='garns.frontend.v1', files=len(self.files),
                    # Distinct resolved references, not lookups performed: the count
                    # describes the program, not how often the resolver repeated work.
                    declarations=len(self.symbols), resolutions=len(set(self.resolutions)),
                    template_applications=self.applications, dependent_obligations=self.obligations,
                    external_bindings=self.external_bindings, selection_trace=self.selection_trace,
                    candidate_rejections=self.candidate_rejections,
                    representation_checks=self.representation_checks,
                    renamer_proposals=self.renamer_proposals,
                    relation_checks=self.relation_checks, read_dependencies=self.read_dependencies,
                    relation_references=self.relation_references,
                    diagnostics=[asdict(d) for d in diagnostics], passed=not diagnostics,
                    complete=not diagnostics and not self.obligations)

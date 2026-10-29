"""Collect candidate module structures from garns.cst.v2 positioned syntax trees.

This is a declaration pass, not resolution: it neither loads imports, chooses
specializations, binds arguments, evaluates expressions nor creates components.
Specialization heads remain syntax until a binder can resolve their canonical
argument identities. Original syntax is retained for subsequent passes.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path
from collections.abc import Mapping
from yidl_dataclass import FieldInitializationError

from .model import children, first, spelling, tokens
from ..cst import (body_items, declared_syntax, parameter_kind as syntax_parameter_kind,
                   reference_spine, declaration_body, after_token,
                   static_path_uses, require_static_names, CSTError)
from .module_kinds import (DeclarationModifier, MemberKind, ParameterKind,
                           ProvenanceKind, Visibility)
from .module_structures import (
    Build, Deployment, DuplicateName, Member, Module, Parameter, Provenance,
    Scope, SourceSpan, Symbol, TemplateFamily, World,
)


@dataclass(frozen=True)
class CollectionDiagnostic:
    code: str
    message: str
    origin: Provenance
    related: tuple[Provenance, ...] = ()


@dataclass
class CollectedFile:
    path: Path
    syntax: Mapping[str, object]
    scope: Scope = field(default_factory=Scope)
    members: list[Symbol] = field(default_factory=list)
    imports: list[Mapping[str, object]] = field(default_factory=list)
    exports: list[Mapping[str, object]] = field(default_factory=list)


@dataclass(frozen=True)
class SpecializationDeclaration:
    target_syntax: Mapping[str, object]
    body: Module | Member
    declaration_scope: Scope
    origin: Provenance


@dataclass
class Collection:
    files: dict[Path, CollectedFile] = field(default_factory=dict)
    modules: list[Module] = field(default_factory=list)
    specializations: list[SpecializationDeclaration] = field(default_factory=list)
    diagnostics: list[CollectionDiagnostic] = field(default_factory=list)

    @property
    def passed(self) -> bool:
        return not self.diagnostics


MODULE_TYPES = {'module_decl': Module, 'world_decl': World,
                'build_decl': Build, 'deployment_decl': Deployment}
SCOPED_MEMBERS = {'record_decl', 'trait_decl', 'value_decl', 'resource_decl',
                  'source_decl', 'view_decl', 'signature_decl', 'context_decl',
                  'operation_decl', 'query_decl', 'question_decl', 'recipe_decl',
                  'workflow_decl', 'coordination_decl', 'enum_decl', 'intent_decl'}
MEMBER_NODES = {kind.value for kind in MemberKind}
BODY_NODES = {'top_item', 'module_body', 'record_body', 'operation_body', 'effects_block',
              'query_block', 'input_section', 'parameters'}
TYPE_NODES = {'type_ref', 'type_union', 'prefix_optional', 'optional_generic',
              'structural_type', 'null_type', 'external_resource_type'}


def _declared_type(node, kind):
    if kind == 'name_alias_decl':
        return first(node, 'path')
    typed = {'alias_decl', 'intent_decl', 'value_decl', 'format_decl', 'field_decl',
             'relationship_decl', 'derived_decl', 'member_decl', 'parameter',
             'signature_member', 'host_requirement'}
    if kind in typed:
        return declared_syntax(node) or (after_token(node, '(') if kind == 'host_requirement' else None)
    if kind in {'resource_decl', 'source_decl', 'view_decl'}:
        return after_token(node, 'of')
    if kind == 'context_decl':
        return after_token(node, 'inherits')
    if kind == 'use_field':
        return after_token(node, 'use')
    return None


def _origin(path, node, kind, label, scope):
    span = node['span']
    site = SourceSpan(path, span['line'], span['column'],
                      span.get('end_line'), span.get('end_column'))
    causes = (scope.owner.origin,) if scope.owner is not None else ()
    return Provenance(kind, site, label, causes)


def _identity(path, node, category):
    return f'{path}:{node["span"]["start"]}:{category}'


def _parameters(node, path, parent_origin=None):
    result = []
    for item in children(first(node, 'template_parameters') or {}, 'template_parameter'):
        kind = first(item, 'parameter_kind')
        nested = first(item, 'template_parameters')
        kind_name = 'module_family' if nested else syntax_parameter_kind(item)
        constraint = default = None
        mark = None
        for part in item['children']:
            if part.get('text') in {':', '='}:
                mark = part['text']
            elif 'node' in part and mark is not None:
                if mark == ':':
                    constraint = part
                else:
                    default = part
                mark = None
        public = tokens(item)[:1] == ['public']
        site = _origin(path, item, ProvenanceKind.FORMAL, spelling(item), Scope()).site
        origin = Provenance(ProvenanceKind.FORMAL, site, spelling(item),
                            (parent_origin,) if parent_origin else ())
        result.append(Parameter(
            symbol_id=_identity(path, item, 'formal'), name=spelling(item),
            origin=origin,
            parameter_kind=ParameterKind(kind_name),
            visibility=Visibility.PUBLIC if public else Visibility.PRIVATE, constraint_syntax=constraint,
            default_syntax=default, syntax=item,
            parameters=_parameters(item, path, origin) if nested else (),
        ))
    return tuple(result)


class Collector:
    def __init__(self):
        self.result = Collection()

    def add(self, file, owner, scope, symbol):
        try:
            if owner is None:
                if symbol.name:
                    scope.declare(symbol)
                file.members.append(symbol)
            else:
                owner.add_member(symbol)
        except DuplicateName as error:
            self.result.diagnostics.append(CollectionDiagnostic(
                'E_COLLECT_DUPLICATE', str(error), symbol.origin,
                (error.previous.origin,)))

    def walk(self, node, file, scope, owner=None, visibility=Visibility.PUBLIC,
             exported=False, modifiers=frozenset()):
        kind = node['node']
        if kind == 'declaration':
            annotation = first(node, 'visibility')
            visibility = Visibility(tokens(annotation)[0]) if annotation else Visibility.PRIVATE
            modifiers = frozenset(DeclarationModifier(tokens(n)[0]) for n in children(node, 'declaration_modifier'))
            for child in children(node):
                if child['node'] not in {'visibility', 'declaration_modifier'}:
                    self.walk(child, file, scope, owner, visibility, exported, modifiers)
            return
        if kind == 'exported_decl':
            file.exports.append(node)
            for child in children(node):
                self.walk(child, file, scope, owner, visibility, True, modifiers)
            return
        if kind == 'specialization_decl' or kind in MODULE_TYPES:
            try:
                if kind == 'specialization_decl':
                    self.specialization(node, file, scope, owner)
                else:
                    self.module(node, file, scope, owner, visibility, exported, modifiers)
            except (DuplicateName, FieldInitializationError) as error:
                # Named factories preserve the original domain error as a cause.
                while not isinstance(error, DuplicateName) and error.__cause__ is not None:
                    error = error.__cause__
                if not isinstance(error, DuplicateName):
                    raise
                self.result.diagnostics.append(CollectionDiagnostic(
                    'E_COLLECT_DUPLICATE', str(error), error.incoming.origin,
                    (error.previous.origin,)))
            return
        if kind == 'import_decl':
            file.imports.append(node)
        elif kind == 'export_decl':
            file.exports.append(node)
        if kind in BODY_NODES or kind == 'start':
            for child in children(node):
                self.walk(child, file, scope, owner)
            return
        # Definitions and policies are retained; expression subtrees are not
        # recursively promoted into the surrounding symbol table.
        if kind in MEMBER_NODES:
            self.member(node, file, scope, owner, visibility, exported, modifiers)
        elif kind.endswith('_decl'):
            self.result.diagnostics.append(CollectionDiagnostic(
                'E_COLLECT_KIND', 'unregistered declaration category: ' + kind,
                _origin(file.path, node, ProvenanceKind.DECLARATION, kind, scope)))

    def module(self, node, file, scope, owner, visibility, exported, modifiers):
        cls = MODULE_TYPES[node['node']]
        name = spelling(node)
        origin = _origin(file.path, node, ProvenanceKind.DECLARATION, name, scope)
        body = first(node, 'module_body')
        # Build/deployment bodies are direct children in the current CST.
        module = cls(symbol_id=_identity(file.path, node, node['node']), name=name,
                     origin=origin, visibility=visibility, exported=exported,
                     modifiers=modifiers, declaration_scope=scope,
                     parameters=_parameters(node, file.path, origin), syntax=node,
                     body_syntax=body or node,
                     declaration_only=node['node'] in {'module_decl', 'world_decl'} and body is None)
        self.result.modules.append(module)
        symbol = module
        if module.parameters:
            symbol = TemplateFamily(symbol_id=module.symbol_id + ':family', name=name,
                                    origin=origin, visibility=visibility, exported=exported,
                                    modifiers=modifiers, declaration_scope=scope, primary=module)
        self.add(file, owner, scope, symbol)
        self.contents(body or node, file, module.member_scope, module)

    def contents(self, node, file, scope, owner):
        if declaration_body(node) is not node:
            parameters = first(node, 'parameters')
            if parameters is not None:
                self.walk(parameters, file, scope, owner)
        for child in body_items(node):
            if child['node'] not in {'name', 'template_parameters', 'base_spec'}:
                self.walk(child, file, scope, owner)

    def member(self, node, file, scope, owner, visibility, exported, modifiers, *, register=True,
               declaration_kind=None, declared_name=None):
        if node['node'] == 'signature_member' and first(node, 'field_decl'):
            self.walk(first(node, 'field_decl'), file, scope, owner, visibility, exported, modifiers)
            return
        kind_name = declaration_kind or node['node']
        name = declared_name if declared_name is not None else spelling(node)
        if node['node'] == 'enum_name':
            name = ''.join(tokens(node))
        # A shared contribution without an explicit alias is not a new symbol.
        if node['node'] in {'export_decl', 'shared_inherit', 'rule_decl', 'change_handler',
                            'conformance', 'identity_clause', 'unique_clause',
                            'world_property', 'build_property', 'deployment_property'}:
            name = spelling(node) if node['node'] == 'shared_inherit' and first(node, 'name') else ''
        origin = _origin(file.path, node, ProvenanceKind.DECLARATION, name or node['node'], scope)
        parameters = _parameters(node, file.path, origin)
        local = Scope(scope) if (kind_name in SCOPED_MEMBERS or parameters
                                 or first(node, 'parameters')) else None
        member = Member(symbol_id=_identity(file.path, node, node['node']), name=name,
                        origin=origin,
                        visibility=visibility, exported=exported, modifiers=modifiers,
                        declaration_scope=scope, declaration_kind=MemberKind(kind_name), syntax=node, parameters=parameters,
                        member_scope=local,
                        declared_type_syntax=_declared_type(node, kind_name))
        if register:
            symbol = member
            if parameters:
                symbol = TemplateFamily(symbol_id=member.symbol_id + ':family', name=name,
                                        origin=origin, visibility=visibility, exported=exported,
                                        modifiers=modifiers, declaration_scope=scope, primary=member)
            self.add(file, owner, scope, symbol)
        if local is not None:
            # Formal declarations stay separate from ordinary body members.
            formal_scope = Scope(scope, member)
            for parameter in parameters:
                parameter.declaration_scope = formal_scope
                try:
                    formal_scope.declare(parameter)
                except DuplicateName as error:
                    self.result.diagnostics.append(CollectionDiagnostic(
                        'E_COLLECT_DUPLICATE', str(error), parameter.origin,
                        (error.previous.origin,)))
            local.lexical_parent = formal_scope
            self.contents(node, file, local, member)
        return member

    def specialization(self, node, file, scope, owner):
        target = first(node, 'type_ref')
        target_view = reference_spine(target)
        name = '.'.join((target_view.name, *(step.name for step in target_view.steps if step.kind == 'member')))
        origin = _origin(file.path, node, ProvenanceKind.SPECIALIZATION, name, scope)
        member_kinds = {'KW_TYPE': 'alias_decl', 'KW_INTENT': 'intent_decl',
                        'KW_RECORD': 'record_decl', 'KW_TRAIT': 'trait_decl',
                        'KW_CONCEPT': 'concept_decl', 'KW_VALUE': 'value_decl', 'KW_ALIAS': 'alias_template_decl',
                        'KW_RECIPE': 'recipe_decl', 'KW_PROFILE': 'profile_decl'}
        member_kind = next((member_kinds[c['token']] for c in node['children']
                            if c.get('token') in member_kinds), None)
        if member_kind:
            body = self.member(node, file, scope, owner, Visibility.PUBLIC, False,
                               frozenset(), register=False, declaration_kind=member_kind, declared_name=name)
            self.result.specializations.append(SpecializationDeclaration(target, body, scope, origin))
            self.result.modules.append(body)
            return
        module_types = {'KW_WORLD': World, 'KW_MODULE': Module,
                        'KW_BUILD': Build, 'KW_DEPLOYMENT': Deployment}
        cls = next(module_types[c['token']] for c in node['children']
                   if c.get('token') in module_types)
        body = cls(symbol_id=_identity(file.path, node, 'specialization'), name=name,
                   origin=origin, declaration_scope=scope,
                   parameters=_parameters(node, file.path, origin), syntax=node,
                   body_syntax=first(node, 'module_body') or node)
        self.result.modules.append(body)
        self.result.specializations.append(SpecializationDeclaration(target, body, scope, origin))
        # Keep source order without declaring another symbol with the family's name.
        if owner is None:
            file.members.append(body)
        else:
            owner.members.append(body)
        self.contents(body.body_syntax, file, body.member_scope, body)


def collect_modules(documents: Mapping[Path, Mapping[str, object]]) -> Collection:
    collector = Collector()
    for filename, document in documents.items():
        if document.get('schema') != 'garns.cst.v2' or document.get('root', {}).get('node') != 'start':
            raise ValueError('collect_modules requires positioned garns.cst.v2 documents')
        path = Path(filename).resolve()
        file = CollectedFile(path, document['root'])
        collector.result.files[path] = file
        for syntax, role in static_path_uses(document['root']):
            try:
                require_static_names(syntax)
            except CSTError as error:
                collector.result.diagnostics.append(CollectionDiagnostic(
                    'E_COLLECT_STATIC_PATH', role+' '+str(error),
                    _origin(path, syntax, ProvenanceKind.DECLARATION, role, file.scope)))
        collector.walk(document['root'], file, file.scope)
    # All declarations and forward references are present before any graph seals.
    for file in collector.result.files.values():
        file.scope.freeze()
    # Specialization bodies are staged separately, not necessarily scope symbols.
    for module in collector.result.modules:
        module.freeze()
    return collector.result

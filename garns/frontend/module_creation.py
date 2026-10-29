"""Standalone positioned-CST-to-component creation for the candidate frontend.

This entry point does not replace the promoted resolver or certify deployment.
Every owned create declaration is visited, even if it has no recorded uses.
"""

from yidl_dataclass import dataclass

from .creation_binding import CreationBinder, CreationFailure, TypeValue
from .instantiation_context import (
    DiagnosticCode,
    InstantiatedObject,
    InstantiationContext,
    InstantiationDiagnostic,
    Severity,
    UseKind,
)
from .model import children, first, tokens, walk
from ..cst import application_target, declaration_clause
from .module_kinds import MemberKind, ModuleKind, ProvenanceKind
from .module_structures import (
    BindingEnvironment,
    BoundModule,
    Component,
    Member,
    Module,
    Parameter,
    Provenance,
    TemplateFamily,
)


@dataclass
class CreationFrame:
    item: InstantiatedObject
    enclosing: "CreationFrame | None" = None

    @property
    def environment(self):
        return self.item.component.definition.environment


class ComponentCreationPass:
    def __init__(self, collection, *, max_components=1000, max_depth=100):
        if max_components < 1 or max_depth < 1:
            raise ValueError("creation limits must be positive")
        self.collection = collection
        self.context = InstantiationContext()
        self.binder = CreationBinder(
            collection,
            self.lookup_creation,
            lambda component: self.frames[component.identity if isinstance(component, Component) else component],
            self.record_reference,
            self.context.candidate_rejections,
        )
        self.max_components, self.max_depth = max_components, max_depth
        self.created = {}
        self.frames = {}
        self.creation_declarations = {}
        self.active_requests = set()
        self.active_definitions = []
        self.failed = {}

    def report(self, failure):
        self.context.diagnostics.append(
            InstantiationDiagnostic(
                failure.code,
                Severity.ERROR,
                str(failure),
                failure.origin,
                failure.related,
            )
        )

    def run(self, entries=None):
        if self.collection.diagnostics:
            raise ValueError("creation requires a successful declaration collection")
        if any(file.imports for file in self.collection.files.values()):
            raise ValueError("candidate creation does not load imported documents")
        if entries is None:
            entries = [
                member
                for file in self.collection.files.values()
                for member in file.members
                if isinstance(member, Member)
                and member.declaration_kind is MemberKind.CREATE
            ]
        from .creation_selection import SpecializationSelector
        try:
            SpecializationSelector(self.binder).validate_declarations()
        except CreationFailure as failure:
            self.report(failure)
            return self.context.finish()
        for declaration in entries:
            try:
                self.ensure(declaration, None)
            except CreationFailure as failure:
                self.report(failure)
        self.scan_members()
        return self.context.finish()

    def owner_frame(self, declaration, frame):
        owner = declaration.declaration_scope.owner
        while frame is not None:
            definition = frame.item.component.definition
            if owner is definition.selected_body or owner is definition.declaration:
                return frame
            frame = frame.enclosing
        if owner is not None:
            self.binder.fail(
                "creation needs its enclosing component", declaration.origin
            )
        return None

    def lookup_creation(self, declaration, frame, *, existing_only=False):
        owner = self.owner_frame(declaration, frame)
        if existing_only:
            key = (owner.item.identity if owner else None, declaration.symbol_id)
            if key not in self.created:
                self.binder.fail(
                    "candidate probing cannot create components",
                    declaration.origin,
                    DiagnosticCode.UNSUPPORTED,
                )
            return self.created[key].component
        return self.ensure(declaration, owner).component

    def ensure(self, declaration, frame):
        if (
            not isinstance(declaration, Member)
            or declaration.declaration_kind is not MemberKind.CREATE
        ):
            raise ValueError("entry must be a collected create declaration")
        key = (frame.item.identity if frame else None, declaration.symbol_id)
        if key in self.created:
            return self.created[key]
        if key in self.failed:
            raise self.failed[key]
        causes = (declaration.origin,) + (
            (frame.item.component.origin,) if frame else ()
        )
        origin = Provenance(
            ProvenanceKind.CREATION, declaration.origin.site, declaration.name, causes
        )
        if key in self.active_requests:
            self.binder.fail(
                "circular creation argument dependency", origin, DiagnosticCode.CYCLE
            )
        self.active_requests.add(key)
        try:
            item = self.expand(declaration, frame, origin)
            self.created[key] = item
            return item
        except CreationFailure as failure:
            self.failed[key] = failure
            raise
        finally:
            self.active_requests.remove(key)

    def target_attachment(self, declaration, kind, environment, origin, frame):
        clause = declaration_clause(declaration.syntax, kind)
        if clause is None:
            return None
        value = self.binder.resolve(first(clause, 'type_ref'), declaration.declaration_scope,
                                    environment, origin, frame).value
        if isinstance(value, Module):
            value = self.binder.bind(value, [], declaration.declaration_scope,
                                     environment, origin, frame)
        if not isinstance(value, BoundModule) or not isinstance(value.declaration, Module) or value.declaration.module_kind is not ModuleKind.MODULE:
            self.binder.fail('target metadata requires a module definition', origin)
        return value

    def expand(self, declaration, frame, origin):
        node = first(declaration.syntax, "type_ref")
        target_view = application_target(node)
        if target_view is None:
            self.binder.fail(
                "qualified creation targets are not yet supported",
                origin,
                DiagnosticCode.UNSUPPORTED,
            )
        name, arguments = target_view
        try:
            target = declaration.declaration_scope.lookup(name)
        except KeyError:
            self.binder.fail(f"unknown creation target: {name}", origin)
        environment = frame.environment if frame else BindingEnvironment()
        if isinstance(target, Parameter):
            try:
                target = environment.lookup(target).argument.value
            except KeyError:
                self.binder.fail(f"unresolved module parameter: {name}", origin)
        module = target.primary if isinstance(target, TemplateFamily) else target
        if isinstance(module, Member) and module.declaration_kind in {
            MemberKind.TYPE_ALIAS, MemberKind.NAME_ALIAS, MemberKind.ALIAS_TEMPLATE
        }:
            target = self.binder.resolve(node, declaration.declaration_scope,
                                         environment, origin, frame).value
            module = target.declaration if isinstance(target, BoundModule) else target
            arguments = []  # The alias application already consumed these arguments.
        if isinstance(module, Module) and isinstance(
            module.declaration_scope.owner, Module
        ):
            ancestor = frame
            while (
                ancestor is not None
                and ancestor.item.component.definition.selected_body
                is not module.declaration_scope.owner
            ):
                ancestor = ancestor.enclosing
            if ancestor is None:
                self.binder.fail(
                    "nested module requires its enclosing creation", origin
                )
        if isinstance(target, BoundModule):
            if arguments:
                self.binder.fail(
                    "already bound definition cannot take more arguments", origin
                )
            bound = target
        else:
            bound = self.binder.bind(
                target,
                arguments,
                declaration.declaration_scope,
                environment,
                origin,
                frame,
            )
        current = bound.environment
        while current is not None:
            if any(self.binder.argument_dependent(binding.argument) for binding in current.bindings.values()):
                self.binder.fail('concrete creation retains pending template arguments', origin)
            current = current.enclosing
        if not isinstance(bound.declaration, Module):
            self.binder.fail("creation requires a module definition", origin)
        if bound.declaration.module_kind is ModuleKind.WORLD and frame is not None:
            if frame.item.component.definition.declaration.module_kind not in {
                ModuleKind.BUILD,
                ModuleKind.DEPLOYMENT,
            }:
                self.binder.fail(
                    "only builds and deployments may create a world", origin
                )
        if bound.selected_body.declaration_only:
            self.binder.fail(
                "selected definition has no body",
                origin,
                DiagnosticCode.NO_BODY,
                (bound.selected_body.origin,),
            )
        if bound.key in self.active_definitions:
            self.binder.fail(
                "endless owned component expansion",
                origin,
                DiagnosticCode.CYCLE,
                (bound.selected_body.origin,),
            )
        if (
            len(self.active_definitions) >= self.max_depth
            or len(self.frames) >= self.max_components
        ):
            self.binder.fail(
                "creation expansion limit reached; finiteness not established",
                origin,
                DiagnosticCode.LIMIT,
            )
        attachment = self.target_attachment(declaration, 'target_scope_clause', environment, origin, frame)
        binding_causes = []
        binding_environment = bound.environment
        while binding_environment is not None:
            binding_causes.extend(
                binding.origin for binding in binding_environment.bindings.values()
            )
            binding_environment = binding_environment.enclosing
        origin = Provenance(
            ProvenanceKind.CREATION,
            origin.site,
            origin.label,
            (origin, bound.selected_body.origin) + tuple(binding_causes),
        )
        try:
            item = self.context.create(
                declaration.name, bound, origin, frame.item if frame else None
            )
        except ValueError as error:
            self.binder.fail(str(error), origin)
        if item is None:
            self.binder.fail("cannot create an incomplete definition", origin)
        if attachment is not None:
            self.context.target_scopes[item.identity] = attachment
        child_frame = CreationFrame(item, frame)
        self.frames[item.component.identity] = child_frame
        self.creation_declarations[item.component.identity] = declaration
        # Allocate before expansion so grounded references can return this identity.
        key = (frame.item.identity if frame else None, declaration.symbol_id)
        self.created[key] = item
        self.active_definitions.append(bound.key)
        try:
            for binding in bound.environment.bindings.values():
                if isinstance(binding.argument.value, Component):
                    try:
                        item.component.share(
                            binding.formal.name, binding.argument.value
                        )
                    except ValueError as error:
                        self.report(
                            CreationFailure(
                                DiagnosticCode.RESOLUTION, str(error), binding.origin
                            )
                        )
            for member in bound.selected_body.members:
                if (
                    isinstance(member, Member)
                    and member.declaration_kind is MemberKind.CREATE
                ):
                    try:
                        self.ensure(member, child_frame)
                    except CreationFailure as failure:
                        self.report(failure)
                elif isinstance(member, Member) and member.declaration_kind not in {
                    MemberKind.RECORD,
                    MemberKind.PRIMITIVE,
                    MemberKind.TYPE_ALIAS,
                    MemberKind.ENUM,
                    MemberKind.VALUE,
                    MemberKind.INTENT,
                    MemberKind.TRAIT,
                    MemberKind.NAME_ALIAS,
                    MemberKind.ALIAS_TEMPLATE,
                    MemberKind.CONCEPT,
                    MemberKind.RECIPE,
                    MemberKind.PROFILE,
                    MemberKind.PREDICATE,
                    MemberKind.POLICY,
                    MemberKind.SIGNATURE,
                    MemberKind.HOST_REQUIREMENT,
                }:
                    self.report(
                        CreationFailure(
                            DiagnosticCode.UNSUPPORTED,
                            f"declaration semantics not yet supported: {member.declaration_kind.value}",
                            origin,
                            (member.origin,),
                        )
                    )
        finally:
            self.active_definitions.pop()
        if declaration.exported:
            self.context.use(item, UseKind.EXPORT, declaration.origin)
        return item

    def scan_members(self):
        for item in self.context.objects:
            if not isinstance(item.declaration, Member):
                continue
            member = item.declaration
            frame = self.frames[item.component.identity]
            origin = Provenance(
                ProvenanceKind.REFERENCE,
                member.origin.site,
                member.name,
                (member.origin, item.component.origin),
            )
            if declaration_clause(member.syntax or {}, 'target_name_clause') is not None:
                try:
                    self.context.target_names[item.identity] = self.target_attachment(
                        member, 'target_name_clause', frame.environment, origin, frame)
                except CreationFailure as failure:
                    self.report(failure)
            if member.declaration_kind in {
                MemberKind.HOST_REQUIREMENT,
                MemberKind.MODULE_REQUIREMENT,
            }:
                self.context.require_binding(
                    item, member.name or member.declaration_kind.value, origin
                )
            if (
                member.syntax is not None
                and member.declaration_kind is MemberKind.FIELD
            ):
                if any(
                    t in {"=", "default", "on", "rule", "derive"}
                    for t in tokens(member.syntax)
                ):
                    self.report(
                        CreationFailure(
                            DiagnosticCode.UNSUPPORTED,
                            "field policies/expressions need semantic resolution",
                            origin,
                        )
                    )
            if member.declaration_kind in {MemberKind.NAME_ALIAS, MemberKind.ALIAS_TEMPLATE}:
                try:
                    self.context.resolved_aliases[item.identity] = self.binder.resolve_names(
                        (member.name,), member.declaration_scope, frame.environment, origin, frame,
                        syntax=member.syntax, _record_root=False)
                except CreationFailure as failure:
                    self.report(failure)
                continue
            if member.declared_type_syntax is not None:
                try:
                    resolved = self.binder.resolve(
                        member.declared_type_syntax,
                        member.declaration_scope,
                        frame.environment,
                        origin,
                        frame,
                    )
                    if not self.binder.is_type_argument(resolved):
                        self.binder.fail(
                            "a schema field/type alias requires a type", origin
                        )
                    self.context.resolved_types[item.identity] = resolved
                except CreationFailure as failure:
                    self.report(failure)
            # Expression-local names need a proper expression scope. Never count
            # token-name coincidence as a resolved reference or an attachment.
            def expression_nodes(node):
                # Nested declaration bodies and compile-time headers have their
                # own owners. Their neutral paths are not runtime receiver uses.
                if (node == member.declared_type_syntax or node['node'] in {
                        'template_requires_clause', 'template_requires_all_clause',
                        'template_parameters', 'parameters', 'module_body',
                        'record_body', 'resource_body', 'signature_body'}):
                    return
                yield node
                for child in children(node):
                    yield from expression_nodes(child)
            if member.declaration_kind is not MemberKind.CONCEPT and member.syntax is not None and any(
                n["node"] in {"expr_call", "path", "callable_path"}
                for n in expression_nodes(member.syntax)
            ):
                self.context.diagnostics.append(
                    InstantiationDiagnostic(
                        DiagnosticCode.UNSUPPORTED,
                        Severity.ERROR,
                        "expression reference discovery is not yet supported",
                        origin,
                    )
                )

    def record_reference(self, symbol, frame, origin):
        if frame is None:
            return
        for item in self.context.objects:
            if item.component is frame.item.component and (
                item.declaration is symbol
                or isinstance(symbol, Member)
                and symbol.declaration_kind is MemberKind.CREATE
                and item is frame.item
                and self.creation_declarations.get(item.component.identity) is symbol
            ):
                use_origin = Provenance(
                    ProvenanceKind.REFERENCE,
                    origin.site,
                    symbol.name,
                    (origin, symbol.origin, frame.item.component.origin),
                )
                self.context.use(item, UseKind.REFERENCE, use_origin)
                return


def create_components(collection, entries=None, **limits):
    """Return a frozen diagnostic-bearing candidate result, including failures."""
    return ComponentCreationPass(collection, **limits).run(entries)

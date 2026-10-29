"""Source specialization deduction, isolated substitution, and partial ordering."""

from .creation_arguments import (
    ArgumentTag,
    CreationFailure,
    DependentMember,
    DependentExpression,
    SubstitutionFailure,
    SubstitutionFailureKind,
    TypeValue,
)
from .instantiation_context import CandidateRejection, DiagnosticCode, RejectionKind
from .model import children, first, tokens
from .module_kinds import MemberKind, ParameterKind, ProvenanceKind
from .module_structures import (
    ArgumentBinding,
    BindingEnvironment,
    Provenance,
    TemplateArgument,
    TemplateFamily,
)
from ..values import Value
from ..cst import application_target


class CandidateMismatch(ValueError):
    def __init__(self, kind, message):
        super().__init__(message)
        self.kind = kind


class SpecializationSelector:
    def __init__(self, binder):
        self.binder = binder

    def validate_declarations(self):
        """Reject equivalent authored definitions before any particular use."""
        from .conditions import LOCAL, validate_clauses
        from .template_core import syntax_identity
        registered = {}
        for declaration in self.binder.collection.specializations:
            validate_clauses(declaration.body.syntax or {}, specialization=True,
                error=lambda message, node: self.binder.fail(message, declaration.origin))
            target_view = application_target(declaration.target_syntax)
            if target_view is None:
                continue  # The application adapter diagnoses unsupported qualification.
            family_name, pattern_nodes = target_view
            try:
                family = declaration.declaration_scope.lookup(family_name)
            except KeyError:
                self.binder.fail('unknown specialization family', declaration.origin)
            formal_names = [formal.name for formal in declaration.body.parameters]
            ordered = []
            def occurrences(identity):
                if len(identity) == 2 and identity[0] == 'formal':
                    name = formal_names[identity[1]]
                    if name not in ordered:
                        ordered.append(name)
                else:
                    for item in identity:
                        if isinstance(item, tuple):
                            occurrences(item)
            occurrences(syntax_identity(declaration.target_syntax, formal_names))
            ordered.extend(name for name in formal_names if name not in ordered)
            pattern_identity = syntax_identity(declaration.target_syntax, ordered)
            captured_names, created_names, aliases = set(), set(), []
            scope = declaration.declaration_scope
            while scope is not None:
                captured_names.update(formal.name for formal in getattr(scope.owner, 'parameters', ()))
                for symbol in scope.names.values():
                    member = symbol.primary if isinstance(symbol, TemplateFamily) else symbol
                    kind = getattr(member, 'declaration_kind', None)
                    if kind is MemberKind.CREATE:
                        created_names.add(member.name)
                    elif kind in {MemberKind.NAME_ALIAS, MemberKind.ALIAS_TEMPLATE, MemberKind.TYPE_ALIAS}:
                        aliases.append(member)
                scope = scope.lexical_parent
            from .substitution_context import depends_on
            changed = True
            while changed:
                changed = False
                for alias in aliases:
                    if alias.name not in created_names and depends_on(alias.syntax, created_names):
                        created_names.add(alias.name)
                        changed = True
            closed = not captured_names and not depends_on(declaration.target_syntax, created_names)
            if not declaration.body.parameters and closed:
                with self.binder.probes.effects(self.binder, ('argument_causes', 'rejections')), self.binder.probes.candidate():
                    formed = self.binder.bind(family, pattern_nodes,
                        declaration.declaration_scope, BindingEnvironment(), declaration.origin, _select=False)
                arguments = tuple(formed.environment.lookup(formal).argument
                    for formal in formed.declaration.parameters)
                if not any(self.binder.argument_dependent(argument) for argument in arguments):
                    pattern_identity = ('canonical', tuple(argument.key for argument in arguments))
            signature = (family.symbol_id, pattern_identity,
                tuple(syntax_identity(clause, ordered) for clause in children(declaration.body.syntax, LOCAL)))
            if signature in registered:
                previous = registered[signature]
                self.binder.fail('duplicate equivalent specialization (ambiguous definitions)',
                    declaration.origin, related=(previous.origin, family.origin))
            registered[signature] = declaration

    def select(self, target, arguments, environment, origin, frame=None):
        module = target.primary if isinstance(target, TemplateFamily) else target
        from .conditions import validate_clauses
        validate_clauses(module.syntax or {}, specialization=False,
            error=lambda message, node: self.binder.fail(message, module.origin))
        if any(self.binder.argument_dependent(argument) for argument in arguments):
            return module, {}
        if self.binder.conditions.clauses(module, environment, origin, frame, family=True) is False:
            self.binder.substitution_failure(SubstitutionFailureKind.INVALID_TYPE,
                'template family requirement is false', origin, dependent=environment.substituted)
        candidates = []
        rejected = []
        for declaration in self.binder.collection.specializations:
            target_view = application_target(declaration.target_syntax)
            if target_view is None:
                self.binder.fail(
                    "qualified specialization targets are not yet supported",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                    (declaration.origin,),
                )
            family_name, pattern_nodes = target_view
            try:
                family = declaration.declaration_scope.lookup(family_name)
            except KeyError:
                continue
            if family is not target:
                continue
            if declaration.body.symbol_kind is not module.symbol_kind:
                self.binder.fail('specialization needs a matching template family definition',
                                 declaration.origin, related=(module.origin,))
            validate_clauses(declaration.body.syntax or {}, specialization=True,
                error=lambda message, node: self.binder.fail(message, declaration.origin))
            cause_start = len(self.binder.argument_causes)
            try:
                with self.binder.probes.candidate() as probe:
                    patterns, captures = self.deduce(
                        declaration,
                        pattern_nodes,
                        arguments,
                        environment,
                        origin,
                        frame,
                        probe,
                        module.parameters,
                    )
                    guard_environment = BindingEnvironment(
                        self.bind_captures(declaration, captures, origin), environment)
                    with probe.substitution():
                        if self.binder.conditions.clauses(declaration.body, guard_environment, origin, frame) is False:
                            raise CandidateMismatch(RejectionKind.SUBSTITUTION, 'template requirement is false')
                    causes = tuple(self.binder.argument_causes[cause_start:])
                    candidates.append((patterns, declaration, captures, probe, causes))
            except CandidateMismatch as failure:
                rejected.append(
                    CandidateRejection(
                        origin,
                        declaration.origin,
                        failure.kind,
                        str(failure),
                        declaration.origin,
                        signature="".join(tokens(declaration.target_syntax)),
                    )
                )
            except SubstitutionFailure as failure:
                rejected.append(
                    CandidateRejection(
                        origin,
                        declaration.origin,
                        RejectionKind.SUBSTITUTION,
                        str(failure),
                        failure.origin,
                        failure.related,
                        failure.kind,
                        "".join(tokens(declaration.target_syntax)),
                    )
                )
            finally:
                # Speculative reference effects stay in the probe; provenance
                # accumulation must likewise leave no residue for the next candidate.
                del self.binder.argument_causes[cause_start:]
        self.binder.rejections.extend(rejected)
        from .template_core import most_specific
        winners = most_specific(candidates, self.subsumes)
        if len(winners) > 1:
            self.binder.fail(
                "ambiguous specialization",
                origin,
                related=tuple(c[1].origin for c in winners),
            )
        if winners:
            _, declaration, captures, probe, causes = winners[0]
            self.binder.probes.commit(probe)
            self.binder.argument_causes.extend(causes)
            return declaration.body, self.bind_captures(declaration, captures, origin)
        if isinstance(target, TemplateFamily) and (target.full or target.partial):
            self.binder.fail(
                "pre-registered specialization tables need a canonical adapter",
                origin,
                DiagnosticCode.UNSUPPORTED,
            )
        if module.declaration_only:
            self.binder.probes.fail(SubstitutionFailureKind.INVALID_TYPE,
                'no viable specialization and no primary body', origin,
                tuple(rejection.candidate for rejection in rejected),
                dependent=frozenset().union(*(a.substituted for a in arguments)))
            self.binder.fail(
                "no viable specialization and no primary body",
                origin,
                DiagnosticCode.NO_BODY,
                tuple(rejection.candidate for rejection in rejected),
            )
        with self.binder.probes.candidate() as probe:
            guarded = self.binder.conditions.dependent_environment(environment)
            try:
                with probe.substitution():
                    accepted = self.binder.conditions.clauses(module, guarded, origin, frame)
            except SubstitutionFailure:
                accepted = False
        if accepted is False:
            self.binder.substitution_failure(SubstitutionFailureKind.INVALID_TYPE,
                'no viable declaration: template requirement is false', origin,
                dependent=environment.substituted)
        self.binder.probes.commit(probe)
        return module, {}

    def deduce(
        self, declaration, pattern_nodes, arguments, environment, origin, frame, probe, formals
    ):
        pattern_bindings = {
            p.symbol_id: ArgumentBinding(
                p,
                TemplateArgument(
                    (ArgumentTag.PATTERN, p.symbol_id),
                    TypeValue((ArgumentTag.PATTERN, p.symbol_id), pattern_kind=p.parameter_kind),
                ),
                p.origin,
            )
            for p in declaration.body.parameters
        }
        from .template_core import bind_formals
        def form_patterns(value_environment):
            context = {}
            def form_pattern(formal, syntax, supplied, index):
                formed = self.binder.resolve_formal_argument(
                    formal, syntax, declaration.body.parameter_scope,
                    value_environment, BindingEnvironment(context, environment),
                    declaration.origin, frame)
                if not isinstance(formed.value, (DependentMember, DependentExpression)):
                    formed = self.binder.check_kind(formal, formed, declaration.origin,
                                                    BindingEnvironment(context, environment))
                context[formal.symbol_id] = ArgumentBinding(formal, formed, declaration.origin)
                return formed
            def arity(*unused):
                self.binder.fail('specialization pattern must name every family parameter', declaration.origin)
            def recover_pattern(failure, formal, syntax, supplied, index):
                if not self.binder.probes.context.can_reject(failure.dependent):
                    raise failure
                argument = self.binder.recovery_argument(formal, syntax,
                    declaration.body.parameter_scope, value_environment,
                    declaration.origin, failure.dependent)
                if formal is not None:
                    context[formal.symbol_id] = ArgumentBinding(formal, argument, declaration.origin)
                return argument
            return bind_formals(formals, pattern_nodes, lambda formal: None,
                                form_pattern, arity, arity,
                                failure_types=(SubstitutionFailure,), recover=recover_pattern,
                                inspect_extra=lambda syntax, index: self.binder.resolve(
                                    syntax, declaration.body.parameter_scope, value_environment,
                                    declaration.origin, frame))
        patterns = form_patterns(BindingEnvironment(pattern_bindings, environment))
        captures, deferred = {}, []
        if len(patterns) != len(arguments) or not all(
            self.match(p, a, captures, deferred) for p, a in zip(patterns, arguments)
        ):
            raise CandidateMismatch(
                RejectionKind.PATTERN, "specialization pattern does not match"
            )
        if any(p.symbol_id not in captures and p.default_syntax is None
               for p in declaration.body.parameters):
            raise CandidateMismatch(
                RejectionKind.UNDEDUCED, "specialization has undeduced parameters"
            )
        captures = {key: TemplateArgument(argument.key, argument.value,
                    substituted=argument.substituted | {self.binder.probes.context.current_token})
                    for key, argument in captures.items()}
        from .template_core import bind_formals
        from .substitution_context import depends_on
        def capture(formal, supplied, explicitly_supplied, index):
            if not explicitly_supplied:
                with probe.substitution(dependent=depends_on(
                        supplied, {p.name for p in declaration.body.parameters}) or depends_on(
                        formal.constraint_syntax, {p.name for p in declaration.body.parameters})):
                    current = BindingEnvironment(self.bind_captures(declaration, captures, origin), environment)
                    captures[formal.symbol_id] = self.binder.resolve_formal_argument(
                        formal, supplied, declaration.body.parameter_scope, current, current,
                        declaration.origin, frame)
        def recover_capture(failure, formal, syntax, supplied, index):
            with probe.substitution():
                if not self.binder.probes.context.can_reject(failure.dependent):
                    raise failure
            current = BindingEnvironment(self.bind_captures(declaration, captures, origin), environment)
            argument = self.binder.recovery_argument(formal, syntax,
                declaration.body.parameter_scope, current, declaration.origin, failure.dependent)
            captures[formal.symbol_id] = argument
            return argument
        bind_formals(declaration.body.parameters, captures, lambda p: p.default_syntax,
                     capture, lambda p: None, lambda: None,
                     actual_for=lambda p, i: (p.symbol_id in captures, captures.get(p.symbol_id)),
                     failure_types=(SubstitutionFailure,), recover=recover_capture)
        bindings = self.bind_captures(declaration, captures, origin)
        substituted = BindingEnvironment(bindings, environment)
        with probe.substitution():
            for formal in declaration.body.parameters:
                # A kind mismatch in deduction rejects this candidate, not the
                # original creation whose declared parameter kinds already passed.
                self.binder.check_kind(formal, captures[formal.symbol_id], origin, substituted)
            if deferred:
                replayed = form_patterns(substituted)
                formed = list(patterns)
                for index, (pattern, resolved, actual) in enumerate(zip(patterns, replayed, arguments)):
                    if (isinstance(pattern.value, DependentMember) and self.binder.is_type_argument(actual)
                            and not self.binder.is_type_argument(resolved)):
                        self.binder.substitution_failure(SubstitutionFailureKind.WRONG_CATEGORY,
                            'substituted member is not a supported type argument', declaration.origin,
                            dependent=resolved.substituted)
                    if resolved.key != actual.key:
                        raise CandidateMismatch(RejectionKind.PATTERN,
                                                'substituted pattern does not match')
                    if isinstance(pattern.value, (DependentExpression, DependentMember)) and isinstance(resolved.value, Value):
                        formed[index] = resolved
                patterns = tuple(formed)
        if getattr(declaration.body, 'declaration_kind', None) is MemberKind.ALIAS_TEMPLATE:
            from .substitution_context import depends_on
            target = children(declaration.body.syntax)[-1]
            with probe.substitution(dependent=depends_on(
                    target, {p.name for p in declaration.body.parameters})):
                self.binder.resolve(target, declaration.body.parameter_scope,
                                    substituted, declaration.origin, frame)
        return patterns, captures

    @staticmethod
    def bind_captures(declaration, captures, origin):
        return {
            p.symbol_id: ArgumentBinding(
                p,
                captures[p.symbol_id],
                Provenance(
                    ProvenanceKind.BINDING,
                    origin.site,
                    p.name,
                    (origin, declaration.origin, p.origin),
                ),
            )
            for p in declaration.body.parameters if p.symbol_id in captures
        }

    @staticmethod
    def match(pattern, argument, captures, deferred=None):
        from .template_core import match_pattern
        def describe(argument):
            value = argument.value
            if isinstance(value, TypeValue):
                constructor = value.constructor
                if isinstance(constructor, tuple) and constructor[0] is ArgumentTag.PATTERN:
                    return ('variable', constructor[1], None)
                return ('node', ('type', constructor), value.arguments)
            return ('node', argument.key, ())
        def special(pattern, actual):
            if isinstance(pattern.value, (DependentMember, DependentExpression)):
                if deferred is not None:
                    deferred.append((pattern.value, actual))
                    return True
                return pattern.key == actual.key
            return None
        return match_pattern(pattern, argument, captures, describe,
                             lambda a,b: a.key == b.key, special=special)

    @classmethod
    def subsumes(cls, general, specific):
        captures, deferred = {}, []
        if len(general) != len(specific) or not all(
            cls.match(p, a, captures, deferred) for p, a in zip(general, specific)
        ):
            return False
        for dependent, argument in deferred:
            if isinstance(dependent, DependentExpression):
                if argument.key != next((p.key for p in general if p.value is dependent), None):
                    return False
                continue
            bound = captures.get(dependent.formal_id)
            other = argument.value
            if not isinstance(other, DependentMember) or other.path != dependent.path:
                return False
            if (
                bound is None
                or not isinstance(bound.value, TypeValue)
                or bound.value.constructor != (ArgumentTag.PATTERN, other.formal_id)
            ):
                return False
        return True

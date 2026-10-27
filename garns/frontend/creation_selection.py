"""Source specialization deduction, isolated substitution, and partial ordering."""

from .creation_arguments import (
    ArgumentTag,
    CreationFailure,
    DependentMember,
    SubstitutionFailure,
    TypeValue,
)
from .instantiation_context import CandidateRejection, DiagnosticCode, RejectionKind
from .model import children, first, tokens
from .module_kinds import ParameterKind, ProvenanceKind
from .module_structures import (
    ArgumentBinding,
    BindingEnvironment,
    Provenance,
    TemplateArgument,
    TemplateFamily,
)


class CandidateMismatch(ValueError):
    def __init__(self, kind, message):
        super().__init__(message)
        self.kind = kind


class SpecializationSelector:
    def __init__(self, binder):
        self.binder = binder

    def select(self, target, arguments, environment, origin, frame=None):
        module = target.primary if isinstance(target, TemplateFamily) else target
        candidates = []
        rejected = []
        for declaration in self.binder.collection.specializations:
            segments = children(declaration.target_syntax, "type_segment")
            if len(segments) != 1:
                self.binder.fail(
                    "qualified specialization targets are not yet supported",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                    (declaration.origin,),
                )
            try:
                family = declaration.declaration_scope.lookup(tokens(segments[0])[0])
            except KeyError:
                continue
            if family is not target:
                continue
            cause_start = len(self.binder.argument_causes)
            try:
                with self.binder.probes.candidate() as probe:
                    patterns, captures = self.deduce(
                        declaration,
                        segments[0],
                        arguments,
                        environment,
                        origin,
                        frame,
                        probe,
                    )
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
        winners = [
            candidate
            for candidate in candidates
            if not any(
                self.subsumes(candidate[0], other[0])
                and not self.subsumes(other[0], candidate[0])
                for other in candidates
                if other is not candidate
            )
        ]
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
            self.binder.fail(
                "no viable specialization and no primary body",
                origin,
                DiagnosticCode.NO_BODY,
                tuple(rejection.candidate for rejection in rejected),
            )
        return module, {}

    def deduce(
        self, declaration, segment, arguments, environment, origin, frame, probe
    ):
        if any(
            p.parameter_kind
            not in {ParameterKind.TYPE, ParameterKind.COMPONENT, ParameterKind.MODULE}
            or p.constraint_syntax is not None
            for p in declaration.body.parameters
        ):
            self.binder.fail(
                "specialization pattern constraints/kinds are not yet supported",
                origin,
                DiagnosticCode.UNSUPPORTED,
                (declaration.origin,),
            )
        pattern_bindings = {
            p.symbol_id: ArgumentBinding(
                p,
                TemplateArgument(
                    (ArgumentTag.PATTERN, p.symbol_id),
                    TypeValue((ArgumentTag.PATTERN, p.symbol_id)),
                ),
                p.origin,
            )
            for p in declaration.body.parameters
        }
        patterns = tuple(
            self.binder.resolve(
                n,
                declaration.body.parameter_scope,
                BindingEnvironment(pattern_bindings, environment),
                declaration.origin,
                frame,
            )
            for n in children(first(segment, "type_arguments") or {})
        )
        captures, deferred = {}, []
        if len(patterns) != len(arguments) or not all(
            self.match(p, a, captures, deferred) for p, a in zip(patterns, arguments)
        ):
            raise CandidateMismatch(
                RejectionKind.PATTERN, "specialization pattern does not match"
            )
        if any(p.symbol_id not in captures for p in declaration.body.parameters):
            raise CandidateMismatch(
                RejectionKind.UNDEDUCED, "specialization has undeduced parameters"
            )
        bindings = self.bind_captures(declaration, captures, origin)
        substituted = BindingEnvironment(bindings, environment)
        with probe.substitution():
            for formal in declaration.body.parameters:
                # A kind mismatch in deduction rejects this candidate, not the
                # original creation whose declared parameter kinds already passed.
                try:
                    self.binder.check_kind(formal, captures[formal.symbol_id], origin)
                except SubstitutionFailure:
                    raise
                except CreationFailure as failure:
                    if failure.code is DiagnosticCode.UNSUPPORTED:
                        raise
                    raise CandidateMismatch(
                        RejectionKind.PATTERN, str(failure)
                    ) from failure
            for dependent, actual in deferred:
                formal = next(
                    p
                    for p in declaration.body.parameters
                    if p.symbol_id == dependent.formal_id
                )
                names = (formal.name,) + dependent.path
                syntax = {
                    "node": "type_ref",
                    "children": tuple(
                        {
                            "node": "type_segment",
                            "children": ({"token": "TYPE_NAME", "text": name},),
                        }
                        for name in names
                    ),
                }
                resolved = self.binder.resolve(
                    syntax,
                    declaration.body.parameter_scope,
                    substituted,
                    declaration.origin,
                    frame,
                )
                if resolved.key != actual.key:
                    raise CandidateMismatch(
                        RejectionKind.PATTERN,
                        "substituted dependent member does not match",
                    )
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
            for p in declaration.body.parameters
        }

    @staticmethod
    def match(pattern, argument, captures, deferred=None):
        if isinstance(pattern.value, DependentMember):
            if deferred is not None:
                deferred.append((pattern.value, argument))
                return True
            return pattern.key == argument.key
        if isinstance(pattern.value, TypeValue):
            constructor = pattern.value.constructor
            if isinstance(constructor, tuple) and constructor[0] is ArgumentTag.PATTERN:
                previous = captures.setdefault(constructor[1], argument)
                return previous.key == argument.key
            if isinstance(argument.value, TypeValue):
                return (
                    constructor == argument.value.constructor
                    and len(pattern.value.arguments) == len(argument.value.arguments)
                    and all(
                        SpecializationSelector.match(p, a, captures, deferred)
                        for p, a in zip(
                            pattern.value.arguments, argument.value.arguments
                        )
                    )
                )
        return pattern.key == argument.key

    @classmethod
    def subsumes(cls, general, specific):
        captures, deferred = {}, []
        if len(general) != len(specific) or not all(
            cls.match(p, a, captures, deferred) for p, a in zip(general, specific)
        ):
            return False
        for dependent, argument in deferred:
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

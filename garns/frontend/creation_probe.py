"""Transient candidate state; rejection never publishes reference/use effects."""

from contextlib import contextmanager
from yidl_dataclass import dataclass, field

from .creation_arguments import SubstitutionFailure


@dataclass
class CandidateProbe:
    references: list = field(default_factory=list)
    substituting: bool = False
    context: object = None

    @contextmanager
    def substitution(self, *, dependent=True):
        previous = self.substituting
        self.substituting = True
        try:
            with self.context.interface(dependent=dependent):
                yield
        finally:
            self.substituting = previous


class ProbeSupport:
    """Algorithms compose this state; no lifecycle or dependency changes needed."""

    def __init__(self, record_reference):
        self.publish_reference = record_reference
        self.stack = []
        from .substitution_context import SubstitutionContext
        self.context = SubstitutionContext()

    @contextmanager
    def effects(self, owner, sequences=(), collections=()):
        rollback = self.context.begin_effects(owner, sequences, collections=collections)
        try:
            yield
        finally:
            rollback()

    def record_reference(self, symbol, frame, origin):
        if self.stack:
            self.stack[-1].references.append((symbol, frame, origin))
        else:
            self.publish_reference(symbol, frame, origin)

    @contextmanager
    def candidate(self):
        probe = CandidateProbe(context=self.context)
        self.stack.append(probe)
        self.context.push_candidate()
        try:
            yield probe
        finally:
            self.stack.pop()
            self.context.pop_candidate()

    @contextmanager
    def definition_body(self):
        probe = self.stack[-1] if self.stack else None
        previous = probe.substituting if probe else False
        if probe:
            probe.substituting = False
        try:
            with self.context.body():
                yield
        finally:
            if probe:
                probe.substituting = previous

    def commit(self, probe):
        for reference in probe.references:
            self.record_reference(*reference)

    def fail(self, kind, message, origin, related=(), *, dependent=None):
        self.context.reject(SubstitutionFailure(kind, message, origin, related), dependent=dependent)
        return False

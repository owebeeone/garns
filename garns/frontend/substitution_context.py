"""Shared permission boundary for speculative template failures.

An adapter supplies a typed failure. This service alone decides whether the
current dependent interface permits rejection; a selected body masks outer
permission. A nested candidate may establish its own interface inside a body.
"""
from contextlib import contextmanager


class SubstitutionContext:
    def __init__(self):
        self.frames = []
        self.speculating = 0
        self.tokens = []
        self.next_token = 0

    @property
    def current_token(self):
        return self.tokens[-1] if self.tokens else None

    def push_candidate(self):
        self.next_token += 1
        self.tokens.append(self.next_token)

    def pop_candidate(self):
        self.tokens.pop()

    def begin_effects(self, owner, sequences=(), hooks=(), *, collections=()):
        """Adapters name their effect surfaces; the journal owns rollback."""
        self.speculating += 1
        self.push_candidate()
        sequences = [(getattr(owner, name), len(getattr(owner, name))) for name in sequences]
        stores = [(getattr(owner, name), getattr(owner, name).copy()) for name in collections]
        missing = object()
        saved_hooks = {name: getattr(owner, name, missing) for name in hooks}
        for name in hooks:
            setattr(owner, name, None)
        def rollback():
            for sequence, length in sequences:
                del sequence[length:]
            for store, snapshot in stores:
                store.clear()
                store.update(snapshot)
            for name, value in saved_hooks.items():
                if value is missing:
                    delattr(owner, name)
                else:
                    setattr(owner, name, value)
            self.speculating -= 1
            self.pop_candidate()
        return rollback

    @contextmanager
    def interface(self, *, dependent):
        self.frames.append((bool(dependent), self.current_token))
        try:
            yield
        finally:
            self.frames.pop()

    @contextmanager
    def body(self):
        with self.interface(dependent=False):
            yield

    def can_reject(self, dependent=None):
        """Query the same scoped permission used when publishing a failure."""
        permitted = bool(self.frames and self.frames[-1][0])
        if isinstance(dependent, frozenset):
            causal = bool(self.frames and self.frames[-1][1] in dependent)
        else:
            causal = dependent is not False
        return permitted and causal

    def reject(self, failure, *, dependent=None):
        if self.can_reject(dependent):
            failure.dependent = (dependent if isinstance(dependent, frozenset)
                                 else frozenset({self.frames[-1][1]}))
            raise failure

    def constant_lookup(self, lookup, path):
        """Let constant validation retain a typed candidate lookup failure.

        Hard diagnostics and host exceptions pass straight through. The original
        typed failure is restored by the adapter if validation returns it.
        """
        from .creation_arguments import SubstitutionFailure
        from ..values import EvaluationError, EvaluationErrorCode
        try:
            return lookup(path)
        except SubstitutionFailure as failure:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, str(failure),
                                  dependent=failure.dependent) from failure


def depends_on(node, names):
    """Syntactic dependence before substitution, including transparent aliases."""
    if not node:
        return False
    if 'token' in node:
        return False
    from ..cst import scalar, reference_spine
    node = scalar(node)
    view = reference_spine(node)
    if view is not None:
        if view.name is not None and view.name in names:
            return True
        if view.name is None and depends_on(view.root, names):
            return True
        for step in view.steps:
            if step.kind in {'application', 'call'} and any(
                    depends_on(argument, names) for argument in step.arguments):
                return True
            if step.kind == 'index' and depends_on(step.expression, names):
                return True
        return False
    return any(depends_on(child, names) for child in node.get('children', ()))



class ExpansionGuard:
    """One cycle/budget owner; adapters supply identity and diagnostics."""
    def __init__(self, limit=32):
        self.active = set()
        self.limit = limit

    @contextmanager
    def enter(self, key, cycle, budget):
        if key in self.active:
            cycle()
        if len(self.active) >= self.limit:
            budget()
        self.active.add(key)
        try:
            yield
        finally:
            self.active.remove(key)

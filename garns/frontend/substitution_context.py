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

    def begin_effects(self, owner, sequences=(), hooks=()):
        """Adapters name their effect surfaces; the journal owns rollback."""
        self.speculating += 1
        sequences = [(getattr(owner, name), len(getattr(owner, name))) for name in sequences]
        missing = object()
        saved_hooks = {name: getattr(owner, name, missing) for name in hooks}
        for name in hooks:
            setattr(owner, name, None)
        def rollback():
            for sequence, length in sequences:
                del sequence[length:]
            for name, value in saved_hooks.items():
                if value is missing:
                    delattr(owner, name)
                else:
                    setattr(owner, name, value)
            self.speculating -= 1
        return rollback

    @contextmanager
    def interface(self, *, dependent):
        self.frames.append(bool(dependent))
        try:
            yield
        finally:
            self.frames.pop()

    @contextmanager
    def body(self):
        with self.interface(dependent=False):
            yield

    def reject(self, failure):
        if self.frames and self.frames[-1]:
            raise failure


def depends_on(node, names):
    """Syntactic dependence before substitution, including transparent aliases."""
    if not node:
        return False
    if 'token' in node:
        return False
    from .model import children, tokens, first
    if node.get('node') == 'type_ref':
        segments = children(node, 'type_segment')
        return (bool(segments) and tokens(segments[0])[0] in names or
                any(depends_on(first(segment, 'type_arguments'), names) for segment in segments))
    if node.get('node') in {'identifier', 'path', 'callable_path'}:
        parts = tokens(node)
        return bool(parts) and parts[0] in names
    return any(depends_on(child, names) for child in node.get('children', ()))


class ExpansionGuard:
    """One cycle/budget owner; adapters supply identity and diagnostics."""
    def __init__(self, limit=128):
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

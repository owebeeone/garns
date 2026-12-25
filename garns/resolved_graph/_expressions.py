"""Immutable presentation of already linked native expression edges."""
from typing import NamedTuple
from . import api


class Requirement(NamedTuple):
    role: str
    expression: object
    origin: object


class Expression(NamedTuple):
    syntax: object
    children: tuple
    result_type: object

    @property
    def syntax_kind(self):
        return self.syntax["node"]

    def accept(self, visitor):
        return visitor.visit_expression(self)


class AfterCommit(Expression):
    """Effects reading the final image of the originating transaction.

    The host supplies its confirmed commit token and a snapshot reader taking
    (token, resource, identity). A reader must fail if that image is unavailable.
    Operation arguments retain their original values.
    """

    __slots__ = ()
    read_state = "committed"

    def bind_reads(self, outcome, commit, read_at):
        """Return a reader pinned to this commit. Rollback suppresses the action."""
        if outcome == "rolled_back":
            return None
        if outcome != "committed" or commit is None:
            raise ValueError("after_commit needs a confirmed commit")
        if not callable(read_at):
            raise TypeError("after_commit requires a snapshot reader")

        def read(resource, identity):
            return read_at(commit, resource, identity)

        return read


class ArithmeticStep(NamedTuple):
    token: str
    left: object
    right: object
    result: object
    check_result: bool


class Arithmetic(NamedTuple):
    """Left fold over children. Each checked result must pass its intent."""

    syntax: object
    children: tuple
    result_type: object
    arithmetic: tuple[ArithmeticStep, ...]

    syntax_kind = Expression.syntax_kind
    accept = Expression.accept


class Linked(NamedTuple):
    syntax: object
    children: tuple
    result_type: object
    target: object

    @property
    def syntax_kind(self):
        return self.syntax["node"]


class Name(Linked):
    __slots__ = ()
    referenced_declaration = Linked.target
    accept = api.NameExpression.accept


class Literal(Linked):
    __slots__ = ()
    value = Linked.target
    accept = api.LiteralExpression.accept


class Input(Linked):
    __slots__ = ()
    validation_owner = Linked.target
    accept = api.ValidationInputExpression.accept


class ConceptUse(Linked):
    __slots__ = ()
    concept = Linked.target
    accept = api.ConceptApplicationExpression.accept

    @property
    def arguments(self):
        return self.concept.arguments


class Call(NamedTuple):
    syntax: object
    children: tuple
    result_type: object
    callee: object
    arguments: tuple

    @property
    def syntax_kind(self):
        return self.syntax["node"]

    def accept(self, visitor):
        return visitor.visit_call(self)


api.Requirement.register(Requirement)
api.Expression.register(Expression)
api.Expression.register(Arithmetic)
api.NameExpression.register(Name)
api.LiteralExpression.register(Literal)
api.ValidationInputExpression.register(Input)
api.ConceptApplicationExpression.register(ConceptUse)
api.CallExpression.register(Call)

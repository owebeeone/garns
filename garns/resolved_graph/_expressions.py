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
api.NameExpression.register(Name)
api.LiteralExpression.register(Literal)
api.ValidationInputExpression.register(Input)
api.ConceptApplicationExpression.register(ConceptUse)
api.CallExpression.register(Call)

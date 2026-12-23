"""Backend-facing contracts; no parser or frontend imports belong here.

Implementations are views over resolved information, not a serialization format.
Identity values are opaque and meaningful within one graph, not migration keys.
"""
from abc import ABC, abstractmethod


class TargetAttachment(ABC):
    @property
    @abstractmethod
    def module(self):
        """Bound module declaration, including evaluated arguments and bindings."""

    @property
    @abstractmethod
    def owner_path(self):
        """Structured logical path of the creation or resource carrying this clause."""

    @property
    @abstractmethod
    def origin(self):
        """Read-only source location of the authored clause."""


class Declaration(ABC):
    @property
    @abstractmethod
    def identity(self):
        """Hashable identity including the selected instance and bindings."""

    @property
    @abstractmethod
    def name(self):
        """Original declaration name, with original case."""

    @property
    @abstractmethod
    def kind(self):
        """GARNS declaration kind, not a chosen database representation."""

    @property
    @abstractmethod
    def path(self):
        """Tuple of logical name components; never a dotted string."""

    @property
    @abstractmethod
    def bindings(self):
        """Tuple of (formal declaration, resolved actual declaration) pairs."""

    @property
    def template_requirements(self):
        """Family and local requirement views, in semantic checking order."""
        return ()

    @property
    def target_scopes(self):
        """Creation attachments in outer-to-inner order; no backend interpretation."""
        return ()

    @property
    def arguments(self):
        """Ordered applied arguments as declaration views; empty if unapplied."""
        return ()

    @property
    def constant_value(self):
        """Immutable evaluated GARNS Value, or None for a nonconstant declaration."""
        return None

    @property
    def alias_target(self):
        """Resolved target, or None for a non-alias or unapplied alias template.

        A terminal name alias retains its authored name. For example, given
        `alias d.Rows as rr`, use world.find(("rr",)).alias_target to read
        the resource. world.declarations also exposes the alias declaration.
        """
        return None

    @property
    @abstractmethod
    def origin(self):
        """Read-only source location, or None for a synthetic fixture."""


class Requirement(ABC):
    @property
    @abstractmethod
    def role(self):
        """'family' for primary requires all; 'local' for this selected declaration."""

    @property
    @abstractmethod
    def expression(self):
        """Original condition AST, resolved in this requirement's binding environment."""

    @property
    @abstractmethod
    def origin(self):
        """Read-only location of the authored requirement clause."""


class Concept(Declaration):
    @property
    @abstractmethod
    def condition(self):
        """Original condition AST; its body is not implicitly inlined at uses."""


class Field(Declaration):
    @property
    def relationship_target(self):
        """Selected Resource for an identity relationship, otherwise None."""
        return None

    @property
    def inverse(self):
        """Authored inverse path as dotted text, or None when omitted."""
        return None

    @property
    def deletion(self):
        """Authored deletion policy path as dotted text, or None when omitted."""
        return None

    @property
    def relationship_optional(self):
        """Whether this relationship carries the optional modifier."""
        return False

    @property
    @abstractmethod
    def declared_type(self):
        """Resolved authored type; record-valued fields remain records."""


class Type(Declaration):
    @property
    def rules(self):
        """Ordered record rule clauses with checked field references."""
        return ()

    @property
    @abstractmethod
    def base_type(self):
        """Declared underlying type, or None; nominal identity is retained."""

    @property
    @abstractmethod
    def requires(self):
        """Tuple of authored requires expression trees."""

    def variants(self):
        """Nominal enum variants in declaration order, empty for other types."""
        return ()

    @abstractmethod
    def fields(self):
        """Record members, without flattening nested records."""


class Callable(Declaration):
    @property
    @abstractmethod
    def parameters(self):
        """Ordered parameter declarations."""

    @property
    @abstractmethod
    def body(self):
        """Expression tree, or None when the declaration has no GARNS body."""

    @property
    @abstractmethod
    def implementation_kind(self):
        """'garns', 'builtin', or 'external'; not an execution-placement choice."""


class Resource(Declaration):
    def inverse_fields(self):
        """Incoming fields with an authored inverse, in logical path order.

        Ties use world and inventory position, then external creation provenance.
        Enumeration order never selects a winner for an ambiguous name.
        """
        return ()

    @property
    def target_name(self):
        """Resource base-name module attachment, or None."""
        return None

    @property
    @abstractmethod
    def row_type(self):
        """The resolved row declaration, or None if none was authored."""

    @abstractmethod
    def fields(self):
        """Logical fields, without choosing database columns."""

    @property
    @abstractmethod
    def identity_paths(self):
        """Authored field-path tuples, or None for a non-field-list identity."""

    @abstractmethod
    def constraints(self):
        """Authored resource constraint syntax, preserving attachment and order."""


class World(Declaration):
    @abstractmethod
    def declarations(self):
        """Declarations in this selected world's component closure."""

    @abstractmethod
    def find(self, path_components):
        """Resolve a world-relative structured path, including aliases."""

    def resources(self):
        return tuple(item for item in self.declarations() if isinstance(item, Resource))

    def callables(self):
        return tuple(item for item in self.declarations() if isinstance(item, Callable))


class ResolvedGraph(ABC):
    def roots(self):
        """Explicit selected root outcomes, including library roots.

        Existing adapters without this capability must report it, not invent
        worlds or silently return an empty inventory.
        """
        raise NotImplementedError("this graph adapter does not expose root outcomes")

    @abstractmethod
    def worlds(self):
        """Selected worlds, once per identity."""

    def world(self, name):
        matches = [world for world in self.worlds() if world.name == name]
        if len(matches) != 1:
            raise LookupError(f"expected one world named {name!r}; found {len(matches)}")
        return matches[0]


class Expression(ABC):
    @property
    @abstractmethod
    def syntax_kind(self):
        """Original frontend node kind."""

    @property
    @abstractmethod
    def children(self):
        """Ordered syntax children; no inlining or implicit callee-body traversal."""

    @property
    @abstractmethod
    def result_type(self):
        """Frontend-resolved type, or None for a structural syntax node."""

    @property
    @abstractmethod
    def syntax(self):
        """Read-only original syntax, including tokens/operators and source span."""

    def accept(self, visitor):
        return visitor.visit_expression(self)


class NameExpression(Expression):
    @property
    @abstractmethod
    def referenced_declaration(self):
        """Declaration and selected bindings used by this occurrence."""

    def accept(self, visitor):
        return visitor.visit_name(self)


class CallExpression(Expression):
    @property
    @abstractmethod
    def callee(self):
        """Resolved callable declaration in its selected binding context."""

    @property
    @abstractmethod
    def arguments(self):
        """Ordered (authored label or None, expression) pairs."""

    def accept(self, visitor):
        return visitor.visit_call(self)


class ConceptApplicationExpression(Expression):
    @property
    @abstractmethod
    def concept(self):
        """Selected concept declaration with its concrete or captured bindings."""

    @property
    @abstractmethod
    def arguments(self):
        """Ordered bound argument declarations, including defaulted arguments."""

    def accept(self, visitor):
        return visitor.visit_concept_application(self)


class LiteralExpression(Expression):
    @property
    @abstractmethod
    def value(self):
        """Exact literal value; numeric spelling remains available in syntax."""

    def accept(self, visitor):
        return visitor.visit_literal(self)


class ValidationInputExpression(Expression):
    @property
    @abstractmethod
    def validation_owner(self):
        """The declaration whose input the authored dollar marker denotes."""

    def accept(self, visitor):
        return visitor.visit_validation_input(self)


class ExpressionVisitor(ABC):
    """Override just the node kinds of interest; default traversal is structural.

Visiting a call visits its syntax children, never its callee's body. A backend
may explicitly visit that body with its own recursion policy.
"""
    def visit_expression(self, expression):
        for child in expression.children:
            child.accept(self)

    def visit_name(self, expression):
        return self.visit_expression(expression)

    def visit_call(self, expression):
        return self.visit_expression(expression)

    def visit_concept_application(self, expression):
        return self.visit_expression(expression)

    def visit_literal(self, expression):
        return self.visit_expression(expression)

    def visit_validation_input(self, expression):
        return self.visit_expression(expression)

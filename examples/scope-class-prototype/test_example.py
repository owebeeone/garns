"""Matched behaviour checks for direct YIDL Dataclass and Scope Class."""

import unittest
from dataclasses import FrozenInstanceError
from yidl_dataclass import FieldValidationError, generated_source

import example as scoped
import direct_dataclass as direct
from scope_class import Role, scopeclass


class ComparisonTests(unittest.TestCase):
    def implementations(self):
        return (scoped, direct)

    def test_generated_field_mechanism_is_identical(self):
        for name in ("Declaration", "BoundScope", "Component"):
            with self.subTest(model=name):
                self.assertEqual(
                    generated_source(getattr(scoped, name)),
                    generated_source(getattr(direct, name)),
                )

    def test_named_factory_and_hidden_input(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                value = model.Declaration(name="A", enclosing_name="B.C")
                self.assertEqual(value.qualified_name, "B.C.A")
                self.assertFalse(hasattr(value, "enclosing_name"))

    def test_validation_and_const_fields(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                value = model.Declaration(name="A")
                with self.assertRaises(FrozenInstanceError):
                    value.name = "Other"
                with self.assertRaises(FieldValidationError):
                    value.visibility = "public"
                self.assertIs(value.visibility, scoped.Visibility.PUBLIC)

    def test_freeze_is_permanent_and_retained_container_is_detached(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                value = model.Declaration(name="A")
                old_members = value.members
                value.freeze()
                old_members["B"] = model.Declaration(name="B", enclosing_name="A")
                self.assertEqual(len(value.members), 0)
                with self.assertRaises(TypeError):
                    value.members["B"] = None
                with self.assertRaises(FrozenInstanceError):
                    value.visibility = scoped.Visibility.PRIVATE
                with self.assertRaises(FrozenInstanceError):
                    del value.members
                value.freeze()

    def test_capture_and_reference_cycles(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                b = scoped.nested_example(
                    model.Declaration, model.BoundScope, model.Component
                )
                c = b.children["C"]
                a = c.children["A"]
                b.freeze()
                self.assertIs(a.references["B"], b)
                self.assertIs(a.owner, c)
                self.assertEqual(
                    a.bound.enclosing.enclosing.arguments, (("ID", "text"),)
                )
                self.assertIs(
                    a.bound.declaration.enclosing.enclosing, b.bound.declaration
                )
                for node in (a, b, c):
                    with self.assertRaises(FrozenInstanceError):
                        node.children = {}
                    with self.assertRaises(FrozenInstanceError):
                        node.bound.arguments = ()
                    with self.assertRaises(FrozenInstanceError):
                        node.bound.declaration.visibility = scoped.Visibility.PRIVATE

    def test_same_bindings_do_not_merge_creations(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                declaration = model.Declaration(name="A")
                bound = model.BoundScope(
                    declaration_key=declaration.scope_key(),
                    declaration=declaration,
                    arguments=(("ID", "text"),),
                )
                other = model.BoundScope(
                    declaration_key=declaration.scope_key(),
                    declaration=declaration,
                    arguments=(("ID", "text"),),
                )
                self.assertEqual(bound.scope_key(), other.scope_key())
                self.assertNotEqual(
                    model.Component(bound=bound).scope_key(),
                    model.Component(bound=bound).scope_key(),
                )
                different = model.BoundScope(
                    declaration_key=declaration.scope_key(),
                    declaration=declaration,
                    arguments=(("ID", "integer"),),
                )
                self.assertNotEqual(bound.scope_key(), different.scope_key())

    def test_hash_is_enabled_only_when_frozen_and_excludes_provenance(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                first = model.Declaration(name="A", origin=("first",))
                second = model.Declaration(name="A", origin=("second",))
                with self.assertRaises(TypeError):
                    hash(first)
                first.freeze()
                second.freeze()
                self.assertEqual(first, second)
                self.assertEqual(hash(first), hash(second))

    def test_revision_retains_predecessor_and_collects_new_members(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                old = model.Declaration(name="A")
                old.freeze()
                new = scoped.revised(old, visibility=scoped.Visibility.PRIVATE)
                self.assertEqual(new.origin[1], old.scope_key())
                new.members["B"] = model.Declaration(name="B", enclosing_name="A")
                self.assertIs(old.visibility, scoped.Visibility.PUBLIC)
                self.assertEqual(len(old.members), 0)
                with self.assertRaises(TypeError):
                    hash(new)
                new.freeze()
                self.assertNotEqual(old.scope_key(), new.scope_key())

    def test_invalid_scope_cannot_freeze_until_repaired(self):
        for model in self.implementations():
            with self.subTest(model=model.__name__):
                parent = model.Declaration(name="A")
                child = model.Declaration(name="B", enclosing_name="A")
                parent.members["wrong"] = child
                with self.assertRaisesRegex(ValueError, "lookup keys"):
                    parent.freeze()
                del parent.members["wrong"]
                parent.members["B"] = child
                parent.freeze()

    def test_scopeclass_rejects_mutable_identity_parts(self):
        declaration = scoped.Declaration(name="A")
        bound = scoped.BoundScope(
            declaration_key=declaration.scope_key(),
            declaration=declaration,
            arguments=(["mutable"],),
        )
        with self.assertRaises(TypeError):
            bound.scope_key()
        with self.assertRaises(TypeError):
            bound.freeze()

    def test_scopeclass_rejects_unknown_identity_field(self):
        class Invalid:
            value: int

        with self.assertRaisesRegex(TypeError, "stored dataclass fields"):
            scopeclass(role=Role.DECLARATION, key=("missing",))(Invalid)


if __name__ == "__main__":
    unittest.main()

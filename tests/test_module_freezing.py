"""Freeze the actual candidate declaration graph, without invoking a binder."""

from dataclasses import FrozenInstanceError
from pathlib import Path
import unittest

from garns import make_parser, parse_text, tree_document
from garns.frontend.module_collector import collect_modules
from garns.frontend.model import walk
from garns.frontend.module_structures import (
    ArgumentBinding,
    BindingEnvironment,
    BoundModule,
    Component,
    DefinitionCache,
    Member,
    MemberKind,
    Module,
    Parameter,
    ParameterKind,
    Provenance,
    ProvenanceKind,
    Scope,
    SourceSpan,
    TemplateArgument,
    Visibility,
)


class ModuleFreezingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def origin(self):
        return Provenance(
            ProvenanceKind.DECLARATION,
            SourceSpan(Path("synthetic.garns"), 1, 1),
            "synthetic",
        )

    def module(self, name="A"):
        return Module(
            symbol_id=name, name=name, origin=self.origin(), declaration_scope=Scope()
        )

    def test_named_factories_link_scopes_and_hide_owner_provider(self):
        formal = Parameter(
            symbol_id="A:T",
            name="T",
            origin=self.origin(),
            parameter_kind=ParameterKind.TYPE,
        )
        module = Module(
            symbol_id="A",
            name="A",
            origin=self.origin(),
            declaration_scope=Scope(),
            parameters=(formal,),
        )
        self.assertIs(formal.declaration_scope, module.parameter_scope)
        self.assertIs(module.parameter_scope.owner, module)
        self.assertIs(module.member_scope.owner, module)
        member = Member(
            symbol_id="A:Row",
            name="Row",
            origin=self.origin(),
            declaration_kind=MemberKind.RECORD,
            member_scope=Scope(module.member_scope),
        )
        self.assertIs(member.member_scope.owner, member)
        self.assertFalse(hasattr(member, "scope_owner_link"))

    def test_freeze_protects_definition_and_lexical_scope_containers(self):
        module = self.module()
        old_members = module.members
        old_names = module.member_scope.names
        child = self.module("Child")
        module.add_member(child)
        module.freeze()
        old_members.clear()
        old_names.clear()
        self.assertEqual(module.members, (child,))
        self.assertIs(module.member_scope.lookup("Child"), child)
        self.assertTrue(child.is_frozen)
        self.assertTrue(module.parameter_scope.is_frozen)
        with self.assertRaises(FrozenInstanceError):
            module.name = "renamed"
        with self.assertRaises(FrozenInstanceError):
            module.add_member(self.module("Late"))
        with self.assertRaises(FrozenInstanceError):
            module.member_scope.declare(self.module("Late"))
        with self.assertRaises(TypeError):
            module.member_scope.names["Late"] = child
        module.freeze()

    def test_frozen_only_hash_uses_declaration_identity(self):
        module = self.module()
        with self.assertRaises(TypeError):
            hash(module)
        module.freeze()
        identity_hash = hash(module)
        module.freeze()
        self.assertEqual(hash(module), identity_hash)

    def test_completed_binding_cache_does_not_reuse_component_identity(self):
        module = self.module()
        cache = DefinitionCache()
        bound = cache.intern(BoundModule(module, module, BindingEnvironment()))
        self.assertTrue(bound.is_frozen)
        self.assertTrue(module.is_frozen)
        first = Component(bound, self.origin())
        second = Component(bound, self.origin())
        self.assertNotEqual(first.identity, second.identity)
        first.share("other", second)
        second.share("other", first)
        first.freeze()
        self.assertIs(second.references["other"], first)
        self.assertTrue(second.is_frozen)
        with self.assertRaises(FrozenInstanceError):
            second.share("late", first)

    def test_environment_snapshot_is_validated_and_detached(self):
        formal = Parameter(
            symbol_id="A:T",
            name="T",
            origin=self.origin(),
            parameter_kind=ParameterKind.TYPE,
        )
        binding = ArgumentBinding(
            formal, TemplateArgument(("type", "text"), "text"), self.origin()
        )
        supplied = {formal.symbol_id: binding}
        environment = BindingEnvironment(supplied)
        supplied.clear()
        self.assertIs(environment.lookup(formal), binding)
        with self.assertRaises(ValueError):
            BindingEnvironment({"wrong": binding})

    def test_collector_freezes_after_all_forward_declarations_are_present(self):
        source = 'module Outer[type T] {module Inner {public type X=T} module Later {}}'
        path = Path("synthetic.garns").resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        result = collect_modules({path: document})
        outer = result.files[path].scope.lookup("Outer").primary
        inner = outer.member_scope.lookup("Inner")
        later = outer.member_scope.lookup("Later")
        self.assertIs(inner.member_scope.lookup("Later"), later)
        self.assertTrue(all(module.is_frozen for module in result.modules))
        self.assertTrue(outer.parameters[0].is_frozen)
        self.assertTrue(result.files[path].scope.is_frozen)
        with self.assertRaises(FrozenInstanceError):
            inner.visibility = Visibility.PUBLIC
        with self.assertRaises(TypeError):
            outer.syntax["node"] = "bad"
        self.assertIsInstance(outer.syntax["children"], tuple)
        original_node = next(
            node for node in walk(document["root"]) if node.get("node") == "module_decl"
        )
        original_node["node"] = "modified input"
        self.assertEqual(outer.syntax["node"], "module_decl")


if __name__ == "__main__":
    unittest.main()

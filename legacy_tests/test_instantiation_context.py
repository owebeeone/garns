"""Candidate result accounting; no syntax adapter or generic solver implied."""

from pathlib import Path
import unittest

from garns.frontend.instantiation_context import (
    DiagnosticCode,
    InstantiationContext,
    UseKind,
)
from garns.frontend.module_structures import (
    ArgumentBinding,
    BindingEnvironment,
    BoundModule,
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


class InstantiationContextTests(unittest.TestCase):
    def origin(self, label="create"):
        return Provenance(
            ProvenanceKind.CREATION, SourceSpan(Path("synthetic.garns"), 1, 1), label
        )

    def module(self, name="App", parameters=()):
        return Module(
            symbol_id=name,
            name=name,
            origin=self.origin(name),
            declaration_scope=Scope(),
            parameters=parameters,
        )

    def bound(self, module=None, environment=None):
        module = module or self.module()
        return BoundModule(module, module, environment or BindingEnvironment())

    def test_same_definition_distinct_creations_paths_and_frozen_inventory(self):
        context = InstantiationContext()
        bound = self.bound()
        roots = [
            context.create(name, bound, self.origin(name)) for name in ("east", "west")
        ]
        for root in roots:
            for name in ("left", "right"):
                context.create(name, bound, self.origin(name), root)
        context.finish()
        self.assertEqual(context.statistics().components, 6)
        self.assertEqual(len({item.component.identity for item in context.objects}), 6)
        self.assertEqual(
            [part.name for part in context.objects[2].path()], ["east", "left"]
        )
        self.assertTrue(all(item.component.is_frozen for item in context.objects))
        self.assertIs(context.finish(), context)
        with self.assertRaises((AttributeError, TypeError)):
            context.objects.append(roots[0])
        with self.assertRaises(Exception):
            context.create("late", bound, self.origin())

    def test_unused_reports_public_fields_but_not_latent_nested_modules(self):
        module = self.module()
        record = Member(
            symbol_id="App:row",
            name="row",
            origin=self.origin(),
            declaration_kind=MemberKind.RECORD,
            member_scope=Scope(module.member_scope),
        )
        field = Member(
            symbol_id="App:row:id",
            name="id",
            origin=self.origin(),
            declaration_kind=MemberKind.FIELD,
            visibility=Visibility.PUBLIC,
        )
        record.add_member(field)
        module.add_member(record)
        module.add_member(self.module("Latent"))
        context = InstantiationContext()
        root = context.create("app", self.bound(module), self.origin())
        context.use(root, UseKind.EXPORT, self.origin("export"))
        context.finish()
        self.assertEqual(context.statistics().objects, 3)
        self.assertEqual(context.statistics().unused, 2)
        self.assertEqual(context.statistics().errors, 0)

    def test_call_is_not_a_required_policy_attachment(self):
        context = InstantiationContext()
        target = context.create("handler", self.bound(), self.origin())
        slot = context.require_binding(target, "on_update", self.origin("require"))
        context.use(target, UseKind.REFERENCE, self.origin("call"))
        context.finish()
        self.assertEqual(context.statistics().unused, 0)
        self.assertEqual(context.statistics().missing_bindings, 1)
        self.assertIs(context.diagnostics[0].origin, slot.origin)

    def test_attachment_records_usage_and_satisfies_only_its_slot(self):
        context = InstantiationContext()
        target = context.create("handler", self.bound(), self.origin())
        slot = context.require_binding(target, "on_update", self.origin())
        context.attach(slot, target, self.origin())
        with self.assertRaises(ValueError):
            context.attach(slot, target, self.origin())
        context.finish()
        self.assertEqual(context.statistics().errors, 0)
        self.assertEqual(context.statistics().unused, 0)

    def test_missing_parameters_report_both_origins_without_allocating(self):
        formal = Parameter(
            symbol_id="A:T",
            name="T",
            origin=self.origin("formal"),
            parameter_kind=ParameterKind.TYPE,
        )
        module = self.module("A", (formal,))
        context = InstantiationContext()
        request = self.origin("request")
        self.assertIsNone(context.create("bad", self.bound(module), request))
        context.finish()
        diagnostic = context.diagnostics[0]
        self.assertIs(diagnostic.code, DiagnosticCode.MISSING_ARGUMENT)
        self.assertIs(diagnostic.origin, request)
        self.assertIs(diagnostic.related[0], formal.origin)
        self.assertEqual(context.statistics().components, 0)

    def test_path_retains_captured_bindings_and_external_targets_rejected(self):
        formal = Parameter(
            symbol_id="Outer:T",
            name="T",
            origin=self.origin(),
            parameter_kind=ParameterKind.TYPE,
        )
        binding = ArgumentBinding(
            formal, TemplateArgument("text", "text"), self.origin()
        )
        captured = BindingEnvironment({formal.symbol_id: binding})
        context = InstantiationContext()
        target = context.create(
            "inner",
            self.bound(environment=BindingEnvironment(enclosing=captured)),
            self.origin(),
        )
        self.assertEqual(target.path()[0].arguments, (("Outer:T", "text"),))
        other = InstantiationContext()
        with self.assertRaises(ValueError):
            other.use(target, UseKind.QUERY, self.origin())
        context.finish()

    def test_no_selected_body_and_duplicate_names(self):
        module = self.module()
        module.declaration_only = True
        context = InstantiationContext()
        self.assertIsNone(context.create("missing", self.bound(module), self.origin()))
        context.create("one", self.bound(), self.origin())
        with self.assertRaises(ValueError):
            context.create("one", self.bound(), self.origin())
        context.finish()
        self.assertEqual(context.statistics().errors, 1)


if __name__ == "__main__":
    unittest.main()

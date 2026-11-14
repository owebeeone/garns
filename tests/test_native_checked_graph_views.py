"""Checked nominal/refinement/resource public views, live and imported."""
import unittest
from garns.resolved_graph import api
from garns.resolved_graph.native import _bindings, from_graph_json


def publish(source):
    return _bindings().resolve_application_sources([("main.garns", source)], "main.garns")


class CheckedGraphViewTests(unittest.TestCase):
    def test_concept_application_visitor_uses_bound_declaration_arguments(self):
        live = publish('world App {concept C[value N:Integer=1]=evaluate(N>0) concept Explicit=evaluate(C[2]) concept Default=evaluate(C)} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            for name, expected in (("Explicit", 2), ("Default", 1)):
                applications = []
                class Visitor(api.ExpressionVisitor):
                    def visit_concept_application(self, expression):
                        applications.append(expression)
                        super().visit_concept_application(expression)
                    def visit_call(self, expression):
                        raise AssertionError("compile-time concept dispatched as runtime call")
                world.find((name,)).condition.accept(Visitor())
                self.assertEqual(len(applications), 1)
                application = applications[0]
                self.assertIsInstance(application, api.ConceptApplicationExpression)
                self.assertEqual(application.result_type.name, "Boolean")
                self.assertEqual(application.concept.name, "C")
                argument, = application.arguments
                self.assertIsInstance(argument, api.Declaration)
                self.assertEqual((argument.name, argument.kind), ("<constant>", "value"))
                self.assertEqual(argument.constant_value.value, expected)
                self.assertEqual(argument.identity, application.concept.arguments[0].identity)

    def test_primitive_authored_base_keeps_its_nominal_identity(self):
        live = publish('world App {primitive Count {base Integer;} record Row {count:Count}} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            nominal = world.find(("Count",))
            self.assertEqual(nominal.kind, "primitive")
            self.assertEqual(nominal.base_type.name, "Integer")
            self.assertNotEqual(nominal.identity, nominal.base_type.identity)
            self.assertEqual(world.find(("Row", "count")).declared_type.identity, nominal.identity)

    def test_record_field_defaults_and_policies_keep_canonical_references(self):
        live = publish('world App {record Row {id:Integer default 1 other:Integer default id assigned 2 on create}} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            identifier = world.find(("Row", "id"))
            other = world.find(("Row", "other"))
            self.assertEqual(len(identifier.default_expressions), 1)
            self.assertEqual(identifier.policy_expressions, ())
            self.assertEqual(len(other.default_expressions), 1)
            self.assertEqual(len(other.policy_expressions), 1)
            self.assertNotEqual(other.default_expressions[0].identity, other.policy_expressions[0].identity)
            names = []
            class Visitor(api.ExpressionVisitor):
                def visit_name(self, expression):
                    names.append(expression.referenced_declaration.identity)
                    super().visit_name(expression)
            other.default_expressions[0].accept(Visitor())
            self.assertEqual(names, [identifier.identity])

    def test_opaque_primitive_preserves_nominal_field_identity(self):
        live = publish('world App {primitive Timestamp {} record Row {stamp:Timestamp}} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            primitive = world.find(("Timestamp",))
            self.assertEqual(primitive.kind, "primitive")
            self.assertIsInstance(primitive, api.Type)
            self.assertIsNone(primitive.base_type)
            self.assertEqual(primitive.fields(), ())
            self.assertEqual(primitive.requires, ())
            self.assertEqual(world.find(("Row", "stamp")).declared_type.identity, primitive.identity)

    def test_concept_conditions_and_actual_boolean_values(self):
        live = publish('world App {concept Yes=evaluate(true) concept No=evaluate(false)} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            for name, expected in (("Yes", True), ("No", False)):
                concept = world.find((name,))
                self.assertIsInstance(concept, api.Concept)
                self.assertIsInstance(concept.condition, api.Expression)
                self.assertEqual(concept.constant_value.value, expected)
                self.assertIsNone(concept.alias_target)

    def test_condition_name_references_the_actual_bound_constant(self):
        live = publish('world App[value N:Integer] {concept Positive=evaluate(N>0)} create App[1] as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            names = []
            class Visitor(api.ExpressionVisitor):
                def visit_name(self, expression):
                    names.append(expression.referenced_declaration)
                    super().visit_name(expression)
            graph.world("App").find(("Positive",)).condition.accept(Visitor())
            self.assertEqual(len(names), 1)
            self.assertEqual(names[0].name, "<constant>")
            self.assertEqual(names[0].kind, "value")
            self.assertEqual(names[0].constant_value.value, 1)
            self.assertIsNone(names[0].alias_target)

    def test_checked_types_bind_real_validation_owner(self):
        live = publish('world App {type Positive=Integer requires $ >= 0 intent Label:Text requires $ != ""} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            for name, carrier in (("Positive", "Integer"), ("Label", "Text")):
                nominal = world.find((name,))
                self.assertIsInstance(nominal, api.Type)
                self.assertEqual(nominal.base_type.name, carrier)
                self.assertEqual(nominal.fields(), ())
                self.assertEqual(len(nominal.requires), 1)
                inputs = []
                class Visitor(api.ExpressionVisitor):
                    def visit_validation_input(self, expression):
                        inputs.append(expression.validation_owner)
                        super().visit_validation_input(expression)
                nominal.requires[0].accept(Visitor())
                self.assertEqual([item.identity for item in inputs], [nominal.identity])

    def test_parameter_defaults_preserve_existing_local_identity(self):
        live = publish('world App {predicate p(x:Integer default 1,y:Integer default x)=x+y>0} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            callable = graph.world("App").find(("p",))
            first, second = callable.parameters
            self.assertIsInstance(first.default_expression, api.Expression)
            self.assertNotEqual(first.default_expression.identity, second.default_expression.identity)
            refs = []
            class Visitor(api.ExpressionVisitor):
                def visit_name(self, expression):
                    refs.append(expression.referenced_declaration)
                    super().visit_name(expression)
            second.default_expression.accept(Visitor())
            self.assertTrue(any(reference.identity == first.identity for reference in refs))

    def test_builtin_constructor_arguments_and_refinement_callee(self):
        live = publish('world App {type Words=list[Text] type Maybe=optional[null] intent Label:Text requires length($)>=1} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            for name, constructor, element in (("Words", "list", "Text"), ("Maybe", "optional", "null")):
                carrier = world.find((name,)).base_type
                self.assertEqual(carrier.name, constructor)
                self.assertEqual(tuple(value.name for value in carrier.arguments), (element,))
            calls = []
            class Visitor(api.ExpressionVisitor):
                def visit_call(self, expression):
                    calls.append(expression)
                    super().visit_call(expression)
            world.find(("Label",)).requires[0].accept(Visitor())
            self.assertEqual(len(calls), 1)
            self.assertEqual(calls[0].callee.implementation_kind, "builtin")
            self.assertIsNone(calls[0].callee.body)
            self.assertEqual(calls[0].callee.identity, world.find(("length",)).identity)

    def test_resource_existing_attachment_and_constraint_contracts(self):
        live = publish('module Metadata {} world App {record Row {id:Integer} resource Items of Row target_name Metadata {identity(id) supplied unique(id)}} create App as app build mainBuild {world app}')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world("App")
            resource = world.find(("Items",))
            row = world.find(("Row",))
            self.assertIsInstance(resource, api.Resource)
            self.assertEqual(resource.row_type.identity, row.identity)
            self.assertEqual(resource.fields()[0].identity, row.fields()[0].identity)
            self.assertEqual(resource.identity_paths, (("id",),))
            self.assertEqual(resource.constraints()[0]["node"], "unique_clause")
            with self.assertRaises(TypeError):
                resource.constraints()[0]["node"] = "changed"
            attachment = resource.target_name
            self.assertIsInstance(attachment, api.TargetAttachment)
            self.assertEqual(attachment.module.name, "Metadata")
            self.assertEqual(attachment.module.identity, world.find(("Metadata",)).identity)
            self.assertEqual(attachment.owner_path, resource.path)
            self.assertIsNotNone(attachment.origin)


if __name__ == "__main__":
    unittest.main()

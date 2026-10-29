"""Direct concept, guard and condition-expression graph views."""
from copy import deepcopy
from pathlib import Path
import unittest

from garns.parser import make_parser, parse_text, tree_document
from garns.resolved_graph import (from_documents, Callable, CallExpression, Concept,
    ConceptApplicationExpression, Declaration, ExpressionVisitor, NameExpression, Requirement, Type)
from garns.values import BooleanValue, IntegerValue


def walk(expression):
    yield expression
    for child in expression.children:
        yield from walk(child)


class ConceptsGraphTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def graph(self, source):
        path = Path('concept-graph.garns').resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        original = deepcopy(document)
        graph = from_documents({path: document}, path)
        self.assertEqual(document, original)
        return graph, document

    def source(self, definitions, creations='public create Host as h'):
        return definitions+' world App {'+creations+'} create App as app build mainBuild {world app}'

    def applications(self, expression):
        return [node for node in walk(expression) if isinstance(node, ConceptApplicationExpression)]

    def test_old_declaration_implementations_keep_empty_requirement_default(self):
        class Legacy(Declaration):
            identity = 'legacy'
            name = 'Legacy'
            kind = 'fixture'
            path = ('Legacy',)
            bindings = ()
            origin = None
        self.assertEqual(Legacy().template_requirements, ())

    def test_concept_declaration_generic_and_bound_condition_values(self):
        graph, _ = self.graph(self.source('module Host {public concept Positive<value N:Integer> = evaluate(N > 0) '
            'public module F<value N:Integer> requires evaluate(Positive<N>) {}}',
            'public create Host as h public create h.F<2> as f'))
        world = graph.world('App')
        declaration = next(item for item in world.declarations() if item.name == 'Positive')
        self.assertIsInstance(declaration, Concept)
        self.assertIsNone(declaration.constant_value)
        self.assertEqual(declaration.path, ('app', 'h', 'Positive'))
        self.assertEqual(declaration.condition.syntax_kind, 'evaluate_expr')
        requirement, = world.find(('f',)).template_requirements
        application, = self.applications(requirement.expression)
        self.assertNotIsInstance(application, CallExpression)
        self.assertEqual(application.syntax_kind, 'type_ref')
        self.assertEqual(application.concept.name, 'Positive')
        self.assertEqual(application.concept.constant_value, BooleanValue(True))
        self.assertEqual([value.constant_value for value in application.arguments], [IntegerValue(2)])
        leaves = [node for node in walk(application.concept.condition) if isinstance(node, NameExpression)]
        self.assertTrue(any(node.referenced_declaration.constant_value == IntegerValue(2) for node in leaves))
        self.assertEqual(application.result_type.name, 'Boolean')
        self.assertIsInstance(hash(application.concept.identity), int)
        resolver = graph._resolver
        state = (list(resolver.obligations), list(resolver.applications), set(resolver.checked),
                 dict(resolver.collection_cache), dict(resolver.components))
        declaration.condition
        application.concept.constant_value
        requirement.expression
        self.assertEqual((resolver.obligations, resolver.applications, resolver.checked,
                          resolver.collection_cache, resolver.components), state)

    def test_selected_specialization_keeps_primary_family_environment(self):
        source = self.source('module F<value N:Integer> requires all evaluate(N >= 0) requires evaluate(N > 0) {} '
            'specialize<value K:Integer> module F<K> requires evaluate(K == 0) {}', 'public create F<0> as zero')
        graph, _ = self.graph(source)
        selected = graph.world('App').find(('zero',))
        requirements = selected.template_requirements
        self.assertEqual([item.role for item in requirements], ['family', 'local'])
        self.assertTrue(all(isinstance(item, Requirement) for item in requirements))
        for requirement in requirements:
            names = [node for node in walk(requirement.expression) if isinstance(node, NameExpression)]
            self.assertEqual([node.referenced_declaration.constant_value for node in names], [IntegerValue(0)])
        self.assertEqual(requirements[0].origin['start'], source.index('requires all'))
        self.assertEqual(requirements[1].origin['start'], source.index('requires evaluate(K'))
        self.assertNotIn('N > 0', str(requirements[1].expression.syntax))
        with self.assertRaises(TypeError):
            requirements[0].origin['line'] = 20

    def test_full_partial_and_false_concept_results_are_exposed_without_retry(self):
        definitions = ('concept C<type T> = evaluate(true) '
            'specialize concept C<Text> = evaluate(false) '
            'specialize<type T> concept C<list<T>> = evaluate(true) '
            'module F<type T> requires supports(C<T>) {}')
        graph, _ = self.graph(self.source(definitions,
            'public create F<Integer> as primary public create F<Text> as exact public create F<list<Integer>> as partial'))
        world = graph.world('App')
        for name, result, start in (('primary', True, definitions.index('concept C')),
                ('exact', False, definitions.index('specialize concept')),
                ('partial', True, definitions.index('specialize<'))):
            with self.subTest(name=name):
                requirement, = world.find((name,)).template_requirements
                application, = self.applications(requirement.expression)
                self.assertEqual(application.concept.origin['start'], start)
                self.assertEqual(application.concept.constant_value, BooleanValue(result))
                self.assertEqual(application.concept.kind, 'concept')
                if name == 'partial':
                    self.assertEqual(application.arguments[0].name, 'list')
                    self.assertIn(('T', 'Integer'), [(formal.name, actual.name) for formal, actual in application.concept.bindings])

    def test_captured_default_and_transparent_alias_applications_share_identity(self):
        definitions = ('module Outer<value Limit:Integer> {'
            'public concept Check<value N:Integer=Limit> = evaluate(N == Limit) '
            'public alias Alias<value N:Integer=Limit> = Check<N>; '
            'public module F<value N:Integer=Limit> requires evaluate(Check) and evaluate(Alias<N>) {}}')
        graph, _ = self.graph(self.source(definitions, 'public create Outer<3> as outer public create outer.F as f'))
        requirement, = graph.world('App').find(('f',)).template_requirements
        applications = self.applications(requirement.expression)
        self.assertEqual(len(applications), 2)
        self.assertEqual([node.concept.name for node in applications], ['Check', 'Check'])
        self.assertEqual(applications[0].concept.identity, applications[1].concept.identity)
        self.assertTrue(all(node.concept.constant_value == BooleanValue(True) for node in applications))
        self.assertEqual([value.constant_value for value in applications[0].arguments], [IntegerValue(3)])
        self.assertIn('Alias', str(applications[1].syntax))
        self.assertEqual({formal.name: actual.constant_value for formal, actual in applications[1].concept.bindings},
                         {'Limit': IntegerValue(3), 'N': IntegerValue(3)})

    def test_leaf_references_and_short_circuit_preserve_authored_unvisited_ast(self):
        definitions = ('concept Gate<value Flag:Boolean> = evaluate(Flag) or evaluate(Missing) '
            'module F<value Flag:Boolean> requires evaluate(Gate<Flag>) {}')
        graph, _ = self.graph(self.source(definitions, 'public create F<true> as f'))
        requirement, = graph.world('App').find(('f',)).template_requirements
        application, = self.applications(requirement.expression)
        condition = application.concept.condition
        flag, = [node for node in walk(condition) if node.syntax_kind == 'identifier' and 'Flag' in str(node.syntax)]
        self.assertIsInstance(flag, NameExpression)
        self.assertEqual(flag.referenced_declaration.constant_value, BooleanValue(True))
        self.assertEqual(flag.syntax['span']['start'], definitions.index('Flag)'))
        missing, = [node for node in walk(condition) if node.syntax_kind == 'identifier' and 'Missing' in str(node.syntax)]
        self.assertNotIsInstance(missing, NameExpression)
        self.assertIsNone(missing.result_type)
        self.assertIn('Missing', str(condition.syntax))

    def test_failed_support_operand_does_not_receive_fake_targets(self):
        definitions = ('concept Gate<module M> = supports(M.Missing) or evaluate(true) '
            'module Empty {} module F<module M> requires evaluate(Gate<M>) {}')
        graph, _ = self.graph(self.source(definitions, 'public create F<Empty> as f'))
        requirement, = graph.world('App').find(('f',)).template_requirements
        application, = self.applications(requirement.expression)
        condition = application.concept.condition
        operand, = [node for node in walk(condition) if node.syntax_kind == 'postfix']
        self.assertNotIsInstance(operand, NameExpression)
        self.assertIsNone(operand.result_type)
        self.assertIn('Missing', str(operand.syntax))

    def test_runtime_call_within_supports_has_callee_without_runtime_use_edge(self):
        definitions = ('module P {public predicate Check(x:Integer)=true} '
            'concept Has<module M> = supports(M.Check(x=1)) '
            'module F<module M> requires evaluate(Has<M>) {}')
        graph, _ = self.graph(self.source(definitions, 'public create F<P> as f'))
        requirement, = graph.world('App').find(('f',)).template_requirements
        application, = self.applications(requirement.expression)
        resolver = graph._resolver
        before = {origin: {key: target.identity() for key, target in edges.items()}
                  for origin, edges in resolver.references.edges.items()}
        condition = application.concept.condition
        calls = [node for node in walk(condition) if isinstance(node, CallExpression)]
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0].callee.name, 'Check')
        self.assertIsInstance(calls[0].callee, Callable)
        self.assertEqual([(label, value.value) for label, value in calls[0].arguments], [('x', 1)])
        self.assertEqual({origin: {key: target.identity() for key, target in edges.items()}
                          for origin, edges in resolver.references.edges.items()}, before)

    def test_template_headers_do_not_enter_runtime_type_predicate_or_callable_body(self):
        definitions = ('module Host {'
            'public type Positive<value N:Integer> requires evaluate(N > 0) = Integer requires $ >= 0 '
            'public recipe read Run<value N:Integer> requires evaluate(N > 0) {} '
            'public predicate Existing(x:Integer)=x >= 0}')
        graph, document = self.graph(self.source(definitions))
        world = graph.world('App')
        typed = world.find(('h', 'Positive'))
        self.assertIsInstance(typed, Type)
        runtime, = typed.requires
        self.assertEqual(runtime.syntax_kind, 'comparison')
        self.assertNotIn('template_requires_clause', str(runtime.syntax))
        self.assertIn('$', str(runtime.syntax))
        self.assertEqual(len(typed.template_requirements), 1)
        recipe = world.find(('h', 'Run'))
        self.assertIsInstance(recipe, Callable)
        self.assertEqual(recipe.body.syntax_kind, 'operation_body')
        self.assertNotIn('requires', str(recipe.body.syntax))
        existing = world.find(('h', 'Existing'))
        self.assertEqual(existing.template_requirements, ())
        self.assertEqual(existing.body.syntax_kind, 'comparison')
        snapshot = deepcopy(document)
        with self.assertRaises(TypeError):
            existing.body.syntax['children'][0]['node'] = 'changed'
        self.assertEqual(document, snapshot)

    def test_runtime_type_and_intent_predicates_keep_own_generic_and_bound_formals(self):
        definitions = ('module Host {'
            'public type Positive<value N:Integer> requires evaluate(N > 0) = Integer requires $ >= N '
            'public intent Sized<value N:Integer> requires evaluate(N > 0) : Integer requires $ >= N '
            'public alias BoundType=Positive<3>; public alias BoundIntent=Sized<4>;}')
        graph, document = self.graph(self.source(definitions))
        world = graph.world('App')
        declarations = {item.name: item for item in world.declarations()}
        original = deepcopy(document)
        for generic, alias, expected in (('Positive', 'BoundType', 3), ('Sized', 'BoundIntent', 4)):
            with self.subTest(kind=generic):
                declaration = declarations[generic]
                runtime, = declaration.requires
                names = [node for node in walk(runtime) if isinstance(node, NameExpression)]
                self.assertEqual(len(names), 1)
                self.assertEqual(names[0].referenced_declaration.name, 'N')
                self.assertEqual(names[0].referenced_declaration.kind, 'parameter')
                self.assertIsNone(names[0].referenced_declaration.constant_value)
                self.assertEqual(len(declaration.template_requirements), 1)
                bound = declarations[alias].alias_target
                self.assertIsInstance(bound, Type)
                runtime, = bound.requires
                names = [node for node in walk(runtime) if isinstance(node, NameExpression)]
                self.assertEqual([node.referenced_declaration.constant_value for node in names], [IntegerValue(expected)])
                self.assertEqual(runtime.syntax_kind, 'comparison')
                self.assertIn('$', str(runtime.syntax))
                self.assertNotIn('evaluate', str(runtime.syntax))
                self.assertEqual(bound.template_requirements[0].role, 'local')
        self.assertEqual(document, original)
        self.assertTrue(graph._resolver.report()['complete'])

    def test_generic_views_keep_captured_scope_without_mutating_complete_analysis(self):
        definitions = ('module Host<value Limit:Integer> {'
            'public concept Generic<module M> = supports(M.Key) '
            'public type Positive<value N:Integer> requires evaluate(N > Limit) = Integer requires $ >= 0 '
            'public recipe read Run<value N:Integer> requires evaluate(N > Limit) {} '
            'public alias Deferred<value N:Integer> = Generic<Host<Limit>>;}')
        graph, document = self.graph(self.source(definitions, 'public create Host<7> as h'))
        world = graph.world('App')
        resolver = graph._resolver
        declarations = {item.name: item for item in world.declarations()}
        original = deepcopy(document)
        state = (list(resolver.obligations), list(resolver.applications), set(resolver.checked),
                 dict(resolver.collection_cache), dict(resolver.components))
        generic = declarations['Generic']
        self.assertIsInstance(generic, Concept)
        self.assertIsNone(generic.constant_value)
        self.assertEqual(generic.path, ('app', 'h', 'Generic'))
        self.assertEqual(generic.condition.syntax_kind, 'supports_expr')
        for name in ('Positive', 'Run'):
            declaration = declarations[name]
            self.assertEqual(declaration.path, ('app', 'h', name))
            requirement, = declaration.template_requirements
            leaves = [node for node in walk(requirement.expression) if isinstance(node, NameExpression)]
            self.assertTrue(any(node.referenced_declaration.constant_value == IntegerValue(7) for node in leaves))
            self.assertTrue(any(node.referenced_declaration.kind == 'parameter' and
                                node.referenced_declaration.name == 'N' for node in leaves))
            self.assertEqual(requirement.role, 'local')
        alias = declarations['Deferred']
        self.assertIsNone(alias.alias_target)
        self.assertEqual((resolver.obligations, resolver.applications, resolver.checked,
                          resolver.collection_cache, resolver.components), state)
        self.assertEqual(document, original)
        self.assertTrue(resolver.report()['complete'])

    def test_default_visitor_distinguishes_concept_application_from_runtime_call(self):
        graph, _ = self.graph(self.source('concept Yes<value N:Integer=1> = evaluate(N > 0) '
            'module F<value N:Integer> requires evaluate(Yes<N>) {}', 'public create F<1> as f'))
        requirement, = graph.world('App').find(('f',)).template_requirements
        visited = []
        class OldVisitor(ExpressionVisitor):
            def visit_expression(self, expression):
                visited.append(expression.syntax_kind)
                return super().visit_expression(expression)
            def visit_call(self, expression):
                self_outer.fail('concept was dispatched as a runtime call')
        self_outer = self
        requirement.expression.accept(OldVisitor())
        self.assertIn('type_ref', visited)
        self.assertNotIn('comparison', visited)  # Callee condition is visited only explicitly.
        concepts = []
        class NewVisitor(ExpressionVisitor):
            def visit_concept_application(self, expression):
                concepts.append(expression.concept.name)
                return super().visit_concept_application(expression)
        requirement.expression.accept(NewVisitor())
        self.assertEqual(concepts, ['Yes'])


if __name__ == '__main__':
    unittest.main()

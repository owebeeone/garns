"""Declaration adapters share binding and specialization rather than selecting locally."""
import unittest

import test_constant_arguments as fixtures
from pathlib import Path
from garns.parser import parse_text, tree_document
from garns.frontend.resolver import Resolver
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity


class GenericDeclarationTests(unittest.TestCase):
    setUpClass = classmethod(fixtures.ConstantArgumentTests.setUpClass.__func__)
    routes = fixtures.ConstantArgumentTests.routes

    def rejected_by_both(self, source):
        path = Path('generic-errors.garns').resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        report = Resolver({path: document}).run()
        self.assertTrue(report['diagnostics'])
        context = create_components(collect_modules({path: document}))
        self.assertTrue(any(d.severity is Severity.ERROR for d in context.diagnostics))
        return report, context
    def test_type_and_record_specializations_in_both_routes(self):
        for declaration, specialization in (
            ('type Item<type T> = T', 'specialize type Item<Text> = Integer'),
            ('record Item<type T> {value:T}', 'specialize record Item<Text> {value:Integer}'),
            ('intent Item<type T> : T', 'specialize intent Item<Text> : Integer'),
            ('value Item<type T> = T', 'specialize value Item<Text> = Integer'),
        ):
            with self.subTest(declaration=declaration):
                self.routes('module M {public '+declaration+' '+specialization+
                            ' public record Row {item:Item<Text>}} export create M as x')

    def test_parameterized_alias_primary_full_and_partial(self):
        for specialization in ('', 'specialize alias Items<Text> = Text;',
                               'specialize<type T> alias Items<list<T>> = T;'):
            with self.subTest(specialization=specialization):
                self.routes('module M {public alias Items<type T> = list<T>; '+specialization+
                            ' public record Row {item:Items<Text>}} export create M as x')

    def test_module_alias_does_not_allocate_until_created(self):
        self.routes('module Storage<type T> {public type Item=T} '
                    'alias Chosen<type T> = Storage<T>; export create Chosen<Text> as x')

    def test_callable_alias_preserves_callee_kind(self):
        self.routes('module Logic {public predicate Positive(v:Integer)=v>0} '
                    'alias Check = Logic.Positive; module Consumer<policy P> {} '
                    'export create Consumer<Check> as x')

    def test_component_alias_shares_existing_allocation(self):
        _, context = self.routes('module Storage {} export create Storage as original '
                    'alias Existing = original; module Consumer<component C> {} '
                    'export create Consumer<Existing> as consumer')
        components = {item.component.identity for item in context.objects if item.component}
        self.assertEqual(len(components), 2)

    def test_alias_specialization_dependent_target_failure_uses_primary(self):
        resolver, context = self.routes('module M {public alias Choose<type T> = T; '
                    'specialize<type T> alias Choose<list<T>> = T.Missing; '
                    'public record Row {item:Choose<list<Text>>}} export create M as x')
        self.assertTrue(context.candidate_rejections)

    def test_value_alias_specialization_operand_failure_uses_primary(self):
        self.routes('alias Choose<value V:Integer> = V; '
                    'specialize<value V:Integer> alias Choose<V> = V+"_x" '
                    'module Consumer<value N:Integer> {} export create Consumer<Choose<1>> as x')

    def test_dependent_pattern_failure_direct_and_through_alias(self):
        for expression in ('T.Missing', 'Extract<T>'):
            with self.subTest(expression=expression):
                _, context = self.routes(
                    'module M {public alias Extract<type T> = T.Missing; '
                    'public alias Choose<type T,type U> = T; '
                    'specialize<type T> alias Choose<T,'+expression+'> = T; '
                    'public record Row {item:Choose<Text,Integer>}} export create M as x')
                self.assertTrue(context.candidate_rejections)

    def test_dependent_value_pattern_failure_direct_and_through_alias(self):
        for expression in ('V+"_x"', 'Label<V>'):
            with self.subTest(expression=expression):
                self.routes('alias Label<value V:Integer> = V+"_x"; '
                    'alias Choose<value V:Integer,value W:Integer> = V; '
                    'specialize<value V:Integer> alias Choose<V,'+expression+'> = V; '
                    'module Consumer<value N:Integer> {} export create Consumer<Choose<1,2>> as x')

    def test_needed_dependent_candidate_default_rejects_candidate(self):
        _, context = self.routes(
            'module M {public alias Choose<type T> = T; '
            'specialize<type T,type U=T.Missing> alias Choose<list<T>> = U; '
            'public record Row {item:Choose<list<Text>>}} export create M as x')
        self.assertTrue(context.candidate_rejections)

    def test_unused_dependent_default_is_not_evaluated(self):
        self.routes('module M {public alias Choose<type T,type U> = U; '
            'specialize<type T,type U=T.Missing> alias Choose<T,list<U>> = U; '
            'public record Row {item:Choose<Text,list<Integer>>}} export create M as x')

    def test_selected_non_alias_body_failure_is_hard(self):
        self.rejected_by_both('module M {module Box<type T> {public type Result=T.Missing} '
            'public alias Choose<type T,type U> = U; '
            'specialize<type T> alias Choose<T,Box<T>.Result> = T; '
            'public record Row {item:Choose<Integer,Text>}} export create M as x')
        self.rejected_by_both('module M {public type Bad<type T> = T.Missing '
            'public alias Choose<type T,value N:Integer> = N; '
            'specialize<type T,value N:Bad<T>> alias Choose<T,N> = N; '
            'module Consumer<value N:Integer> {} create Consumer<Choose<Text,1>> as actual} '
            'export create M as x')

    def test_no_viable_nested_selection_rejects_outer_candidate(self):
        _, context = self.routes('module M {module Only<type T>; '
            'specialize module Only<Text> {public type Result=Text} '
            'public alias Read<type T> = Only<T>.Result; '
            'public alias Choose<type T,type U> = U; '
            'specialize<type T> alias Choose<T,Read<T>> = T; '
            'public record Row {item:Choose<Integer,Text>}} export create M as x')
        self.assertTrue(context.candidate_rejections)

    def test_ambiguous_nested_selection_is_hard(self):
        self.rejected_by_both('module M {module Only<type A,type B>; '
            'specialize<type T> module Only<T,Text> {public type Result=Text} '
            'specialize<type U> module Only<Text,U> {public type Result=Text} '
            'public alias Read<type T> = Only<T,Text>.Result; '
            'public alias Choose<type T,type U> = U; '
            'specialize<type T> alias Choose<T,Read<T>> = T; '
            'public record Row {item:Choose<Text,Text>}} export create M as x')

    def test_recursive_alias_is_a_hard_error(self):
        self.rejected_by_both('module M {public alias Loop<type T> = Loop<T>; '
            'public record Row {item:Loop<Text>}} export create M as x')

    def test_bad_explicit_value_does_not_reject_candidates(self):
        self.rejected_by_both('module M<value N:Integer> {} '
            'specialize module M<1> {} export create M<"bad"> as x')

    def test_specialization_kind_mismatches_are_hard(self):
        sources = (
            'module M {public alias A<type T> = T; specialize type A<Text> = Integer '
            'public record Row {item:A<Text>}} export create M as x',
            'module M {public record A<type T> {} specialize type A<Text> = Integer '
            'public record Row {item:A<Text>}} export create M as x',
            'module A<type T> {} specialize record A<Text> {} export create A<Text> as x',
            'module A<type T> {} specialize world A<Text> {} export create A<Text> as x',
        )
        for source in sources:
            with self.subTest(source=source):
                self.rejected_by_both(source)

    def test_captured_and_parameterized_members_retain_selected_owner(self):
        _, context = self.routes('module M<type T> {public record Row {id:T} '
            'public record Generic<type U> {id:U} public alias Same=Row; '
            'record Link {first:Row repeated:Row through:Same generic:Generic<T>}} '
            'export create M<Text> as one export create M<Text> as two')
        grouped = {}
        for item in context.objects:
            if item.name in {'first', 'repeated', 'through', 'generic'}:
                grouped.setdefault(item.component.identity, {})[item.name] = context.resolved_types[item.identity].key
        self.assertEqual(len(grouped), 2)
        owners = list(grouped.values())
        for entries in owners:
            self.assertEqual(entries['first'], entries['repeated'])
            self.assertEqual(entries['first'], entries['through'])
        self.assertNotEqual(owners[0]['first'], owners[1]['first'])
        self.assertNotEqual(owners[0]['generic'], owners[1]['generic'])

    def test_literal_only_failure_in_dependent_expression_is_hard(self):
        for declarations in (
            'alias Choose<value V:Integer> = V; '
            'specialize<value V:Integer> alias Choose<V> = V+(1+"x"); ',
            'specialize<value V:Integer> alias Choose<V> = V+(1+"x"); '
            'alias Choose<value V:Integer> = V; ',
        ):
            with self.subTest(declarations=declarations):
                self.rejected_by_both(declarations+'module M<value V:Integer> {} '
                                     'export create M<Choose<1>> as x')

    def test_constant_alias_failure_forwarded_through_dependent_target_is_hard(self):
        self.rejected_by_both('alias Bad<type T> = 1+"x"; '
            'alias Forward<type U> = Bad<U>; alias Choose<type T> = T; '
            'specialize<type T> alias Choose<list<T>> = Forward<T>; '
            'module M {public record Row {item:Choose<list<Text>>}} export create M as x')

    def test_nested_selection_dependence_does_not_escape_its_candidate(self):
        prefix = ('alias Literal<value N:Integer> = N; '
            'specialize alias Literal<1> = "x"; '
            'alias Bad<value P:Integer> = P; alias Choose<value V:Integer> = V; ')
        suffix = 'module M<value N:Integer> {} export create M<Choose<1>> as x'
        self.rejected_by_both(prefix+
            'specialize<value V:Integer> alias Choose<V> = Bad<Literal<1>>; '+suffix)
        self.routes(prefix+
            'specialize<value V:Integer> alias Choose<V> = Bad<Literal<V>>; '+suffix)
        prefix = ('alias Literal<type T> = 1; '
            'specialize<type T> alias Literal<list<T>> = "x"; '
            'alias Bad<value P:Integer> = P; alias Choose<type T> = 1; ')
        suffix = 'module M<value N:Integer> {} export create M<Choose<list<Text>>> as x'
        self.rejected_by_both(prefix+
            'specialize<type T> alias Choose<list<T>> = Bad<Literal<list<Integer>>>; '+suffix)
        self.routes(prefix+
            'specialize<type T> alias Choose<list<T>> = Bad<Literal<list<T>>>; '+suffix)
        self.rejected_by_both('module Known<type T> {} '
            'alias Bad<type T> = Known<Text>.Missing; alias Choose<type T> = T; '
            'specialize<type T> alias Choose<list<T>> = Bad<T>; '
            'module M {public record Row {item:Choose<list<Text>>}} export create M as x')

    def test_needed_candidate_defaults_use_formal_type(self):
        prefix = 'alias Choose<type T> = T; specialize<type T,value W:list<Integer>=[]> '
        suffix = 'alias Choose<list<T>> = T; module M {public record Row {item:Choose<list<Text>>}} export create M as x'
        self.routes(prefix+suffix)
        self.rejected_by_both(prefix.replace('list<Integer>=[]', 'Integer="x"')+suffix)
        self.routes('alias Choose<type T> = T; '
            'specialize<type T,value W:T="x"> alias Choose<list<T>> = T; '
            'module M {public record Row {item:Choose<list<Integer>>}} export create M as x')

    def test_specialized_alias_cycles_are_typed_errors(self):
        self.rejected_by_both('alias Loop<type T> = T; '
            'specialize<type T> alias Loop<list<T>> = Loop<list<T>>; '
            'module M {public record Row {item:Loop<list<Text>>}} export create M as x')
        self.rejected_by_both('alias A<type T> = T; alias B<type T> = T; '
            'specialize<type T> alias A<list<T>> = B<list<T>>; '
            'specialize<type T> alias B<list<T>> = A<list<T>>; '
            'module M {public record Row {item:A<list<Text>>}} export create M as x')
        self.routes('alias A<type T> = T; alias B<type T> = A<T>; '
            'module M {public record Row {item:B<Text>}} export create M as x')
        self.rejected_by_both('alias Grow<type T> = Grow<list<T>>; '
            'module M {public record Row {item:Grow<Text>}} export create M as x')

    def test_no_viable_specialization_exposes_rejection_reason(self):
        report, _ = self.rejected_by_both('module M<type A,type B>; '
            'specialize<type T> module M<T,T.Missing> {} '
            'export create M<Text,Integer> as x export create M<Integer,Text> as y')
        diagnostics = [d for d in report['diagnostics'] if d['code'] == 'E_NO_SPECIALIZATION']
        self.assertTrue(diagnostics)
        self.assertTrue(all('Missing' in d['message'] for d in diagnostics))
        records = report['candidate_rejections']
        self.assertGreaterEqual(len({repr(r['arguments']) for r in records}), 2)

    def test_chained_successful_lookup_preserves_causal_evidence(self):
        for member in ('Inner', 'Chain'):
            primary = 'alias Choose<module T> = T; '
            specialized = 'specialize<module T> alias Choose<T> = T.'+member+'.Missing; '
            for declarations in (primary+specialized, specialized+primary):
                with self.subTest(member=member, declarations=declarations):
                    _, context = self.routes('module Source {public alias Inner=Text; '
                        'public alias Chain=Inner;} '+declarations+
                        'module Consumer<module T> {} export create Consumer<Choose<Source>> as x')
                    self.assertTrue(context.candidate_rejections)
        self.rejected_by_both('module Source {public alias Inner=Text;} alias Choose<module T> = T; '
            'specialize<module T> alias Choose<T> = Source.Inner.Missing; '
            'module Consumer<module T> {} export create Consumer<Choose<Source>> as x')

    def test_general_alias_publication_preserves_non_type_targets(self):
        for kind in ('module', 'profile', 'recipe read'):
            with self.subTest(kind=kind):
                _, context = self.routes('module M {public '+kind+' F<type T> {} '
                    'public alias Chosen=F<Text>; public alias Again=F<Text>;} export create M as x')
                aliases = [item for item in context.objects if item.name in {'Chosen', 'Again'}]
                self.assertEqual(len(aliases), 2)
                targets = [context.resolved_aliases[item.identity] for item in aliases]
                self.assertEqual(targets[0].key, targets[1].key)
                self.assertEqual(targets[0].value.declaration.name, 'F')
                self.assertIn('Text', [binding.argument.value.constructor
                    for binding in targets[0].value.environment.bindings.values()])
                self.assertEqual(len({item.component.identity for item in context.objects}), 1)
                self.assertTrue(all(item.identity not in context.resolved_types for item in aliases))
        self.rejected_by_both('module M {public module F<type T> {} '
            'public record Row {item:F<Text>}} export create M as x')
        self.rejected_by_both('module M {public module F<type T> {} '
            'public type Wrong=F<Text>} export create M as x')

    def test_list_expected_type_dependence_is_retained(self):
        for literal in ('[]', '[1]'):
            with self.subTest(literal=literal):
                prefix = 'alias Choose<type T> = T; specialize<type T,value W:T='+literal+'> '
                suffix = 'alias Choose<list<T>> = T; '
                resolver, context = self.routes(prefix+suffix+
                    'module M {public record Row {item:Choose<list<Integer>>}} export create M as x')
                self.assertTrue(context.candidate_rejections)
                self.assertTrue(resolver.candidate_rejections)
                self.routes(prefix+suffix+
                    'module M {public record Row {item:Choose<list<list<Integer>>>}} export create M as x')
                self.rejected_by_both(prefix.replace('W:T=', 'W:Integer=')+suffix+
                    'module M {public record Row {item:Choose<list<Integer>>}} export create M as x')
        self.routes('alias Choose<value V:Integer> = V; '
            'specialize<value V:Integer> alias Choose<V> = [V,"x"]; '
            'module M<value N:Integer> {} export create M<Choose<1>> as x')
        self.rejected_by_both('alias Choose<type T> = T; '
            'specialize<type T,value W:T=[1,"x"]> alias Choose<list<T>> = T; '
            'module M {public record Row {item:Choose<list<Integer>>}} export create M as x')

    def test_independent_list_references_do_not_become_candidate_fallback(self):
        aliases = 'alias One=1; alias TextValue="x"; '
        primary = 'alias Choose<type T> = T; '
        suffix = 'module M {public record Row {item:Choose<list<Integer>>}} export create M as x'
        for expression in ('[One,"x"]', '[1,TextValue]', '[[],One,"x"]', '[Unknown]', '[[],Unknown]'):
            specialized = 'specialize<type T,value W:T='+expression+'> alias Choose<list<T>> = T; '
            for declarations in (primary+specialized, specialized+primary):
                with self.subTest(expression=expression, declarations=declarations):
                    report, context = self.rejected_by_both(aliases+declarations+suffix)
                    if 'Unknown' in expression:
                        self.assertTrue(any('Unknown' in d['message'] for d in report['diagnostics']))
                        self.assertTrue(any('Unknown' in d.message for d in context.diagnostics
                                            if d.severity is Severity.ERROR))
                    elif expression != '[[],One,"x"]':
                        self.assertTrue(any('constant has wrong result type' in d['message']
                                            for d in report['diagnostics']))
                        self.assertTrue(any('constant has wrong result type' in d.message
                                            for d in context.diagnostics if d.severity is Severity.ERROR))

    def test_list_reference_validation_preserves_contextual_empty_inference(self):
        prefix = 'alias Choose<type T> = T; specialize<type T,value W:T=[[],[]]> alias Choose<list<T>> = T; '
        self.routes(prefix+'module M {public record Row {item:Choose<list<Integer>>}} export create M as x')
        self.routes(prefix+'module M {public record Row {item:Choose<list<list<list<Integer>>>>}} '
                    'export create M as x')

    def test_list_validation_checks_all_siblings_before_candidate_rejection(self):
        primary = 'alias Choose<type T,value V:Integer> = T; '
        suffix = ('module M {public record Row {item:Choose<list<Integer>,1>}} '
                  'export create M as x')
        aliases = 'alias One=1; alias TextValue="x"; '
        # Each ordering must report the independent error, even after a
        # dependent operation or nested list has failed.
        for dependent in ('V+"x"', '(V+"x")'):
            for independent in ('1+"x"', 'Unknown', '1/2', '[One,TextValue]'):
                for elements in (dependent+','+independent, independent+','+dependent):
                    specialized = ('specialize<type T,value V:Integer,value W:T=['+
                                   elements+']> alias Choose<list<T>,V> = T; ')
                    for declarations in (primary+specialized, specialized+primary):
                        with self.subTest(elements=elements, declarations=declarations):
                            self.rejected_by_both(aliases+declarations+suffix)
        for expression in ('[V+"x",One,TextValue]', '[V,One,TextValue]',
                           '[V+"x",1+"x"+V]',
                           '[[V+"x"],[One,TextValue]]', '[[],V+"x",One,TextValue]'):
            specialized = ('specialize<type T,value V:Integer,value W:T='+expression+
                           '> alias Choose<list<T>,V> = T; ')
            with self.subTest(expression=expression):
                self.rejected_by_both(aliases+primary+specialized+suffix)
        for expression in ('[V+"x"]', '[V+"x",1]', '[[],V+"x"]'):
            specialized = ('specialize<type T,value V:Integer,value W:T='+expression+
                           '> alias Choose<list<T>,V> = T; ')
            with self.subTest(control=expression):
                report, context = self.routes(primary+specialized+suffix)
                self.assertTrue(report.candidate_rejections)
                self.assertTrue(context.candidate_rejections)


if __name__ == '__main__':
    unittest.main()

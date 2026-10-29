"""Promoted Gate B concepts: substitution boundaries, identity and effects."""
from pathlib import Path
import unittest
from unittest.mock import patch

from garns.parser import make_parser, parse_text, tree_document
from garns.frontend.resolver import Resolver
from garns.frontend.model import Ref
from garns.frontend.analysis import analyze_resolved
from garns.values import BooleanValue


class ConceptBoundariesTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def documents(self, source):
        path = Path('concept-boundaries.garns').resolve()
        return path, {path: tree_document(parse_text(source, self.parser), source, str(path))}

    def resolve(self, source, *, observer=None, limit=None):
        path, docs = self.documents(source)
        resolver = Resolver(docs)
        resolver.graph_observer = observer
        if limit is not None:
            resolver.concept_expansion.limit = limit
        resolver.run()
        return resolver

    def valid(self, source):
        resolver = self.resolve(source)
        self.assertEqual(resolver.report()['diagnostics'], [])
        return resolver

    def codes(self, source, **kwargs):
        return {d.code for d in self.resolve(source, **kwargs).diagnostics}

    def test_b1_accessibility_and_missing_member_reject_only_dependent_probe(self):
        prefix = ('module A {public type Key=Integer} module Hidden {private type Key=Integer} module Empty {} '
            'module F<module M> {} specialize<module M> module F<M> requires supports(M.Key) {} ')
        resolver = self.valid(prefix+'export create F<A> as x')
        self.assertIsNotNone(next(iter(resolver.components.values())).symbol.family)
        for actual in ('Hidden', 'Empty'):
            with self.subTest(actual=actual):
                resolver = self.valid(prefix+'export create F<'+actual+'> as x')
                self.assertIsNone(next(iter(resolver.components.values())).symbol.family)
                self.assertTrue(any('requirement' in item['reason'] for item in resolver.candidate_rejections))
                self.assertTrue(all(item['line'] > 0 and item['column'] > 0 for item in resolver.candidate_rejections))
        self.assertEqual(self.codes('concept C = supports(Unknown.Key)'), {'E_NAME'})

    def test_b2_b3_substituted_application_kinds_arity_and_entity_alias_parity(self):
        for member in ('Inner', 'Make'):
            for arguments, viable in (('Integer', True), ('Integer,Integer', False)):
                source = ('module A {public module Inner<type T> {} public alias Make<type T> = Inner<T>;} '
                    'module F<module M> {} specialize<module M> module F<M> requires supports(M.'+member+'<'+arguments+'>) {} '
                    'export create F<A> as x')
                with self.subTest(member=member, arguments=arguments):
                    resolver = self.valid(source)
                    selected = next(iter(resolver.components.values()))
                    self.assertEqual(selected.symbol.family is not None, viable)
                    self.assertEqual(len(resolver.components), 1)
        for target in ('Inner', 'Alias'):
            source = ('module Inner<module M> {} alias Alias<module M> = Inner<M>; '
                'module Provider {public type Item=Integer} '
                'module F<module M> {} specialize<module M> module F<M> requires supports('+target+'<M.Item>) {} '
                'export create F<Provider> as x')
            resolver = self.valid(source)
            self.assertIsNone(next(iter(resolver.components.values())).symbol.family)
        self.assertIn('E_ARITY', self.codes('module A<type T> {} concept C = supports(A<Integer,Integer>)'))
        events = []
        source = ('module A {public module Inner<type T> {} public alias Make<type T> = Inner<T>;} '
            'module F<module M> requires supports(M.Inner<Integer>) and supports(M.Make<Integer>) {} '
            'export create F<A> as x')
        resolver = self.resolve(source, observer=lambda *event: events.append(event))
        self.assertEqual(resolver.report()['diagnostics'], [])
        applied = [event[2] for event in events if event[0] == 'condition_reference'
                   and event[2].symbol.name == 'Inner' and event[2].args]
        self.assertGreaterEqual(len(applied), 2)
        self.assertEqual(applied[0].identity(), applied[-1].identity())

    def test_b4_calls_check_types_and_named_signature_bindings(self):
        prefix = ('module A {public predicate Check(x:Integer,y:Text)=true} '
            'module F<module M> {} specialize<module M> module F<M> requires supports(M.Check(')
        suffix = ')) {} export create F<A> as x'
        for arguments, viable in (('y="ok",x=1', True), ('y=1,x="bad"', False), ('wrong=1,y="ok"', False)):
            with self.subTest(arguments=arguments):
                resolver = self.valid(prefix+arguments+suffix)
                self.assertEqual(next(iter(resolver.components.values())).symbol.family is not None, viable)

    def test_needed_callable_signature_errors_precede_dependent_call_rejection(self):
        cases = (
            ('public predicate check(x:Integer,y:Unknown)=true', '"wrong",1'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'x="wrong",y=1'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'y=1,x="wrong"'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'wrong=1'),
            ('public predicate check(x:Integer,y:Unknown)=true', ''),
            ('requires pure function check(x:Integer):Unknown', '"wrong"'),
            ('requires pure function check(x:Integer):Unknown', 'wrong=1'),
            ('requires pure function check(x:Integer):Unknown', ''))
        for declaration, arguments in cases:
            source = ('module P {'+declaration+'} module Consumer<module M> {} '
                'specialize<module M> module Consumer<M> requires supports(M.check('+arguments+')) {} '
                'world App {public create Consumer<P> as c} create App as app build mainBuild {world app}')
            with self.subTest(declaration=declaration, arguments=arguments):
                path, docs = self.documents(source)
                _, report, _ = analyze_resolved(docs, path)
                self.assertEqual({d['code'] for d in report['diagnostics']}, {'E_NAME'})
                self.assertTrue(all('Unknown' in d['message'] for d in report['diagnostics']))
                self.assertTrue(all(d['line'] > 0 and d['column'] > 0 for d in report['diagnostics']))

    def test_signature_dependent_type_failure_does_not_hide_later_independent_error(self):
        for declaration, arguments, expected in (
                ('public predicate check(x:Q.Missing,y:Unknown)=true', '1,1', 'E_NAME'),
                ('public predicate check(y:Unknown,x:Q.Missing)=true', 'y=1,x=1', 'E_NAME'),
                ('requires pure function check(x:Q.Missing):Unknown', '1', 'E_NAME'),
                ('public predicate check(x:Q.Missing,y:Integer)=true', '1,1+"x"', 'E_CONSTANT_OPERAND_TYPE')):
            source = ('module Empty {} module P<module Q> {'+declaration+'} module Consumer<module M> {} '
                'specialize<module M> module Consumer<M> requires supports(M.check('+arguments+')) {} '
                'world App {public create Consumer<P<Empty>> as c} create App as app build mainBuild {world app}')
            with self.subTest(declaration=declaration, arguments=arguments):
                path, docs = self.documents(source)
                _, report, _ = analyze_resolved(docs, path)
                self.assertEqual({d['code'] for d in report['diagnostics']}, {expected})

    def test_valid_signature_mismatch_and_dependent_signature_lookup_still_fall_back(self):
        for provider, arguments in (
                ('module P {public predicate check(x:Integer,y:Text)=true}', '"wrong",1'),
                ('module P {public predicate check(x:Integer,y:Text)=true}', 'y=1,x="wrong"'),
                ('module P {public predicate check(x:Integer)=true}', 'wrong=1'),
                ('module P {public predicate check(x:Integer)=true}', ''),
                ('module Empty {} module Generic<module Q> {public predicate check(x:Q.Missing)=true} alias P=Generic<Empty>;', '1')):
            source = (provider+' module Consumer<module M> {} '
                'specialize<module M> module Consumer<M> requires supports(M.check('+arguments+')) {} '
                'world App {public create Consumer<P> as c} create App as app build mainBuild {world app}')
            with self.subTest(provider=provider, arguments=arguments):
                path, docs = self.documents(source)
                resolver, report, _ = analyze_resolved(docs, path)
                self.assertEqual(report['diagnostics'], [])
                self.assertTrue(resolver.candidate_rejections)
                selected = [component for component in resolver.components.values() if component.symbol.name == 'Consumer']
                self.assertTrue(selected)
                self.assertTrue(all(component.symbol.family is None for component in selected))
        # An unrelated dependent receiver never lends permission to fixed-target arity.
        source = ('module P {public predicate check(x:Integer)=true} module Consumer<module M> {} '
            'specialize<module M> module Consumer<M> requires supports(P.check()) {} '
            'world App {public create Consumer<P> as c} create App as app build mainBuild {world app}')
        path, docs = self.documents(source)
        _, report, _ = analyze_resolved(docs, path)
        self.assertEqual({d['code'] for d in report['diagnostics']}, {'E_CONSTRAINT'})

    def test_b5_independent_bad_definitions_and_alias_constants_stay_hard(self):
        for condition in ('supports(1+"x")', 'supports(Bad)', 'evaluate(Bad == 1)'):
            source = ('alias Bad=1+"x"; module F<type T> {} '
                'specialize<type T> module F<T> requires '+condition+' {} export create F<Integer> as x')
            with self.subTest(condition=condition):
                self.assertIn('E_CONSTANT_OPERAND_TYPE', self.codes(source))
        self.assertIn('E_NAME', self.codes('module F<type T> {} '
            'specialize<type T> module F<T> requires supports(Missing) {} export create F<Integer> as x'))

    def test_b5_template_argument_validation_finishes_independent_siblings(self):
        prefix = 'module Empty {} module F<module M> {} specialize<module M> module F<M> requires '
        for arguments in ('M.Missing,Unknown', 'Unknown,M.Missing'):
            source = 'module Target<type T,type U> {} '+prefix+'supports(Target<'+arguments+'>) {} export create F<Empty> as x'
            with self.subTest(arguments=arguments):
                self.assertIn('E_NAME', self.codes(source))
        source = ('module Target<type T,value V:T = 1+"x"> {} '+prefix+
            'supports(Target<M.Missing>) {} export create F<Empty> as x')
        self.assertIn('E_CONSTANT_OPERAND_TYPE', self.codes(source))
        source = ('module Target<type T> {} '+prefix+
            'supports(Target<M.Missing,Unknown>) {} export create F<Empty> as x')
        self.assertIn('E_NAME', self.codes(source))
        control = ('module Target<type T,type U> {} '+prefix+
            'supports(Target<M.Missing,Integer>) {} export create F<Empty> as x')
        resolver = self.valid(control)
        self.assertIsNone(next(iter(resolver.components.values())).symbol.family)
        # A fixed constructor's arity never becomes dependent merely because
        # one of its authored argument expressions mentions a parameter.
        self.assertIn('E_ARITY', self.codes('module Target<type T> {} '+prefix+
            'supports(Target<M.Missing,Integer>) {} export create F<Empty> as x'))

    def test_deduced_candidate_defaults_validate_independent_later_defaults(self):
        for defaults, expected in (
                ('type X=M.Missing,type U=Unknown', 'E_NAME'),
                ('type U=Unknown,type X=M.Missing', 'E_NAME'),
                ('type X=M.Missing,value V:X=1+"x"', 'E_CONSTANT_OPERAND_TYPE')):
            source = ('module Empty {} module F<module M> {} '
                'specialize<module M,'+defaults+'> module F<M> requires evaluate(true) {} '
                'world App {public create F<Empty> as x} create App as app build mainBuild {world app}')
            with self.subTest(defaults=defaults):
                path, docs = self.documents(source)
                _, report, _ = analyze_resolved(docs, path)
                self.assertIn(expected, {d['code'] for d in report['diagnostics']})
        source = ('module Empty {} module F<module M> {} '
            'specialize<module M,type X=M.Missing,type U=Integer> module F<M> requires evaluate(true) {} '
            'world App {public create F<Empty> as x} create App as app build mainBuild {world app}')
        path, docs = self.documents(source)
        resolver, report, _ = analyze_resolved(docs, path)
        self.assertEqual(report['diagnostics'], [])
        self.assertTrue(resolver.candidate_rejections)

    def test_d1_wrapper_parity_for_needed_hard_boundary_classes(self):
        scenarios = (
            ('alias Bad=1+"x";', 'supports(Bad)', 'E_CONSTANT_OPERAND_TYPE'),
            ('module Inner<type T>; specialize module Inner<Integer> requires evaluate(true) {} '
             'specialize module Inner<Integer> requires evaluate(1 < 2) {}',
             'supports(Inner<T>)', 'E_SPECIALIZATION_AMBIGUOUS'),
            ('module Broken<type T> {public type Item=T.Missing}',
             'supports(Broken<T>)', 'E_MEMBER'))
        for definitions, atomic, expected in scenarios:
            for wrapper in ('direct', 'named', 'alias'):
                condition = atomic if wrapper == 'direct' else 'evaluate('+('Named' if wrapper == 'named' else 'Alias')+'<T>)'
                source = (definitions+' concept Named<type T> = '+atomic+' '
                    'alias Alias<type T> = Named<T>; module F<type T> {} '
                    'specialize<type T> module F<T> requires '+condition+' {} '
                    'world App {public create F<Integer> as x} create App as app build mainBuild {world app}')
                with self.subTest(expected=expected, wrapper=wrapper):
                    path, docs = self.documents(source)
                    _, report, _ = analyze_resolved(docs, path)
                    self.assertIn(expected, {d['code'] for d in report['diagnostics']})

    def test_a8_true_or_skips_rhs_but_needed_bad_declaration_remains_hard(self):
        for rhs in ('evaluate(1+"x" == 0)', 'evaluate(Named<T>)', 'evaluate(Alias<T>)'):
            definitions = ('concept Named<type T> = evaluate(1+"x" == 0) alias Alias<type T> = Named<T>; '
                           if 'Named' in rhs or 'Alias' in rhs else '')
            source = (definitions+' concept C<type T> = evaluate(false) '
                'specialize<type T> concept C<list<T>> = evaluate(true) or '+rhs+' '
                'module F<type T> requires evaluate(C<T>) {} export create F<list<Integer>> as x')
            with self.subTest(rhs=rhs):
                if definitions:
                    self.assertIn('E_CONSTANT_OPERAND_TYPE', self.codes(source))
                else:
                    self.valid(source)
        # The alias is independently needed by an ordinary selected member too;
        # the true-or concept branch cannot hide that member's declaration error.
        source = ('alias Bad<type T> = 1+"x"; concept C<type T> = evaluate(false) '
            'specialize<type T> concept C<list<T>> = evaluate(true) or evaluate(Bad<T> == 0) '
            'module F<type T> requires evaluate(C<T>) {public alias Needed=Bad<T>;} '
            'world App {public create F<list<Integer>> as x} create App as app build mainBuild {world app}')
        path, docs = self.documents(source)
        _, report, _ = analyze_resolved(docs, path)
        self.assertIn('E_CONSTANT_OPERAND_TYPE', {d['code'] for d in report['diagnostics']})

    def test_b6_nested_no_viable_selection_is_local_substitution_failure(self):
        for target in ('Inner', 'Alias'):
            source = ('module Inner<type T>; specialize module Inner<Text> {} '
                'alias Alias<type T> = Inner<T>; module Outer<type T> {} '
                'specialize<type T> module Outer<T> requires supports('+target+'<T>) {} '
                'export create Outer<Integer> as x')
            resolver = self.valid(source)
            self.assertIsNone(next(iter(resolver.components.values())).symbol.family)
            self.assertTrue(resolver.candidate_rejections)

    def test_b7_nested_ambiguity_and_selected_body_are_hard(self):
        ambiguous = ('module Inner<type T>; '
            'specialize module Inner<Integer> requires evaluate(true) {} '
            'specialize module Inner<Integer> requires evaluate(1 < 2) {} '
            'module Outer<type T> {} specialize<type T> module Outer<T> requires supports(Inner<T>) {} '
            'export create Outer<Integer> as x')
        self.assertIn('E_SPECIALIZATION_AMBIGUOUS', self.codes(ambiguous))
        for target in ('Broken', 'Alias'):
            source = ('module Broken<type T> {public type Item=T.Missing} alias Alias<type T> = Broken<T>; '
                'module Outer<type T> {} specialize<type T> module Outer<T> requires supports('+target+'<T>) {} '
                'export create Outer<Integer> as x')
            with self.subTest(target=target):
                self.assertIn('E_MEMBER', self.codes(source))

    def test_b8_cycles_limits_and_unsupported_operations_never_fallback(self):
        sources = (
            ('concept C<value N:Integer> = evaluate(C<N>)', 'E_CONCEPT_CYCLE'),
            ('concept C<value N:Integer> = evaluate(D<N>) concept D<value N:Integer> = evaluate(C<N>)', 'E_CONCEPT_CYCLE'),
            ('concept C<value N:Integer> = evaluate(C<N+1>)', 'E_CONCEPT_LIMIT'),
            ('concept C<value N:Integer> = evaluate(N / 2 == 0)', 'E_CONSTANT_UNSUPPORTED'))
        for definition, code in sources:
            source = definition+' module F<value N:Integer> {} specialize<value N:Integer> module F<N> requires evaluate(C<N>) {} export create F<1> as x'
            with self.subTest(code=code):
                resolver = self.resolve(source, limit=6)
                self.assertIn(code, {d.code for d in resolver.diagnostics})
                self.assertTrue(all(d.line > 0 and d.column > 0 for d in resolver.diagnostics))

    def test_b9_rejected_probes_restore_caches_observers_and_allocations(self):
        source = ('module Valid<type T> {public type Item=T public create Child<T> as child} '
            'module Child<type T> {} module F<type T> {} '
            'specialize<type T> module F<T> requires supports(Valid<T>) and evaluate(false) {} '
            'export create F<Integer> as x')
        events = []
        resolver = self.resolve(source, observer=lambda *event: events.append(event))
        self.assertEqual(resolver.report()['diagnostics'], [])
        valid = next(symbol for symbol in resolver.symbols if symbol.name == 'Valid')
        self.assertFalse(any(key[0][0] == valid.uid and key[0][4] for key in resolver.checked))
        self.assertFalse(any(item['template'] == valid.uid for item in resolver.applications))
        from garns.frontend.specialization import dependent
        self.assertFalse(any(component.symbol.name == 'Valid' or
            component.symbol.name == 'Child' and not dependent(component) for component in resolver.components.values()))
        self.assertTrue(resolver.candidate_rejections)
        self.assertFalse(any(event[0].startswith('condition') and event[1].get('span', {}).get('start', 0) >= source.index('specialize')
                             for event in events))
        self.assertIsNotNone(resolver.graph_observer)
        self.assertEqual(resolver.substitution.speculating, 0)
        self.assertEqual(resolver.substitution.tokens, [])
        from garns.frontend.templates import apply
        from garns.frontend.semantics import check_symbol
        scope = resolver.files[next(iter(resolver.files))]
        ordinary = apply(resolver, Ref(valid), [resolver.builtins.names['Integer']], valid.node, scope, {})
        check_symbol(resolver, ordinary)
        self.assertTrue(any(key[0] == ordinary.identity() for key in resolver.checked))
        self.assertTrue(any(component.symbol.name == 'Child' and not dependent(component)
                            for component in resolver.components.values()))

    def test_losing_alias_candidate_does_not_publish_its_concept_target(self):
        source = ('concept Broad<type T> = evaluate(true) concept Narrow<type T> = evaluate(true) '
            'alias A<type T> = Broad<T>; '
            'specialize<type T> alias A<T> requires evaluate(true) = Broad<T>; '
            'specialize<type T> alias A<list<T>> = Narrow<T>; '
            'module F<type T> requires evaluate(A<T>) {} export create F<list<Integer>> as x')
        events = []
        resolver = self.resolve(source, observer=lambda *event: events.append(event))
        self.assertEqual(resolver.report()['diagnostics'], [])
        from garns.frontend.specialization import dependent
        concrete = [event[2].symbol.name for event in events if event[0] == 'concept_application'
                    and not dependent(event[2]) and event[2].args]
        self.assertIn('Narrow', concrete)
        self.assertNotIn('Broad', concrete)

    def test_d1_inline_named_alias_parity_for_pending_success_and_failure(self):
        prefix = ('concept E<module M> = supports(M.Key) alias Alias<module M> = E<M>; '
            'module A {public type Key=Integer} module Empty {} ')
        for condition in ('supports(M.Key)', 'evaluate(E<M>)', 'evaluate(Alias<M>)'):
            generic = prefix+'module F<module M> requires '+condition+' {} '
            with self.subTest(condition=condition):
                self.assertTrue(self.valid(generic).obligations)
                self.valid(generic+'export create F<A> as x')
                self.assertEqual(self.codes(generic+'export create F<Empty> as x'), {'E_TEMPLATE_REQUIREMENT'})

    def test_d2_d3_concept_primary_full_and_partial_share_selection(self):
        prefix = ('concept C<type T> = evaluate(true) '
            'specialize concept C<Text> = evaluate(false) '
            'specialize<type T> concept C<list<T>> = evaluate(false) '
            'module F<type T> requires evaluate(C<T>) {} ')
        self.valid(prefix+'export create F<Integer> as x')
        for actual in ('Text', 'list<Integer>'):
            with self.subTest(actual=actual):
                self.assertEqual(self.codes(prefix+'export create F<'+actual+'> as x'), {'E_TEMPLATE_REQUIREMENT'})

    def test_d4_captured_defaults_and_concept_composition(self):
        self.valid('module A<type T=Integer> {} module B<module M=A> requires supports(M) {} export create B as x')
        self.valid('concept Positive<value N:Integer> = evaluate(N > 0) '
            'concept Default<value N:Integer=2> = evaluate(Positive<N>) '
            'module Outer<value N:Integer> {public concept Inner<value V:Integer=N> = evaluate(V == N) and evaluate(Default)} '
            'module F<module M> requires evaluate(M.Inner) {} export create F<Outer<3>> as x')

    def test_d5_finite_recursive_concept_specialization_terminates(self):
        self.valid('concept Count<value N:Integer> = evaluate(Count<N-1>) '
            'specialize concept Count<0> = evaluate(true) '
            'module F<value N:Integer> requires evaluate(Count<N>) {} export create F<4> as x')

    def test_d6_same_named_instances_keep_boolean_binding_and_method_receiver_edges(self):
        source = ('concept Enabled<component M> = evaluate(M.enabled) '
            'module Data<type T,public value enabled:Boolean> {signature Contract {function ping():Boolean} requires context worker:Contract} '
            'world App {public create Data<Text,true> as one public create Data<Integer,false> as two '
            'public alias One=Enabled<one>; public alias Two=Enabled<two>; '
            'operation run() {returns {one.worker.ping()}}} '
            'create App as app build mainBuild {world app}')
        path, docs = self.documents(source)
        resolver, report, worlds = analyze_resolved(docs, path)
        self.assertEqual(report['diagnostics'], [])
        world = worlds[0]
        values = [resolver.dereference(resolver.member(world, name, resolver.files[path], world.symbol.node),
                  resolver.files[path], world.symbol.node).symbol.constant for name in ('One', 'Two')]
        self.assertEqual(values, [BooleanValue(True), BooleanValue(False)])
        used = [edge for edge in report['reference_edges'] if edge['target']['role_owner'] and edge.get('signature')]
        self.assertTrue(used)
        self.assertTrue(any(edge['target']['instance'][-1].endswith(':instance:one') for edge in used))
        self.assertFalse(any(edge['target']['instance'][-1].endswith(':instance:two') for edge in used))

    def test_selected_guards_publish_receiver_specific_compiletime_evidence(self):
        source = ('concept Enabled<module M> = evaluate(M.enabled) '
            'module Flags<public value enabled:Boolean> {} '
            'module F<module M> requires evaluate(Enabled<M>) {} '
            'module Pick<module M> {} specialize<module M> module Pick<M> '
            'requires supports(M.enabled) and evaluate(false) {} '
            'export create F<Flags<true>> as yes export create Pick<Flags<false>> as no')
        events = []
        resolver = self.resolve(source, observer=lambda *event: events.append(event))
        self.assertEqual(resolver.report()['diagnostics'], [])
        applications = [event for event in events if event[0] == 'concept_application' and event[2].symbol.name == 'Enabled']
        self.assertTrue(applications)
        self.assertTrue(any(any(value.symbol.name == 'Flags' for value in event[2].env.values()) for event in applications))
        member = [event for event in events if event[0] == 'condition_reference' and event[2].symbol.name == 'enabled']
        self.assertTrue(member)
        concrete = [event for event in member if event[2].env]
        self.assertTrue(concrete)
        self.assertTrue(all(next(iter(event[2].env.values())).symbol.constant == BooleanValue(True) for event in concrete))
        rejected_start = source.index('specialize')
        rejected_end = source.index('export create')
        self.assertFalse(any(rejected_start <= event[1].get('span', {}).get('start', -1) < rejected_end
                             for event in events if event[0] in {'condition_reference', 'concept_application', 'condition'}))
        self.assertTrue(any(event[0] == 'condition' for event in events))

    def test_d7_canonical_concept_identity_and_per_use_provenance(self):
        import garns.frontend.concepts as concepts
        observed = []
        original = concepts.application_value
        def record(r, ref, scope, node, **kwargs):
            if ref.symbol.name == 'C' and ref.args and all(argument.symbol.constant is not None for argument in ref.args):
                observed.append((ref.identity(), tuple(argument.provenance for argument in ref.args)))
            return original(r, ref, scope, node, **kwargs)
        with patch.object(concepts, 'application_value', side_effect=record):
            self.valid('concept C<value N:Integer> = evaluate(N == 2) '
                'module F<value B:Boolean> {} export create F<C<2>> as one export create F<C<1+1>> as two')
        self.assertGreaterEqual(len(observed), 2)
        self.assertEqual(observed[0][0], observed[-1][0])
        self.assertNotEqual(observed[0][1], observed[-1][1])
        self.assertTrue(all(provenance for _, groups in observed for provenance in groups))


if __name__ == '__main__':
    unittest.main()

"""Candidate concept integration and speculative signature boundaries."""
import unittest
import test_concepts_candidate as fixtures


class CandidateConceptBoundaryTests(unittest.TestCase):
    setUpClass = classmethod(fixtures.CandidateConceptTests.setUpClass.__func__)
    create = fixtures.CandidateConceptTests.create
    errors = fixtures.CandidateConceptTests.errors

    def test_static_predicate_calls_validate_signature_without_body(self):
        for actuals, succeeds in (('1,"x"', True), ('y="x",x=1', True),
                                  ('"x",1', False), ('x=1,z="x"', False),
                                  ('x=1,x=2', False), ('x=1', False), ('1,x=2', False)):
            with self.subTest(actuals=actuals):
                result = self.create('module P {public predicate check(x:Integer,y:Text)=Unknown} '
                    'module F<module M> requires supports(M.check('+actuals+')) {} create F<P> as x')
                self.assertEqual(not self.errors(result), succeeds, self.errors(result))

    def test_static_declared_function_call_and_runtime_member(self):
        for operand in ('M.f(1)', 'M.flag', 'not M.flag', 'M.f(1) and M.flag', 'M.S.f(1)'):
            result = self.create('module P {requires pure function f(x:Integer):Boolean '
                'requires value flag:Boolean public signature S {function f(x:Integer):Boolean}} '
                'module F<module M> requires supports('+operand+') {} '
                'create F<P> as x')
            self.assertEqual(self.errors(result), [])
        result = self.create('module P {requires pure function f(x:Integer):Boolean} '
            'module F<module M> requires evaluate(M.f(1)) {} create F<P> as x')
        self.assertTrue(self.errors(result))

    def test_dependent_wrong_signature_rejects_candidate(self):
        result = self.create('module P {public predicate check(x:Integer)=Unknown} '
            'module F<module M> {record Fallback {id:Integer}} specialize<module M> module F<M> '
            'requires supports(M.check("x")) {} create F<P> as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def test_call_independent_invalid_argument_stays_hard(self):
        result = self.create('module P {public predicate check(x:Integer)=true} '
            'module F<module M> {} specialize<module M> module F<M> '
            'requires supports(M.check(1+"x")) {} create F<P> as x')
        self.assertTrue(self.errors(result))
        self.assertFalse(result.candidate_rejections)

    def test_selected_schema_body_failure_and_nested_ambiguity_are_hard(self):
        for definitions, operand, expected in (
                ('module Target<type T> {record Bad {field:Unknown}}', 'Target<T>', 'Unknown'),
                ('module Target<type T> {} specialize module Target<Text> requires evaluate(true) {} '
                 'specialize module Target<Text> requires evaluate(1 > 0) {}', 'Target<T>', 'ambiguous')):
            with self.subTest(expected=expected):
                result = self.create(definitions+' module F<type T> {} specialize<type T> module F<T> '
                    'requires supports('+operand+') {} create F<Text> as x')
                self.assertTrue(any(expected in message for message in self.errors(result)), self.errors(result))
                self.assertFalse(result.candidate_rejections)

    def test_dependent_no_body_application_and_alias_preserve_fallback(self):
        for operand in ('Target<T>', 'Via<T>'):
            result = self.create('module Target<type T>; alias Via<type T> = Target<T>; '
                'module F<type T> {record Fallback {id:Integer}} '
                'specialize<type T> module F<T> requires supports('+operand+') {} create F<Text> as x')
            self.assertEqual(self.errors(result), [])
            self.assertTrue(result.candidate_rejections)
            self.assertIn('Fallback', [item.name for item in result.objects])

    def test_probes_do_not_allocate_components_or_leak_nested_rejections(self):
        from unittest.mock import patch
        from garns.frontend.module_structures import Component
        from garns.frontend.module_creation import ComponentCreationPass
        from garns.frontend.module_collector import collect_modules
        from garns import tree_document, parse_text
        from pathlib import Path
        source = ('module Target<type T> {} specialize<type T> module Target<T> requires evaluate(false) {} '
            'module F<type T> requires supports(Target<T>) {} create F<Text> as x')
        path = Path('candidate-isolation.garns').resolve()
        documents = {path: tree_document(parse_text(source, self.parser), source, str(path))}
        creation = ComponentCreationPass(collect_modules(documents))
        from garns.frontend.instantiation_context import InstantiationContext
        original = InstantiationContext.create
        calls = []
        def allocating(context, name, definition, origin, parent=None):
            calls.append(name)
            return original(context, name, definition, origin, parent)
        with patch.object(InstantiationContext, 'create', allocating):
            result = creation.run()
        self.assertEqual(self.errors(result), [])
        self.assertEqual(calls, ['x'])
        self.assertFalse(result.candidate_rejections)
        self.assertEqual(creation.binder.probes.stack, [])
        self.assertEqual(creation.binder.probes.context.tokens, [])
        self.assertEqual(creation.binder.probes.context.frames, [])
        self.assertEqual(creation.binder.probes.context.speculating, 0)
        self.assertEqual(creation.binder.alias_expansion.active, set())

    def test_concept_partial_selection_defaults_and_unchanged_false(self):
        for actual, succeeds in (('Integer', True), ('Text', False), ('list<Integer>', True), ('list<Text>', False)):
            result = self.create('concept C<type T=Integer> = evaluate(true) '
                'specialize concept C<Text> = evaluate(false) '
                'specialize<type U> concept C<list<U>> = evaluate(C<U>) '
                'module F<type T> requires evaluate(C<T>) {} create F<'+actual+'> as x')
            self.assertEqual(not self.errors(result), succeeds, self.errors(result))

    def test_changing_argument_concept_recursion_is_bounded(self):
        result = self.create('concept C<value N:Integer> = evaluate(C<N+1>) '
            'module F<value N:Integer> requires evaluate(C<N>) {} create F<0> as x')
        self.assertTrue(any('depth' in message for message in self.errors(result)), self.errors(result))
        self.assertFalse(result.candidate_rejections)

    def test_receiver_captures_and_canonical_alias_identity(self):
        from garns.values import BooleanValue
        result = self.create('module Box<value N:Integer> {} '
            'module Outer<value N:Integer> {public concept Positive = evaluate(N>0) '
            'public alias result=Positive; public alias A=Box<1+1>; public alias B=Box<2>;} '
            'create Outer<1> as positive create Outer<-1> as negative')
        self.assertEqual(self.errors(result), [])
        by_component = {}
        for item in result.objects:
            if item.name in {'result', 'A', 'B'}:
                by_component.setdefault(item.component.identity, {})[item.name] = result.resolved_aliases[item.identity]
        self.assertEqual(len(by_component), 2)
        flags = set()
        for aliases in by_component.values():
            self.assertEqual(aliases['A'].value.key, aliases['B'].value.key)
            flags.add(aliases['result'].value)
        self.assertEqual(flags, {BooleanValue(True), BooleanValue(False)})

    def test_guarded_duplicate_definitions_rejected_without_family_use(self):
        for definitions in (
            'module F<type T> {} specialize module F<Text> requires evaluate(true) {} '
            'specialize module F<Text> requires evaluate(true) {}',
            'concept F<type T> = evaluate(true) '
            'specialize<type T> concept F<list<T>> requires evaluate(true) = evaluate(true) '
            'specialize<type U> concept F<list<U>> requires evaluate(true) = evaluate(false)'):
            result = self.create(definitions+' module Unrelated {} create Unrelated as x')
            self.assertTrue(any('duplicate equivalent' in message for message in self.errors(result)), self.errors(result))

    def test_dependent_application_kind_and_arity_reject_without_allocation(self):
        for operand in ('Target<M>', 'list<M>'):
            with self.subTest(operand=operand):
                result = self.create('module P {} module Target<type T> {} '
                    'alias Via<type T> = Target<T>; '
                    'module F<module M> {record Fallback {id:Integer}} '
                    'specialize<module M> module F<M> requires supports('+operand+') {} create F<P> as x')
                self.assertEqual(self.errors(result), [])
                self.assertTrue(result.candidate_rejections)
                self.assertIn('Fallback', [item.name for item in result.objects])
                self.assertEqual(len({item.component.identity for item in result.objects}), 1)

    def test_accessibility_and_short_circuit_guarded_member_use(self):
        for declaration, selected in (('public type Key=Integer', True), ('private type Key=Integer', False), ('', False)):
            result = self.create('module P {'+declaration+'} module F<module M> {record Fallback {id:Integer}} '
                'specialize<module M> module F<M> requires supports(M.Key) and evaluate(true) '
                '{record Selected {id:Integer}} create F<P> as x')
            self.assertEqual(self.errors(result), [])
            self.assertEqual(any(item.name == 'Selected' for item in result.objects), selected)
            if not selected:
                self.assertTrue(result.candidate_rejections)
                self.assertGreater(result.candidate_rejections[0].failure_origin.site.line, 0)
        result = self.create('module P {} module F<module M> {record Fallback {id:Integer}} '
            'specialize<module M> module F<M> requires supports(M.Missing) and evaluate(M.Missing) {} '
            'create F<P> as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        result = self.create('module F<type T> requires evaluate(true) or supports(Unknown) {} create F<Text> as x')
        self.assertEqual(self.errors(result), [])

    def test_pending_capture_is_rechecked_after_concrete_binding(self):
        from pathlib import Path
        from garns import parse_text, tree_document
        from garns.frontend.module_collector import collect_modules
        from garns.frontend.creation_binding import CreationBinder
        from garns.frontend.creation_arguments import ArgumentTag, TypeValue, CreationFailure
        from garns.frontend.module_kinds import ParameterKind
        from garns.frontend.module_structures import ArgumentBinding, BindingEnvironment, TemplateArgument
        source = ('module Provider {public type Key=Integer} module Missing {} '
            'module Outer<module M> {public module Inner requires supports(M.Key) {}}')
        path = Path('candidate-pending.garns').resolve()
        collection = collect_modules({path: tree_document(parse_text(source, self.parser), source, str(path))})
        scope = collection.files[path].scope
        outer = scope.lookup('Outer').primary
        inner = outer.member_scope.lookup('Inner')
        formal = outer.parameters[0]
        binder = CreationBinder(collection, lambda *args, **kwargs: self.fail('unexpected creation'),
            lambda component: self.fail('unexpected frame'), lambda *args: None, [])
        def environment(argument):
            return BindingEnvironment({formal.symbol_id: ArgumentBinding(formal, argument, formal.origin)})
        pending = TemplateArgument((ArgumentTag.PATTERN, formal.symbol_id),
            TypeValue((ArgumentTag.PATTERN, formal.symbol_id), pattern_kind=ParameterKind.MODULE))
        bound = binder.bind(inner, (), scope, environment(pending), inner.origin)
        self.assertTrue(binder.argument_dependent(bound.environment.lookup(formal).argument))
        provider = scope.lookup('Provider')
        concrete = TemplateArgument((ArgumentTag.MODULE, provider.symbol_id), provider)
        bound = binder.bind(inner, (), scope, environment(concrete), inner.origin)
        self.assertFalse(binder.argument_dependent(bound.environment.lookup(formal).argument))
        missing = scope.lookup('Missing')
        with self.assertRaises(CreationFailure):
            binder.bind(inner, (), scope, environment(TemplateArgument(
                (ArgumentTag.MODULE, missing.symbol_id), missing)), inner.origin)
        self.assertEqual(binder.probes.context.tokens, [])
        self.assertEqual(binder.probes.context.frames, [])

    def test_nontemplate_guarded_member_reference_uses_common_admission(self):
        tails = {'type': '=Integer', 'intent': ':Integer', 'record': '{id:Integer}',
                 'trait': '{id:Integer}', 'value': '=Integer', 'alias': '=Integer;',
                 'concept': '=evaluate(true)'}
        for kind, tail in tails.items():
            for truth in ('true', 'false'):
                with self.subTest(kind=kind, truth=truth):
                    result = self.create('module M {public '+kind+' Item requires evaluate('+truth+') '+tail+
                        ' public alias Selected=Item;} create M as x')
                    self.assertEqual(not self.errors(result), truth == 'true', self.errors(result))

    def test_callable_entity_alias_preserves_signature_and_failure_classification(self):
        for supplied, succeeds in (('1', True), ('"x"', False)):
            result = self.create('module P {public predicate check(x:Integer)=Unknown} '
                'alias Forward<module M> = M.check; '
                'module F<module M> requires supports((Forward<M>)('+supplied+')) {} create F<P> as x')
            self.assertEqual(not self.errors(result), succeeds, self.errors(result))

    def test_arity_failure_depends_on_receiver_signature_not_argument_contents(self):
        for operand in ('Target<M,M>', 'list<M,M>', 'Via<M,M>'):
            result = self.create('module P {} module Target<type T> {} alias Via<type T> = Target<T>; '
                'module F<module M> {} specialize<module M> module F<M> requires supports('+operand+') {} '
                'create F<P> as x')
            self.assertTrue(self.errors(result))
            self.assertFalse(result.candidate_rejections)
        for operand in ('M.Store<Text,Text>', 'M.Store'):
            result = self.create('module P {public module Store<type T> {}} '
                'module F<module M> {record Fallback {id:Integer}} specialize<module M> module F<M> '
                'requires supports('+operand+') {} create F<P> as x')
            # A bare definition is an entity reference, not a missing-argument application.
            self.assertEqual(self.errors(result), [])
            if '<' in operand:
                self.assertTrue(result.candidate_rejections)

    def test_application_arguments_finish_independent_validation_after_rejection(self):
        for arguments in ('M.Missing,Unknown', 'Unknown,M.Missing',
                          'M.Missing,Text,Unknown', 'Text,M.Missing,Unknown'):
            with self.subTest(arguments=arguments):
                result = self.create('module P {} module Target<type T,type U> {} '
                    'module F<module M> {} specialize<module M> module F<M> '
                    'requires supports(Target<'+arguments+'>) {} create F<P> as x')
                self.assertTrue(any('Unknown' in message for message in self.errors(result)), self.errors(result))
                self.assertFalse(result.candidate_rejections)
        result = self.create('module P {} module Target<type T,type U=Unknown> {} '
            'module F<module M> {} specialize<module M> module F<M> '
            'requires supports(Target<M.Missing>) {} create F<P> as x')
        self.assertTrue(any('Unknown' in message for message in self.errors(result)), self.errors(result))
        self.assertFalse(result.candidate_rejections)

    def test_builtin_formation_uses_shared_sibling_validation(self):
        for operand in ('list<M.Missing,Unknown>', 'object<M,1>', 'object<1,M>'):
            result = self.create('module P {} module F<module M> {} specialize<module M> module F<M> '
                'requires supports('+operand+') {} create F<P> as x')
            self.assertTrue(self.errors(result))
            self.assertFalse(result.candidate_rejections)
            if 'Unknown' in operand:
                self.assertTrue(any('Unknown' in message for message in self.errors(result)), self.errors(result))

    def test_recovered_formal_keeps_later_expected_type_validation_hard(self):
        result = self.create('module P {} module Target<type T,value V:T> {} '
            'module F<module M> {} specialize<module M> module F<M> '
            'requires supports(Target<M.Missing,1+"x">) {} create F<P> as x')
        self.assertTrue(self.errors(result))
        self.assertFalse(result.candidate_rejections)

    def test_specialization_defaults_finish_independent_validation(self):
        for suffix, hard in (('type B=Unknown', True), ('type B=Text', False)):
            result = self.create('module P {} module F<module M> {record Fallback {id:Integer}} '
                'specialize<module X,type A=X.Missing,'+suffix+'> module F<X> {} create F<P> as x')
            self.assertEqual(bool(self.errors(result)), hard, self.errors(result))
            if hard:
                self.assertTrue(any('Unknown' in message for message in self.errors(result)))
                self.assertFalse(result.candidate_rejections)
            else:
                self.assertTrue(result.candidate_rejections)
                self.assertIn('Fallback', [item.name for item in result.objects])

    def test_direct_named_and_alias_wrappers_preserve_hard_failures(self):
        cases = (
            ('module Target<type T> {record Bad {id:Unknown}}', 'supports(Target<T>)', 'Unknown'),
            ('module Target<type T> {} specialize module Target<Text> requires evaluate(true) {} '
             'specialize module Target<Text> requires evaluate(1>0) {}', 'supports(Target<T>)', 'ambiguous'),
            ('alias Bad=(1+"x");', 'evaluate(Bad)', 'expected'))
        for definitions, direct, expected in cases:
            for form in ('direct', 'named', 'alias'):
                with self.subTest(expected=expected, form=form):
                    named = 'concept Check<type T> = '+direct+' alias Wrapped<type T> = Check<T>; '
                    condition = direct if form == 'direct' else 'evaluate('+('Check' if form == 'named' else 'Wrapped')+'<T>)'
                    result = self.create(definitions+' '+named+' module F<type T> {} '
                        'specialize<type T> module F<T> requires '+condition+' {} create F<Text> as x')
                    self.assertTrue(self.errors(result))
                    self.assertTrue(any(expected in message for message in self.errors(result)), self.errors(result))
                    self.assertFalse(result.candidate_rejections)

    def test_indirect_concept_cycle_stays_hard(self):
        result = self.create('concept First<type T> = evaluate(Second<T>) '
            'concept Second<type T> = evaluate(First<T>) module F<type T> {} '
            'specialize<type T> module F<T> requires evaluate(First<T>) {} create F<Text> as x')
        self.assertTrue(any('circular' in message for message in self.errors(result)), self.errors(result))
        self.assertFalse(result.candidate_rejections)

    def test_rejected_outer_probe_does_not_publish_inner_application_references(self):
        from pathlib import Path
        from garns import parse_text, tree_document
        from garns.frontend.module_collector import collect_modules
        from garns.frontend.module_creation import ComponentCreationPass
        source = ('module Root {public module Target<type T> {public type Item=T} '
            'public module F<type T> {} specialize<type T> module F<T> '
            'requires supports(Target<T>) and evaluate(false) {} '
            'public alias Later=Target<Text>; create F<Text> as f} create Root as root')
        path = Path('candidate-rejected-reference.garns').resolve()
        creation = ComponentCreationPass(collect_modules({path: tree_document(
            parse_text(source, self.parser), source, str(path))}))
        events = []
        publish = creation.binder.probes.publish_reference
        def observe(symbol, frame, origin):
            events.append((symbol.name, origin))
            return publish(symbol, frame, origin)
        creation.binder.probes.publish_reference = observe
        result = creation.run()
        self.assertEqual(self.errors(result), [])
        self.assertEqual(sum(name == 'Target' for name, origin in events), 1)
        self.assertEqual(len(result.candidate_rejections), 1)
        later = next(item for item in result.objects if item.name == 'Later')
        resolved = result.resolved_aliases[later.identity].value
        self.assertEqual(resolved.declaration.name, 'Target')
        self.assertEqual(resolved.selected_body.name, 'Target')
        self.assertEqual(len({item.component.identity for item in result.objects}), 2)
        self.assertEqual(creation.binder.probes.context.frames, [])
        self.assertEqual(creation.binder.probes.context.tokens, [])

    def test_repeated_concept_application_identity_keeps_use_origins(self):
        from unittest.mock import patch
        from garns.frontend.creation_binding import CreationBinder
        from garns.frontend.module_kinds import MemberKind
        original = CreationBinder.bind
        applications = []
        def observe(binder, *args, **kwargs):
            bound = original(binder, *args, **kwargs)
            if getattr(bound.declaration, 'declaration_kind', None) is MemberKind.CONCEPT:
                applications.append((bound.key, args[4].site))
            return bound
        with patch.object(CreationBinder, 'bind', observe):
            result = self.create('concept C<value N:Integer> = evaluate(N>0) '
                'module M {public alias A=C<2>;\n public alias B=C<1+1>;} create M as x')
        self.assertEqual(self.errors(result), [])
        self.assertEqual(len(applications), 2)
        self.assertEqual(applications[0][0], applications[1][0])
        self.assertNotEqual(applications[0][1], applications[1][1])

    def test_true_or_skips_wrapper_but_does_not_hide_needed_invalid_alias(self):
        from unittest.mock import patch
        from garns.frontend.creation_binding import CreationBinder
        from garns.frontend.module_kinds import MemberKind
        original = CreationBinder.bind
        expanded = []
        def observe(binder, *args, **kwargs):
            bound = original(binder, *args, **kwargs)
            if getattr(bound.declaration, 'declaration_kind', None) is MemberKind.CONCEPT:
                expanded.append(bound.key)
            return bound
        for right in ('evaluate(Bad)', 'evaluate(Broken<T>)', 'evaluate(Via<T>)'):
            with self.subTest(right=right), patch.object(CreationBinder, 'bind', observe):
                result = self.create('module Root {public alias Bad=(1+"x"); '
                    'public concept Broken<type T> = evaluate(Bad) public alias Via<type T> = Broken<T>; '
                    'module F<type T> requires evaluate(true) or '+right+' {} create F<Text> as f} '
                    'create Root as root')
                self.assertTrue(any('expected' in message for message in self.errors(result)), self.errors(result))
        self.assertEqual(expanded, [])

    def test_specialization_patterns_do_not_hide_independent_errors(self):
        for tail, hard in (('X.Missing,Unknown', True), ('Unknown,X.Missing', True),
                           ('X.Missing,Text', False)):
            result = self.create('module P {} module F<module M,type A,type B> {record Fallback {id:Integer}} '
                'specialize<module X> module F<X,'+tail+'> {} create F<P,Text,Text> as x')
            self.assertEqual(bool(self.errors(result)), hard, self.errors(result))
            if hard:
                self.assertTrue(any('Unknown' in message for message in self.errors(result)), self.errors(result))
                self.assertFalse(result.candidate_rejections)
            else:
                self.assertTrue(result.candidate_rejections)
                self.assertIn('Fallback', [item.name for item in result.objects])

    def test_closed_full_duplicates_use_canonical_argument_identity(self):
        for definitions in (
            'module F<value N:Integer> {} '
            'specialize module F<1+1> requires evaluate(true) {} '
            'specialize module F<2> requires evaluate(true) {}',
            'alias Same=Text; module F<type T> {} '
            'specialize module F<Same> requires evaluate(true) {} '
            'specialize module F<Text> requires evaluate(true) {}'):
            result = self.create(definitions+' module Unrelated {} create Unrelated as x')
            self.assertTrue(any('duplicate equivalent' in message for message in self.errors(result)), self.errors(result))

    def test_canonical_matching_patterns_with_distinct_guards_remain_eligible(self):
        result = self.create('module F<value N:Integer> {} '
            'specialize module F<1+1> requires evaluate(true) {} '
            'specialize module F<2> requires evaluate(false) {} create F<2> as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)

    def test_registration_forms_closed_actuals_without_target_selection_or_effects(self):
        from unittest.mock import patch
        from pathlib import Path
        from garns import parse_text, tree_document
        from garns.frontend.module_collector import collect_modules
        from garns.frontend.module_creation import ComponentCreationPass
        from garns.frontend.creation_binding import CreationBinder
        source = ('alias Same=(1+1); module F<value N:Integer> requires evaluate(false) {} '
            'specialize module F<Same> requires evaluate(true) {} module Unrelated {} create Unrelated as x')
        path = Path('candidate-registration.garns').resolve()
        creation = ComponentCreationPass(collect_modules({path: tree_document(
            parse_text(source, self.parser), source, str(path))}))
        selected, published = [], []
        original = CreationBinder.select
        def select(binder, target, *args, **kwargs):
            selected.append(target.name)
            return original(binder, target, *args, **kwargs)
        creation.binder.probes.publish_reference = lambda symbol, frame, origin: published.append(symbol.name)
        with patch.object(CreationBinder, 'select', select):
            result = creation.run()
        self.assertEqual(self.errors(result), [])
        self.assertNotIn('F', selected)
        self.assertNotIn('Same', published)
        self.assertFalse(creation.binder.argument_causes)
        self.assertFalse(result.candidate_rejections)
        self.assertEqual(len({item.component.identity for item in result.objects}), 1)

    def test_registration_defers_component_dependent_full_pattern_identity(self):
        result = self.create('module Provider<public type Item> {} module Choose<type T> {} '
            'alias Later=future; specialize module Choose<Later.Item> requires evaluate(true) {} '
            'create Choose<Text> as chosen create Provider<Text> as future')
        self.assertTrue(any('cannot create components' in message for message in self.errors(result)), self.errors(result))
        self.assertEqual(len({item.component.identity for item in result.objects}), 1)
        self.assertEqual(result.objects[0].name, 'future')

    def test_needed_complete_callable_signature_stays_hard_before_call_mismatch(self):
        for signature, arguments in (
            ('public predicate check(x:Integer,y:Unknown)=true', '"x",1'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'y=1,x="x"'),
            ('public predicate check(x:Integer,y:Unknown)=true', 'wrong=1,x="x"'),
            ('public predicate check(x:Integer,y:Unknown)=true', ''),
            ('public predicate check(x:Integer,y:Unknown)=true', '"x",1,2'),
            ('requires pure function check(x:Integer):Unknown', '"x"'),
            ('requires pure function check(x:Integer):Unknown', 'wrong="x"'),
            ('requires pure function check(x:Integer):Unknown', '')):
            with self.subTest(signature=signature, arguments=arguments):
                source = ('module P {'+signature+'} module F<module M> {} '
                    'specialize<module M> module F<M> requires supports(M.check('+arguments+')) {} '
                    'create F<P> as x')
                fixtures.CandidateConceptTests.assert_hard_in_both_routes(self, source)
                result = self.create(source)
                self.assertTrue(any('Unknown' in message for message in self.errors(result)), self.errors(result))
                self.assertFalse(result.candidate_rejections)

    def test_valid_callable_signature_wrong_argument_still_falls_back(self):
        for signature, arguments in (
                ('public predicate check(x:Integer,y:Integer)=true', '"x",1'),
                ('public predicate check(x:Integer,y:Integer)=true', 'y=1,x="x"'),
                ('requires pure function check(x:Integer):Boolean', '"x"')):
            source = ('module P {'+signature+'} module F<module M> {record Fallback {id:Integer}} '
                'specialize<module M> module F<M> requires supports(M.check('+arguments+')) {} create F<P> as x')
            import test_concepts_acceptance as acceptance
            _, result = acceptance.ConceptsAcceptanceTests.routes(self, source)
            self.assertEqual(self.errors(result), [])
            self.assertTrue(result.candidate_rejections)
            self.assertIn('Fallback', [item.name for item in result.objects])

    def test_signature_type_formation_checks_independent_later_types(self):
        for signature in ('public predicate check(x:R.Missing,y:Unknown)=true',
                          'requires pure function check(x:R.Missing):Unknown'):
            result = self.create('module P {} module Provider<module R> {'+signature+'} '
                'module F<module M> {} specialize<module M> module F<M> '
                'requires supports(M.check("x",1)) {} create F<Provider<P>> as x')
            self.assertTrue(any('Unknown' in message for message in self.errors(result)), self.errors(result))
            self.assertFalse(result.candidate_rejections)
        result = self.create('module P {} module Provider<module R> {'
            'public predicate check(x:R.Missing)=true} module F<module M> {record Fallback {id:Integer}} '
            'specialize<module M> module F<M> requires supports(M.check(1)) {} create F<Provider<P>> as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def test_receiver_evidence_does_not_soften_independent_signature_type(self):
        source = ('module Known {} module P {public predicate check(x:Known.Missing)=true} '
            'module F<module M> {} specialize<module M> module F<M> '
            'requires supports(M.check("x")) {} create F<P> as x')
        fixtures.CandidateConceptTests.assert_hard_in_both_routes(self, source)
        result = self.create(source)
        self.assertTrue(any('Missing' in message for message in self.errors(result)), self.errors(result))
        self.assertFalse(result.candidate_rejections)

"""Specialization and family-argument tests use generic programs, not corpus answer dispatch."""
import unittest

from garns.frontend.substitution_context import ExpansionGuard
import test_frontend as fixtures

syntax = fixtures.syntax


class SpecializationTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    @classmethod
    def setUpClass(cls):
        cls.parser = syntax.make_parser()

    def test_full_partial_and_primary(self):
        source = ('module Tags {public record PG{} public record Mongo{}} module F[type T,type B] {public type Result=Boolean} specialize[type V] module F[V,Tags.PG] {public type Result=V} specialize module F[Text,Tags.PG] {public type Result=Integer} create F[Text,Tags.PG] as exact create F[Integer,Tags.PG] as partial create F[Text,Tags.Mongo] as primary')
        _, report = self.accepted(source)
        selected = {entry['selected'] for entry in report['selection_trace']}
        self.assertEqual(len(selected), 3)

    def test_declaration_only_no_match(self):
        self.rejected('module F[type T]; specialize module F[Text] {} create F[Integer] as wrong', 'E_NO_SPECIALIZATION')
        self.accepted('module F[type T]; specialize module F[Text] {} create F[Text] as ok')

    def test_ambiguity_and_explicit_full_disambiguation(self):
        common = ('module Tags {public record PG{}} module F[type T,type B]; specialize[type V] module F[V,Tags.PG] {} specialize[type B] module F[Text,B] {} ')
        self.rejected(common+'create F[Text,Tags.PG] as bad', 'E_SPECIALIZATION_AMBIGUOUS')
        self.accepted(common+'specialize module F[Text,Tags.PG] {} create F[Text,Tags.PG] as good')

    def test_nested_and_repeated_patterns(self):
        common = ('module F[type A,type B]; specialize[type T] module F[list[T],T] {public type Result=T} ')
        self.accepted(common+'create F[list[Text],Text] as a')
        self.rejected(common+'create F[list[Text],Integer] as bad', 'E_NO_SPECIALIZATION')

    def test_qualified_owner_arguments_are_part_of_pattern(self):
        common = ('module Box[type T] {public record Item {value:T}} module F[type T]; ')
        self.rejected(common+'specialize module F[Box[Text].Item] {} create F[Box[Integer].Item] as bad', 'E_NO_SPECIALIZATION')
        self.accepted(common+'specialize[type V] module F[Box[V].Item] {} create F[Box[Integer].Item] as good')

    def test_bad_patterns_and_duplicate_alpha_equivalent(self):
        self.rejected('module F[type T]; specialize[type Unused] module F[Text] {}',
                      'E_UNBOUND_SPECIALIZATION_PARAMETER')
        self.rejected('module F[type T]; specialize module F[Text,Integer] {}',
                      'E_SPECIALIZATION_ARITY')
        self.rejected('module F[type T]; specialize[target X] module F[X] {}',
                      'E_SPECIALIZATION_KIND')
        self.rejected('module F[type T]; specialize[type X] module F[list[X]] {} specialize[type Y] module F[list[Y]] {}', 'E_DUPLICATE_SPECIALIZATION')

    def test_imported_alias_retains_family_identity(self):
        _, report = self.accepted({
            'a.garns': 'export module F[type T]; specialize module F[Text] {public type R=Text}',
            'b.garns': 'import "a.garns" as p select {export F as Renamed}',
            'c.garns': 'import "b.garns" as q select {Renamed} create Renamed[Text] as x'})
        self.assertEqual(len({t['family'] for t in report['selection_trace']}), 1)
        self.rejected({'a.garns': 'export module F[type T];',
                       'b.garns': 'import "a.garns" as p specialize module p.F[Text] {}'},
                      'E_SPECIALIZATION_OWNER')

    def test_family_accepts_instantiates_and_forwards(self):
        _, report = self.accepted(
            'module F[type T] {public type Value=T} module Consumer[module Maker[type V]] {create Maker[Text] as chosen} module Forward[module Family[type X]] {create Consumer[Family] as used} create Forward[F] as result')
        self.assertTrue(report['selection_trace'])
        receiver = next(s for s in self.resolve(
            'module C[module Family[type X,type Y]] {}')[0].symbols if s.name == 'C')
        self.assertEqual(len(receiver.formals), 1)

    def test_family_wrong_kind_arity_and_no_lifting(self):
        self.rejected('module F[type T] {} create F[Text] as concrete module C[module Maker[type V]] {} create C[concrete] as wrong',
                      'E_FAMILY_ARGUMENT_KIND')
        self.rejected('module F[type T,type U] {} module C[module Maker[type V]] {} create C[F] as wrong', 'E_FAMILY_SIGNATURE')
        self.rejected('module F[target T] {} module C[module Maker[type V]] {} create C[F] as wrong', 'E_FAMILY_SIGNATURE')
        self.rejected('module C[module Maker[type V]] {public type Wrong=V}', 'E_NAME')

    def test_selected_result_surface_after_substitution(self):
        common = ('module Surface[type V] {public record Row {value:V}} module F[type T]; specialize module F[Text] inherits Surface[Text] {} specialize module F[Integer] inherits Surface[Text] {} module C[module Maker[type V]:Surface[V].Surface,type Value] {create Maker[Value] as selected} ')
        self.accepted(common+'create C[F,Text] as good')
        self.rejected(common+'create C[F,Integer] as bad', 'E_FAMILY_RESULT_SURFACE')

    def test_unselected_body_checks_and_instantiation_traces(self):
        self.rejected('module F[type T]; specialize module F[Text] inherits Missing {}',
                      'E_NAME')
        self.rejected('module Base {public final policy Allow():true} module F[type T]; specialize module F[Text] inherits Base {public override policy Allow():false}', 'E_OVERRIDE_FORBIDDEN')
        diagnostics = self.rejected(
            'module F[type T]; specialize module F[Text] {public type Broken=Missing} create F[Text] as first create F[Text] as second', 'E_NAME')
        related = {entry['declaration'] for d in diagnostics for entry in d['related']}
        self.assertTrue({'F', 'first', 'second'} <= related, related)

    def test_constraints_defaults_and_order_independence(self):
        self.accepted('module F[type T=Text]; specialize module F[Text] {} create F as x')
        self.rejected('module F[type T]; specialize[type V:Integer] module F[list[V]] {} create F[list[Text]] as wrong', 'E_NO_SPECIALIZATION')
        self.accepted('module F[type T]; specialize[type V:Integer] module F[list[V]] {} create F[list[Integer]] as good')
        parts = ['specialize[type V] module F[list[V]] {} ',
                 'specialize module F[list[Text]] {} ']
        for order in [parts, list(reversed(parts))]:
            self.accepted('module F[type T]; '+''.join(order)+'create F[list[Text]] as x')
        self.rejected('module F[type T:Integer] {} module C[module Maker[type V]] {} create C[F] as wrong', 'E_FAMILY_SIGNATURE')

    def test_declared_type_recursion_follows_instances_not_declarations(self):
        # C[list[U]].R follows C[U].R: the same declaration with other bindings.
        peel = ('module C[type T]; specialize module C[Integer] {public type R = Integer} '
                'specialize module C[Text] {public type R = Text} '
                'specialize[type U] module C[list[U]] {public type R = C[U].R} '
                'module Need[type V:Integer] {} ')
        for argument in ('Integer', 'list[Integer]', 'list[list[Integer]]',
                         'list[list[list[list[Integer]]]]'):
            with self.subTest(argument=argument):
                self.accepted(peel+'create Need[C['+argument+'].R] as k')
        self.rejected(peel+'create Need[C[list[list[list[Text]]]].R] as k', 'E_CONSTRAINT')
        counted = ('module C[value N:Integer]; specialize module C[0] {public type T = Integer} '
                   'specialize[value N:Integer] module C[N] {public type T = C[N-1].T} '
                   'module Need[type V:Integer] {} ')
        for depth in (2, 5, 30):
            with self.subTest(depth=depth):
                self.accepted(counted+'create Need[C['+str(depth)+'].T] as k')
        self.rejected('module M {public type A = B public type B = A} module Need[type V:Integer] {} '
                      'create Need[M.A] as k', 'E_CONSTRAINT')

    def test_distinct_declared_type_chains_are_not_capped(self):
        # Only steps that revisit a declaration already on the chain count toward the
        # alias-expansion limit (32): distinct declarations resolve at any length, and a
        # chain through one declaration resolves at the limit and stops one step past it.
        limit = ExpansionGuard().limit
        chain = ' '.join(['public type A0 = Integer'] +
                         ['public type A%d = A%d' % (step, step - 1) for step in range(1, 41)])
        distinct = 'module M {'+chain+'} module Need[type V:Integer] {} '
        for steps in (limit, limit + 1, 40):
            with self.subTest(distinct=steps):
                self.accepted(distinct+'create Need[M.A%d] as k' % steps)
        counted = ('module C[value N:Integer]; specialize module C[0] {public type T = Integer} '
                   'specialize[value N:Integer] module C[N] {public type T = C[N-1].T} '
                   'module Need[type V:Integer] {} ')
        self.accepted(counted+'create Need[C[%d].T] as k' % limit)
        self.rejected(counted+'create Need[C[%d].T] as k' % (limit + 1), 'E_CONSTRAINT')

    def test_declared_field_type_follows_instances(self):
        # A field typed C[N-1].Row reaches its underlying type through Row in other
        # instances of C; the record constraint compares the field structurally.
        def program(underlying):
            return ('module C[value N:Integer]; '
                    'specialize module C[0] {public type Row = %s public record Holder {item:%s}} '
                    'specialize[value N:Integer] module C[N] {public type Row = C[N-1].Row '
                    'public record Holder {item:C[N-1].Row}} '
                    'module S {public record Shape {item:Integer}} module Need[type V:S.Shape] {} '
                    % (underlying, underlying))
        for depth in (2, 5, 30):
            with self.subTest(depth=depth):
                # The field of C[depth+1].Holder is typed C[depth].Row.
                self.accepted(program('Integer')+'create Need[C[%d].Holder] as k' % (depth + 1))
        self.rejected(program('Text')+'create Need[C[3].Holder] as k', 'E_CONSTRAINT')

    def test_declared_type_cycles_are_reported(self):
        # P0-1 rule 5 (RustResolver-Phase0-Log.md): a declared type that can never reach
        # an underlying type is E_ALIAS_CYCLE at each declaration on the cycle.
        codes = lambda source: [d['code'] for d in self.resolve(source)[1]['diagnostics']]
        self.assertEqual(codes('module A {type X=Y type Y=X record Row {id:X}} create A as root'),
                         ['E_ALIAS_CYCLE', 'E_ALIAS_CYCLE'])
        self.assertEqual(codes('module A {type X=X} create A as root'), ['E_ALIAS_CYCLE'])
        self.assertEqual(codes('module A {type T[type U]=T[U]}'), ['E_ALIAS_CYCLE'])
        self.accepted('module A {type X=Y type Y=Integer record Row {id:X}} create A as root')
        self.accepted('module A {type T[type U]=T[list[U]]}')

    def test_family_result_can_be_a_dependent_base(self):
        self.accepted('module Surface[type T] {public type Item=T} module F[type T] inherits Surface[T] {} module C[module Maker[type V]:Surface[V].Surface,type Selected] inherits Maker[Selected] {} create C[F,Text] as good')

    def test_specialization_private_and_instance_identity(self):
        common = ('module F[type T]; specialize module F[Text] {private type Secret=Text public record S {id:Text} public resource R of S {identity(id) supplied}} create F[Text] as one create F[Text] as two ')
        self.rejected(common+'module Leak {public type Wrong=one.Secret}', 'E_VISIBILITY')
        self.rejected(common+'module Need[target R:one.R] {} create Need[two.R] as bad',
                      'E_CONSTRAINT')


if __name__ == '__main__':
    unittest.main()

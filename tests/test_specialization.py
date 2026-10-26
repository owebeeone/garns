"""Specialization and family-argument tests use generic programs, not corpus answer dispatch."""
import unittest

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
        source = ('module Tags {public record PG{} public record Mongo{}} '
                  'module F<type T,type B> {public type Result=Boolean} '
                  'specialize<type V> module F<V,Tags.PG> {public type Result=V} '
                  'specialize module F<Text,Tags.PG> {public type Result=Integer} '
                  'instance exact=F<Text,Tags.PG> instance partial=F<Integer,Tags.PG> '
                  'instance primary=F<Text,Tags.Mongo>')
        _, report = self.accepted(source)
        selected = {entry['selected'] for entry in report['selection_trace']}
        self.assertEqual(len(selected), 3)

    def test_declaration_only_no_match(self):
        self.rejected('module F<type T>; specialize module F<Text> {} '
                      'instance wrong=F<Integer>', 'E_NO_SPECIALIZATION')
        self.accepted('module F<type T>; specialize module F<Text> {} instance ok=F<Text>')

    def test_ambiguity_and_explicit_full_disambiguation(self):
        common = ('module Tags {public record PG{}} module F<type T,type B>; '
                  'specialize<type V> module F<V,Tags.PG> {} '
                  'specialize<type B> module F<Text,B> {} ')
        self.rejected(common+'instance bad=F<Text,Tags.PG>', 'E_SPECIALIZATION_AMBIGUOUS')
        self.accepted(common+'specialize module F<Text,Tags.PG> {} '
                      'instance good=F<Text,Tags.PG>')

    def test_nested_and_repeated_patterns(self):
        common = ('module F<type A,type B>; '
                  'specialize<type T> module F<list<T>,T> {public type Result=T} ')
        self.accepted(common+'instance a=F<list<Text>,Text>')
        self.rejected(common+'instance bad=F<list<Text>,Integer>', 'E_NO_SPECIALIZATION')

    def test_qualified_owner_arguments_are_part_of_pattern(self):
        common = ('module Box<type T> {public record Item {value:T}} module F<type T>; ')
        self.rejected(common+'specialize module F<Box<Text>.Item> {} '
                      'instance bad=F<Box<Integer>.Item>', 'E_NO_SPECIALIZATION')
        self.accepted(common+'specialize<type V> module F<Box<V>.Item> {} '
                      'instance good=F<Box<Integer>.Item>')

    def test_bad_patterns_and_duplicate_alpha_equivalent(self):
        self.rejected('module F<type T>; specialize<type Unused> module F<Text> {}',
                      'E_UNBOUND_SPECIALIZATION_PARAMETER')
        self.rejected('module F<type T>; specialize module F<Text,Integer> {}',
                      'E_SPECIALIZATION_ARITY')
        self.rejected('module F<type T>; specialize<target X> module F<X> {}',
                      'E_SPECIALIZATION_KIND')
        self.rejected('module F<type T>; specialize<type X> module F<list<X>> {} '
                      'specialize<type Y> module F<list<Y>> {}', 'E_DUPLICATE_SPECIALIZATION')

    def test_imported_alias_retains_family_identity(self):
        _, report = self.accepted({
            'a.garns': 'export module F<type T>; specialize module F<Text> {public type R=Text}',
            'b.garns': 'import "a.garns" as p select {export F as Renamed}',
            'c.garns': 'import "b.garns" as q select {Renamed} instance x=Renamed<Text>'})
        self.assertEqual(len({t['family'] for t in report['selection_trace']}), 1)
        self.rejected({'a.garns': 'export module F<type T>;',
                       'b.garns': 'import "a.garns" as p specialize module p.F<Text> {}'},
                      'E_SPECIALIZATION_OWNER')

    def test_family_accepts_instantiates_and_forwards(self):
        _, report = self.accepted(
            'module F<type T> {public type Value=T} '
            'module Consumer<module Maker<type V>> {instance chosen=Maker<Text>} '
            'module Forward<module Family<type X>> {instance used=Consumer<Family>} '
            'instance result=Forward<F>')
        self.assertTrue(report['selection_trace'])
        receiver = next(s for s in self.resolve(
            'module C<module Family<type X,type Y>> {}')[0].symbols if s.name == 'C')
        self.assertEqual(len(receiver.formals), 1)

    def test_family_wrong_kind_arity_and_no_lifting(self):
        self.rejected('module F<type T> {} instance concrete=F<Text> '
                      'module C<module Maker<type V>> {} instance wrong=C<concrete>',
                      'E_FAMILY_ARGUMENT_KIND')
        self.rejected('module F<type T,type U> {} module C<module Maker<type V>> {} '
                      'instance wrong=C<F>', 'E_FAMILY_SIGNATURE')
        self.rejected('module F<target T> {} module C<module Maker<type V>> {} '
                      'instance wrong=C<F>', 'E_FAMILY_SIGNATURE')
        self.rejected('module C<module Maker<type V>> {public type Wrong=V}', 'E_NAME')

    def test_selected_result_surface_after_substitution(self):
        common = ('module Surface<type V> {public record Row {value:V}} '
                  'module F<type T>; '
                  'specialize module F<Text> inherits Surface<Text> {} '
                  'specialize module F<Integer> inherits Surface<Text> {} '
                  'module C<module Maker<type V>:Surface<V>.Surface,type Value> '
                  '{instance selected=Maker<Value>} ')
        self.accepted(common+'instance good=C<F,Text>')
        self.rejected(common+'instance bad=C<F,Integer>', 'E_FAMILY_RESULT_SURFACE')

    def test_unselected_body_checks_and_instantiation_traces(self):
        self.rejected('module F<type T>; specialize module F<Text> inherits Missing {}',
                      'E_NAME')
        self.rejected('module Base {public final policy Allow():true} module F<type T>; '
                      'specialize module F<Text> inherits Base '
                      '{public override policy Allow():false}', 'E_OVERRIDE_FORBIDDEN')
        diagnostics = self.rejected(
            'module F<type T>; specialize module F<Text> {public type Broken=Missing} '
            'instance first=F<Text> instance second=F<Text>', 'E_NAME')
        related = {entry['declaration'] for d in diagnostics for entry in d['related']}
        self.assertTrue({'F', 'first', 'second'} <= related, related)

    def test_constraints_defaults_and_order_independence(self):
        self.accepted('module F<type T=Text>; specialize module F<Text> {} instance x=F')
        self.rejected('module F<type T>; specialize<type V:Integer> module F<list<V>> {} '
                      'instance wrong=F<list<Text>>', 'E_NO_SPECIALIZATION')
        self.accepted('module F<type T>; specialize<type V:Integer> module F<list<V>> {} '
                      'instance good=F<list<Integer>>')
        parts = ['specialize<type V> module F<list<V>> {} ',
                 'specialize module F<list<Text>> {} ']
        for order in [parts, list(reversed(parts))]:
            self.accepted('module F<type T>; '+''.join(order)+'instance x=F<list<Text>>')
        self.rejected('module F<type T:Integer> {} module C<module Maker<type V>> {} '
                      'instance wrong=C<F>', 'E_FAMILY_SIGNATURE')

    def test_family_result_can_be_a_dependent_base(self):
        self.accepted('module Surface<type T> {public type Item=T} '
                      'module F<type T> inherits Surface<T> {} '
                      'module C<module Maker<type V>:Surface<V>.Surface,type Selected> '
                      'inherits Maker<Selected> {} instance good=C<F,Text>')

    def test_specialization_private_and_instance_identity(self):
        common = ('module F<type T>; specialize module F<Text> '
                  '{private type Secret=Text public record S {id:Text} '
                  'public resource R of S {identity(id) supplied}} '
                  'instance one=F<Text> instance two=F<Text> ')
        self.rejected(common+'module Leak {public type Wrong=one.Secret}', 'E_VISIBILITY')
        self.rejected(common+'module Need<target R:one.R> {} instance bad=Need<two.R>',
                      'E_CONSTRAINT')


if __name__ == '__main__':
    unittest.main()

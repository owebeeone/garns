"""Static module bundles preserve selected dependencies and enforce their public surface."""
import unittest
from pathlib import Path

import test_frontend as fixtures
from garns.frontend.templates import canonical
from garns.frontend import Resolver
from garns.frontend.loader import load


class BundleTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def declarations(self):
        return ('module Catalogue {public record Shape {id:Text} public resource Item '
                'of Shape {identity(id) supplied}} '
                'module Ports {public extern resource Bridge {identity Text}} '
                'module External {public signature SlotShape {key:Text} '
                'public extern resource Slot conforms SlotShape {identity Text}} '
                'module Bundle<public component Catalogue:Catalogue.Surface,'
                'public target SlotTarget:External.SlotShape,public component Ports:Ports.Surface> {} '
                'module Consumer<module Dependencies:Bundle.Surface> {} ')

    def test_empty_module_is_valid_for_empty_required_surface(self):
        self.accepted('module EmptySurface {} module Empty {} '
                      'module Receiver<module D:EmptySurface.Surface> {} '
                      'instance valid=Receiver<Empty>')

    def test_missing_and_wrong_kind_bundle_are_rejected_at_surface(self):
        self.rejected(self.declarations()+'module Empty {} instance bad=Consumer<Empty>',
                      'E_CONSTRAINT')
        self.rejected(self.declarations()+
                      'module Wrong<public type Catalogue,public target SlotTarget,public module Ports> {} '
                      'instance wrong=Wrong<Text,External.Slot,Ports> '
                      'instance bad=Consumer<wrong>', 'E_CONSTRAINT')
        self.rejected(self.declarations()+
                      'instance bad=Bundle<Catalogue,Text,Ports>', 'E_ARGUMENT_KIND')

    def test_bundle_forwarding_preserves_selected_catalogue_slot_and_bridge(self):
        source = self.declarations() + (
            'module Legacy<component R:Catalogue.Surface,target C:External.SlotShape,'
            'component P:Ports.Surface> {public type ItemId=identity<R.Item> '
            'public type SlotShapeId=identity<C> public type BridgeId=identity<P.Bridge>} '
            'module Bundled<module Dependencies:Bundle.Surface> {'
            'public type ItemId=identity<Dependencies.Catalogue.Item> '
            'public type SlotShapeId=identity<Dependencies.SlotTarget> '
            'public type BridgeId=identity<Dependencies.Ports.Bridge>} '
            'module Forward<module Dependencies:Bundle.Surface> {'
            'instance inner=Bundled<Dependencies>} '
            'instance refs=Catalogue instance providers=Ports '
            'instance dependencies=Bundle<refs,External.Slot,providers> '
            'instance old=Legacy<refs,External.Slot,providers> '
            'instance forwarded=Forward<dependencies> '
            'export refs,providers,dependencies,old,forwarded')
        resolver, _ = self.accepted(source)
        exports = next(iter(resolver.exports.values()))
        scope = next(iter(resolver.files.values()))
        node = exports['old'].symbol.node
        old = resolver.dereference(exports['old'], scope, node)
        new = resolver.member(exports['forwarded'], 'inner', scope, node)
        for name in ['ItemId', 'SlotShapeId', 'BridgeId']:
            left = canonical(resolver, resolver.member(old, name, scope, node)).args[0]
            right = canonical(resolver, resolver.member(new, name, scope, node)).args[0]
            self.assertEqual(left.identity(), right.identity(), name)
        bundle = resolver.dereference(exports['dependencies'], scope, node)
        for member, original in [('Catalogue', 'refs'), ('Ports', 'providers')]:
            selected = resolver.dereference(resolver.member(bundle, member, scope, node), scope, node)
            self.assertEqual(selected.identity(), resolver.dereference(
                exports[original], scope, node).identity())
        self.assertFalse(any(s.kind == 'target' and s.scope.owner is bundle.symbol
                             for s in resolver.symbols))

    def test_exact_bundle_surface_rejects_different_selected_instances(self):
        source = self.declarations() + (
            'instance one=Catalogue instance two=Catalogue instance providers=Ports '
            'instance expected=Bundle<one,External.Slot,providers> '
            'instance other=Bundle<two,External.Slot,providers> '
            'module Need<module D:Bundle<one,External.Slot,providers>.Surface> {} ')
        self.accepted(source+'instance good=Need<expected>')
        self.rejected(source+'instance wrong=Need<other>', 'E_CONSTRAINT')

    def test_surface_formals_apply_dependent_constraints_in_order(self):
        common = ('module Data {public record S {id:Text} public resource R of S '
                  '{identity(id) supplied}} instance one=Data instance two=Data '
                  'module Bundle<public component Domain:Data.Surface,public target Selected:Domain.R> {} '
                  'module Other<public component Domain:Data.Surface,public target Selected> {} '
                  'module Need<module D:Bundle.Surface> {} ')
        self.accepted(common+'instance alternative=Other<one,one.R> '
                      'instance good=Need<alternative>')
        self.rejected(common+'instance alternative=Other<one,two.R> '
                      'instance wrong=Need<alternative>', 'E_CONSTRAINT')

    def test_surface_keeps_family_and_selected_module_distinct(self):
        common = ('module F<type T> {} module Plain {} instance selected=Plain '
                  'module Bundle<public module Factory<type Value>> {} '
                  'module Carrier<public module Factory<type Other>> {} '
                  'module SelectedCarrier<public component Factory> {} '
                  'module Need<module D:Bundle.Surface> {} ')
        self.accepted(common+'instance correct=Carrier<F> instance good=Need<correct>')
        self.rejected(common+'instance wrong=SelectedCarrier<selected> '
                      'instance bad=Need<wrong>', 'E_FAMILY_ARGUMENT_KIND')
        self.rejected(common+'module WrongArity<type T,type U> {} '
                      'module Other<public module Factory<type X,type Y>> {} '
                      'instance wrong=Other<WrongArity> instance bad=Need<wrong>', 'E_FAMILY_SIGNATURE')

    def test_missing_member_primary_blames_concrete_aliased_argument_through_forwarder(self):
        sources = {
            'contract.garns': 'export module Required {\n    public type Needed=Text\n}',
            'bad.garns': 'export module Wrong {}',
            'aliases.garns': 'import "bad.garns" as original select {export Wrong as Alias}',
            'receiver.garns': ('import "contract.garns" as contract select {Required}\n'
                               'export module Receiver<module Dependencies:Required.Surface> {}'),
            'forward.garns': ('import "receiver.garns" as consumer select {Receiver}\n'
                              'export module Forward<module D> {\n'
                              '    instance used=Receiver<D>\n}'),
            'app.garns': ('import "aliases.garns" as aliases select {Alias}\n'
                          'import "forward.garns" as forwarding select {Forward}\n'
                          'instance broken=Forward<Alias>')}
        diagnostics = self.rejected(sources, 'E_CONSTRAINT', 'does not provide required member Needed')
        self.assertEqual(len(diagnostics), 1, diagnostics)
        diagnostic = diagnostics[0]
        self.assertEqual((diagnostic['file'], diagnostic['line'], diagnostic['column']),
                         ('/virtual/app.garns', 3, 25))
        related = diagnostic['related']
        expected = [('Required', '/virtual/contract.garns', 1),
                    ('Needed', '/virtual/contract.garns', 2),
                    ('Dependencies', '/virtual/receiver.garns', 2),
                    ('Wrong', '/virtual/bad.garns', 1),
                    ('argument Forward.D', '/virtual/app.garns', 3),
                    ('argument Receiver.Dependencies', '/virtual/forward.garns', 3)]
        for declaration, file, line in expected:
            self.assertTrue(any(n['declaration'] == declaration and n['file'] == file and
                                n['line'] == line for n in related), (declaration, related))
        self.assertTrue(any(n['declaration'] == 'argument Receiver.Dependencies' and
                            n['column'] == 28 for n in related), related)
        # A valid generic forwarding declaration is not blamed before it is concretely bound.
        self.accepted({k:v for k,v in sources.items() if k != 'app.garns'})
        self.accepted({**sources, 'bad.garns': 'export module Wrong {public type Needed=Text}'})
        repeated = {**sources, 'app.garns': sources['app.garns'] +
                    '\ninstance another=Forward<Alias>'}
        errors = self.rejected(repeated, 'E_CONSTRAINT')
        self.assertEqual([(d['file'], d['line'], d['column']) for d in errors],
                         [('/virtual/app.garns', 3, 25), ('/virtual/app.garns', 4, 26)])

    def test_private_definition_does_not_satisfy_required_public_member(self):
        sources = ('module Required {public type Needed=Text} '
                   'module Wrong {private type Needed=Text} '
                   'module Consumer<module D:Required.Surface> {} instance bad=Consumer<Wrong>')
        diagnostics = self.rejected(sources, 'E_CONSTRAINT', 'does not provide required member Needed')
        self.assertEqual(diagnostics[0]['column'], sources.index('Consumer<Wrong>')+10)


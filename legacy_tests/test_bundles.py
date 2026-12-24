"""Static module bundles preserve selected dependencies and enforce their public surface."""
import unittest
from pathlib import Path

import legacy_resolution as fixtures
import test_native_bundles as native
from garns.frontend.templates import canonical


class BundleTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    declarations = native.BundleTests.declarations

    def test_bundle_forwarding_preserves_selected_catalogue_slot_and_bridge(self):
        source = self.declarations() + (
            'module Legacy[component R:Catalogue.Surface,target C:External.SlotShape,component P:Ports.Surface] {public type ItemId=identity[R.Item] public type SlotShapeId=identity[C] public type BridgeId=identity[P.Bridge]} module Bundled[module Dependencies:Bundle.Surface] {public type ItemId=identity[Dependencies.Catalogue.Item] public type SlotShapeId=identity[Dependencies.SlotTarget] public type BridgeId=identity[Dependencies.Ports.Bridge]} module Forward[module Dependencies:Bundle.Surface] {create Bundled[Dependencies] as inner} create Catalogue as refs create Ports as providers create Bundle[refs,External.Slot,providers] as dependencies create Legacy[refs,External.Slot,providers] as old create Forward[dependencies] as forwarded export refs,providers,dependencies,old,forwarded')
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


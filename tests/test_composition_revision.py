"""Accepted GYLD composition syntax and identifier visibility, using synthetic models."""
from pathlib import Path
import unittest

import legacy_resolution as fixtures
from garns.frontend.templates import canonical
from test_native_composition_revision import CATALOGUE


class CompositionRevisionTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    def selected(self, resolver, name):
        scope = resolver.files[Path('/virtual/test.garns').resolve()]
        ref = scope.names[name]
        return resolver.dereference(ref, scope, ref.symbol.node)

    def member(self, resolver, ref, name):
        return resolver.dereference(resolver.member(ref, name,
            resolver.files[Path('/virtual/test.garns').resolve()], ref.symbol.node),
            resolver.files[Path('/virtual/test.garns').resolve()], ref.symbol.node)

    def test_ordinary_definitions_skip_identity_walk_when_no_inherited_views_exist(self):
        from types import SimpleNamespace
        from unittest.mock import Mock
        from garns.frontend.composition import selected
        identity = Mock(side_effect=AssertionError('unnecessary graph identity walk'))
        ref = SimpleNamespace(symbol=SimpleNamespace(kind='module'), instance=(), identity=identity)
        resolver = SimpleNamespace(components={}, inherited_components=set())
        self.assertFalse(selected(resolver, ref))
        identity.assert_not_called()

    def test_create_export_and_import_preserve_selection(self):
        resolver, _ = self.accepted({
            'base.garns': CATALOGUE+' export create Catalogue[Text] as selected',
            'middle.garns': 'import "base.garns" as p select {export selected as again}',
            'test.garns': 'import "base.garns" as p select {selected} '
                          'import "middle.garns" as q select {again} '
                          'module Consumer {type T=again.Id}',
        })
        self.assertEqual(self.selected(resolver, 'selected').identity(),
                         self.selected(resolver, 'again').identity())

    def test_two_parents_each_own_two_children(self):
        resolver, _ = self.accepted(CATALOGUE+'\n module Pair[module Definition] {\n  public create Definition as left\n  public create Definition as right\n }\n create Pair[Catalogue[Text]] as first\n create Pair[Catalogue[Text]] as second\n ')
        items = [self.member(resolver, self.member(resolver,
            self.selected(resolver, parent), child), 'Items')
            for parent in ['first', 'second'] for child in ['left', 'right']]
        self.assertEqual(len({ref.identity() for ref in items}), 4)

    def test_public_component_and_module_parameters_have_distinct_identity(self):
        resolver, _ = self.accepted(CATALOGUE+'\n module Clone[public module Definition,public component Existing] {\n  public create Definition as fresh\n }\n create Catalogue[Text] as data\n create Clone[data,data] as cloned\n ')
        original = self.selected(resolver, 'data')
        clone = self.selected(resolver, 'cloned')
        definition = self.member(resolver, clone, 'Definition')
        self.assertEqual(self.member(resolver, clone, 'Existing').identity(), original.identity())
        self.assertFalse(definition.instance)
        self.assertEqual(canonical(resolver, self.member(resolver, definition, 'Id')).symbol.name,
                         'Text')
        self.assertNotEqual(self.member(resolver, self.member(resolver, clone, 'fresh'),
                                      'Items').identity(),
                            self.member(resolver, original, 'Items').identity())

    def test_nested_definitions_capture_types_without_creating_children(self):
        resolver, _ = self.accepted('module Outer[type Id] {\n public module Inner[public type Extra] {public record Row {id:Id extra:Extra}}\n public create Inner[Integer] as owned\n }\n create Outer[Text] as outer\n create outer.Inner[Boolean] as independent\n ')
        inner = self.member(resolver, self.selected(resolver, 'independent'), 'Row')
        self.assertEqual(canonical(resolver, resolver.value_type(
            self.member(resolver, inner, 'id'), inner.symbol.members, inner.symbol.node)
            ).symbol.name, 'Text')
        self.rejected('module Outer {private module Inner {}} create Outer as outer '
                      'create outer.Inner as inaccessible', 'E_VISIBILITY')

    def test_nested_outer_relation_keeps_outer_owner(self):
        resolver, _ = self.accepted('module Outer {\n public record Row {id:Text}\n public resource Items of Row {identity(id) supplied}\n public module Inner {public type Key=identity[Items]}\n public create Inner as owned\n }\n create Outer as outer\n create outer.Inner as detached\n ')
        outer = self.selected(resolver, 'outer')
        expected = self.member(resolver, outer, 'Items')
        for child in [self.member(resolver, outer, 'owned'), self.selected(resolver, 'detached')]:
            key = canonical(resolver, self.member(resolver, child, 'Key'))
            self.assertEqual(key.args[0].identity(), expected.identity())

    def test_shared_members_are_unqualified_and_identity_preserving(self):
        resolver, _ = self.accepted(CATALOGUE+'\n module Reports[component C] {public shared inherit C public type Key=identity[Items]}\n create Catalogue[Text] as data\n create Reports[data] as reports\n ')
        self.assertEqual(self.member(resolver, self.selected(resolver, 'data'), 'Items').identity(),
                         self.member(resolver, self.selected(resolver, 'reports'), 'Items').identity())

    def test_alias_selects_ambiguous_name_without_changing_qualified_paths(self):
        source = CATALOGUE+'\n module Reports[public component L,public component R] {\n  public shared inherit L\n  public shared inherit R\n  public alias L.Items as Items\n  public alias R.Items as OtherItems\n }\n create Catalogue[Text] as left\n create Catalogue[Text] as right\n create Reports[left,right] as reports\n '
        resolver, _ = self.accepted(source)
        reports = self.selected(resolver, 'reports')
        self.assertEqual(self.member(resolver, reports, 'Items').identity(),
                         self.member(resolver, self.selected(resolver, 'left'), 'Items').identity())
        self.assertEqual(self.member(resolver, reports, 'OtherItems').identity(),
                         self.member(resolver, self.member(resolver, reports, 'R'), 'Items').identity())
        self.rejected(source.replace('public alias L.Items as Items', '')+
                      'module Use {type K=identity[reports.Items]}', 'E_AMBIGUOUS')

    def test_multiple_world_creations_are_distinct(self):
        resolver, _ = self.accepted('world Root {} deployment Hosting {'
                                    'public create Root as east public create Root as west}')
        scope = resolver.files[Path('/virtual/test.garns').resolve()]
        hosting = scope.names['Hosting']
        self.assertNotEqual(self.member(resolver, hosting, 'east').identity(),
                            self.member(resolver, hosting, 'west').identity())

    def test_shared_inheritance_respects_protected_and_private_members(self):
        source = 'module Base {protected type Hidden=Text private type Secret=Text} '
        self.accepted(source+'create Base as base module Child {public shared inherit base '
                      'public type Exposed=Hidden} create Child as child '
                      'module Use {type T=child.Exposed}')
        self.rejected(source+'create Base as base module Child {public shared inherit base} '
                      'create Child as child module Use {type T=child.Hidden}', 'E_VISIBILITY')
        self.rejected(source+'create Base as base module Child {public shared inherit base '
                      'public type Exposed=Secret}', 'E_NAME')

    def test_alias_does_not_retarget_original_member_body(self):
        resolver, _ = self.accepted('''module A {public type Item=Text public type Use=Item}
 module B {public type Item=Integer}
 create A as a create B as b
 module Joined {public shared inherit a public shared inherit b public alias b.Item as Item}
 create Joined as joined''')
        result = self.selected(resolver, 'joined')
        self.assertEqual(canonical(resolver, self.member(resolver, result, 'Item')).symbol.name,
                         'Integer')
        self.assertEqual(canonical(resolver, self.member(resolver, result, 'Use')).symbol.name,
                         'Text')

    def test_projected_recreation_keeps_external_component_dependencies(self):
        resolver, _ = self.accepted(CATALOGUE+'\n module Consumer[public component External] {\n  public create Catalogue[Integer] as owned\n  public type Key=identity[External.Items]\n }\n module Factory[module Definition] {public create Definition as copy}\n create Catalogue[Text] as supplied\n create Consumer[supplied] as original\n create Factory[original] as factory')
        original = self.selected(resolver, 'original')
        copy = self.member(resolver, self.selected(resolver, 'factory'), 'copy')
        self.assertEqual(canonical(resolver, self.member(resolver, copy, 'Key')).args[0].identity(),
                         canonical(resolver, self.member(resolver, original, 'Key')).args[0].identity())
        self.assertNotEqual(self.member(resolver, copy, 'owned').identity(),
                            self.member(resolver, original, 'owned').identity())

    def test_infinite_latent_creation_is_rejected(self):
        self.rejected('module Loop {create Loop as child} create Loop as root', 'E_CREATION_CYCLE')

    def test_growing_owned_arguments_hit_an_explicit_checking_limit(self):
        self.rejected('module Grow[type T] {create Grow[list[T]] as child} create Grow[Text] as root', 'E_CREATION_LIMIT')

    def test_world_specialization_selects_from_public_settings(self):
        resolver, _ = self.accepted('module Backends {public type Postgres=Text public type Mongo=Integer}\n module Settings[public type Backend] {}\n module Store[type Backend,type Id];\n specialize[type Id] module Store[Backends.Postgres,Id] {public type Chosen=Text}\n specialize[type Id] module Store[Backends.Mongo,Id] {public type Chosen=Integer}\n world Root[module Config] {public create Store[Config.Backend,Text] as data}\n create Root[Settings[Backends.Postgres]] as sql\n create Root[Settings[Backends.Mongo]] as documents')
        for root, expected in [('sql', 'Text'), ('documents', 'Integer')]:
            value = self.member(resolver, self.member(resolver, self.selected(resolver, root),
                                'data'), 'Chosen')
            self.assertEqual(canonical(resolver, value).symbol.name, expected)

    def test_specialized_world_retains_kind_and_has_root_body(self):
        resolver, _ = self.accepted('world Root[type Backend,type Id];\n specialize[type Id] world Root[Text,Id] {public type Key=Id durability durable}\n create Root[Text,Integer] as root build Server {world root language rust}')
        root = self.selected(resolver, 'root')
        self.assertEqual(root.symbol.kind, 'world')
        self.assertEqual(canonical(resolver, self.member(resolver, root, 'Key')).symbol.name,
                         'Integer')


if __name__ == '__main__':
    unittest.main()

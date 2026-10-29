"""Cross-module inverse navigation and aliases retain selected component ownership."""
from pathlib import Path
import unittest

import test_frontend as fixtures
from garns.frontend.collection_types import type_key


PARENTS = '''module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}'''
CHILDREN = 'module ChildData<public component P:ParentData.Surface> {\n public record Child {id:Text parent:identity::<P.Parents> inverse children deletion cascade}\n public resource Children of Child {identity(id) supplied}\n}'
PAIR = 'module Pair {\n public create ParentData as parents\n public query read(p:identity::<parents.Parents>) {select {p.children}}\n public create ChildData::<parents> as children\n} create Pair as first create Pair as second'
ALIASES = 'module Scalars {public intent UserId:Text public intent IssueId:Text}\nmodule Rows<public component S:Scalars.Surface> {\n public record Issue {id:S.IssueId}\n public resource Issues of Issue {identity(id) supplied}\n public record Assignment {issue:identity::<Issues> assignee:S.UserId}\n public resource Assignments of Assignment {identity(issue,assignee) natural}\n}\nmodule Bundle {\n public create Scalars as S\n public alias S as Same\n public create Rows::<Same> as Work\n}\nmodule Actions<component D:Bundle.Surface> {\n requires context actor:D.S.UserId\n query Assigned() {from D.Work.Assignments as assignment\n  join D.Work.Issues as issue on issue.id == assignment.issue.id\n  where assignment.assignee == actor show selectedIssue=issue.id}\n}\ncreate Bundle as east create Bundle as west\ncreate Actions::<east> as eastActions create Actions::<west> as westActions\n'


class RelationshipInstanceTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def path(self, resolver, *names):
        scope = resolver.files[Path('/virtual/test.garns').resolve()]
        ref = resolver.resolve_path(names, scope, {}, scope.names[names[0]].symbol.node)
        return resolver.dereference(ref, scope, ref.symbol.node)

    def inverse(self, resolver, *names):
        target = self.path(resolver, *names)
        return resolver.member(target, 'children', target.symbol.scope, target.symbol.node)

    def test_cross_module_inverse_is_order_independent_and_instance_specific(self):
        resolver, report = self.accepted(PARENTS+CHILDREN+PAIR)
        self.assertTrue(report['complete'], report)
        results = []
        for name in ['first', 'second']:
            inverse = self.inverse(resolver, name, 'parents', 'Parents')
            self.assertEqual(inverse.symbol.name, 'list')
            self.assertEqual(inverse.args[0].symbol.name, 'identity')
            resource = inverse.args[0].args[0]
            expected = self.path(resolver, name, 'children', 'Children')
            self.assertEqual(resource.identity(), expected.identity())
            owner = self.path(resolver, name)
            read = next(check for check in report['read_dependencies']
                        if tuple(check['read']['instance']) == owner.instance)
            self.assertEqual([tuple(dep['root']['instance']) for dep in read['direct_dependencies']],
                             [expected.instance])
            results.append(resource.identity())
        self.assertNotEqual(*results)

    def test_imported_components_and_reexport_aliases_do_not_duplicate_inverse(self):
        resolver, report = self.accepted({
            'data.garns': PARENTS+CHILDREN+
                          'export create ParentData as parents export create ChildData::<parents> as children',
            'middle.garns': 'import "data.garns" as data select {export children as again}',
            'test.garns': 'import "data.garns" as data select {parents,children} import "middle.garns" as middle select {again} module Reads {query q(p:identity::<parents.Parents>) {select {p.children}}}',
        })
        self.assertTrue(report['complete'], report)
        inverse = self.inverse(resolver, 'parents', 'Parents')
        self.assertEqual(inverse.args[0].args[0].identity(),
                         self.path(resolver, 'children', 'Children').identity())

    def test_inverse_missing_on_other_parent_instance(self):
        source = PARENTS+CHILDREN+'\ncreate ParentData as one create ParentData as two\ncreate ChildData::<one> as children\nmodule Reads {query q(p:identity::<two.Parents>) {select {p.children}}}\n'
        self.rejected(source, 'E_MEMBER')

    def test_unselected_definition_and_unexported_component_do_not_supply_inverses(self):
        read = 'module Reads {query q(p:identity::<parents.Parents>) {select {p.children}}}'
        self.rejected(PARENTS+CHILDREN+'create ParentData as parents '+read, 'E_MEMBER')
        self.rejected({
            'data.garns': PARENTS+CHILDREN+'export create ParentData as parents create ChildData::<parents> as hidden',
            'test.garns': 'import "data.garns" as data select {parents} '+read,
        }, 'E_MEMBER')

    def test_private_component_and_other_world_are_not_discovered(self):
        read = 'module Reads {query q(p:identity::<parents.Parents>) {select {p.children}}}'
        for owner in [
                'module Hidden {private create ChildData::<parents> as children} create Hidden as hidden',
                'world Hidden {public create ChildData::<parents> as children} create Hidden as hidden']:
            with self.subTest(owner=owner):
                self.rejected(PARENTS+CHILDREN+'create ParentData as parents '+owner+' '+read,
                              'E_MEMBER')

    def test_inherited_module_and_optional_relationship_keep_selected_owner(self):
        children = CHILDREN.replace('identity::<P.Parents> inverse',
                                    'optional identity::<P.Parents> inverse')
        pair = PAIR.replace('ChildData::<parents>', 'Derived::<parents>')
        resolver, report = self.accepted(PARENTS+children+
            'module Derived<component P:ParentData.Surface> inherits ChildData::<P> as childData {}'+pair)
        self.assertTrue(report['complete'], report)
        for owner in ['first', 'second']:
            self.assertEqual(self.inverse(resolver, owner, 'parents', 'Parents')
                             .args[0].args[0].identity(),
                             self.path(resolver, owner, 'children', 'Children').identity())

    def test_inverse_through_generic_component_contract(self):
        _, report = self.accepted(PARENTS+CHILDREN+PAIR+'\nmodule Consumer<component D:Pair.Surface> {\n query read(p:identity::<D.parents.Parents>) {select {p.children}}\n}\ncreate Consumer::<first> as firstReader create Consumer::<second> as secondReader\n')
        self.assertTrue(report['complete'], report)

    def test_cross_instance_inverse_values_cannot_be_assigned_to_each_other(self):
        source = PARENTS+CHILDREN+PAIR+'\nmodule Reads {public record Output {id:Text children:list::<identity::<second.children.Children>>}\n public view Wrong of Output {key(id) select {from first.parents.Parents as p\n  show id=p.id,children=p.children}}}\n'
        self.rejected(source, 'E_COLLECTION_PROJECTION_TYPE')

    def test_distinct_relationships_with_same_inverse_name_are_ambiguous(self):
        source = PARENTS+CHILDREN+'\ncreate ParentData as parents\ncreate ChildData::<parents> as left create ChildData::<parents> as right\nmodule Reads {query q(p:identity::<parents.Parents>) {select {p.children}}}\n'
        self.rejected(source, 'E_INVERSE_AMBIGUOUS')

    def test_direct_component_aliases_do_not_create_extra_relationships(self):
        pair = PAIR.replace('public create ChildData::<parents> as children',
                            'public create ChildData::<parents> as children public alias children as SameChildren public alias parents as SameParents')
        resolver, report = self.accepted(PARENTS+CHILDREN+pair)
        self.assertTrue(report['complete'], report)
        for owner in ['first', 'second']:
            inverse = self.inverse(resolver, owner, 'SameParents', 'Parents')
            self.assertEqual(inverse.args[0].args[0].identity(),
                             self.path(resolver, owner, 'SameChildren', 'Children').identity())

    def test_joined_query_accepts_component_aliases_without_erasing_nominal_identity(self):
        resolver, report = self.accepted(ALIASES)
        self.assertTrue(report['complete'], report)
        for owner in ['east', 'west']:
            paths = [('S', 'UserId'), ('Same', 'UserId'), ('Work', 'S', 'UserId')]
            keys = [type_key(resolver, self.path(resolver, owner, *path)) for path in paths]
            self.assertTrue(all(key == keys[0] for key in keys))
        self.assertNotEqual(type_key(resolver, self.path(resolver, 'east', 'S', 'UserId')),
                            type_key(resolver, self.path(resolver, 'west', 'S', 'UserId')))

    def test_joined_query_rejects_actor_from_different_component_or_nominal_type(self):
        for actor in ['west.S.UserId', 'D.S.IssueId']:
            with self.subTest(actor=actor):
                self.rejected(ALIASES.replace('actor:D.S.UserId', 'actor:'+actor),
                              'E_COLLECTION_TYPE')

    def test_definition_parameter_does_not_pretend_to_preserve_selected_scalar_identity(self):
        self.rejected(ALIASES.replace('public component S:', 'public module S:'),
                      'E_COLLECTION_TYPE')


if __name__ == '__main__':
    unittest.main()

"""Cross-module inverse navigation and aliases retain selected component ownership."""
import unittest

import test_frontend as fixtures


PARENTS = '''module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}'''
CHILDREN = 'module ChildData[public component P:ParentData.Surface] {\n public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}\n public resource Children of Child {identity(id) supplied}\n}'
PAIR = 'module Pair {\n public create ParentData as parents\n public query read(p:identity[parents.Parents]) {select {p.children}}\n public create ChildData[parents] as children\n} create Pair as first create Pair as second'


class RelationshipInstanceTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    def test_inverse_missing_on_other_parent_instance(self):
        source = PARENTS+CHILDREN+'\ncreate ParentData as one create ParentData as two\ncreate ChildData[one] as children\nmodule Reads {query q(p:identity[two.Parents]) {select {p.children}}}\n'
        self.rejected(source, 'E_MEMBER')

    def test_unselected_definition_and_unexported_component_do_not_supply_inverses(self):
        read = 'module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}'
        self.rejected(PARENTS+CHILDREN+'create ParentData as parents '+read, 'E_MEMBER')
        self.rejected({
            'data.garns': PARENTS+CHILDREN+'export create ParentData as parents create ChildData[parents] as hidden',
            'test.garns': 'import "data.garns" as data select {parents} '+read,
        }, 'E_MEMBER')

    def test_private_component_and_other_world_are_not_discovered(self):
        read = 'module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}'
        for owner in [
                'module Hidden {private create ChildData[parents] as children} create Hidden as hidden',
                'world Hidden {public create ChildData[parents] as children} create Hidden as hidden']:
            with self.subTest(owner=owner):
                self.rejected(PARENTS+CHILDREN+'create ParentData as parents '+owner+' '+read,
                              'E_MEMBER')

    def test_inverse_through_generic_component_contract(self):
        _, report = self.accepted(PARENTS+CHILDREN+PAIR+'\nmodule Consumer[component D:Pair.Surface] {\n query read(p:identity[D.parents.Parents]) {select {p.children}}\n}\ncreate Consumer[first] as firstReader create Consumer[second] as secondReader\n')
        self.assertTrue(report['complete'], report)

    def test_cross_instance_inverse_values_cannot_be_assigned_to_each_other(self):
        source = PARENTS+CHILDREN+PAIR+'\nmodule Reads {public record Output {id:Text children:list[identity[second.children.Children]]}\n public view Wrong of Output {key(id) select {from first.parents.Parents as p\n  show id=p.id,children=p.children}}}\n'
        self.rejected(source, 'E_COLLECTION_PROJECTION_TYPE')

    def test_distinct_relationships_with_same_inverse_name_are_ambiguous(self):
        source = PARENTS+CHILDREN+'\ncreate ParentData as parents\ncreate ChildData[parents] as left create ChildData[parents] as right\nmodule Reads {query q(p:identity[parents.Parents]) {select {p.children}}}\n'
        self.rejected(source, 'E_INVERSE_AMBIGUOUS')

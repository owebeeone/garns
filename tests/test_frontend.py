"""Compiler-front-end rejection tests; syntax-valid programs, no domain-name dispatch."""
from pathlib import Path
import unittest

from garns.frontend import Resolver
from garns import parser as syntax


class FrontendTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = syntax.make_parser()

    def resolve(self, sources):
        if isinstance(sources, str):
            sources = {'test.garns': sources}
        docs = {}
        for file, source in sources.items():
            path = Path('/virtual') / file
            docs[path] = syntax.tree_document(syntax.parse_text(source, self.parser), source,
                                              str(path))
        resolver = Resolver(docs)
        report = resolver.run()
        return resolver, report

    def accepted(self, source):
        resolver, report = self.resolve(source)
        self.assertEqual(report['diagnostics'], [], report['diagnostics'])
        return resolver, report

    def rejected(self, source, code, message=None):
        _, report = self.resolve(source)
        matches = [d for d in report['diagnostics'] if d['code'] == code]
        self.assertTrue(matches, report['diagnostics'])
        self.assertTrue(all(d['line'] >= 1 and d['column'] >= 1 for d in matches))
        if message:
            self.assertTrue(any(message in d['message'] for d in matches), matches)
        return matches

    def test_nominal_intent_arguments_remain_distinct(self):
        common = ('module A {public intent Tag<type T>:list<T>} '
                  'module Need<intent T:A.Tag<Text>> {} ')
        self.accepted(common+'instance good=Need<A.Tag<Text>>')
        self.rejected(common+'instance bad=Need<A.Tag<Integer>>', 'E_CONSTRAINT')

    def test_generic_alias_carrier_sees_own_formals(self):
        self.accepted('module A {public record S {id:Text} '
                      'public resource R of S {identity(id) supplied} '
                      'public intent Ref<target T:resource>:identity<T> {existence governed} '
                      'public record Bound {target:Ref<R>} '
                      'public predicate P(value:Bound)=value.target.id == "key"}')

    def test_unapplied_shape_constraint_preserves_family(self):
        self.accepted('module A {public value Pair<type T> {value:T} '
                      'public intent TextPair=Pair<Text> '
                      'public trait Wrapped<intent S:Pair> {use S as pair} '
                      'public record Good conforms Wrapped<TextPair> {}}')
        self.rejected('module A {public value Pair<type T> {value:T} '
                      'public intent Wrong=Text '
                      'public trait Wrapped<intent S:Pair> {use S as pair} '
                      'public record Bad conforms Wrapped<Wrong> {}}', 'E_CONSTRAINT')

    def test_closed_scopes_and_unknown_names(self):
        self.rejected('module A { public type T = Missing }', 'E_NAME', 'Missing')
        self.rejected('module A {} module A {}', 'E_DUPLICATE')
        self.rejected('module A { public record R {x:Text} } module B { type T=R }', 'E_NAME')

    def test_import_export_alias_identity(self):
        resolver, _ = self.accepted({
            'a.garns': 'export module A { public record R {x:Text} }',
            'b.garns': 'import "a.garns" as pkg select {export A as B} export pkg.A as C',
            'c.garns': 'import "b.garns" as middle select {B, C} module D {type X=B.R type Y=C.R}',
        })
        exports = resolver.exports[Path('/virtual/b.garns')]
        self.assertIs(exports['B'].symbol, exports['C'].symbol)

    def test_nonexported_and_missing_import(self):
        self.rejected({'a.garns': 'module Hidden {}',
                       'b.garns': 'import "a.garns" as a select {Hidden}'}, 'E_NOT_EXPORTED')
        self.rejected('import "missing.garns" as p', 'E_IMPORT_MISSING')

    def test_cycles_and_collisions(self):
        self.rejected({'a.garns': 'import "b.garns" as p',
                       'b.garns': 'import "a.garns" as q'}, 'E_IMPORT_CYCLE')
        self.rejected({'a.garns': 'export module A {}',
                       'b.garns': 'module A {} import "a.garns" as p select {A}'}, 'E_DUPLICATE')
        self.rejected('module A {} export A, A', 'E_DUPLICATE_EXPORT')

    def test_member_visibility(self):
        self.accepted('module A { public type T=Text private type H=T }')
        self.rejected('module A { private type H=Text } module B {type T=A.H}', 'E_VISIBILITY')
        self.rejected('module A {protected type H=Text} module B {type T=A.H}', 'E_VISIBILITY')
        self.accepted('module A {protected type H=Text} module B inherits A {type T=H}')

    def test_template_arity_and_instantiation(self):
        self.accepted('module Box<type T> { public type Item=T } instance x=Box<Text>')
        self.rejected('module Box<type T> {} instance x=Box', 'E_ARITY')
        self.rejected('module Box<type T> {} instance x=Box<Text,Integer>', 'E_ARITY')
        self.rejected('module Box {} instance x=Box<Text>', 'E_ARITY')

    def test_inherited_template_arguments(self):
        self.accepted('module Base<type T> {public type V=T} '
                      'module Child<type U> inherits Base<U> {} instance x=Child<Text>')
        self.rejected('module Base<type T> {} module Bad inherits Base {}', 'E_ARITY')
        self.rejected('module Bad inherits Missing {}', 'E_NAME')
        self.rejected('module M {public type T=Text} module Bad inherits M.T {}', 'E_TEMPLATE_KIND')

    def test_argument_kinds(self):
        self.rejected('module M<module D> {} instance x=M<Text>', 'E_ARGUMENT_KIND')
        self.rejected('module M<target R> {} module A {} instance x=M<A>', 'E_ARGUMENT_KIND')
        self.rejected('module M<record R> {} instance x=M<Text>', 'E_ARGUMENT_KIND')
        self.rejected('module M<intent I> {} instance x=M<Text>', 'E_ARGUMENT_KIND')
        self.rejected('module M<policy P> {} instance x=M<Text>', 'E_ARGUMENT_KIND')
        self.rejected('module A {public record R {id:Text}} '
                      'module B {public type T=identity<A.R>}', 'E_ARGUMENT_KIND')

    def test_defaults_and_constraint_parameter_order(self):
        self.accepted('module M<type T=Text> {public type V=T} instance x=M')
        self.accepted('module Signature {public type T=Text} '
                      'module M<module Signature:Signature.Surface> '
                      '{public type T=Signature.T} instance x=M<Signature>')

    def test_substitution_and_dependent_members(self):
        self.accepted('module D {public type T=Text} '
                      'module M<module X> {public type V=X.T} instance x=M<D>')
        errors = self.rejected('module D {} module M<module X> {public type V=X.Missing} '
                               'instance bad=M<D>', 'E_MEMBER', 'Missing')
        self.assertTrue(any(any(n['declaration'] == 'bad' for n in d['related']) for d in errors))
        _, report = self.accepted('module M<module X> {public type V=X.Future}')
        self.assertTrue(report['dependent_obligations'])
        self.assertFalse(report['complete'])

    def test_surface_constraints(self):
        self.accepted('module S {public type T=Text} module D {public type T=Text} '
                      'module M<module X:S.Surface> {} instance x=M<D>')
        self.rejected('module S {public type T=Text} module D {} '
                      'module M<module X:S.Surface> {} instance x=M<D>', 'E_CONSTRAINT')
        self.rejected('module S {public type T=Text} module D {public type T=Integer} '
                      'module M<module X:S.Surface> {} instance x=M<D>', 'E_CONSTRAINT')

    def test_nominal_intent_constraint(self):
        self.accepted('module D {public intent Positive:Integer requires value>0 '
                      'public intent More:Positive} module M<type T:D.Positive> {} '
                      'instance x=M<D.More>')
        self.rejected('module D {public intent Positive:Integer requires value>0} '
                      'module M<type T:D.Positive> {} instance x=M<Integer>', 'E_CONSTRAINT')

    def test_resource_instance_identity(self):
        common = ('module Data {public record Shape {id:Text} '
                  'public resource R of Shape {identity(id) supplied}} '
                  'module M<component D:Data.Surface,target T:D.R> {} '
                  'instance left=Data instance right=Data ')
        self.accepted(common + 'instance ok=M<left,left.R>')
        self.rejected(common + 'instance bad=M<left,right.R>', 'E_CONSTRAINT')

    def test_module_identity_requirement(self):
        common = ('module Data {} module Uses<public component D:Data.Surface> {} '
                  'module Consumer<component D:Data.Surface,module A:Uses.Surface> '
                  '{ require module A.D == D } instance a=Data instance b=Data '
                  'instance uses=Uses<a> ')
        self.accepted(common+'instance ok=Consumer<a,uses>')
        self.rejected(common+'instance bad=Consumer<b,uses>', 'E_INSTANCE_IDENTITY')

    def test_override_and_final(self):
        common = 'module Base {public replaceable policy Allow(x:Text):true} '
        self.accepted(common+'module Child inherits Base {public override policy Allow(x:Text):false}')
        self.rejected(common+'module Child inherits Base {public policy Allow(x:Text):false}',
                      'E_OVERRIDE_REQUIRED')
        self.rejected('module Child {public override policy Missing:true}', 'E_OVERRIDE_MISSING')
        self.rejected('module Base {public final policy Allow:true} '
                      'module Child inherits Base {public override policy Allow:false}',
                      'E_OVERRIDE_FORBIDDEN')
        self.rejected(common+'module Child inherits Base {public override policy Allow(x:Integer):false}',
                      'E_OVERRIDE_CONTRACT')

    def test_inheritance_cycle_and_ambiguity(self):
        self.rejected('module A inherits B {} module B inherits A {}', 'E_INHERITANCE_CYCLE')
        self.rejected('module A {public type T=Text} module B {public type T=Integer} '
                      'module C inherits A,B {public type X=T}', 'E_AMBIGUOUS')

    def test_unknown_expression_names_fields_and_lexical_locals(self):
        self.rejected('module M {public predicate P(x:Text)=typo}', 'E_NAME', 'typo')
        self.rejected('module M {public record R {x:Text} public predicate P(r:R)=r.typo}',
                      'E_MEMBER', 'typo')
        self.accepted('module M {public predicate P(x:Text)=length(x)>0}')
        self.rejected('module M {public predicate P()=x public predicate Q(x:Text)=true}', 'E_NAME')

    def test_dependent_base_timing(self):
        common = ('module Base {public replaceable policy P:true} '
                  'module Other {} module Child<module Parent> inherits Parent '
                  '{ public override policy P:false } ')
        self.accepted(common + 'instance ok=Child<Base>')
        self.rejected(common + 'instance bad=Child<Other>', 'E_OVERRIDE_MISSING')
        self.rejected('module X<module P> inherits Missing {}', 'E_NAME')

    def test_nested_repeated_instances_remain_distinct(self):
        common = ('module Data {public record S {id:Text} '
                  'public resource R of S {identity(id) supplied}} '
                  'assembly App {instance data=Data} instance one=App instance two=App '
                  'module Need<component D:Data.Surface,target R:D.R> {} ')
        self.accepted(common + 'instance ok=Need<one.data,one.data.R>')
        self.rejected(common + 'instance bad=Need<one.data,two.data.R>', 'E_CONSTRAINT')

    def test_identity_role_ownership_and_kind(self):
        common = ('module Data {public record S {id:Text; owner:identity<R>} '
                  'public resource R of S {identity(id) supplied}} '
                  'module Need<target R:resource,role Owner:R.IdentityRole> {} '
                  'instance a=Data instance b=Data ')
        self.accepted(common + 'instance ok=Need<a.R,a.R.owner>')
        self.rejected(common + 'instance bad=Need<a.R,b.R.owner>', 'E_CONSTRAINT')
        self.rejected(common + 'instance bad=Need<a.R,a.R.id>', 'E_CONSTRAINT')

    def test_policy_signature_constraint(self):
        common = ('module Data {public record S {id:Text} '
                  'public resource R of S {identity(id) supplied}} '
                  'instance a=Data instance b=Data '
                  'module Policies {public policy A(x:identity<a.R>):true '
                  'public policy B(x:identity<b.R>):true} '
                  'module Need<target R:resource,policy Read:row(R)> {} ')
        self.accepted(common+'instance ok=Need<a.R,Policies.A>')
        self.rejected(common+'instance bad=Need<a.R,Policies.B>', 'E_CONSTRAINT')

    def test_field_defaults_keys_and_structural_type_references(self):
        self.rejected('module M {public operation f(x:{field:Missing}) {}}', 'E_NAME')
        self.rejected('module M {public operation f(x:Text default missing) {}}', 'E_NAME')
        self.rejected('module M {public extern resource R {identity Missing}}', 'E_NAME')
        self.rejected('module M {public record S {id:Text} '
                      'public resource R of S {identity(typo) supplied}}', 'E_MEMBER')
        self.rejected('module M {public record S {id:Text} public resource R of S '
                      '{identity(id) supplied unique(id) when row.typo}}', 'E_MEMBER')

    def test_aliases_preserve_instance_identity(self):
        resolver, _ = self.accepted({'a.garns':
            'module D {} instance selected=D export selected as first, selected as second'})
        exports = resolver.exports[Path('/virtual/a.garns')]
        first = resolver.dereference(exports['first'], resolver.files[Path('/virtual/a.garns')], {})
        second = resolver.dereference(exports['second'], resolver.files[Path('/virtual/a.garns')], {})
        self.assertEqual(first.identity(), second.identity())

    def test_final_authority_clause_survives_override(self):
        common = ('module Base {public replaceable operation write() '
                  '{final authority {false}}} ')
        self.rejected(common+'module Child inherits Base {public override operation write() '
                      '{authority {true}}}', 'E_FINAL_CLAUSE')
        self.accepted(common+'module Child inherits Base {public override operation write() '
                      '{final authority {false}}}')

    def test_identity_identifier_does_not_capture_instance(self):
        self.accepted('module Data {} module Uses<module D:Data.Surface> {} '
                      'assembly App {instance identity=Data instance use=Uses<identity>}')
        self.accepted('module Data {public record S {id:Text} public resource R of S '
                      '{identity(id) supplied}} instance identity=Data '
                      'module Uses {public type Ref=identity<identity.R>}')

    def test_associated_target_names_have_target_kind(self):
        self.accepted('module P {public signature Port {associated target Object:external resource '
                      'method get(object:identity<Object>) returns Bytes}}')

    def test_private_base_implementation_is_definition_bound(self):
        self.accepted('module Base {private type Hidden=Text public type Visible=Hidden} '
                      'module Child inherits Base {}')
        self.rejected('module Base {private type Hidden=Text} '
                      'module Child inherits Base {public type Leak=Hidden}', 'E_VISIBILITY')

    def test_signature_conformance_is_checked(self):
        self.accepted('module M {public signature Key {key:Text} '
                      'public extern resource R conforms Key {identity Text}}')
        self.rejected('module M {public signature Key {key:Integer} '
                      'public extern resource R conforms Key {identity Text}}', 'E_CONFORMANCE')

    def test_throws_and_rule_identifiers_are_checked(self):
        self.rejected('module M {public signature P {method f() returns Text throws Missing}}',
                      'E_NAME')
        self.rejected('module M {public record S {x:Text rule {missing}}}', 'E_NAME')

    def test_alias_resource_types_keep_receiver_instance(self):
        common = ('module Data {public record S {id:Text} '
                  'public resource R of S {identity(id) supplied} public type Link=identity<R>} '
                  'instance a=Data instance b=Data module Need<type T:a.Link> {} ')
        self.accepted(common+'instance ok=Need<a.Link>')
        self.rejected(common+'instance bad=Need<b.Link>', 'E_CONSTRAINT')

    def test_related_declarations_and_exact_location(self):
        errors = self.rejected('module A {private type Hidden=Text}\n'
                               'module B {public type T=A.Hidden}', 'E_VISIBILITY')
        self.assertEqual(errors[0]['line'], 2)
        self.assertTrue(errors[0]['related'])


if __name__ == '__main__':
    unittest.main()

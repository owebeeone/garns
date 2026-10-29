"""Static-only native CST roles reject suffixes before lookup or substitution."""
import importlib.util
from pathlib import Path
import unittest
from garns.parser import parse_document
from garns.frontend.resolver import Resolver
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity
from garns.cst import children, static_names, static_path_uses, require_static_names, CSTError
from garns.frontend.collection_queries import origin

class StaticPathCases:
    def documents(self, source):
        path=Path('static-shape-synthetic.garns').resolve()
        return {path:parse_document(source,str(path),engine=self.engine)}

    def rejected(self, source, offending):
        documents=self.documents(source)
        report=Resolver(documents).run()
        errors=[d for d in report['diagnostics'] if d['code']=='E_STATIC_PATH']
        self.assertTrue(errors,report['diagnostics'])
        offset=source.index(offending)
        line=source.count('\n',0,offset)+1
        column=offset-source.rfind('\n',0,offset)
        self.assertTrue(any((d['line'],d['column'])==(line,column)for d in errors),errors)
        self.assertFalse(any(d['code']=='E_INTERNAL'for d in report['diagnostics']))
        collection=collect_modules(documents)
        self.assertFalse(collection.passed)
        candidate=[d for d in collection.diagnostics if d.code=='E_COLLECT_STATIC_PATH']
        self.assertTrue(any((d.origin.site.line,d.origin.site.column)==(line,column)for d in candidate),candidate)

    def test_field_binding_labels_reject_all_nonstatic_suffixes(self):
        for label in ['x()','x[0]','x::<Integer>']:
            with self.subTest(label=label):
                self.rejected('module M {\nrecord R{x:Integer}\noperation P(){effects{new R{'+label+' =1}}}}',label)

    def test_alias_as_rejects_call_index_and_application(self):
        for target in ['A()','A[0]','A::<Integer>']:
            with self.subTest(target=target):
                self.rejected('module A<type T>{}\nalias '+target+' as B',target)

    def test_keys_dependencies_and_configuration_slots(self):
        cases=[
            ('module M{record R{x:Integer} resource Rows of R{identity(x()) supplied}}','x()'),
            ('module M{record R{x:Integer} source S of R{key(x[0])}}','x[0]'),
            ('module M{record R{x:Integer} source S of R{key(x)} query Read(){depends{S::<Integer>} select{S}}}','S::<Integer>'),
            ('world App{} create App as app build mainBuild{world app()}','app()'),
            ('module M{} create M as app deployment mainDeployment{binding app[0] with read}','app[0]'),
            ('module A{} module B{shared inherit A()}','A()'),
        ]
        for source,offending in cases:
            with self.subTest(offending=offending,source=source):
                self.rejected(source,offending)

    def test_shape_errors_are_hard_even_in_unused_generic_specializations(self):
        self.rejected('module P{} module F<module M>{} '
                      'specialize<module M> module F::<M>{alias M() as Invalid} '
                      'create F::<P> as selected','M()')

    def test_plain_dotted_labels_and_alias_controls(self):
        for source in [
            'module M{record Address{x:Integer} record R{address:Address} operation P(){effects{new R{address.x=1}}}}',
            'module A{} alias A as B create B as selected',
            'module Box<type T>{public type Item=T} alias Applied=Box::<Integer>; create Applied as selected',
        ]:
            with self.subTest(source=source):
                documents=self.documents(source)
                self.assertEqual(Resolver(documents).run()['diagnostics'],[])
                collection=collect_modules(documents)
                self.assertTrue(collection.passed,collection.diagnostics)
                result=create_components(collection)
                self.assertFalse([d for d in result.diagnostics if d.severity is Severity.ERROR],result.diagnostics)

    def test_dynamic_lineage_remains_conservative_and_placement_wildcard_is_sibling(self):
        document=next(iter(self.documents('alias Result=Rows::<Integer>().field;').values()))
        self.assertEqual(list(static_path_uses(document['root'])),[])
        pending=[document['root']];path=None
        while pending:
            node=pending.pop()
            if node.get('node')=='path':path=node;break
            pending.extend(children(node))
        self.assertIsNone(static_names(path))
        self.assertIsNone(origin(path,{},None))
        with self.assertRaises(CSTError):require_static_names(path)
        document=next(iter(self.documents('deployment D{authority Zones.Eu for app.*}').values()))
        paths=[require_static_names(node)for node,role in static_path_uses(document['root'])]
        self.assertIn(('Zones','Eu'),paths)
        self.assertIn(('app',),paths)

class PythonStaticPathTests(StaticPathCases,unittest.TestCase):
    engine='python'

@unittest.skipUnless(importlib.util.find_spec('_garns_native'),'optional native wheel not installed')
class NativeStaticPathTests(StaticPathCases,unittest.TestCase):
    engine='native'

class InventoryStaticAdmissionTests(unittest.TestCase):
    def test_accounting_rejects_nonstatic_keys_before_extracting_names(self):
        import tempfile
        from tools.check_public_inventory import declarations
        from garns.parser import ValidationError
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/'schema.garns'
            source='module M{\nrecord R{x:Integer} resource Rows of R{identity(x()) supplied}}'
            path.write_text(source,encoding='utf-8')
            with self.assertRaises(ValidationError) as caught:
                declarations(Path(folder))
            self.assertEqual(caught.exception.line,2)
            self.assertEqual(caught.exception.column,source.splitlines()[1].index('x()')+1)
            self.assertIn(str(path),str(caught.exception))
            path.write_text(source.replace('x()','x'),encoding='utf-8')
            authored=declarations(Path(folder))
            self.assertEqual(authored[(path.resolve(),'M','Rows')]['key_fields'],['x'])

if __name__=='__main__':
    unittest.main()

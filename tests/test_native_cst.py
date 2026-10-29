"""Direct native CST views; no reconstructed compatibility syntax."""
import unittest
from types import MappingProxyType
from garns.parser import make_parser, parse_text, tree_document
from garns.cst import (children, scalar, boolean_chain, reference_spine,
                       call_arguments, static_names, body_items, parameter_kind,
                       conformance_types, declaration_clause)

class NativeCSTTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def nodes(self, source, kind):
        root = tree_document(parse_text(source, self.parser), source, 'synthetic.garns')['root']
        def walk(node):
            if node.get('node') == kind:
                yield node
            for child in children(node):
                yield from walk(child)
        return list(walk(root))

    def test_reference_roles_and_named_argument_rhs(self):
        node = self.nodes('alias A=M.Factory::<Integer>.field(label=1)[0];', 'path')[0]
        view = reference_spine(node)
        self.assertEqual(view.name, 'M')
        self.assertEqual([step.kind for step in view.steps],
                         ['member','application','member','call','index'])
        actual = call_arguments(view.steps[3])[0]
        self.assertEqual(actual.name, 'label')
        self.assertEqual(scalar(actual.syntax)['node'], 'number')
        self.assertIsNone(static_names(node))
        self.assertEqual(reference_spine(MappingProxyType(node)), view)

    def test_boolean_chain_preserves_exists_scope(self):
        node = self.nodes('module M{predicate P()=true and exists Rows row where row.ok or false;}',
                          'boolean_sequence')[0]
        operands, operators = boolean_chain(node)
        self.assertEqual(operators, ('and',))
        self.assertEqual(operands[1]['node'], 'exists_expr')
        self.assertIs(operands[0], children(node)[0])

    def test_owned_body_ignores_conformance_field_block(self):
        nodes = self.nodes('module M{record R conforms T {} {y:Text}}', 'record_decl')
        self.assertEqual([n['node'] for n in body_items(nodes[0])], ['field_decl'])
        self.assertEqual(children(body_items(nodes[0])[0], 'name')[0]['children'][0]['text'], 'y')

    def test_module_parameter_kinds(self):
        nodes = self.nodes('module F<module M,module Family<type T>>{}', 'template_parameter')
        self.assertEqual(parameter_kind(nodes[0]), 'module')
        self.assertEqual(parameter_kind(nodes[1]), 'module_family')

    def test_owning_conformance_and_body_clauses(self):
        node = self.nodes('module M{record R conforms T {} {conforms U item:Integer}}', 'record_decl')[0]
        self.assertEqual([static_names(target) for target in conformance_types(node)], [('T',),('U',)])
        resource = self.nodes('module M{resource Rows of R target_name Naming {identity(id) supplied}}', 'resource_decl')[0]
        self.assertEqual(declaration_clause(resource,'target_name_clause')['node'], 'target_name_clause')
        self.assertEqual(declaration_clause(resource,'identity_clause')['node'], 'identity_clause')

    def test_long_flat_boolean_chain_does_not_consume_nesting_budget(self):
        source = 'module M{predicate P()='+(' or '.join('x=='+str(i) for i in range(300)))+';}'
        node = self.nodes(source,'boolean_sequence')[0]
        operands,operators = boolean_chain(node)
        self.assertEqual(len(operands),300)
        self.assertEqual(operators,('or',)*299)
        pending=[(node,1)];maximum=0
        while pending:
            current,depth=pending.pop()
            maximum=max(maximum,depth)
            pending.extend((child,depth+1) for child in children(current))
        self.assertLess(maximum,10)

if __name__ == '__main__':
    unittest.main()


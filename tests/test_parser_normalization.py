"""Early duplicate forest normalization preserves syntax and bounded parsing."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

from garns.parser import make_parser, parse_text, tree_document, ValidationError


ROOT = Path(__file__).resolve().parents[1]


class ParserNormalizationTests(unittest.TestCase):
    def test_exact_public_template_examples_parse_with_bounded_forest(self):
        # A subprocess deadline protects the runner from the original Cartesian
        # forest expansion; this exact unchanged public document triggered it.
        code = """import json,re
from pathlib import Path
from garns.parser import make_parser,parse_text
source='\\n'.join(re.findall(r'```garns\\n(.*?)```',Path('TEMPLATES.md').read_text(encoding='utf-8'),re.S))
tree=parse_text(source,make_parser())
print(json.dumps({'root':str(tree.data),'nodes':sum(1 for _ in tree.iter_subtrees()),'bytes':len(source)}))
"""
        result = subprocess.run([sys.executable, '-B', '-c', code], cwd=ROOT,
                                capture_output=True, text=True, timeout=20)
        self.assertEqual(result.returncode, 0, result.stderr)
        summary = json.loads(result.stdout)
        self.assertEqual(summary['root'], 'start')
        self.assertGreater(summary['bytes'], 1000)
        self.assertLess(summary['nodes'], 1000)

    def test_normalized_reference_shapes_preserve_tokens_and_positions(self):
        source = 'module M<type T> {alias A=Outer<list<T>>; concept C = supports(A<Text>.check(1))}'
        document = tree_document(parse_text(source), source, 'synthetic.garns')
        def walk(node):
            if 'token' in node:
                self.assertEqual(source[node['span']['start']:node['span']['end']], node['text'])
            for child in node.get('children', []):
                walk(child)
        walk(document['root'])
        self.assertNotIn('_ambig', json.dumps(document))
        self.assertNotIn('applied_reference', json.dumps(document))

    def test_real_ambiguity_remains_an_error(self):
        with self.assertRaisesRegex(ValidationError, 'ambiguous syntax'):
            parse_text('concept C = evaluate(A<B>-C)')
        parse_text('concept C = evaluate((A<B>) - C)')
        parse_text('concept C = evaluate((A < B) > (-C))')
        with self.assertRaisesRegex(ValidationError, 'ambiguous syntax'):
            parse_text('x', make_parser('start: a | b\n a: "x"\n b: "x"'))


if __name__ == '__main__':
    unittest.main()

"""Crash-prone depth cases always execute in a deadline-limited subprocess."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[3]
CHILD = r'''import hashlib,json,sys
from garns.parser import parse_document
mode,count=sys.argv[1],int(sys.argv[2])
if mode == "grouped":
 source="concept Deep = evaluate("+"("*count+"true"+")"*count+")"
else:
 source="concept Deep = evaluate("+" and ".join(["true"]*count)+")"
if mode == "malformed": source += " ?"
try:
 document=parse_document(source,"synthetic")
 serialized=json.dumps(document,sort_keys=True)
 maximum=0; pending=[(document["root"],1)]
 while pending:
  current,depth=pending.pop();maximum=max(maximum,depth)
  pending.extend((child,depth+1) for child in current.get("children",()) if "node" in child)
 print(json.dumps({"valid":True,"json_bytes":len(serialized),"max_depth":maximum,
                   "document_sha256":hashlib.sha256(serialized.encode()).hexdigest()}))
except Exception as error:
 print(json.dumps({"type":type(error).__name__,"message":str(error),
                   "offset":getattr(error,"offset",None),"line":getattr(error,"line",None),
                   "column":getattr(error,"column",None)}))
'''

class SafetyTests(unittest.TestCase):
    def child(self, mode, count):
        result = subprocess.run([sys.executable, '-c', CHILD, mode, str(count)],
            capture_output=True, text=True, timeout=15, cwd=ROOT)
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def test_large_flat_boolean_chains_parse_and_serialize(self):
        for count in (1500, 5000):
            results = [self.child('chain', count) for _ in range(2)]
            self.assertEqual(results[0], results[1])
            self.assertTrue(results[0]['valid'])
            self.assertGreater(results[0]['json_bytes'], 0)
            self.assertLess(results[0]['max_depth'], 128)

    def test_nested_grouping_is_safe_and_small_documents_still_serialize(self):
        self.assertEqual(self.child('grouped', 500)['type'], 'ParserLimitError')
        self.assertTrue(self.child('chain', 20)['valid'])

    def test_deep_malformed_syntax_precedes_the_depth_limit(self):
        results = [self.child('malformed', 5000) for _ in range(2)]
        self.assertEqual(results[0], results[1])
        self.assertEqual(results[0]['type'], 'ValidationError')
        self.assertTrue(results[0]['message'].startswith('invalid syntax at '))

    def test_malformed_locations_match_full_document_entrypoints(self):
        from garns.parser import parse_document, ValidationError
        sources = ['module M {', 'module M {} ?', 'module M { alias A="café 😊" }\r\n?', 'module M { alias A="unterminated', 'module M { /* unfinished', 'alias A=F[Integer;', 'module M { alias A=1 + }', 'concept C=evaluate(true and )', 'module M {\r\n\t?\r\n}']
        for source in sources:
            with self.subTest(source=source), self.assertRaises(ValidationError) as caught:
                parse_document(source)
            error = caught.exception
            self.assertEqual(error.line, source.count("\n", 0, error.offset) + 1)
            self.assertEqual(error.column, error.offset - source.rfind("\n", 0, error.offset))

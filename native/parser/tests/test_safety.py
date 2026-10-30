"""Crash-prone depth cases always execute in a deadline-limited subprocess."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[3]
CHILD = r'''import hashlib,json,sys
from garns.parser import parse_document
engine,mode,count=sys.argv[1],sys.argv[2],int(sys.argv[3])
if mode == "grouped":
 source="concept Deep = evaluate("+"("*count+"true"+")"*count+")"
else:
 source="concept Deep = evaluate("+" and ".join(["true"]*count)+")"
if mode == "malformed": source += " ?"
try:
 document=parse_document(source,"synthetic",engine=engine)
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

@unittest.skipUnless(importlib.util.find_spec('_garns_native'), 'optional native wheel not installed')
class SafetyTests(unittest.TestCase):
    def child(self, engine, mode, count):
        result = subprocess.run([sys.executable, '-c', CHILD, engine, mode, str(count)],
            capture_output=True, text=True, timeout=15, cwd=ROOT)
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def test_large_flat_boolean_chains_parse_and_serialize(self):
        for count in (1500, 5000):
            results = [self.child(engine, 'chain', count) for engine in ('native', 'python')]
            self.assertEqual(results[0], results[1])
            self.assertTrue(results[0]['valid'])
            self.assertGreater(results[0]['json_bytes'], 0)
            self.assertLess(results[0]['max_depth'], 128)

    def test_nested_grouping_is_safe_and_small_documents_still_serialize(self):
        for engine in ('native', 'python'):
            with self.subTest(engine=engine):
                self.assertEqual(self.child(engine, 'grouped', 500)['type'], 'ParserLimitError')
                self.assertTrue(self.child(engine, 'chain', 20)['valid'])

    def test_deep_malformed_syntax_precedes_the_depth_limit(self):
        results = [self.child(engine, 'malformed', 5000) for engine in ('native', 'python')]
        self.assertEqual(results[0], results[1])
        self.assertEqual(results[0]['type'], 'ValidationError')
        self.assertTrue(results[0]['message'].startswith('invalid syntax at '))

    def test_malformed_locations_match_full_document_entrypoints(self):
        code = 'import json\nfrom garns.parser import parse_document\nsources=[\'module M {\',\'module M {} ?\', \'module M { alias A="caf\\u00e9 \\U0001f60a" }\\r\\n?\',\n         \'module M { alias A="unterminated\', \'module M { /* unfinished\',\n         \'alias A=F[Integer;\', \'module M { alias A=1 + }\',\n         \'concept C=evaluate(true and )\', \'module M {\\r\\n\\t?\\r\\n}\']\nresults=[]\nfor source in sources:\n pair=[]\n for engine in (\'native\',\'python\'):\n  try: parse_document(source,engine=engine);pair.append(\'accepted\')\n  except Exception as e:pair.append([type(e).__name__,str(e),e.offset,e.line,e.column])\n results.append(pair)\nprint(json.dumps(results))'
        result=subprocess.run([sys.executable,'-c',code],capture_output=True,text=True,
                              timeout=15,cwd=ROOT)
        self.assertEqual(result.returncode,0,result.stderr)
        for native,python in json.loads(result.stdout):
            self.assertEqual(native,python)

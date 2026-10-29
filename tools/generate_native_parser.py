"""Export the canonical strict LALR grammar to the optional native runtime.

Lark's private parse/lexer structures are pinned to requirements.txt. Unknown
regex FIRST-byte constructs deliberately use every byte; this optimization may
skip impossible candidates but never introduces a lexical priority decision.
"""
from pathlib import Path
from lark import Lark, __version__ as lark_version
from lark.parsers.lalr_analysis import LALR_Analyzer, Shift
import json, hashlib
root = Path(__file__).resolve().parents[1] / 'native' / 'parser'
grammar_path = root.parents[1] / 'garns' / 'grammar.lark'
if lark_version != '1.3.1':
    raise RuntimeError('native table export requires pinned Lark 1.3.1')
g = grammar_path.read_text(encoding='utf-8')
original = LALR_Analyzer.compute_lalr1_states

def strict(self):
    self.strict = True
    return original(self)
LALR_Analyzer.compute_lalr1_states = strict
p = Lark(g, parser='lalr', lexer='contextual', keep_all_tokens=True, propagate_positions=True, maybe_placeholders=False)
rules = p.rules
rule_ids = {r: i for i, r in enumerate(rules)}
names = sorted({str(r.origin.name) for r in rules} | {t.name for t in p.terminals} | {r.alias for r in rules if r.alias} | {'$END'})
ids = {n: i for i, n in enumerate(names)}
table = p.parser.parser._parse_table
from re import _parser as regex_parser
ALL = set(range(256))

def first_bytes(tokens):
    result = set()
    nullable = True
    for opcode, arg in tokens:
        name = str(opcode)
        if name in {'AT', 'ASSERT', 'ASSERT_NOT'}:
            continue
        if name == 'LITERAL':
            current = {chr(arg).encode('utf-8')[0]}
            empty = False
        elif name == 'IN':
            current = set()
            empty = False
            for op, item in arg:
                if str(op) == 'LITERAL':
                    current.add(chr(item).encode('utf-8')[0])
                elif str(op) == 'RANGE' and item[1] < 128:
                    current.update(range(item[0], item[1] + 1))
                else:
                    current = ALL.copy()
                    break
        elif name == 'BRANCH':
            options = [first_bytes(branch) for branch in arg[1]]
            current = set().union(*(v for v, n in options))
            empty = any((n for v, n in options))
        elif name == 'SUBPATTERN':
            current, empty = first_bytes(arg[-1]) if not arg[1] and (not arg[2]) else (ALL.copy(), True)
        elif name in {'MAX_REPEAT', 'MIN_REPEAT', 'POSSESSIVE_REPEAT'}:
            current, inner_empty = first_bytes(arg[-1])
            empty = arg[0] == 0 or inner_empty
        else:
            current = ALL.copy()
            empty = True
        result.update(current)
        if not empty:
            nullable = False
            break
    return (result, nullable)
terminals = []
for t in p.terminals:
    terminals.append({'name': ids[t.name], 'pattern': t.pattern.to_regexp().replace('\\/', '/'), 'ignore': t.name in p.ignore_tokens, 'first': sorted(first_bytes(regex_parser.parse(t.pattern.to_regexp()))[0])})
term_ids = {t.name: i for i, t in enumerate(p.terminals)}
lexers = []
callbacks = {}
for state in range(len(table.states)):
    lexer = p.parser.lexer.lexers[state]
    lexer._build_scanner()
    if lexer.callback:
        callbacks[state] = list(lexer.callback)
    lexers.append([term_ids[t.name] for t in lexer.terminals])
if callbacks:
    raise RuntimeError('Lexer callbacks require explicit port: ' + str(callbacks))
rows = []
for state in range(len(table.states)):
    rows.append(sorted(((ids[str(sym)], 0 if act is Shift else 1, target if act is Shift else rule_ids[target]) for sym, (act, target) in table.states[state].items())))
data = {'format_version': 1, 'generator_lark_version': lark_version, 'symbols': names, 'terminals': terminals, 'lexers': lexers, 'states': rows, 'rules': [{'origin': ids[str(r.origin.name)], 'kind': ids[r.alias or str(r.origin.name)], 'expand1': bool(r.options.expand1 and (not r.alias)), 'rhs': [(ids[str(s.name)], bool(not s.is_term and str(s.name).startswith('_'))) for s in r.expansion]} for r in rules], 'start': table.start_states['start'], 'end': table.end_states['start'], 'eof': ids['$END'], 'grammar_sha256': hashlib.sha256(g.encode()).hexdigest()}
(root / 'table.json').write_text(json.dumps(data, separators=(',', ':')), encoding='utf-8')
print(json.dumps({'symbols': len(names), 'terminals': len(terminals), 'rules': len(rules), 'states': len(rows), 'table_bytes': (root / 'table.json').stat().st_size, 'grammar_sha256': data['grammar_sha256']}))

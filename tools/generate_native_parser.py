"""Deterministic native tables from the one canonical GARNS grammar.

Lark's private parse/lexer structures are pinned to requirements.txt. Unknown
regex FIRST-byte constructs conservatively retain every byte. Lexer priority
always comes from the actual contextual lexer, never terminal sorting.
Importing this module does not compile a grammar or patch Lark.
"""
from collections import deque
import argparse
import hashlib
import json
import os
import tempfile
from pathlib import Path
from re import _parser as regex_parser
from unittest.mock import patch

from lark import Lark, __version__ as lark_version
from lark.parsers.lalr_analysis import LALR_Analyzer, Shift

ROOT = Path(__file__).resolve().parents[1]
GRAMMAR = ROOT / 'garns' / 'grammar.lark'
OUTPUT = ROOT / 'native' / 'parser' / 'table.json'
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

def canonical_states(table):
    """Number the reachable LR graph by deterministic symbol-ordered BFS."""
    start = table.start_states['start']
    order, identities = [], {start: 0}
    pending = deque([start])
    while pending:
        state = pending.popleft()
        order.append(state)
        edges = sorted(table.states[state].items(), key=lambda pair: str(pair[0]))
        for _symbol, (action, target) in edges:
            if action is Shift and target not in identities:
                identities[target] = len(identities)
                pending.append(target)
    if len(order) != len(table.states):
        raise RuntimeError('native export found unreachable LR states')
    return order, identities


def generate(grammar):
    """Compile strictly and return a JSON-compatible table without file effects."""
    if lark_version != '1.3.1':
        raise RuntimeError('native table export requires pinned Lark 1.3.1')
    original = LALR_Analyzer.compute_lalr1_states

    def strict(analyzer):
        analyzer.strict = True
        return original(analyzer)

    # Strict parser conflicts are errors. Lark strict=True additionally requires
    # an optional regex collision dependency, unrelated to LR determinism.
    # This scoped hook is restored even if grammar construction fails.
    with patch.object(LALR_Analyzer, 'compute_lalr1_states', strict):
        parser = Lark(grammar, parser='lalr', lexer='contextual', keep_all_tokens=True,
                      propagate_positions=True, maybe_placeholders=False)
    rules = sorted(parser.rules, key=lambda rule: (
        str(rule.origin.name), tuple((str(part.name), part.is_term) for part in rule.expansion),
        str(rule.alias or ''), bool(rule.options.expand1)))
    rule_ids = {rule: index for index, rule in enumerate(rules)}
    terminal_definitions = sorted(parser.terminals, key=lambda terminal: terminal.name)
    names = sorted({str(rule.origin.name) for rule in rules} |
                   {terminal.name for terminal in terminal_definitions} |
                   {str(rule.alias) for rule in rules if rule.alias} | {'$END'})
    symbol_ids = {name: index for index, name in enumerate(names)}
    terminals = []
    for terminal in terminal_definitions:
        pattern = terminal.pattern.to_regexp()
        terminals.append(dict(name=symbol_ids[terminal.name], pattern=pattern.replace(r'\/', '/'),
                              ignore=terminal.name in parser.ignore_tokens,
                              first=sorted(first_bytes(regex_parser.parse(pattern))[0])))
    terminal_ids = {terminal.name: index for index, terminal in enumerate(terminal_definitions)}
    table = parser.parser.parser._parse_table
    states, state_ids = canonical_states(table)
    lexers, rows = [], []
    for state in states:
        lexer = parser.parser.lexer.lexers[state]
        lexer._build_scanner()
        if lexer.callback:
            raise RuntimeError('lexer callbacks require an explicit native port: ' + str(list(lexer.callback)))
        # Keep this order exactly: sorting it changes contextual token selection.
        lexers.append([terminal_ids[terminal.name] for terminal in lexer.terminals])
        rows.append(sorted((symbol_ids[str(symbol)], 0 if action is Shift else 1,
                            state_ids[target] if action is Shift else rule_ids[target])
                           for symbol, (action, target) in table.states[state].items()))
    return dict(format_version=1, generator_lark_version=lark_version, symbols=names,
                terminals=terminals, lexers=lexers, states=rows,
                rules=[dict(origin=symbol_ids[str(rule.origin.name)],
                            kind=symbol_ids[str(rule.alias or rule.origin.name)],
                            expand1=bool(rule.options.expand1 and not rule.alias),
                            rhs=[(symbol_ids[str(part.name)], bool(not part.is_term and str(part.name).startswith('_')))
                                 for part in rule.expansion]) for rule in rules],
                start=state_ids[table.start_states['start']], end=state_ids[table.end_states['start']],
                eof=symbol_ids['$END'], grammar_sha256=hashlib.sha256(grammar.encode('utf-8')).hexdigest())


def encode(table):
    return json.dumps(table, separators=(',', ':'), ensure_ascii=True).encode('utf-8')


def main(argv=None):
    command = argparse.ArgumentParser(description=__doc__)
    command.add_argument('--output', type=Path, default=OUTPUT, help='artifact destination (default: native/parser/table.json)')
    command.add_argument('--check', action='store_true', help='fail on drift without modifying the artifact')
    options = command.parse_args(argv)
    table = generate(GRAMMAR.read_text(encoding='utf-8'))
    generated = encode(table)
    if options.check:
        if not options.output.is_file() or options.output.read_bytes() != generated:
            command.exit(1, 'native parser table is missing or stale; regenerate with tools/generate_native_parser.py\n')
    else:
        with tempfile.NamedTemporaryFile(dir=options.output.parent, prefix=options.output.name+'.',
                                         suffix='.tmp', delete=False) as temporary:
            temporary.write(generated)
            temporary_path = Path(temporary.name)
        try:
            os.replace(temporary_path, options.output)
        finally:
            temporary_path.unlink(missing_ok=True)
    print(json.dumps(dict(symbols=len(table['symbols']), terminals=len(table['terminals']),
                          rules=len(table['rules']), states=len(table['states']), table_bytes=len(generated),
                          grammar_sha256=table['grammar_sha256'], check=options.check)))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())

"""Bounded token-lookahead experiment; production grammar/runtime stay unchanged.

At an ambiguous '<', fork the existing deterministic parser state and feed
either APPLY_OPEN or the ordinary comparison token. Nested decisions are
handled the same way. This deliberately exposes ambiguity and branch costs;
it is not an accepted language policy or a production implementation.
"""
from pathlib import Path
import json
import re
import sys
import time
import subprocess

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from lark import Token
from garns.parser import make_parser


def probe(parser, source, branch_limit=64, step_limit=100_000):
    pending = [(parser.parse_interactive(''), 0, ())]
    accepted = []
    steps = forks = 0
    peak = 1
    patterns = {}
    started = time.perf_counter()
    while pending:
        machine, pos, decisions = pending.pop()
        while True:
            steps += 1
            if steps > step_limit:
                return dict(status='step-budget', steps=steps, forks=forks, peak=peak)
            if pos == len(source):
                try:
                    machine.feed_eof()
                    accepted.append(decisions)
                except Exception:
                    pass
                break
            state = machine.parser_state.position
            lexer = parser.parser.lexer.lexers[state]
            matches = []
            for terminal in lexer.terminals:
                pattern = '<' if terminal.name == 'APPLY_OPEN' else terminal.pattern.to_regexp()
                key = (terminal.name, pattern)
                if key not in patterns:
                    patterns[key] = re.compile(pattern)
                compiled = patterns[key]
                match = compiled.match(source, pos)
                if match:
                    matches.append((terminal.name, match.end()))
            if not matches:
                break
            kind, end = matches[0]
            if kind in parser.lexer_conf.ignore:
                pos = end
                continue
            choices = [(kind, end)]
            if source[pos] == '<':
                # Only the exact one-character operators branch; <= stays intact.
                choices = list(dict.fromkeys((k, e) for k, e in matches
                    if e == pos + 1 and k in {'APPLY_OPEN', 'LESSTHAN'})) or choices
            branches = []
            for kind, end in choices:
                trial = machine.copy() if len(choices) > 1 else machine
                try:
                    trial.feed_token(Token(kind, source[pos:end], start_pos=pos,
                                           end_pos=end, line=1, column=pos + 1,
                                           end_line=1, end_column=end + 1))
                except Exception:
                    continue
                trace = decisions + ((pos, kind),) if len(choices) > 1 else decisions
                branches.append((trial, end, trace))
            if not branches:
                break
            machine, pos, decisions = branches.pop()
            pending.extend(branches)
            forks += len(branches)
            peak = max(peak, len(pending) + 1)
            if peak > branch_limit:
                return dict(status='branch-budget', steps=steps, forks=forks, peak=peak)
    return dict(status='accepted' if accepted else 'rejected', parses=len(accepted),
                decisions=accepted, steps=steps, forks=forks, peak=peak,
                milliseconds=round((time.perf_counter() - started) * 1000, 3))


def main():
    grammar = subprocess.check_output(['git', 'show',
        'c257a84bac1b29d9447047b3758bb52b983d3545:garns/grammar.lark'],
        cwd=ROOT, text=True)
    parser = make_parser(grammar)
    fixtures = {
        'simple': 'module Box<type T> {} create Box<Integer> as b',
        'nested': 'module Box<type T> {} create Box<Box<Integer>> as b',
        'comparison': 'module M { predicate p(x:Integer,y:Integer) = x < y }',
        'chain': 'module M { predicate p(a:Integer,b:Integer,c:Integer) = a < b > c }',
        'boolean-actual': 'module B<value X:Boolean> {} create B<(3 > 2)> as b',
        'mixed': 'module M { predicate p(a:Integer,b:Integer) = F<Integer>(a) < b }',
        'ambiguous': 'module M { predicate p(a:Integer,b:Integer,c:Integer) = a < b > (c) }',
        'comment-string': 'module Box<value T:Text> {} create Box<"<not an angle>"> as b // >',
        'malformed': 'module Box<type T> {} create Box<Box<Integer> as b',
    }
    for name, source in fixtures.items():
        print(json.dumps(dict(case=name, **probe(parser, source))))
    for depth in (8, 32, 64):
        source = 'module Box<type T> {} create ' + 'Box<' * depth + 'Integer' + '>' * depth + ' as b'
        print(json.dumps(dict(case=f'nesting-{depth}', **probe(parser, source))))
    for count in (2, 4, 8):
        source = 'module M { predicate p() = ' + ' and '.join(['F<T>(x)'] * count) + ' }'
        result = probe(parser, source, step_limit=20_000)
        result.pop('decisions', None)
        print(json.dumps(dict(case=f'ambiguous-sites-{count}', **result)))


if __name__ == '__main__':
    main()

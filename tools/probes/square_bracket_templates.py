"""In-memory Python-only square-bracket compatibility probe, not production.

Legacy-valid test inputs are translated by their old concrete syntax tree,
not by blindly replacing comparison operators. Tests run against the new
grammar and existing semantic consumers. Explicit native execution is not
measured: parse_document is forced to Python in this experimental process.
Replacements are whitespace-padded to preserve original test-source offsets.
Token spellings/widths and CST shape assertions still need interpretation.
Nothing is rewritten on disk.
"""
from pathlib import Path
import argparse
import json
import sys
import unittest
import subprocess

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT), str(ROOT / 'tests')]
from lark import Token
import garns.parser as syntax


def bracket_grammar(text):
    text = text.replace('type_arguments: APPLY_OPEN template_argument ("," template_argument)* ">"',
                        'type_arguments: "[" template_argument ("," template_argument)* "]"')
    text = text.replace(' | "[" expr "]"', '')
    # The dedicated optional application overlaps prefix optional + list literal.
    # Probe translates existing optional applications to the retained prefix form.
    text = text.replace('     | KW_OPTIONAL APPLY_OPEN argument_type_expr ">" -> optional_generic\n', '')
    text = text.replace('template_parameters: "<" template_parameter ("," template_parameter)* ">"',
                        'template_parameters: "[" template_parameter ("," template_parameter)* "]"')
    start = text.index('// Delimiter-containing comparisons')
    end = text.index('FOR_LOOP.2:', start)
    text = text[:start] + text[end:]
    return text.replace('argument_type_expr', 'type_expr').replace('argument_expr', 'expr')


def migrate(source, old_parser):
    try:
        tree = old_parser.parse(source)
    except Exception:
        # No assertion of migration correctness for already-invalid fixtures.
        return source
    edits = {}
    for node in tree.iter_subtrees():
        if node.data not in {'type_arguments', 'template_parameters', 'optional_generic'}:
            continue
        tokens = [item for item in node.children if isinstance(item, Token)]
        opening = next(t for t in tokens if t.type in {'APPLY_OPEN', 'LESSTHAN'})
        closing = next(t for t in reversed(tokens) if str(t) == '>')
        optional = node.data == 'optional_generic'
        width = opening.end_pos - opening.start_pos
        edits[opening.start_pos] = (opening.end_pos, (' ' if optional else '[').ljust(width))
        edits[closing.start_pos] = (closing.end_pos, ' ' if optional else ']')
    for start, (end, value) in sorted(edits.items(), reverse=True):
        source = source[:start] + value + source[end:]
    return source


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--pattern', action='append')
    cli.add_argument('--report', type=Path)
    args = cli.parse_args()
    original_make = syntax.make_parser
    original_document = syntax.parse_document
    text = subprocess.check_output(['git', 'show',
        'c257a84bac1b29d9447047b3758bb52b983d3545:garns/grammar.lark'],
        cwd=ROOT, text=True)
    old = original_make(text)
    candidate = original_make(bracket_grammar(text))
    examples = {
        'nested': 'module Box[type T] {} create Box[Box[Integer]] as b',
        'partial-specialization': 'module Box[type T] {} specialize [type T] module Box[list[T]] {}',
        'boolean-comparison': 'module B[value X:Boolean] {} create B[3 > 2] as b',
        'index-and-comparison': 'module M { predicate p(a:Integer) = a[1] < 2 }',
        'mixed-arguments': 'alias X = F[Integer, "text", true, 4]',
    }
    syntax_checks = {}
    for name, source in examples.items():
        try:
            candidate.parse(source)
            syntax_checks[name] = True
        except Exception as exc:
            syntax_checks[name] = str(exc)
    parse = candidate.parse
    translated = 0

    def candidate_parse(source, *a, **kw):
        nonlocal translated
        replacement = migrate(source, old)
        translated += replacement != source
        return parse(replacement, *a, **kw)

    candidate.parse = candidate_parse
    syntax.make_parser = lambda grammar=None: candidate if grammar is None else original_make(grammar)

    def python_document(source, filename='<input>', *, engine=None):
        return original_document(source, filename, engine='python')

    syntax.parse_document = python_document
    suite = unittest.TestSuite()
    for pattern in args.pattern or ['test_generic_declarations.py', 'test_concept*.py', 'test_target_naming.py']:
        for directory in ('tests', 'legacy_tests'):
            suite.addTests(unittest.TestLoader().discover(str(ROOT / directory), pattern=pattern))
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    report = dict(strict_conflict_free=True, engine='python-only',
                  syntax_checks=syntax_checks,
                  translated_inputs=translated, tests=result.testsRun,
                  failures=[dict(test=t.id(), traceback=message) for t, message in result.failures],
                  errors=[dict(test=t.id(), traceback=message) for t, message in result.errors],
                  skipped=[dict(test=t.id(), reason=why) for t, why in result.skipped],
                  limitation='Whitespace-padded fixture translation preserves offsets; token widths/CST shapes need interpretation; native requests forced to Python.')
    if args.report:
        args.report.write_text(json.dumps(report, indent=2), encoding='utf-8')
    print(json.dumps({k: len(v) if isinstance(v, list) else v for k, v in report.items()}))


if __name__ == '__main__':
    main()

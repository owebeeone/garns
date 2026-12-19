"""From member root, in historical environment. Emit samples, never edit expectations."""
import contextlib
import io
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
from time import perf_counter_ns as clock

ENTRY = 'tests/analysis_fixtures/main.garns'


def child(count):
    from garns import analyzer, validator
    from garns.frontend import Resolver
    from garns.__main__ import main

    times = {}

    def timed(fn, key):
        def wrapper(*args, **kwargs):
            start = clock()
            value = fn(*args, **kwargs)
            times[key] += clock() - start
            return value
        return wrapper

    validator.load = timed(validator.load, "load_parse")
    Resolver.run = timed(Resolver.run, "analysis")
    analyzer.load = timed(analyzer.load, 'load_parse')
    analyzer.analyze = timed(analyzer.analyze, 'analysis')
    Resolver.report = timed(Resolver.report, 'report')
    for _ in range(count):
        times.update(load_parse=0, analysis=0, report=0)
        out = io.StringIO()
        start = clock()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
            status = main([mode_name, ENTRY, '--json'])
        total = clock() - start
        r = json.loads(out.getvalue())
        if mode_name == 'check':
            assert status == 1 and not r['passed'] and not r['complete']
            assert [(d['code'], d['line'], d['column']) for d in r['diagnostics']] == [
                ('E_WORLD_INCOMPLETE', 16, 11), ('E_WORLD_INCOMPLETE', 22, 11)]
        else:
            assert status == 0 and r['passed'] and r['complete'] and r['coverage_complete']
            assert [v['name'] for v in r['analysis_targets']] == ['mainBuild', 'mainDeployment']
            assert r['reference_edges'] and r['reference_inventory'] and not r['diagnostics']
        load, analysis, report = times.values()
        assert load and analysis >= report > 0
        print(json.dumps([load, analysis-report, report, total-load-analysis, total]))


def run(n):
    start = clock()
    raw = subprocess.check_output([sys.executable, __file__, str(n)], text=True)
    elapsed = clock() - start
    rows = [json.loads(line) for line in raw.splitlines()]
    assert len(rows) == n
    if n == 1:
        rows[0].append(elapsed)
    return rows


if __name__ == '__main__':
    if sys.flags.optimize or os.environ.get('GARNS_PARSER_ENGINE') != 'python':
        raise SystemExit('Enable assertions and select historical python engine')
    mode_name = os.environ.get('WORKLOAD', 'analyze')
    assert mode_name in ('check', 'analyze')
    if len(sys.argv) > 1:
        child(int(sys.argv[1]))
    else:
        assert Path(ENTRY).is_file()
        run(1)
        for mode, rows in [('cold', [run(1)[0] for _ in range(5)]),
                           ('repeat', run(10)[1:])]:
            for i, row in enumerate(rows):
                print(mode_name, mode, i+1, *row)
            print(mode_name, mode, 'median', *(statistics.median(c) for c in zip(*rows)))

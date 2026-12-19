"""Run from the member root with the matching native build. See verdict.gyld.py Performance for sample columns."""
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
    from garns.__main__ import main
    from garns import _snapshot
    original = _snapshot.load
    def load(*args, **kwargs):
        nonlocal loaded
        start = clock()
        result = original(*args, **kwargs)
        loaded = clock() - start
        return result
    _snapshot.load = load
    for _ in range(count):
        loaded = 0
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
        assert total >= loaded > 0
        print(json.dumps([loaded, total-loaded, total]))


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
    if sys.flags.optimize:
        raise SystemExit("Enable assertions")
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

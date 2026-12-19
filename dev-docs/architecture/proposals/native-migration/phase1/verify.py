"""Check evidence from member root against the pinned product tree."""
import ast
import csv
from hashlib import sha256
from pathlib import Path
from statistics import median
import subprocess

HERE = Path(__file__).resolve().parent
BASE = '554569bd5e54c6799c6df59f4c77c3c799c54f3f'


def verify():
    if not __debug__:
        raise SystemExit('Assertions required')
    subprocess.run(['git', 'diff', '--exit-code', BASE, '--', 'garns', 'native', 'tests',
                    'requirements.txt', 'requirements-module-model.txt'], check=True)
    paths = subprocess.check_output(['git', 'ls-files', 'garns/*.py'], text=True).splitlines()
    sources = {Path(s).relative_to('garns').with_suffix('').as_posix() for s in paths}
    with (HERE / 'routes.tsv').open() as stream:
        header, *rows = csv.reader(stream, delimiter='\t')
    assert len(rows) == len({r[0] for r in rows}) == 19
    covered = set()
    for row in rows:
        assert len(row) == len(header) and all(row)
        for pattern in row[1].split():
            matches = {s for s in sources if (s.startswith(pattern[:-1]) if pattern.endswith('*') else s == pattern)}
            assert matches, pattern
            covered |= matches
    assert covered == sources and len(sources) == 85, sources - covered
    for path in paths:
        ast.parse(Path(path).read_bytes())
    conf = Path('native/conformance')
    lines = (conf / 'phase6/reviews.tsv').read_text().splitlines()
    cases = {i: line.split('\t') for i, line in enumerate(lines, 1)
             if line.startswith('captured/scheduler_variadics/')}
    assert len(cases) == 54
    for i, (name, digest, decision, rules, reason) in cases.items():
        assert sha256((conf / 'cases' / name).read_bytes()).hexdigest() == digest
        assert decision == ('GAP' if i in (884, 886, 887) else 'CONFIRM')
    fixture = Path('tests/analysis_fixtures/main.garns')
    assert sha256(fixture.read_bytes()).hexdigest() == '524af7cb6cf1bb34b1545d4fb18482abd74d8d035e0654d137e39c4e002b973b'
    data = [s.split() for s in (HERE / 'samples.txt').read_text().splitlines()]
    for work in ('check', 'analyze'):
        for mode, count, width in [('cold', 5, 6), ('repeat', 9, 5)]:
            group = [row[2:] for row in data if row[:2] == [work, mode]]
            assert [r[0] for r in group] == [str(i+1) for i in range(count)] + ['median']
            samples = [list(map(int, r[1:])) for r in group]
            assert all(len(r) == width and min(r) > 0 for r in samples)
            assert all(sum(r[:4]) == r[4] for r in samples[:-1])
            assert [median(c) for c in zip(*samples[:-1])] == samples[-1]
    assert len(data) == 32
    print('19 routes, 85 package sources, 54 variadic decisions, 28 samples and 4 medians')


if __name__ == '__main__':
    verify()

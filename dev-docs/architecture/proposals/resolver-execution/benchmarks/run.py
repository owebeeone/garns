"""From this folder run python3 -B run.py /path/to/garns-wz-resolver-redesign/garns."""
from pathlib import Path
from statistics import median
import csv
import io
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
PIN = 'af2e6a4324f7d8d5a6394a643b5a5f6085ef6337'


def output(*args):
    return subprocess.check_output(args, cwd=MEMBER, text=True).strip()


def measure(target):
    subprocess.run(['cargo', 'build', '--release', '--offline', '--locked', '-p', 'garns_resolver',
                    '--target-dir', str(target)], cwd=MEMBER / 'native', check=True)
    deps = target / 'release' / 'deps'
    command = ['rustc', '--edition=2024', '-O', '-L', f'dependency={deps}']
    for name in ('garns_resolver', 'garns_syntax', 'garns_values'):
        library, = deps.glob(f'lib{name}-*.rlib')
        command.extend(['--extern', f'{name}={library}'])
    binary = target / 'resolve'
    subprocess.run(command + [str(HERE / 'resolve.rs'), '-o', str(binary)], check=True)
    return output(str(binary), '12')


def report(raw):
    results = {}
    for row in csv.DictReader(io.StringIO(raw)):
        if int(row['run']) > 0:
            key = row['case'], int(row['n'])
            results.setdefault(key, []).append(int(row['cold_ns']) / 1e6)
    print('case,n,minimum_ms,median_ms,maximum_ms')
    for name, n in [('length', 256), ('peel', 256), ('zip', 100)]:
        for size in (n, n * 4):
            times = results[name, size]
            if len(times) != 12:
                raise ValueError('Incomplete measurements')
            print(f'{name},{size},{min(times):.2f},{median(times):.2f},{max(times):.2f}')
        ratio = median(results[name, n * 4]) / median(results[name, n])
        print(f'{name} 4x growth {ratio:.3f}x', file=sys.stderr)


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    MEMBER = Path(sys.argv[1]).resolve()
    if output('git', 'rev-parse', 'HEAD') != PIN or output('gwz', '--root', str(MEMBER.parent), 'status', '--porcelain'):
        raise SystemExit('Baseline needs a clean GWZ lane at member ' + PIN)
    with tempfile.TemporaryDirectory(prefix='garns-timing-') as directory:
        report(measure(Path(directory)))

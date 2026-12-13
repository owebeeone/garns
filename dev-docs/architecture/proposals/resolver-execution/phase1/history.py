"""Read only the recorded local Git objects. No checkout or workspace mutation."""
from pathlib import Path
import re
import subprocess


def git(path, *args):
    return subprocess.check_output(['git', '--no-lazy-fetch', *args], cwd=path, text=True).strip()


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check_pair(root, pair):
    workspace, member = pair.split()
    for path, rev in [(root, workspace), (root / 'garns', member)]:
        require(re.fullmatch('[0-9a-f]{40}', rev) and git(path, 'rev-parse', rev + '^{commit}') == rev, pair)
    lock = git(root, 'show', workspace + ':gwz.conf/gwz.lock.yml')
    require(re.findall(r'^    commit: (\w+)$', lock, re.M) == [member], pair)
    require('    branch: resolver-redesign' in lock and '    dirty: false' in lock, workspace)
    return workspace, member


def step(root, previous, pair):
    workspace, member = check_pair(root, pair)
    for path, rev, parent in zip([root, root / 'garns'], [workspace, member], previous):
        require(git(path, 'show', '-s', '--format=%P', rev) == parent, rev)
    paths = git(root, 'diff', '--name-only', previous[0], workspace).splitlines()
    require(all(re.fullmatch(r'gwz\.conf/(gwz\.lock\.yml|markers/(conf-integrity\.yml|[a-f0-9-]+\.yaml))',
                             key) for key in paths), paths)
    changes = git(root / 'garns', 'diff', '--no-renames', '--numstat', previous[1], member)
    lines = 0
    for change in changes.splitlines():
        added, removed, name = change.split('\t')
        require(name in ('native/Cargo.toml', 'native/Cargo.lock') or
                name.startswith(('native/kernel/', 'native/engine/', 'native/conformance/phase1/')), name)
        if name.endswith('.rs'):
            lines += int(added)
    return (workspace, member), lines


def verify_history(root, evidence):
    root = Path(root)
    before = check_pair(root, evidence['base'])
    for key, count in [('decisions', 0), ('algebra', 994), ('chains', 989), ('growth', 296),
                       ('catalogue', 979), ('exits', 0), ('coverage', 0)]:
        before, actual = step(root, before, evidence[key])
        require(count == actual, key)
    print('Verified seven step pairs, scope and Rust counts.')
    return before


def verify_counts(lane, pair, sizes):
    root = Path(lane) / 'garns'
    files = git(root, 'ls-tree', '-r', pair[1], '--', 'native/kernel', 'native/engine')
    measured = {'algebra': 0, 'chains': 0, 'growth': 0, 'catalogue': 0}
    for line in files.splitlines():
        obj, path = line.split('\t')
        if not path.endswith('.rs'):
            continue
        group = 'catalogue' if path.startswith('native/engine/') else 'algebra'
        for test in ('chains', 'growth'):
            if path.startswith('native/kernel/tests/' + test):
                group = test
        source = subprocess.check_output(['git', '--no-lazy-fetch', 'cat-file', 'blob', obj.split()[-1]], cwd=root)
        measured[group] += len(source.splitlines())
    require(measured == sizes, (sizes, measured))
    print('Rust line counts at', pair[1][:12], measured)


def repairs(lane, previous, receipt, **additions):
    for key, count in additions.items():
        previous, actual = step(lane, previous, receipt[key])
        require(actual == count, (key, actual, count))
    return previous

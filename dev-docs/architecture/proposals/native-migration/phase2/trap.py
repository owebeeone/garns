"""Mac acceptance probe. Instrument a disposable copy, never the product parser."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def main():
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        tracked = subprocess.check_output(['git', 'ls-files', '-z', 'native', 'garns/grammar.lark'])
        for name in tracked.decode().split('\0'):
            if name:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(name, root / name)
        syntax = root / 'native/syntax/src/lib.rs'
        marker = 'pub fn parse(&self, source: &str) -> Result<(Value, Stats), Failure> {'
        code = syntax.read_text()
        if code.count(marker) != 1:
            raise RuntimeError('Check the parser instrumentation site')
        syntax.write_text(code.replace(marker, marker + """
        if std::env::var_os("GARNS_TEST_NO_PARSE").is_some() {
            return Err(Failure::Internal("unexpected native reparse".into()));
        }
        eprintln!("SLICE_PARSE");
"""))
        env = dict(os.environ, CARGO_TARGET_DIR=str(root / 'target'), PYTHONPATH=str(root))
        subprocess.run(['cargo', 'rustc', '--locked', '--offline', '--release',
                        '-p', 'garns-native-parser', '--lib', '--', '-C', 'link-arg=-undefined',
                        '-C', 'link-arg=dynamic_lookup'], cwd=root / 'native', env=env, check=True)
        (root / '_garns_native.so').symlink_to(root / 'target/release/lib_garns_native.dylib')
        test = [sys.executable, '-B', '-S', 'tests/test_native_schema_slice.py']
        control = subprocess.run(test, env=dict(env, GARNS_TEST_NO_PARSE='1'),
                                 text=True, capture_output=True)
        if not control.returncode or 'unexpected native reparse' not in control.stderr:
            raise RuntimeError('Native trap did not fire under positive control')
        run = subprocess.run(test, env=env, text=True, stderr=subprocess.PIPE)
        # Four source and snapshot pairs, one changed source pair, one invalid file.
        if run.returncode or run.stderr.splitlines().count('SLICE_PARSE') != 19:
            raise RuntimeError(run.stderr)
        print('Trap control rejected. 19 parser entries. No snapshot reparse.')


if __name__ == '__main__':
    main()

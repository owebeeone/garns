"""Optional resolve-only comparison on the pinned local slice, outside the work gate."""
import json
import os
from pathlib import Path
from shutil import copyfile
from statistics import median
from subprocess import DEVNULL, check_output, run
import sys
from tempfile import TemporaryDirectory

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / "phase1"))
from history import git, require

lane = Path(sys.argv[1]).resolve()
native = lane / "garns/native"
require(git(lane / "garns", "rev-parse", "HEAD") == "da8c30ea28713b2b159e8e36bb76f5a06b3e38b0",
        "Expected the reviewed slice")
require(not check_output(["gwz", "status", "--porcelain"], cwd=lane).strip(), "Dirty slice checkout")
with TemporaryDirectory() as tmp:
    directory = Path(tmp)
    (directory / "src").mkdir()
    copyfile(here / "timing.rs", directory / "src/main.rs")
    copyfile(native / "Cargo.lock", directory / "Cargo.lock")
    deps = ["kernel", "decl", "engine", "syntax", "resolver", "cases", "conformance"]
    manifest = '[package]\nname="compare-slice"\nedition="2024"\nversion="0.1.0"\n[workspace]\n[dependencies]\n'
    for name in deps:
        manifest += 'garns_' + name + '={path=' + json.dumps(str(native / name)) + '}\n'
    (directory / "Cargo.toml").write_text(manifest)
    env = dict(os.environ, N=str(native))
    run(["cargo", "metadata", "--format-version=1", "--offline", "--filter-platform",
         "aarch64-apple-darwin"], cwd=directory, env=env, stdout=DEVNULL, check=True)
    output = check_output(["cargo", "run", "--locked", "--offline", "--release", "--quiet"],
                          cwd=directory, env=env, text=True)
    values = {}
    for row in output.splitlines():
        iteration, name, size, old, elapsed = row.split()
        if int(iteration):
            values.setdefault((name, int(size), "legacy" if old == "true" else "slice"), []).append(int(elapsed))
    require(len(values) == 8 and all(len(items) == 3 for items in values.values()), "Incomplete observations")
    for key, observations in sorted(values.items()):
        print(*key, observations, "median us", median(observations))

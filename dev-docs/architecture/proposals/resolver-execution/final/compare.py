"""Repeat the timings, check the nominal constructor answer or test the R21 witness.

Use an otherwise idle machine. The constructor requires substantial memory.
Use a separate local Cargo target to avoid competing with the product build.
"""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "phase1"))
from history import git, require

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("lane", type=Path)
parser.add_argument("mode", choices=("time", "exact", "witness"))
args = parser.parse_args()
lane = args.lane.resolve()
repo = lane / "garns"
native = repo / "native"
baseline = "da8c30ea28713b2b159e8e36bb76f5a06b3e38b0"
require(not subprocess.check_output(["gwz", "status", "--porcelain"], cwd=lane).strip(), "Dirty lane")
print("Testing", git(repo, "rev-parse", "HEAD"), file=sys.stderr)

with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    src = work / "src"
    src.mkdir()
    deps = {name: native / name for name in ("kernel", "decl", "engine", "syntax", "cases", "conformance")}
    recipe = HERE.parent / "phase3/timing.rs"
    require(sha256(recipe.read_bytes()).hexdigest() ==
            "c03f58af5aff621ef271b28ea0eb2884eaa01c7ecf431b7de4a7b64b6fd0f3d6", "Timing recipe")
    if args.mode == "time":
        # Use the pre-cutover resolver sources against the same linked Core.
        # The historical checkout and today's facade stay untouched.
        paths = git(repo, "ls-tree", "-r", "--name-only", baseline, "--",
                    "native/resolver/src", "native/resolver/Cargo.toml").splitlines()
        for name in paths:
            path = work / name
            path.parent.mkdir(parents=True, exist_ok=True)
            data = subprocess.check_output(["git", "--no-lazy-fetch", "show", baseline + ":" + name], cwd=repo)
            if path.name == "Cargo.toml":
                data = data.replace(b'path = "../', ('path = "' + native.as_posix() + '/').encode())
            path.write_bytes(data)
        deps["resolver"] = work / "native/resolver"
        shutil.copyfile(recipe, src / "main.rs")
    elif args.mode == "witness":
        shutil.copyfile(HERE / "validity.rs", src / "main.rs")
        deps = {"kernel": native / "kernel"}
    else:
        shutil.copyfile(HERE / "exact.rs", src / "main.rs")
        registry = Path("native/conformance/cases/growth-generators.txt")
        (src / registry.parent).mkdir(parents=True)
        shutil.copyfile(repo / registry, src / registry)
    name = {"time": "compare-slice", "exact": "check-constructor", "witness": "check-validity"}[args.mode]
    text = f'[package]\nname="{name}"\nedition="2024"\nversion="0.1.0"\n[workspace]\n[dependencies]\n'
    for dep, path in deps.items():
        text += "garns_" + dep + "={path=" + json.dumps(str(path)) + "}\n"
    text += '[workspace.package]\nversion="0.1.0"\nedition="2024"\n'
    (work / "Cargo.toml").write_text(text)
    shutil.copyfile(native / "Cargo.lock", work / "Cargo.lock")
    env = dict(os.environ, N=str(native))
    host = next(line.split()[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host:"))
    metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version=1", "--offline",
                                                   "--filter-platform", host], cwd=work, env=env))
    subprocess.run(["cargo", "build", "--locked", "--offline", "--release"], cwd=work, env=env, check=True)
    binary = Path(metadata["target_directory"]) / "release" / (name + (".exe" if os.name == "nt" else ""))
    subprocess.run([binary], cwd=work, env=env, timeout=300, check=True)

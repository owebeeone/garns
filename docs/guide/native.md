[Guide](README.md) / Setup

# Install the native graph reader

The [first chapter](01-first.md) installs both the checker and the graph reader. Use these steps to rebuild the package or verify the installation.

Start in the GARNS repository with that Python 3.13 virtual environment active. Install a Rust toolchain with Cargo and Rust 1.96 or later, plus the build tools for your platform. The first build needs access to the Rust dependencies. The commands use the repository’s lockfile and write a wheel into the virtual environment.

```sh
rustc --version
cargo --version
python -m pip install "maturin>=1.9,<2"
maturin build --release --locked --interpreter python --out .venv/wheels
python -m pip install --force-reinstall --no-index --find-links .venv/wheels garns
python -c "import _garns_native as n; print(n.RESOLVED_GRAPH_API_VERSION)"
python examples/guide/read_settings.py clients
```

Look for graph API version `6`, then a complete result with `LocalRetries` equal to `0` and `LiveRetries` equal to `3`. The last command exercises the actual bindings.

The Python package requires a matching native extension. If a command reports a missing extension or an API mismatch, check that `python -m pip --version` points inside the active environment. Start with an empty wheel output directory and repeat the build and reinstall commands above. Restart long-running Python sessions so they load the new binary.

The distribution name is `garns`. Use `garns.resolved_graph` for the public reader API. The `_garns_native` import above checks the installed binary.

Tested on macOS with Python 3.13. Windows and Linux builds are unverified here. See the [native component notes](../../native/parser/README.md) for removal and compatibility checks.

[Startup](03-startup.md) · [Fleet](04-fleet.md) · [Wi-Fi](05-wifi.md) · [Database options](09-options.md) · [Automation](10-automation.md)

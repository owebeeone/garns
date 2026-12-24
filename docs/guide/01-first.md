[Guide](README.md) / 1 of 10

# Check your first configuration

A client should retry a request three times. You want a clear error if somebody misspells the setting or supplies the wrong type. GARNS lets you put that expectation next to the configuration.

## Set up the checker

Use Python 3.13, [uv](https://docs.astral.sh/uv/) and Rust 1.96 or later with Cargo. Start at the root of the GARNS repository. In a GWZ workspace, change into the `garns` member first. Use a fresh virtual environment.

**macOS or Linux**

```sh
python3.13 -m venv .venv
source .venv/bin/activate
```

**Windows PowerShell**

```powershell
py -3.13 -m venv .venv
.\.venv\Scripts\Activate.ps1
```

**Both platforms**

```sh
uv pip install "maturin>=1.9,<2"
maturin build --release --locked --out .venv/wheels -i python
uv pip install --no-index --find-links .venv/wheels garns
python -m garns --help
```

Look for `parse`, `check`, `analyze` and [`fmt`](../formatter.md). The wheel includes the Python API and the Rust compiler. Keep this environment active for the rest of the guide. See [installation checks](native.md) if you run into trouble.

## Give the client a value

Open [first.garns](../../examples/guide/first.garns). This is the whole file.

```garns
module Client[value Retries: Integer] {
    public alias RetryLimit = Retries
}
create Client[3] as Production
```

The first line asks for an integer. The second gives callers a name for that setting. The last line supplies `3` and calls this particular client `Production`. Other GARNS declarations can now refer to `Production.RetryLimit`.

```sh
python -m garns check examples/guide/first.garns --require-complete
```

Expect exit status `0`, zero errors and zero dependent obligations. An obligation is a check waiting for information, such as the actual module supplied to a parameter. The strict flag makes the command fail if any remain.

## Make a mistake on purpose

On line 2, change only the right-hand `Retries` to `Retris`. Run both commands.

```sh
python -m garns parse examples/guide/first.garns
python -m garns check examples/guide/first.garns --require-complete
```

Parsing succeeds. `Retris` is a legal name. Checking fails with `E_NAME` on line 2, column 31 because no declaration gives it a meaning. The related locations point back to the surrounding declarations.

Restore `Retries` and repeat the check. A clean result means the configuration passed the checker. Your application still decides how to perform retries.

[Next · Reuse a definition →](02-settings.md) · [Setup problems](errors.md)

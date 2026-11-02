"""Generated records and their canonical, vendored Taut runtime.

Normal consumers do not need the Taut compiler or an installed Taut package.
An already loaded compatible canonical runtime is reused across generated schemas.
"""

import importlib.util
from pathlib import Path
import sys


def _foundation():
    if "taut" in sys.modules:
        return
    source = Path(__file__).parent / "taut"
    spec = importlib.util.spec_from_file_location(
        "taut", source / "__init__.py", submodule_search_locations=[str(source)],
    )
    if spec is None or spec.loader is None:
        raise ImportError("Vendored Taut runtime is unavailable")
    runtime = importlib.util.module_from_spec(spec)
    sys.modules["taut"] = runtime
    try:
        spec.loader.exec_module(runtime)
    except BaseException:
        if sys.modules.get("taut") is runtime:
            del sys.modules["taut"]
        raise


_foundation()

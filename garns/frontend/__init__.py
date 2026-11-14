"""Name resolution, selected template applications and inheritance analysis."""
from .loader import load

__all__ = ["Resolver", "load"]


def __getattr__(name):
    # Loading parsed documents does not require the Python semantic resolver.
    if name == "Resolver":
        from .resolver import Resolver

        return Resolver
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")

"""Name resolution, selected template applications and inheritance analysis."""
from .resolver import Resolver
from .loader import load

__all__ = ["Resolver", "load"]

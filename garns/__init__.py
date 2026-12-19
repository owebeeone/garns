"""GARNS syntax parsing and concrete syntax tree output."""

__all__ = ["ParserLimitError", "ValidationError", "make_parser", "parse_document", "parse_text", "tree_document"]


def __getattr__(name):
    """Keep historical syntax exports lazy for native-only graph consumers."""
    if name in __all__ or name == "parser":
        from importlib import import_module
        parser = import_module(".parser", __name__)
        return parser if name == "parser" else getattr(parser, name)
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


def __dir__():
    return sorted(set(globals()).union(__all__, {"parser"}))

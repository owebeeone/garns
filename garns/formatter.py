"""Formatting API. The native engine owns syntax, layout and verification."""

from dataclasses import dataclass

from .native_parser import NativeUnavailable, load_native


@dataclass(frozen=True)
class FormatResult:
    text: str
    overflow: tuple[tuple[int, int], ...]  # one-based line, scalar width
    replacements: int


class FormatError(ValueError):
    def __init__(self, filename, message, line=None, column=None):
        super().__init__(message)
        self.filename = filename
        self.line = line
        self.column = column


def format_source(source: str, filename: str = "<stdin>") -> FormatResult:
    """Format one document. Parsed ++ becomes + even for ill-typed expressions."""
    module, parser = load_native()
    if not callable(getattr(parser, "format_source", None)):
        raise NativeUnavailable("rebuild the GARNS extension with formatter support")
    try:
        text, overflow, replacements = parser.format_source(source)
    except (module.NativeSyntaxError, module.NativeLimitError) as exc:
        message, _, line, column = exc.args
        raise FormatError(filename, message, line, column) from exc
    except (RuntimeError, UnicodeError) as exc:
        raise FormatError(filename, str(exc)) from exc
    return FormatResult(text, tuple(overflow), replacements)

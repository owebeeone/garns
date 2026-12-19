"""GARNS native parser installation and ABI checks."""
from __future__ import annotations

import hashlib
import importlib
from pathlib import Path
import threading


class NativeUnavailable(RuntimeError):
    """The binary is absent or incompatible with this grammar/API."""


class NativeLimitError(ValueError):
    def __init__(self, message, offset=0, line=1, column=1):
        super().__init__(message)
        self.offset, self.line, self.column = offset, line, column


class NativeSyntaxError(ValueError):
    def __init__(self, message, offset, line, column):
        super().__init__(message)
        self.offset, self.line, self.column = offset, line, column


_lock = threading.Lock()
_cached = None


def load_native():
    """Return the fingerprint-checked GARNS parser."""
    global _cached
    try:
        grammar = Path(__file__).with_name("grammar.lark").read_text(encoding="utf-8")
    except OSError as error:
        raise NativeUnavailable("Reinstall GARNS with the bundled grammar") from error
    fingerprint = hashlib.sha256(grammar.encode("utf-8")).hexdigest()
    with _lock:
        if _cached is not None and _cached[0] == fingerprint:
            return _cached[1]
        try:
            module = importlib.import_module("_garns_native")
        except (ImportError, OSError) as error:
            raise NativeUnavailable("install the matching GARNS native extension from native/parser") from error
        if getattr(module, "API_VERSION", None) != 2:
            raise NativeUnavailable("native parser API mismatch; rebuild the extension")
        errors = [getattr(module, name, None) for name in ('NativeSyntaxError', 'NativeLimitError')]
        if (getattr(module, 'MAX_CST_DEPTH', None) != 128 or
                not callable(getattr(module, 'NativeParser', None)) or
                any(not isinstance(error, type) or not issubclass(error, Exception) for error in errors)):
            raise NativeUnavailable('native parser ABI exports are incomplete; rebuild the extension')
        try:
            parser = module.NativeParser(fingerprint)
        except (ValueError, AttributeError) as error:
            raise NativeUnavailable(f"{error}. Rebuild native/parser") from error
        try:
            compatible = (parser.table_format == 1 and parser.grammar_sha256 == fingerprint and
                          parser.generator_lark_version == "1.3.1")
        except AttributeError as error:
            raise NativeUnavailable('native parser metadata is incomplete. Rebuild native/parser') from error
        if not compatible:
            raise NativeUnavailable("native parser table or grammar mismatch. Rebuild native/parser")
        _cached = (fingerprint, (module, parser))
        return _cached[1]


def parse_document(source: str, filename: str):
    """Return an ordinary CST document; never fall back after native parsing."""
    module, parser = load_native()
    try:
        document, _metrics = parser.parse_document(source, filename)
    except module.NativeLimitError as error:
        message, offset, line, column = error.args
        raise NativeLimitError(message, offset, line, column) from error
    except module.NativeSyntaxError as error:
        message, offset, line, column = error.args
        raise NativeSyntaxError(message, offset, line, column) from error
    return document

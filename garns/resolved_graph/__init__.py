"""Resolved GARNS graph explorer and visitor API.

Source and loaded-document requests publish immutable native views over one
checked session. Imported JSON links the same views without executing GARNS.
Use stable logical paths across graphs and identity within a graph. Queries,
predicates and concepts expose expression trees with links to their selected
declarations. Sources and views expose row_type, keys and the optional body.
An unbound declaration can retain its authored guard. A pending selected
obligation prevents complete publication. Native graph API version 6 is required for derived callables.

Rebuild or reinstall the native extension together with the Python package.
Older JSON without tied external inverses retains its shape. If import reports
"missing or inconsistent inverse order", regenerate the export from source
using matching bindings. Older strict readers cannot read ranked ties.

For an identity field, relationship_target and declared_type.arguments[0]
refer to the same Resource. Read inverse and deletion for the authored dotted
paths (None if absent), and relationship_optional for the optional modifier.
Resource.inverse_fields() returns the linked fields with inverse names. These
are checked declarations, with no row navigation or deletion execution.
"""
import os
from pathlib import Path
from .errors import GraphError
from .api import (TargetAttachment, Callable, CallExpression, Concept, ConceptApplicationExpression,
                  Requirement, Declaration, Expression,
                  ExpressionVisitor, Field, LiteralExpression, NameExpression,
                  ResolvedGraph, Resource, Type, ValidationInputExpression, World)
from .native import NativeGraphUnavailable, from_graph_json, read_graph_json, resolve_sources, resolve_library_sources, resolve_application_sources


__all__ = ['GraphError', 'resolve_garns', 'from_documents', 'TargetAttachment', 'Callable', 'CallExpression', 'Declaration', 'Expression',
           'ExpressionVisitor', 'Field', 'LiteralExpression', 'NameExpression',
           'ResolvedGraph', 'Resource', 'Type', 'ValidationInputExpression',
           'World', 'Concept', 'ConceptApplicationExpression', 'Requirement',
           'NativeGraphUnavailable', 'from_graph_json', 'read_graph_json', 'resolve_sources', 'resolve_library_sources', 'resolve_application_sources']


def _graph(load, entry):
    try:
        return load().checked_graph(os.fspath(entry))
    except (ValueError, TypeError, OverflowError) as error:
        raise GraphError(str(error)) from error


def resolve_garns(entry):
    from .. import _snapshot
    path = Path(entry).resolve()
    return _graph(lambda: _snapshot.load([path]), path)


def from_documents(documents, entry):
    from .. import _snapshot
    return _graph(lambda: _snapshot.snapshots(documents), entry)

"""Resolved GARNS graph explorer and visitor API.

The ABCs can be implemented without importing the GARNS frontend. A GARNS adapter can implement the same contracts without changing consumers.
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

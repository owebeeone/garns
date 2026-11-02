"""Resolved GARNS graph explorer and visitor API.

The ABCs can be implemented without importing the GARNS frontend. A GARNS adapter can implement the same contracts without changing consumers.
"""
from .api import (TargetAttachment, Callable, CallExpression, Concept, ConceptApplicationExpression,
                  Requirement, Declaration, Expression,
                  ExpressionVisitor, Field, LiteralExpression, NameExpression,
                  ResolvedGraph, Resource, Type, ValidationInputExpression, World)
from .native import NativeGraphUnavailable, from_graph_json, read_graph_json, resolve_sources, resolve_library_sources, resolve_application_sources


__all__ = ['TargetAttachment', 'Callable', 'CallExpression', 'Declaration', 'Expression',
           'ExpressionVisitor', 'Field', 'LiteralExpression', 'NameExpression',
           'ResolvedGraph', 'Resource', 'Type', 'ValidationInputExpression',
           'World', 'Concept', 'ConceptApplicationExpression', 'Requirement',
           'NativeGraphUnavailable', 'from_graph_json', 'read_graph_json', 'resolve_sources', 'resolve_library_sources', 'resolve_application_sources']


def resolve_garns(entry):
    from .adapter import resolve_garns as resolve
    return resolve(entry)


def from_documents(documents, entry):
    from .adapter import from_documents as resolve
    return resolve(documents, entry)

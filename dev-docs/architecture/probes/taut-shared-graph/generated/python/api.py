"""GENERATED native Python types — do not edit."""
# Generator build: python-oneof-reference.1; descriptor=1; codec=1; owner=taut.python.foundation
from __future__ import annotations
from dataclasses import dataclass as _taut_dataclass, field as _taut_field
from enum import Enum as _taut_Enum
from typing import ClassVar as _taut_ClassVar
try:
    from taut.contracts import require_contract as _taut_require_contract
    _taut_require_contract(artifact='schema_d84a4169f2e2b3f0', descriptor=1, codec=1, capabilities=('descriptors.v1', 'codec.v1', 'oneof.v1'), generator='python-oneof-reference.1')
    from taut import facts as _taut_facts
    from taut.descriptors import publish as _taut_publish, MessageDescriptor as _taut_MessageDescriptor
except ImportError as _taut_error:
    raise ImportError('schema_d84a4169f2e2b3f0: compatible taut foundation required (owner=taut.python.foundation, descriptor=1, codec=1); supply compatible runtime and regenerate/rebind artifacts') from _taut_error

@_taut_dataclass(slots=True)
class Node:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    id: str
    kind: str
    name: str
    target: str | None
    boolean: bool | None
    integer: str | None
    children: list[str]

@_taut_dataclass(slots=True)
class Graph:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    version: int
    roots: list[str]
    nodes: list[Node]

SCHEMA = _taut_facts.freeze_schema(_taut_facts.Schema(enums={}, messages={'Node': _taut_facts.MessageDef(name='Node', fields=(_taut_facts.FieldDef(name='id', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='kind', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='name', tag=3, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='target', tag=4, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='boolean', tag=5, type=_taut_facts.Scalar(kind='bool'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='integer', tag=6, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='children', tag=7, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=8, options={}), 'Graph': _taut_facts.MessageDef(name='Graph', fields=(_taut_facts.FieldDef(name='version', tag=1, type=_taut_facts.Scalar(kind='int'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='roots', tag=2, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='nodes', tag=3, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='Node')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={})}, services={}, extensions=(), options={}))
SCHEMA_DESCRIPTOR, BINDING = _taut_publish(
    SCHEMA, {'Node': Node, 'Graph': Graph},
    {},
    identity='schema_d84a4169f2e2b3f0', ir_version=2, external=(),
    attributes={'Node': {'id': 'id', 'kind': 'kind', 'name': 'name', 'target': 'target', 'boolean': 'boolean', 'integer': 'integer', 'children': 'children'}, 'Graph': {'version': 'version', 'roots': 'roots', 'nodes': 'nodes'}})

__all__ = ['Node', 'Graph', 'SCHEMA', 'SCHEMA_DESCRIPTOR', 'BINDING']

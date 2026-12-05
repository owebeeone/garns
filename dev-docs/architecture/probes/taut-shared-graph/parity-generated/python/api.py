"""GENERATED native Python types — do not edit."""
# Generator build: python-oneof-reference.1; descriptor=1; codec=1; owner=taut.python.foundation
from __future__ import annotations
from dataclasses import dataclass as _taut_dataclass, field as _taut_field
from enum import Enum as _taut_Enum
from typing import ClassVar as _taut_ClassVar
try:
    from taut.contracts import require_contract as _taut_require_contract
    _taut_require_contract(artifact='schema_64338bc57de5876d', descriptor=1, codec=1, capabilities=('descriptors.v1', 'codec.v1', 'oneof.v1'), generator='python-oneof-reference.1')
    from taut import facts as _taut_facts
    from taut.descriptors import publish as _taut_publish, MessageDescriptor as _taut_MessageDescriptor
except ImportError as _taut_error:
    raise ImportError('schema_64338bc57de5876d: compatible taut foundation required (owner=taut.python.foundation, descriptor=1, codec=1); supply compatible runtime and regenerate/rebind artifacts') from _taut_error

class Choice(_taut_Enum):
    empty = 0
    text = 1
    count = 2

@_taut_dataclass(slots=True)
class Child:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    label: str

@_taut_dataclass(slots=True)
class Packet:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    child: Child
    maybe: str | None
    values: list[int]
    labels: dict[str, int]
    choice: Choice
    text: str | None = _taut_field(default=None, kw_only=True)
    count: int | None = _taut_field(default=None, kw_only=True)
    boolean: bool

SCHEMA = _taut_facts.freeze_schema(_taut_facts.Schema(enums={'Choice': _taut_facts.EnumDef(name='Choice', members={'empty': 0, 'text': 1, 'count': 2}, options={})}, messages={'Child': _taut_facts.MessageDef(name='Child', fields=(_taut_facts.FieldDef(name='label', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'Packet': _taut_facts.MessageDef(name='Packet', fields=(_taut_facts.FieldDef(name='child', tag=1, type=_taut_facts.MsgRef(name='Child'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='maybe', tag=2, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='values', tag=3, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='int')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='labels', tag=4, type=_taut_facts.MapOf(key=_taut_facts.Scalar(kind='str'), value=_taut_facts.Scalar(kind='int')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='choice', tag=5, type=_taut_facts.EnumRef(name='Choice'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='Choice', virtual=False, exhaustive=False), cases=()), _taut_facts.FieldDef(name='text', tag=6, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='choice', enum='Choice', member='text'),)), _taut_facts.FieldDef(name='count', tag=7, type=_taut_facts.Scalar(kind='int'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='choice', enum='Choice', member='count'),)), _taut_facts.FieldDef(name='boolean', tag=8, type=_taut_facts.Scalar(kind='bool'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=9, options={})}, services={}, extensions=(), options={}))
SCHEMA_DESCRIPTOR, BINDING = _taut_publish(
    SCHEMA, {'Child': Child, 'Packet': Packet},
    {'Choice': Choice},
    identity='schema_64338bc57de5876d', ir_version=3, external=(),
    attributes={'Child': {'label': 'label'}, 'Packet': {'child': 'child', 'maybe': 'maybe', 'values': 'values', 'labels': 'labels', 'choice': 'choice', 'text': 'text', 'count': 'count', 'boolean': 'boolean'}})

__all__ = ['Choice', 'Child', 'Packet', 'SCHEMA', 'SCHEMA_DESCRIPTOR', 'BINDING']

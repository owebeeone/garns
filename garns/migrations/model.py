"""Bounded physical migration inputs, independent of parsing and execution."""
from dataclasses import dataclass
import hashlib
import json
import re

FORMAT = 'garns-physical-v1'


class MigrationError(ValueError):
    """A refused transition; no readiness or migration success is implied."""


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), ensure_ascii=True,
                      allow_nan=False)


def digest(value):
    return hashlib.sha256(canonical(value).encode('utf-8')).hexdigest()


def identifier(value):
    if not isinstance(value, str) or not re.fullmatch(r'[A-Za-z][A-Za-z0-9_]*', value):
        raise MigrationError('physical names require ASCII letters, digits and underscores')
    if value.lower().startswith('sqlite_'):
        raise MigrationError('SQLite reserved name')


def label(value):
    if not isinstance(value, str) or not value or len(value) > 512:
        raise MigrationError('identity and revision labels require nonempty bounded text')


@dataclass(frozen=True)
class Column:
    name: str
    kind: str
    nullable: bool = False
    primary: bool = False

    def __post_init__(self):
        identifier(self.name)
        if self.kind not in ('INTEGER', 'TEXT'):
            raise MigrationError('only INTEGER and TEXT columns are supported')
        if type(self.nullable) is not bool or type(self.primary) is not bool:
            raise MigrationError('column flags must be boolean')
        if self.primary and self.nullable:
            raise MigrationError('primary keys must be required')

    def data(self):
        return dict(name=self.name, kind=self.kind, nullable=self.nullable, primary=self.primary)


@dataclass(frozen=True)
class Table:
    identity: str
    name: str
    columns: tuple[Column, ...]
    seeds: tuple[tuple, ...] = ()

    def __post_init__(self):
        label(self.identity)
        identifier(self.name)
        if type(self.columns) is not tuple or not self.columns or not all(
                type(c) is Column for c in self.columns):
            raise MigrationError('columns must be a nonempty tuple of Columns')
        if len({c.name.lower() for c in self.columns}) != len(self.columns):
            raise MigrationError('duplicate column name')
        keys = [i for i, c in enumerate(self.columns) if c.primary]
        if len(keys) != 1:
            raise MigrationError('exactly one required primary key is supported')
        if type(self.seeds) is not tuple:
            raise MigrationError('seeds must be an immutable tuple')
        seen = set()
        for row in self.seeds:
            if type(row) is not tuple or len(row) != len(self.columns):
                raise MigrationError('seed rows must supply every column')
            for c, value in zip(self.columns, row):
                if value is None and c.nullable:
                    continue
                valid = (type(value) is int and -(2**63) <= value < 2**63
                         if c.kind == 'INTEGER' else type(value) is str)
                if not valid:
                    raise MigrationError('seed value violates column type or presence: '+c.name)
            key = row[keys[0]]
            if key in seen:
                raise MigrationError('duplicate seed primary key')
            seen.add(key)

    def data(self, include_seeds=True):
        result = dict(identity=self.identity, name=self.name,
                      columns=[c.data() for c in self.columns])
        if include_seeds:
            key = next(i for i, c in enumerate(self.columns) if c.primary)
            result['seeds'] = [list(row) for row in sorted(self.seeds, key=lambda row: row[key])]
        return result


@dataclass(frozen=True)
class Token:
    binding: str
    revision: str
    physical: str


@dataclass(frozen=True)
class Snapshot:
    binding: str
    revision: str
    tables: tuple[Table, ...]

    def __post_init__(self):
        label(self.binding)
        label(self.revision)
        if type(self.tables) is not tuple or not all(type(t) is Table for t in self.tables):
            raise MigrationError('tables must be a tuple of Tables')
        if len({t.identity for t in self.tables}) != len(self.tables):
            raise MigrationError('duplicate logical relation identity')
        if len({t.name.lower() for t in self.tables}) != len(self.tables):
            raise MigrationError('duplicate physical table name')

    def data(self):
        return dict(format=FORMAT, binding=self.binding, revision=self.revision,
                    tables=[t.data() for t in sorted(self.tables, key=lambda t: t.identity)])

    @property
    def token(self):
        physical = dict(format=FORMAT, binding=self.binding,
                        tables=[t.data(False) for t in sorted(self.tables, key=lambda t: t.identity)])
        return Token(self.binding, digest(self.data()), digest(physical))

    def dumps(self):
        return canonical(self.data())

    @classmethod
    def loads(cls, text):
        try:
            data = json.loads(text)
            if set(data) != {'format', 'binding', 'revision', 'tables'} or data['format'] != FORMAT:
                raise ValueError('unknown snapshot format')
            tables = []
            for t in data['tables']:
                if set(t) != {'identity', 'name', 'columns', 'seeds'}:
                    raise ValueError('unknown table fields')
                tables.append(Table(t['identity'], t['name'],
                                    tuple(Column(**c) for c in t['columns']),
                                    tuple(tuple(row) for row in t['seeds'])))
            result = cls(data['binding'], data['revision'], tuple(tables))
            if result.dumps() != text:
                raise ValueError('snapshot is not canonical')
            return result
        except (ValueError, TypeError, KeyError, AttributeError) as exc:
            raise MigrationError('invalid saved migration snapshot') from exc


@dataclass(frozen=True)
class Plan:
    kind: str
    before: Token | None
    after: Token
    additions: tuple[Table, ...]


def plan(previous, candidate):
    """Classify; refuse changing/removing any retained physical/seed contract."""
    if type(candidate) is not Snapshot or (previous is not None and type(previous) is not Snapshot):
        raise MigrationError('planner requires validated snapshots')
    if previous is None:
        return Plan('bootstrap', None, candidate.token, tuple(sorted(candidate.tables, key=lambda t: t.identity)))
    if previous.binding != candidate.binding:
        raise MigrationError('wrong managed application binding')
    current = {t.identity: t for t in candidate.tables}
    for old in previous.tables:
        if old.identity not in current or old.data() != current[old.identity].data():
            raise MigrationError('unsupported change to existing relation or initialization: '+old.identity)
    old_ids = {t.identity for t in previous.tables}
    additions = tuple(sorted((t for t in candidate.tables if t.identity not in old_ids),
                             key=lambda t: t.identity))
    kind = 'additive' if additions else ('noop' if previous.token == candidate.token else 'null')
    return Plan(kind, previous.token, candidate.token, additions)

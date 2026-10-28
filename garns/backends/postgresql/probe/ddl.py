"""Disposable schema-generation probe consuming the resolved-graph ABCs.

Physical choices are explicit probe inputs. This is not production admission,
expression lowering, migrations, or executable-operation readiness.
"""
from dataclasses import dataclass


class ProbeUnsupported(ValueError):
    pass


def quote(name):
    if not isinstance(name, str) or not name or "\x00" in name:
        raise ValueError("SQL identifiers must be nonempty strings without NUL")
    if len(name.encode("utf-8")) > 63:
        raise ValueError("identifier exceeds PostgreSQL's default 63-byte limit")
    return '"' + name.replace('"', '""') + '"'


@dataclass(frozen=True)
class Column:
    field: object
    name: str
    sql_type: str
    nullable: bool


@dataclass(frozen=True)
class Table:
    resource: object
    schema: str
    name: str
    columns: tuple[Column, ...]
    primary_key: tuple[str, ...]


@dataclass(frozen=True)
class ForeignKey:
    source: object
    target: object
    name: str
    columns: tuple[str, ...]
    referenced_columns: tuple[str, ...]


@dataclass(frozen=True)
class Index:
    resource: object
    name: str
    columns: tuple[str, ...]
    unique: bool = False


@dataclass(frozen=True)
class Check:
    resource: object
    name: str
    expression: object
    validation_input: str


def generate(world, tables, foreign_keys=(), indexes=(), checks=()):
    """Generate deterministic DDL from an explicitly mapped world.

    Mapping identities refer to API declarations; no logical-name parsing or
    implicit type, nullability, key, relationship, or flattening inference occurs.
    """
    resources = {r.identity: r for r in world.resources()}
    mapped = {t.resource: t for t in tables}
    if len(mapped) != len(tables) or set(mapped) != set(resources):
        raise ValueError("map every resource exactly once")
    names = [(t.schema, t.name) for t in tables]
    if len(set(names)) != len(names):
        raise ValueError("duplicate physical table name")
    allowed = {"text", "boolean", "bigint", "numeric", "bytea"}
    def table_name(t):
        return quote(t.schema) + "." + quote(t.name)
    def columns_sql(names):
        return ", ".join(quote(n) for n in names)
    for t in tables:
        r = resources[t.resource]
        if tuple(r.constraints()):
            raise ProbeUnsupported("resource constraints need explicit lowering")
        fields = {f.identity for f in r.fields()}
        if {c.field for c in t.columns} != fields or len(t.columns) != len(fields):
            raise ValueError("map every field exactly once; nested flattening is not implemented")
        if len({c.name for c in t.columns}) != len(t.columns):
            raise ValueError("duplicate physical column")
        if not t.columns:
            raise ProbeUnsupported("empty table probe is unsupported")
        if any(c.sql_type not in allowed or type(c.nullable) is not bool for c in t.columns):
            raise ProbeUnsupported("unsupported SQL type or nullability mapping")
        if not t.primary_key or len(set(t.primary_key)) != len(t.primary_key):
            raise ValueError("provide a nonempty primary key without duplicates")
        if not set(t.primary_key) <= {c.name for c in t.columns}:
            raise ValueError("primary key references an unknown column")
        if any(c.nullable for c in t.columns if c.name in t.primary_key):
            raise ValueError("primary key columns must be mapped nonnullable")
    statements = ["CREATE SCHEMA IF NOT EXISTS " + quote(s) + ";"
                  for s in sorted({t.schema for t in tables})]
    for t in sorted(tables, key=lambda t: (t.schema, t.name)):
        definitions = [quote(c.name) + " " + c.sql_type + ("" if c.nullable else " NOT NULL")
                       for c in t.columns]
        definitions.append("PRIMARY KEY (" + columns_sql(t.primary_key) + ")")
        statements.append("CREATE TABLE " + table_name(t) + " (\n  " +
                          ",\n  ".join(definitions) + "\n);")
    index_names = set()
    for index in sorted(indexes, key=lambda i: (mapped[i.resource].schema, i.name)):
        table = mapped[index.resource]
        key = (table.schema, index.name)
        if key in index_names or key in names:
            raise ValueError("duplicate index or table name in schema")
        index_names.add(key)
        if type(index.unique) is not bool or not index.columns:
            raise ValueError("index requires columns and explicit boolean uniqueness")
        if len(set(index.columns)) != len(index.columns):
            raise ValueError("duplicate index column")
        if not set(index.columns) <= {c.name for c in table.columns}:
            raise ValueError("index references unknown column")
        statements.append("CREATE " + ("UNIQUE " if index.unique else "") + "INDEX " +
                          quote(index.name) + " ON " + table_name(table) +
                          " (" + columns_sql(index.columns) + ");")
    check_names = set()
    for check in sorted(checks, key=lambda c: (mapped[c.resource].schema, mapped[c.resource].name, c.name)):
        from .expressions import lower_expression
        table = mapped[check.resource]
        if check.validation_input not in {c.name for c in table.columns}:
            raise ValueError("check references an unknown column")
        if (check.resource, check.name) in check_names:
            raise ValueError("duplicate check constraint name")
        check_names.add((check.resource, check.name))
        sql = lower_expression(check.expression, validation_input=check.validation_input)
        statements.append("ALTER TABLE " + table_name(table) + " ADD CONSTRAINT " +
                          quote(check.name) + " CHECK (" + sql + ");")
    seen = set()
    for fk in sorted(foreign_keys, key=lambda f: (mapped[f.source].schema, mapped[f.source].name, f.name)):
        source, target = mapped[fk.source], mapped[fk.target]
        key = (fk.source, fk.name)
        if key in seen:
            raise ValueError("duplicate foreign key name on a table")
        seen.add(key)
        if not fk.columns or len(set(fk.columns)) != len(fk.columns):
            raise ValueError("foreign key requires distinct source columns")
        if not set(fk.columns) <= {c.name for c in source.columns}:
            raise ValueError("foreign key references an unknown source column")
        if fk.referenced_columns != target.primary_key or len(fk.columns) != len(fk.referenced_columns):
            raise ProbeUnsupported("probe foreign keys must reference the complete primary key")
        statements.append("ALTER TABLE " + table_name(source) + " ADD CONSTRAINT " +
                          quote(fk.name) + " FOREIGN KEY (" + columns_sql(fk.columns) +
                          ") REFERENCES " + table_name(target) + " (" +
                          columns_sql(fk.referenced_columns) + ");")
    return "\n\n".join(statements) + "\n"

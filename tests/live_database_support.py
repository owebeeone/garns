"""Explicitly owned ephemeral database names; never enumerate/drop a prefix."""
from contextlib import contextmanager
import re
import uuid

PREFIX = 'garns_test_'


def test_name(case):
    if not re.fullmatch('[a-z][a-z0-9_]{0,14}', case):
        raise ValueError('invalid test case suffix')
    return PREFIX+uuid.uuid4().hex+'_'+case


def owned_name(name, expected):
    if name != expected or not re.fullmatch(r'garns_test_[0-9a-f]{32}_[a-z][a-z0-9_]{0,14}', name):
        raise ValueError('refusing cleanup of unowned database name')


@contextmanager
def postgres_database(admin_dsn, case):
    import psycopg
    from psycopg import sql
    name, owner = test_name(case), uuid.uuid4().hex
    with psycopg.connect(admin_dsn, autocommit=True) as admin:
        admin.execute(sql.SQL('CREATE DATABASE {}').format(sql.Identifier(name)))
        try:
            admin.execute(sql.SQL('COMMENT ON DATABASE {} IS {}').format(sql.Identifier(name), sql.Literal(owner)))
            dsn = psycopg.conninfo.make_conninfo(admin_dsn, dbname=name)
            yield name, dsn
        finally:
            owned_name(name, name)
            found = admin.execute("SELECT pg_catalog.shobj_description(oid, 'pg_database') "
                                  'FROM pg_catalog.pg_database WHERE datname=%s', (name,)).fetchone()
            if found != (owner,):
                raise ValueError('refusing cleanup: PostgreSQL ownership marker changed')
            admin.execute(sql.SQL('DROP DATABASE {} WITH (FORCE)').format(sql.Identifier(name)))


@contextmanager
def mongo_database(client, case):
    name, owner = test_name(case), uuid.uuid4().hex
    database = client[name]
    database['_garns_test_owner'].insert_one({'_id': 1, 'owner': owner})
    try:
        yield name, database
    finally:
        owned_name(database.name, name)
        if database['_garns_test_owner'].find_one({'_id': 1}) != {'_id': 1, 'owner': owner}:
            raise ValueError('refusing cleanup: MongoDB ownership marker changed')
        client.drop_database(name)

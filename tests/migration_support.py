"""Synthetic physical-state fixtures shared by pure and database tests."""
from garns.migrations import Column, Table, Snapshot


def table(identity='company', name='companies', seeds=((1, 'initial'),)):
    return Table(identity, name, (Column('id', 'INTEGER', primary=True),
                                 Column('name', 'TEXT')), seeds)


def snapshot(revision='v1', tables=None, binding='test/crm'):
    return Snapshot(binding, revision, (table(),) if tables is None else tables)

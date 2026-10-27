"""Closed naming vocabularies for the initial built-in lowerers.

These contracts validate names only. They do not certify backend capabilities,
physical schema compatibility, or the database's active mapping fingerprint.
"""
from dataclasses import dataclass
import hashlib
import re


@dataclass(frozen=True)
class NamingContract:
    backend: str
    namespace: str
    relation_property: str
    field_property: str
    version: int = 1

    @property
    def lowerer(self):
        return 'garns.' + self.backend

    def role(self, kind):
        return self.relation_property if kind == 'relation' else self.field_property

    def validate(self, kind, value):
        if not isinstance(value, str) or not value or '\x00' in value:
            return 'names must be nonempty strings without NUL'
        try:
            encoded = value.encode('utf-8')
        except UnicodeEncodeError:
            return 'names must contain valid Unicode scalar values'
        if self.backend == 'postgresql' and len(encoded) > 63:
            return 'PostgreSQL names must fit 63 UTF-8 bytes; truncation is not permitted'
        if self.backend == 'sqlite' and kind == 'relation' and value.lower().startswith('sqlite_'):
            return 'SQLite reserves names starting with sqlite_'
        if self.backend == 'mongodb' and (
                '$' in value or kind == 'field' and '.' in value or
                kind == 'relation' and value.startswith('system.')):
            return 'name is outside the initial MongoDB naming contract'
        return None

    def collision_key(self, value):
        # PostgreSQL emission must quote identifiers; SQLite folds ASCII only.
        if self.backend == 'sqlite':
            return value.translate(str.maketrans('ABCDEFGHIJKLMNOPQRSTUVWXYZ',
                                                'abcdefghijklmnopqrstuvwxyz'))
        return value

    def propose(self, path, kind, salt=''):
        text = '.'.join(path[1:]) if kind == 'relation' else path[-1]
        text = re.sub(r'[^a-zA-Z0-9_]', '_', text).lower().strip('_') or kind
        if self.backend == 'sqlite' and text.startswith('sqlite_'):
            text = 'garns_' + text
        if salt or len(text.encode()) > 63:
            suffix = '_' + hashlib.sha256(('.'.join(path) + salt).encode()).hexdigest()[:12]
            text = text[:50] + suffix
        return text


CONTRACTS = {
    'postgresql': NamingContract('postgresql', 'public', 'relation.table_name', 'field.column_name'),
    'sqlite': NamingContract('sqlite', 'main', 'relation.table_name', 'field.column_name'),
    'mongodb': NamingContract('mongodb', 'default', 'relation.collection_name', 'field.document_name'),
}

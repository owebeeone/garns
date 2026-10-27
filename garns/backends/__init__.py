"""Built-in backend profiles; external plugin discovery and lowering are deferred."""
from .contract import (AdmissionReport, BackendPlugin, Disposition, EngineVersion,
                       Requirement, TargetProfile)
from .mongodb import MongoDBBackend
from .postgresql import PostgreSQLBackend
from .sqlite import SQLiteBackend


def backend(name):
    factories = {'postgresql': PostgreSQLBackend, 'mongodb': MongoDBBackend, 'sqlite': SQLiteBackend}
    if name not in factories:
        raise ValueError('unknown backend: '+name)
    return factories[name]()

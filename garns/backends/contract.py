"""Pure, versioned backend capability admission; no database connections or lowering."""
from dataclasses import dataclass
from enum import Enum
import re
from typing import Protocol

from ..diagnostics import location, record


API_VERSION = 1
FOREIGN_KEY = 'constraint.foreign_key.enforced'
DEFERRED_FOREIGN_KEY = 'constraint.foreign_key.deferred'
ATOMIC_MULTI_RECORD = 'transaction.single_database.multi_record'
VIRTUAL_COLUMN = 'column.virtual.builtin_scalar'
FEATURES = (FOREIGN_KEY, DEFERRED_FOREIGN_KEY, ATOMIC_MULTI_RECORD, VIRTUAL_COLUMN)


@dataclass(frozen=True)
class EngineVersion:
    parts: tuple[int, ...]

    def __post_init__(self):
        if not 1 <= len(self.parts) <= 3 or any(type(n) is not int or n < 0 for n in self.parts):
            raise ValueError('version requires one to three nonnegative integer components')

    @classmethod
    def parse(cls, text):
        if not isinstance(text, str) or not re.fullmatch(r'[0-9]+(?:\.[0-9]+){0,2}', text):
            raise ValueError('database version must be a dotted integer string')
        return cls(tuple(int(part) for part in text.split('.')))

    def at_least(self, text):
        other = self.parse(text)
        return self.parts+(0,)*(3-len(self.parts)) >= other.parts+(0,)*(3-len(other.parts))

    def __str__(self):
        return '.'.join(str(part) for part in self.parts)


@dataclass(frozen=True)
class TargetProfile:
    backend: str
    version: EngineVersion
    options: tuple[tuple[str, str], ...] = ()

    def __post_init__(self):
        if not isinstance(self.version, EngineVersion):
            raise TypeError('profile requires an EngineVersion, not a float or implicit version')
        if len(dict(self.options)) != len(self.options):
            raise ValueError('profile options must not contain duplicate keys')


@dataclass(frozen=True)
class Requirement:
    feature: str
    file: str | None = None
    line: int | None = None
    column: int | None = None
    instance: tuple[str, ...] = ()
    bindings: tuple[tuple[str, str], ...] = ()
    context: str = ''


class Disposition(Enum):
    NATIVE = 'native'
    UNSUPPORTED = 'unsupported'
    CHECK_REQUIRED = 'runtime_check_required'


@dataclass(frozen=True)
class StartupCheck:
    property: str
    allowed_values: tuple[str, ...]


@dataclass(frozen=True)
class Admission:
    requirement: Requirement
    disposition: Disposition
    reason: str
    checks: tuple[StartupCheck, ...] = ()


@dataclass(frozen=True)
class AdmissionReport:
    profile: TargetProfile
    admissions: tuple[Admission, ...]
    diagnostics: tuple[dict, ...]

    @property
    def compilable(self):
        return not self.diagnostics

    @property
    def ready(self):
        return self.compilable and not any(a.checks for a in self.admissions)


class BackendPlugin(Protocol):
    def describe(self) -> dict: ...
    def admit(self, profile: TargetProfile,
              requirements: tuple[Requirement, ...]) -> AdmissionReport: ...


def native(requirement, reason):
    return Admission(requirement, Disposition.NATIVE, reason)


def unsupported(requirement, reason):
    return Admission(requirement, Disposition.UNSUPPORTED, reason)


def configured(requirement, profile, checks, reason):
    options, pending = dict(profile.options), []
    for check in checks:
        actual = options.get(check.property)
        if actual is None:
            pending.append(check)
        elif actual not in check.allowed_values:
            return unsupported(requirement, check.property+'='+actual+' violates '+reason)
    return Admission(requirement, Disposition.CHECK_REQUIRED if pending else Disposition.NATIVE,
                     reason, tuple(pending))


class CapabilityBackend:
    """Initial plugin implementation: admission only, never a lowerer certificate."""
    name = ''
    major_families = ()
    minimum_precision = 1

    def describe(self):
        return dict(backend=self.name, api_version=API_VERSION, plugin_version='0.1.0',
                    major_families=list(self.major_families), known_features=list(FEATURES),
                    stages=['capability_admission'])

    def admit(self, profile, requirements):
        diagnostics, admissions = [], []
        if (profile.backend != self.name or profile.version.parts[0] not in self.major_families or
                len(profile.version.parts) < self.minimum_precision):
            diagnostics.append(record('E_BACKEND_PROFILE', 'plugin '+self.name+
                                      ' has no sufficiently specified profile for '+profile.backend+' '+
                                      str(profile.version)))
            return AdmissionReport(profile, (), tuple(diagnostics))
        for requirement in requirements:
            admission = self.evaluate(profile, requirement) if requirement.feature in FEATURES else (
                unsupported(requirement, 'plugin does not understand this semantic requirement'))
            admissions.append(admission)
            if admission.disposition is Disposition.UNSUPPORTED:
                detail = ('instance '+ '/'.join(requirement.instance)+'; ' if requirement.instance else '')
                detail += ', '.join(name+'='+value for name, value in requirement.bindings)
                detail += ('; '+requirement.context) if requirement.context else ''
                notes = [dict(location=location(requirement.file, requirement.line, requirement.column),
                              message=detail)] if detail else []
                diagnostics.append(record('E_BACKEND_CAPABILITY', requirement.feature+' is unavailable on '+
                    self.name+' '+str(profile.version)+': '+admission.reason,
                    requirement.file, requirement.line, requirement.column, related=notes))
        return AdmissionReport(profile, tuple(admissions), tuple(diagnostics))

    def evaluate(self, profile, requirement):
        raise NotImplementedError

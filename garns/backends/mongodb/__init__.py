"""MongoDB admission preserves topology and feature-compatibility conditions."""
from ..contract import (ATOMIC_MULTI_RECORD, CapabilityBackend, EngineVersion,
                        StartupCheck, configured, unsupported)


class MongoDBBackend(CapabilityBackend):
    name = 'mongodb'
    major_families = (8,)
    minimum_precision = 2

    def evaluate(self, profile, requirement):
        if requirement.feature != ATOMIC_MULTI_RECORD:
            return unsupported(requirement, 'no equivalent native constraint/column primitive in this profile')
        options = dict(profile.options)
        topology = options.get('topology')
        minimum = '4.2' if topology == 'sharded' else '4.0'
        fcv = options.get('feature_compatibility_version')
        if fcv is not None:
            try:
                actual = EngineVersion.parse(fcv)
            except ValueError:
                return unsupported(requirement, 'feature compatibility version is not a dotted version')
            if not actual.at_least(minimum):
                return unsupported(requirement, 'transaction topology needs compatibility version '+minimum)
            # A claimed compatibility version newer than the selected engine is invalid.
            if not profile.version.at_least(fcv):
                return unsupported(requirement, 'compatibility version exceeds selected engine version')
        checks = [StartupCheck('topology', ('replica_set', 'sharded'))]
        if fcv is None:
            # This property names a probe result, not a guessed default version.
            checks.append(StartupCheck('transaction_fcv_compatible', ('yes',)))
        elif topology is None:
            # An unknown topology can require the stronger sharded FCV threshold.
            if not EngineVersion.parse(fcv).at_least('4.2'):
                checks = [StartupCheck('topology', ('replica_set',))]
        return configured(requirement, profile, checks,
                          'multi-record transactions require compatible topology and FCV')

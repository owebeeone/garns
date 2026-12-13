"""Verify Phase 1 records alongside the existing proposal and decision checks."""
from hashlib import sha256
import json
from pathlib import Path
from gyld.authoring import capture
from gyld.model import encode_snapshot

HERE = Path(__file__).resolve().parent
PLAN = HERE.parent
inputs = {
    'execution_concepts': 'concepts.py',
    'execution_baseline': 'baseline.gyld.py',
    'execution_decisions': 'decisions.gyld.py',
    'december': 'rulings/december.gyld.py',
    'mandate': 'phase1/mandate.gyld.py',
}
attrs = json.loads((PLAN / 'annotations.json').read_text())
attrs['source_pins'] = {k: v for k, v in attrs['source_pins'].items() if k in inputs}
attrs['declarations'] = {k: v for k, v in attrs['declarations'].items() if k.split(':')[0] in inputs}


def declare(module, pin, names):
    attrs['source_pins'][module] = pin
    for name in names.split():
        key = module + ':' + name
        attrs['declarations'][key] = {'key': key}


declare('december', '572c8bfbebc78e71340ecf41108db1b904aa25c533bae39011c579b666658310',
        'Decision Resolves OwnerReview DependencyAtom DiagnosticCompatibility DecemberReview')
attrs['declarations']['december:Resolves'].update(
    owner={'sort': 'occurrence', 'accepts': 'december:Decision'},
    roles={'targets': {'sort': 'occurrence'}}, mode='observed')
declare('mandate', '659be115cff121a3a4928b1b0a4e0bfb81b2ea78327c3946157d370386650031',
        'Direction Dispatch Boundary PendingGuard PhaseOneMandate')


def verify(entry, root):
    sources = {k: (PLAN / v).read_text(encoding='utf-8') for k, v in inputs.items()}

    def build():
        return capture(sources, entry=entry, root=root, lineage='garns-resolver-phase1-' + entry,
                       revision='1', annotations=attrs, context={'semantics': 'GY-IC@0.2',
                       'scope': 'resolver redesign phase 1 only'})

    result = build()
    data = encode_snapshot(result)
    if data != encode_snapshot(build()):
        raise ValueError('Unstable ' + entry)
    print(root, sha256(data).hexdigest())
    return result.data


data = verify('mandate', 'PhaseOneMandate')
definitions = data['catalogue']['definitions']
names = {row['id']: definitions[row['definition']]['label'] for row in data['occurrences']}
links = [(names[a['owner']['occurrence']], names[t['occurrence']])
         for a in data['assertions'] if a['source']['qualified_slot'].endswith('.resolves')
         for t in a['roles']['targets']['refs']]
if links != [('Dispatch', 'Staffing')]:
    raise ValueError(links)


def subject(module, pin, names):
    inputs[module] = 'phase1/' + module + '.gyld.py'
    declare(module, pin, names)


subject('candidates', '20ee4a20dfcf8ca2551e8679d0c1c852bfdd4ebc4100e1210bbc01a37d775afe',
        'CandidateOne')
subject('measurements', 'fb523d5ccccf00f19194a11088cf5f27fd18cc5151521c0a8713c936a1b83bf8',
        'Environment FirstModel CaseCoverage')
subject('round1', 'c0287e8d37b280759f81062674128f9aa669b82c5232d3e4d1d346e5fc3d1a01',
        'FirstReviews NestedFailure PendingEvidence RepairScope')
subject('followups', 'b4ebc11b060d6b5e99f675e75864941078969dfcd116c46cf198019e97e2c1a6',
        'ComparingEvidence FaultTransport UnsupportedRoutes RegistrationLifetime MeasuringWork RemainingCoverage')
subject('review', '4b3e77e56b2c5d55dbea3201d5013fe3dfb0f781d18175f5650bc6ce2523ac1e',
        'FirstGate')


def records(data):
    definitions = data['catalogue']['definitions'].values()
    return {d['label']: d['source']['authoring']['properties'] for d in definitions}


first = records(verify('review', 'FirstGate'))
from history import verify_history, verify_counts, repairs
import argparse
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('lane', type=Path, help='GWZ checkout holding the resolver-redesign commits')
lane = parser.parse_args().lane.resolve()
pair = verify_history(lane, first['CandidateOne'])

# The next capture cites the old receipt, without importing unrelated policy modules.
def omit(*modules):
    for module in modules:
        del inputs[module]
        del attrs['source_pins'][module]
    attrs['declarations'] = {k: v for k, v in attrs['declarations'].items() if k.split(':')[0] in inputs}


omit('review', 'followups', 'measurements', 'mandate', 'december', 'execution_decisions')
subject('baseline_runs', 'af0d5b3010d8aa6fcb6c24552923d65fcf46a34b19de7d6ce1a654f204671eeb',
        'NativeChecks Conformance Repetition')
subject('repairs', '1530028a6ba9a04e63ad7d9229dc0c94f943ae0e42d4d6d2d7e0620042e5e9a0',
        'CandidateTwo ModelRepairs RegressionChecks')
subject('round2', '3ff252186df90331eecc68656ea2394e3bdb5b922b1d7562f6af9bb9ba40f6fb',
        'SecondReviews FourOperands SecondGate')
second = records(verify('round2', 'SecondGate'))
pair = repairs(lane, pair, second['CandidateTwo'], pending=92, groups=1312)
verify_counts(lane, pair, dict(algebra=1947, chains=989, growth=492, catalogue=984))

subject('regressions', '5b2087e610b3962acf8285830166f4ade2a3cb27548d3e49ce491598266c8867',
        'ThirdControls AdversarialGrowth ProjectionChecks')
subject('composition', '95e040a46ebfec9429852f0554201e02cdcfcf83003946aaaab5697b0e709949',
        'CandidateThree SharedProjection ThirdChecks')
subject('round3', '83581394564cab6b620aece1669a7b9480fef8058f79adf2908aeb752ccb56cb',
        'ThirdReviews ReuseCriteria ThirdGate')
third = records(verify('round3', 'ThirdGate'))
pair = repairs(lane, pair, third['ThirdControls'], pending=33, witnesses=66)
pair = repairs(lane, pair, third['CandidateThree'], composition=1004)
verify_counts(lane, pair, dict(algebra=1673, chains=989, growth=884, catalogue=984))

subject('reuse', '04e9efb96c663aa68a8865ed59a64eb13c29c9d3491e3087e5e4ee44f63b6bb0',
        'CandidateFour Reuse ReuseChecks')
subject('round4', 'eb441e3ce40fb4425f4aad124425dee7974c1b560c36e9ece22d1c9a5a5e4732',
        'FourthReviews RestrictedMaps FourthGate')
fourth = records(verify('round4', 'FourthGate'))
pair = repairs(lane, pair, fourth['CandidateFour'], reuse=507)
verify_counts(lane, pair, dict(algebra=1925, chains=989, growth=1102, catalogue=984))

subject('round5', '1cda64437f785ece5e69cb5fc128e1b5a4f46f4f99a236e82613d6631dbb49e3',
        'CandidateFive FifthChecks FifthReviews FifthGate')
fifth = records(verify('round5', 'FifthGate'))
pair = repairs(lane, pair, fifth['CandidateFive'], pair=270)
verify_counts(lane, pair, dict(algebra=1965, chains=989, growth=1211, catalogue=984))
subject('outcome', '7d66f46cf32323daa4b99bc9d6831a9329cfdd1cf7c02c510a2519420e6b5793',
        'FinalCandidate GateEvidence IndependentReview Disposition PhaseOneOutcome')
last = records(verify('outcome', 'PhaseOneOutcome'))
pair = repairs(lane, pair, last['FinalCandidate'], pair=193)
verify_counts(lane, pair, dict(algebra=1995, chains=989, growth=1344, catalogue=984))

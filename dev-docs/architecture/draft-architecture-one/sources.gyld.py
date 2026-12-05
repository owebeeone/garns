"""Pinned Gyld reference inputs; original language requirements are not replaced."""
from draft_concepts import SourceArtifact
class QualitySource(SourceArtifact):
    'R1 through R8 sibling records are controlling quality requirements; full clauses remain at their captured paths.'
    path = '../current/capture/requirements/quality_r1.gyld.py'
    sha256 = 'dd7db2c1f9bc192d860bb17433ab09b0dfe6b40e99a43a119ac3b523f57a54c4'
    reference_inventory_sha256 = 'dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953'
    evidence_scope = 'requirement/lesson source, not evidence of implementation acceptance'
class ApplicationSource(SourceArtifact):
    'Native facts, loaded input, one format, pending, exact values, privacy and consumer obligations.'
    path = '../current/capture/requirements/application.gyld.py'
    sha256 = '9f8562fe9365398c91297691eccf1ac28940fb2e48d1918da6e1e5f5b994b8e0'
    reference_inventory_sha256 = 'dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953'
    evidence_scope = 'requirement/lesson source, not evidence of implementation acceptance'
class LanguageSource(SourceArtifact):
    'D/H and causal requirement siblings retain the language rules; no blanket conformance claim.'
    path = '../current/capture/requirements/language_d1.gyld.py'
    sha256 = '3b61167d948ec6e138154de3a084e54981cfc816ae4ca69af80c92450b1b838f'
    reference_inventory_sha256 = 'dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953'
    evidence_scope = 'requirement/lesson source, not evidence of implementation acceptance'
class LessonSource(SourceArtifact):
    'Do not confuse scheduler tests with publication or consumer acceptance; recognise substantial work packages.'
    path = '../current/capture/retrospective/lessons.gyld.py'
    sha256 = '0a9f7bacba0713170458443023db1fdf5291f7f0e1c499d63590bc21eb17bd07'
    reference_inventory_sha256 = 'dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953'
    evidence_scope = 'requirement/lesson source, not evidence of implementation acceptance'
class MeaningSource(SourceArtifact):
    'Semantic identity/use, owner roles, outcomes, literal observations and snapshot trust.'
    path = '../current/capture/meaning/distinctions.gyld.py'
    sha256 = '8846e834971bd07493beab97249ed8a78d915b9fec93aadf9695176d35fb4db6'
    reference_inventory_sha256 = 'dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953'
    evidence_scope = 'requirement/lesson source, not evidence of implementation acceptance'

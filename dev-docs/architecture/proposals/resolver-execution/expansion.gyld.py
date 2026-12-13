"""Phase 4. Each specialist owns distinct leaf modules and dedicated tests."""
from execution_concepts import Policy, Package, Gate, Applies, Cites, Follows, Raises
from execution_baseline import Design, PhaseZero
from execution_decisions import DepthCharge, Diagnostics
from execution_coordination import Assurance, Integration
from execution_slice import SliceGate

class AreaContract(Policy):
    """Proposed scheduling after a positive owner ruling at the slice gate."""
    input = 'Lead supplies the same integrated slice, interface revision, exact files, rule IDs and case assignments from 1.5 to every worker. Existing shared files remain with the lead.'
    local = 'Each numbered step delivers its own implementation, tests, assigned authoritative rule cases, assigned captured files and remaining gaps. Keep all applicable variadic cases enabled. Verify cold, warm, reordered and isolated queries where supported.'
    order = 'Start six specialists together if assigned. Lead integrates signatures, patterns, requirements, values, packs and applications in that order. This is a proposed landing order. Independent drafting can overlap. Recheck consuming packages after each provider lands.'
    contention = 'For a missing provider, test the agreed boundary and mark end-to-end results pending. Avoid duplicate evaluators and alternate caches. For overlapping files, send a minimal request to the lead or sequence the edits.'
    cites = Cites[Design]

class Signatures(Package):
    """Supply formal information to binding and matching."""
    owner = 'Signatures specialist'
    steps = '4.1 4.2'
    output = 'Signature, slot and default modules with dedicated tests.'
    accept = 'Check earlier-formal defaults, omitted values, kinds and pack tails under the same positional schedule.'
    follows = Follows[SliceGate]
    applies = Applies[AreaContract]

class Patterns(Package):
    """Consume the signature contract without owning its storage."""
    owner = 'Patterns specialist'
    steps = '4.3 4.4'
    output = 'Specialisation ranking, family patterns and signature relations.'
    accept = 'Check repeated pack equality, ambiguity and ordering. Preserve DR-10 and list the unresolved language rule.'
    follows = Follows[SliceGate]
    applies = Applies[AreaContract]

class Requirements(Package):
    """Own probe boundaries and selection across concept bodies."""
    owner = 'Requirements specialist'
    steps = '4.5 4.6 4.10 4.11 4.14'
    output = 'Entry, fallback and exhaustion, supports composition, concepts, nested probes and member support.'
    accept = 'Verify DR-11 and DR-12, independent sibling checks, inherited bindings, candidate rejection and the selected-body barrier. Values owns Boolean scheduling.'
    follows = Follows[SliceGate]
    applies = Applies[AreaContract]

class Values(Package):
    """Return typed value outcomes to the common classifier."""
    owner = 'Values specialist'
    steps = '4.7 4.8 4.9'
    output = 'Evaluate, mandatory Boolean operands, scalar shim calls, lists and list indexing.'
    accept = 'Run mandatory operand and bounds cases. Preserve the shim and native/values boundary. Pack indexing belongs to Packs.'
    follows = Follows[SliceGate]
    applies = Applies[AreaContract]

class Packs(Package):
    """Exercise expansion across the common cursor and alias projection."""
    owner = 'Packs specialist'
    steps = '4.12 4.13'
    output = 'Pack indexing, peeling, builtins, expressions and zip completion.'
    accept = 'Check empty, singleton and many arguments, written suffixes, pending lengths, known unequal lengths, unrelated packs and transparent aliases. Compare with dependent-only controls.'
    follows = Follows[SliceGate]
    applies = Applies[AreaContract]

class Applications(Package):
    """Complete requests behind existing graph consumers."""
    owner = 'Applications specialist'
    steps = '4.15 4.16 4.20'
    output = 'Member values and formal members, creation and component identities, library roots, effects and Apply.'
    accept = 'Verify captured graph and application sessions. Resolve Context environments in the new adapter before claiming reordered coverage for the ten affected sessions. Refer shared adapter edits to lead.'
    follows = Follows[SliceGate]
    applies = Applies[AreaContract]
    cites = Cites[PhaseZero]

class CrossCutting(Package):
    """One writer reconciles cycles, depth and diagnostic anchoring after all producers land."""
    owner = 'Lead'
    steps = '4.17 4.18 4.19'
    output = 'Integrated cycle, limit and rendering policies and cross-area tests.'
    accept = 'Keep component IDs unique within the session for stalled cycles. Check edge charges, root limits, cache hits, deterministic ordering, positions and related notes against the recorded rulings.'
    follows = Follows[Signatures, Patterns, Requirements, Values, Packs, Applications]
    applies = Applies[Integration]
    raises = Raises[DepthCharge, Diagnostics]

class EngineGate(Gate):
    """Report behaviour and cost on the integrated revision."""
    owner = 'Lead'
    steps = 'gate4'
    output = 'All-case comparison, growth and size reports, independent reviews and discrepancy dispositions.'
    accept = 'Require 140/140 rows and 26/26 probes, including the session portions of graph cases. Every case agrees or has a closed disposition. Every applicable growth generator passes. Record remaining graph-entry checks at 5.4.'
    follows = Follows[CrossCutting]
    applies = Applies[Assurance]
    cites = Cites[Design, PhaseZero]

"""Naming policy over serialized native selection facts; no semantic evaluator.

The native scheduler owns declarations, paths, concrete identities and inventories.
This consumer applies the existing backend naming policy and emits review proposals.
Variadic pack actuals have no legacy v1 fingerprint contract and remain explicit
E_RENAMER_UNSUPPORTED diagnostics pending an additive, versioned identity contract.
"""
import hashlib
import json
from pathlib import Path

from ..cst import children, tokens
from .contracts import CONTRACTS


def first(node, kind):
    return next(iter(children(node, kind)), None)


def digest(value):
    return 'sha256:' + hashlib.sha256(json.dumps(value, sort_keys=True,
                                                ensure_ascii=True).encode()).hexdigest()


def literal(text):
    return None if text == 'none' else json.loads(text)


def parse(node):
    destination = literal(tokens(first(node, 'renamer_proposal_destination'))[1])
    header = dict(destination=destination)
    if first(node, 'renamer_file_state'):
        strings = [literal(c['text']) for c in node['children'] if c.get('token') == 'STRING']
        versions = [int(c['text']) for c in node['children'] if c.get('token') == 'RENAMER_VERSION']
        paths = children(node, 'path')
        baseline = tokens(first(node, 'renamer_baseline'))
        header.update(format=strings[0], lowerer=strings[1], namespace=strings[2],
                      version=versions[0], mapping_version=versions[1],
                      state=tokens(first(node, 'renamer_file_state'))[0],
                      target=''.join(tokens(paths[0])), backend=''.join(tokens(paths[1])),
                      baseline={key: literal(baseline[baseline.index(key)+1])
                                for key in ('accepted', 'applied', 'physical', 'model', 'binding')},
                      mode=baseline[baseline.index('mode')+1])
    entries = []
    for entry in children(node, 'rename_entry'):
        state = next(c for c in children(entry) if c['node'].startswith('renamer_') and
                     c['node'] != 'renamer_path')
        words = tokens(state)
        entries.append(dict(path=''.join(tokens(first(entry, 'renamer_path'))),
                            state=words[1], object=literal(words[3]), property=literal(words[5]),
                            value=literal(words[7]), node=entry))
    return header, entries


def render(name, header, entries):
    q = lambda value: 'none' if value is None else json.dumps(value, ensure_ascii=True)
    b = header['baseline']
    lines = [f'export renamer {name} {{',
             '    format "garns.renamer" version 1', '    state proposed',
             '    target '+header['target'],
             f'    lowerer {q(header["lowerer"])} mapping version 1',
             '    backend '+header['backend'], '    namespace '+q(header['namespace']),
             '    proposal '+q(header['destination']), '    baseline {',
             '        mode '+header['mode']]
    lines.extend('        '+key+' '+q(b[key]) for key in
                 ('accepted', 'applied', 'physical', 'model', 'binding'))
    lines.append('    }')
    for entry in entries:
        lines.extend(['    rename '+entry['path']+' {', '        state '+entry['state'],
                      '        object '+q(entry['object']),
                      '        property '+q(entry['property'])+' = '+q(entry['value']), '    }'])
    return '\n'.join([*lines, '}', ''])


def _constant_key(value):
    kind = value['kind']
    if kind == 'integer':
        return kind, int(value['value'], 16)
    if kind in {'string', 'boolean'}:
        return kind, value['value']
    from ..values import ValueKind
    element = value['element']
    scalar = {'Text': ValueKind.STRING, 'Integer': ValueKind.INTEGER,
              'Boolean': ValueKind.BOOLEAN}[element['scalar']]
    for _ in range(element['lists']):
        scalar = ('list', scalar)
    return 'list', scalar, tuple(_constant_key(item) for item in value['items'])


def _constant_uid(value):
    def render(key):
        if type(key) is int:
            return hex(key)
        if isinstance(key, tuple):
            parts = ', '.join(render(item) for item in key)
            return '(' + parts + (',' if len(key) == 1 else '') + ')'
        return repr(key)
    return 'constant:' + render(_constant_key(value))


def portable_selection(fact, references, nodes=None, memo=None, active=None,
                       recursive_context=None):
    """Hash the observed DAG with child IDs from the established v1 contract."""
    memo = {} if memo is None else memo
    active = set() if active is None else active
    recursive_context = set() if recursive_context is None else recursive_context
    node_id = fact if isinstance(fact, str) else None
    if node_id is not None:
        fact = nodes[node_id]
        if node_id in active:
            # This stub belongs only to this DFS path. It must never poison
            # the memo for the complete semantic node in another occurrence.
            recursive_context.update(active)
            fact = {**fact, 'recursive': True}
        elif node_id in memo:
            return memo[node_id]
        else:
            active.add(node_id)
    if 'unsupported' in fact:
        raise ValueError(fact['unsupported'])
    if 'constant' in fact:
        fact = dict(declaration=_constant_uid(fact['constant']), name='<constant>',
                    kind='value', instance=[], surface=False, arguments=[],
                    bindings={}, role_owner=None, provenance=[])
    identity = {key: fact[key] for key in ('declaration', 'instance', 'surface')}
    recursive = fact.get('recursive', False)
    def child(value):
        return portable_selection(value, references, nodes, memo, active,
                                  recursive_context)['reference_id']
    if recursive:
        identity['recursive'] = True
    else:
        identity['arguments'] = [child(arg) for arg in fact['arguments']]
        identity['bindings'] = {key: child(arg)
                                for key, arg in sorted(fact['bindings'].items())}
        identity['role_owner'] = child(fact['role_owner']) if fact['role_owner'] else None
    reference_id = hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest()
    result = dict(reference_id=reference_id, name=fact['name'], kind=fact['kind'],
                  **identity, provenance=list(fact['provenance']))
    existing = references.get(reference_id)
    if existing:
        for site in result['provenance']:
            if site not in existing['provenance']:
                existing['provenance'].append(site)
        result = existing
    else:
        references[reference_id] = result
    if node_id is not None and not recursive:
        active.remove(node_id)
        if node_id not in recursive_context:
            memo[node_id] = result
    return result


def unsupported_identities(context):
    """Inspect the observer's explicit unsupported markers without resolving source."""
    nodes = context.get('portable_facts')
    if nodes is not None:
        return sorted({fact['unsupported'] for fact in nodes.values() if 'unsupported' in fact})
    pending = [item['portable_selection'] for item in context['objects']]
    messages = set()
    while pending:
        fact = pending.pop()
        if 'unsupported' in fact:
            messages.add(fact['unsupported'])
        pending.extend(fact.get('arguments', []))
        pending.extend(fact.get('bindings', {}).values())
        if fact.get('role_owner'):
            pending.append(fact['role_owner'])
    return sorted(messages)


def reconcile(report, context, input_paths):
    node = context['syntax']
    header, entries = parse(node)
    root_name = context['target']
    fatal = []

    def error(code, message, entry=None, blocking=False):
        at = entry['node'] if entry else node
        report['diagnostics'].append(dict(code=code, message=message,
            file=context['source'], line=at['line'], column=at['column'],
            related=[context['deployment_note']]))
        if blocking:
            fatal.append(code)

    stores = context['stores']
    if len(stores) != 1 or stores[0][0] not in CONTRACTS:
        error('E_RENAMER_BACKEND', 'renamer requires exactly one store with a registered naming contract',
              blocking=True)
        return
    contract = CONTRACTS[stores[0][0]]
    if not context['bound']:
        error('E_RENAMER_UNBOUND', 'renamer deployment must be fully instantiated', blocking=True)
        return
    minimal = 'state' not in header
    if minimal:
        header.update(format='garns.renamer', version=1, mapping_version=1, state='proposed',
                      target=root_name, lowerer=contract.lowerer,
                      backend=contract.backend, namespace=contract.namespace, mode='bootstrap',
                      baseline=dict(accepted=None, applied=None, physical=None, model=None,
                                    binding='naming:'+digest([context['deployment_source'],
                                        root_name, context['deployment_instance'], stores[0], contract.namespace])))
    else:
        if (header['format'], header['version'], header['mapping_version']) != ('garns.renamer', 1, 1):
            error('E_RENAMER_FORMAT', 'unsupported renamer or mapping format', blocking=True)
        if (header['backend'], header['lowerer'], header['target']) != (
                contract.backend, contract.lowerer, root_name):
            error('E_RENAMER_BACKEND', 'renamer target/backend/lowerer does not match deployment',
                  blocking=True)
        b = header['baseline']
        if contract.validate('namespace', header['namespace']) or not b['binding']:
            error('E_RENAMER_BASELINE', 'namespace and binding must be nonempty', blocking=True)
        pins = [b[key] for key in ('accepted', 'applied', 'physical')]
        if (header['mode'] == 'bootstrap' and any(pins) or
                header['mode'] == 'continuation' and not all(pins)):
            error('E_RENAMER_BASELINE', 'baseline mode and predecessor pins disagree', blocking=True)
    try:
        if not header['destination'] or '\x00' in header['destination']:
            raise ValueError('empty or NUL-containing filename')
        destination = Path(context['source']).parent / header['destination']
        if destination.resolve() in input_paths:
            raise ValueError('proposal destination is an input file')
    except (OSError, ValueError, RuntimeError) as problem:
        error('E_RENAMER_OUTPUT', 'invalid proposal destination: '+str(problem), blocking=True)
        return
    if fatal:
        return
    if not context['inventory_valid']:
        if not report['diagnostics']:
            raise ValueError('invalid native naming inventory has no diagnostic')
        return
    unsupported = unsupported_identities(context)
    if unsupported:
        for message in unsupported:
            error('E_RENAMER_UNSUPPORTED', message, blocking=True)
        return
    objects = {item['key']: dict(item) for item in context['objects']}
    memo = {}
    for item in objects.values():
        item['selection'] = portable_selection(item['portable_selection'], report['relation_references'],
                                                context.get('portable_facts'), memo)
    paths = context['paths']
    used, anchors, occupied, output = {}, {}, {}, []
    missing, entry_paths = [], set()
    for entry in entries:
        entry = dict(entry)
        output.append(entry)
        assignment = (entry['path'], entry['property'])
        if assignment in entry_paths:
            error('E_RENAMER_DUPLICATE', 'duplicate mapping entry: '+entry['path'], entry, True)
        entry_paths.add(assignment)
        key = paths.get(entry['path'])
        property_kind = ('relation' if entry['property'] == contract.relation_property else
                         'field' if entry['property'] == contract.field_property else None)
        if property_kind is None:
            error('E_RENAMER_PROPERTY', 'unknown naming property: '+entry['property'], entry, True)
        if entry['object'] is not None:
            if not entry['object']:
                error('E_RENAMER_IDENTITY', 'object anchor must be nonempty', entry, True)
            identity = key if key is not None else ('unresolved', entry['path'])
            if entry['object'] in anchors and anchors[entry['object']] != identity:
                error('E_RENAMER_IDENTITY', 'object anchor is assigned to distinct instances: '+
                      entry['object'], entry, True)
            anchors[entry['object']] = identity
        if property_kind and entry['value'] is not None:
            reason = contract.validate(property_kind, entry['value'])
            if reason:
                error('E_RENAMER_PROPERTY', reason+': '+entry['path'], entry, True)
        if key is None:
            if entry['path'].split('.')[0] != root_name:
                error('E_RENAMER_PATH', 'mapping is outside the selected deployment: '+entry['path'], entry)
            else:
                error('E_RENAMER_PATH', 'mapping path no longer resolves: '+entry['path'], entry)
            entry['state'] = 'unresolved' if entry['object'] and entry['value'] else 'unmapped'
            # A broken table path must not free its accepted physical name for reuse.
            if property_kind == 'relation' and entry['value'] is not None:
                collision = ('relation', header['namespace'], contract.collision_key(entry['value']))
                if collision in occupied:
                    error('E_RENAMER_COLLISION', 'unresolved relation still owns physical name: '+
                          entry['value'], entry, True)
                occupied[collision] = ('unresolved', entry['path'])
            continue
        item = objects[key]
        entry['selection'] = item['selection']
        expected = contract.role(item['kind'])
        if entry['property'] != expected:
            error('E_RENAMER_PROPERTY', 'expected '+expected+' for '+entry['path'], entry, True)
            continue
        if key in used:
            error('E_RENAMER_DUPLICATE', 'multiple mappings address the same concrete object: '+
                  entry['path'], entry, True)
        used[key] = entry
        if entry['value'] is not None:
            domain = item['owner'] if item['kind'] == 'field' else header['namespace']
            collision = (item['kind'], domain, contract.collision_key(entry['value']))
            if collision in occupied and occupied[collision] != key:
                error('E_RENAMER_COLLISION', 'physical name collision: '+entry['value'], entry, True)
            occupied[collision] = key
        if entry['state'] != 'resolved':
            missing.append(entry['path'])
    # Retain every old entry, including ones which cannot be matched. Allocate only
    # review suggestions; no similarity matching or automatic continuity repair.
    for key, item in sorted(objects.items(), key=lambda pair: pair[1]['path']):
        existing = used.get(key)
        if existing and existing['state'] != 'unmapped':
            continue
        path, kind = existing['path'] if existing else item['path'], item['kind']
        parts = path.split('.')
        entry = existing or dict(path=path, state='unmapped', object=None,
                                 property=contract.role(kind), value=None,
                                 selection=item['selection'])
        if entry['value'] is None:
            value = contract.propose(parts, kind)
            domain = item['owner'] if kind == 'field' else header['namespace']
            attempt = 0
            while (kind, domain, contract.collision_key(value)) in occupied:
                attempt += 1
                value = contract.propose(parts, kind, str(attempt))
            occupied[(kind, domain, contract.collision_key(value))] = key
            entry['value'] = value
        if entry['object'] is None:
            identity = [header['baseline']['binding'], path, kind]
            anchor = kind+':'+digest(identity)[7:]
            attempt = 0
            while anchor in anchors and anchors[anchor] != key:
                attempt += 1
                anchor = kind+':'+digest([*identity, attempt])[7:]
            entry['object'] = anchor
            anchors[anchor] = key
        if existing is None:
            output.append(entry)
            missing.append(path)
    if any(not d['code'].startswith('E_RENAMER_') for d in report['diagnostics']):
        fatal.append('graph')
    if report['dependent_obligations']:
        fatal.append('unbound')
    if missing:
        error('E_RENAMER_INCOMPLETE', 'mapping requires review for: '+', '.join(missing))
    if not minimal and header['state'] == 'proposed':
        error('E_RENAMER_PROPOSED', 'proposed renamer must be reviewed before acceptance')
    old_model = header['baseline']['model']
    header['baseline'] = {**header['baseline'], 'model': digest([
        [item['path'], item['selection']] for item in sorted(objects.values(), key=lambda x:x['path'])])}
    proposal = dict(target=root_name, renamer=context['renamer'],
                  source=context['source'], destination=str(destination.absolute()),
                  backend=contract.backend, backend_version=stores[0][1],
                  naming_valid=not fatal and not missing and not any(
                      e['state'] != 'resolved' for e in output) and header['state'] == 'accepted',
                  baseline_verified=False, lowering_verified=False, previous_model=old_model,
                  model_fingerprint_kind='garns.selected-naming-graph.v1',
                  entries=[{k:v for k,v in entry.items() if k != 'node'} for entry in output],
                  writable=not fatal, text=render(context['renamer'], header, output))
    report['renamer_proposals'].append(proposal)



def complete_naming(report, documents):
    """Complete only explicitly pending native naming stages in place."""
    contexts = report.get('native_naming_inputs', [])
    if not contexts or not any(d['code'] == 'E_NATIVE_NAMING_PENDING'
                               for d in report['diagnostics']):
        return report
    report['diagnostics'] = [d for d in report['diagnostics']
                             if d['code'] != 'E_NATIVE_NAMING_PENDING']
    paths = {Path(path).resolve() for path in documents}
    for context in contexts:
        reconcile(report, context, paths)
    unique = {}
    for diagnostic in report['diagnostics']:
        unique.setdefault(json.dumps(diagnostic, sort_keys=True), diagnostic)
    report['diagnostics'] = sorted(unique.values(), key=lambda d: (
        d['file'], d['line'], d['column'], d['code'], d['message']))
    report['passed'] = not report['diagnostics']
    report['complete'] = report['passed'] and not report['dependent_obligations']
    report['report_capabilities']['renamer_proposals'] = 'native_inventory_application_naming_policy'
    return report

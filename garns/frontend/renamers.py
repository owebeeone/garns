"""Validate naming against concrete selections and construct review-only proposals."""
from ..cst import declaration_clause
import hashlib
import json

from ..renamers.contracts import CONTRACTS
from .collection_types import fields, selected as describe, unbound
from .collections import frames
from .composition import selected
from .model import children, first, tokens
from .references import normalized
from .templates import canonical
from .inheritance import contributes_storage


def digest(value):
    return 'sha256:' + hashlib.sha256(json.dumps(value, sort_keys=True,
                                                ensure_ascii=True).encode()).hexdigest()


def literal(text):
    return None if text == 'none' else json.loads(text)


def parse(ref):
    node = ref.symbol.node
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


def member_names(r, ref, active=None, kinds=None):
    active = set() if active is None else active
    if ref.identity() in active:
        return set()
    active = active | {ref.identity()}
    result = {name for name, member in ref.symbol.members.names.items()
              if kinds is None or member.symbol.kind in kinds} if ref.symbol.members else set()
    for base in r.bases(ref, ref.symbol.members, ref.symbol.node):
        result.update(member_names(r, base, active, kinds))
    from .composition import shared_bases
    for base, _ in shared_bases(r, ref, ref.symbol.members, ref.symbol.node):
        result.update(member_names(r, base, active, kinds))
    return result


def inventory(r, deployment):
    """Index paths, retaining relation ownership even for one shared record type."""
    from .analysis import consumer_worlds
    objects, paths = {}, {}
    scope, node = deployment.symbol.members, deployment.symbol.node
    root_name = getattr(r, 'renamer_roots', {}).get(deployment.identity(), deployment.symbol.name)

    def add(path, kind, ref, owner=None):
        key = (kind, normalized(ref).identity()) if owner is None else (
            kind, owner, path[-1])
        text = '.'.join(path)
        paths[text] = key
        item = objects.setdefault(key, dict(path=text, kind=kind, ref=ref, owner=owner,
                                            selection=describe(r, ref)))
        item['path'] = min(item['path'], text)
        return key

    def visit(ref, path, active):
        if unbound(ref):
            r.error('E_RENAMER_UNBOUND', 'renamer requires a fully bound component at '+
                    '.'.join(path), node, scope, [ref])
        if ref.identity() in active:
            return
        if len(paths) > 10000:
            r.error('E_RENAMER_LIMIT', 'naming graph exceeds 10000 paths', node, scope)
        active = active | {ref.identity()}
        with frames(r, ref):
            storage_kinds = {'target', 'instance', 'shared', 'name_alias'}
            for name, declaration in sorted(ref.symbol.members.names.items()):
                if declaration.symbol.kind not in storage_kinds and not (
                        declaration.symbol.kind == 'parameter' and
                        'component' in declaration.symbol.flags):
                    continue
                member = r.members(ref, name, ref.symbol.members, node)
                if member is None:
                    r.error('E_RENAMER_GRAPH', 'inherited storage member is not addressable: '+
                            '.'.join([*path, name]), node, scope, [ref])
                member = r.dereference(member, scope, node)
                child_path = [*path, name]
                if member.symbol.kind == 'target':
                    relation_key = add(child_path, 'relation', member)
                    shape = first(member.symbol.node, 'type_ref')
                    row = canonical(r, r.declaration_type(member, shape)) if shape else member
                    names = fields(r, row) | fields(r, member)
                    identity = declaration_clause(member.symbol.node, 'identity_clause')
                    if identity and first(identity, 'type_ref'):
                        names.add('key')
                    for field_name in sorted(names):
                        field = r.member(member, field_name, member.symbol.members, node)
                        add([*child_path, field_name], 'field', field, relation_key)
                elif member.symbol.kind in {'module', 'world'} and selected(r, member):
                    visit(member, child_path, active)
            for edge, base in r.base_entries(ref, ref.symbol.members, node):
                label = first(edge, 'name') if edge.get('node') == 'base_spec' else None
                if label:
                    r.inherited_components.add(base.identity())
                    visit(base, [*path, tokens(label)[0]], active)
                elif contributes_storage(r, base):
                    r.error('E_INHERITANCE_NAME', 'inherited storage requires an explicit as name',
                            edge, ref.symbol.members, [base])

            body = first(ref.symbol.node, 'module_body') or ref.symbol.node
            for edge in children(body, 'shared_inherit'):
                if first(edge, 'name'):
                    continue  # Named shared aliases were visited as own members.
                reference = r.static_path(first(edge, 'path'), ref.symbol.members, 'shared storage reference')
                base = r.dereference(r.resolve_path(reference, ref.symbol.members,
                                                    ref.env, edge), scope, edge)
                visit(base, [*path, *reference], active)

    # Resolve each selected clause in its own binding environment, but address
    # inherited configuration through the concrete consuming deployment.
    def roots(consumer, active):
        if consumer.identity() in active:
            r.error('E_INHERITANCE_CYCLE', 'cyclic deployment configuration', node, scope)
        active = active | {consumer.identity()}
        with frames(r, consumer):
            for clause in children(consumer.symbol.node, 'deployment_property'):
                if tokens(clause)[:1] == ['world']:
                    path = r.static_path(first(clause, 'path'), consumer.symbol.members, 'world reference')
                    root = r.dereference(r.resolve_path(path, consumer.symbol.members,
                                         consumer.env, clause), scope, clause)
                    visit(root, [root_name, *path], set())
            for base in r.bases(consumer, consumer.symbol.members, consumer.symbol.node):
                roots(base, active)
    consumer_worlds(r, deployment)  # Enforce the same concrete-world rule as analysis.
    roots(deployment, set())
    return objects, paths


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


def validate(r, deployment, renamer):
    scope, node = renamer.symbol.scope, renamer.symbol.node
    header, entries = parse(renamer)
    root_name = getattr(r, 'renamer_roots', {}).get(deployment.identity(), deployment.symbol.name)
    fatal = []

    def error(code, message, entry=None, blocking=False):
        r.attempt(r.error, code, message, entry['node'] if entry else node, scope,
                  [deployment])
        if blocking:
            fatal.append(code)

    stores = []
    for name in sorted(member_names(r, deployment, kinds={'store'})):
        member = r.members(deployment, name, deployment.symbol.members, deployment.symbol.node)
        if member and member.symbol.kind == 'store':
            constructor = first(member.symbol.node, 'backend_constructor')
            stores.append([literal(c['text']) for c in constructor['children']
                           if c.get('token') == 'STRING'])
    if len(stores) != 1 or stores[0][0] not in CONTRACTS:
        error('E_RENAMER_BACKEND', 'renamer requires exactly one store with a registered naming contract',
              blocking=True)
        return
    contract = CONTRACTS[stores[0][0]]
    if unbound(deployment):
        error('E_RENAMER_UNBOUND', 'renamer deployment must be fully instantiated', blocking=True)
        return
    minimal = 'state' not in header
    if minimal:
        header.update(format='garns.renamer', version=1, mapping_version=1, state='proposed',
                      target=root_name, lowerer=contract.lowerer,
                      backend=contract.backend, namespace=contract.namespace, mode='bootstrap',
                      baseline=dict(accepted=None, applied=None, physical=None, model=None,
                                    binding='naming:'+digest([str(deployment.symbol.file),
                                        root_name, deployment.instance, stores[0], contract.namespace])))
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
        destination = renamer.symbol.file.parent / header['destination']
        if destination.resolve() in r.documents:
            raise ValueError('proposal destination is an input file')
    except (OSError, ValueError, RuntimeError) as problem:
        error('E_RENAMER_OUTPUT', 'invalid proposal destination: '+str(problem), blocking=True)
        return
    if fatal:
        return
    before = len(r.diagnostics)
    result = r.attempt(inventory, r, deployment)
    if result is None or len(r.diagnostics) != before:
        return
    objects, paths = result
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
    if any(not d.code.startswith('E_RENAMER_') for d in r.diagnostics):
        fatal.append('graph')
    if r.obligations:
        fatal.append('unbound')
    if missing:
        error('E_RENAMER_INCOMPLETE', 'mapping requires review for: '+', '.join(missing))
    if not minimal and header['state'] == 'proposed':
        error('E_RENAMER_PROPOSED', 'proposed renamer must be reviewed before acceptance')
    old_model = header['baseline']['model']
    header['baseline'] = {**header['baseline'], 'model': digest([
        [item['path'], item['selection']] for item in sorted(objects.values(), key=lambda x:x['path'])])}
    report = dict(target=root_name, renamer=renamer.symbol.name,
                  source=str(renamer.symbol.file), destination=str(destination.absolute()),
                  backend=contract.backend, backend_version=stores[0][1],
                  naming_valid=not fatal and not missing and not any(
                      e['state'] != 'resolved' for e in output) and header['state'] == 'accepted',
                  baseline_verified=False, lowering_verified=False, previous_model=old_model,
                  model_fingerprint_kind='garns.selected-naming-graph.v1',
                  entries=[{k:v for k,v in entry.items() if k != 'node'} for entry in output],
                  writable=not fatal, text=render(renamer.symbol.name, header, output))
    r.renamer_proposals.append(report)


def process(r, check_orphans=False):
    references = getattr(r, 'references', None)
    recording = references.recording if references else None
    if references:
        references.recording = False  # Inspecting names is not executable use.
    try:
        for deployment, renamer in r.renamer_requests.values():
            r.attempt(validate, r, deployment, renamer)
    finally:
        if references:
            references.recording = recording
    if check_orphans:
        consumed = {renamer.symbol.uid for _, renamer in r.renamer_requests.values()}
        for symbol in r.symbols:
            if symbol.kind == 'renamer' and symbol.uid not in consumed:
                r.attempt(r.error, 'E_RENAMER_CONTEXT',
                          'renamer validation requires selection by a concrete deployment',
                          symbol.node, symbol.scope)

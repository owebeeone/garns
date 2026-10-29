"""Usage coverage for the selected application graph, separate from type checking."""
from ..cst import declared_syntax
from collections import defaultdict

from ..diagnostics import DiagnosticSeverity, location, record
from .collection_types import RELATIONS, selected, unbound, value_type
from .model import Ref, children, first, tokens


DATA_TYPES = {'record', 'primitive', 'type', 'intent', 'enum', 'value_type', 'format'}
ENTRY_KINDS = {'query', 'question', 'operation', 'recipe', 'workflow'}


def normalized(ref):
    """Ignore unrelated lexical bindings, preserving allocation and bound formals."""
    allowed = {formal.uid for formal in ref.symbol.formals}
    scope = ref.symbol.scope
    while scope:
        if scope.owner:
            allowed.update(formal.uid for formal in scope.owner.formals)
        scope = scope.parent
    return Ref(ref.symbol, {key: value for key, value in ref.env.items() if key in allowed},
               ref.instance, ref.args, ref.surface,
               role_owner=normalized(ref.role_owner) if (
                   ref.role_owner and ref.symbol.kind == 'method') else None,
               provenance=ref.provenance)


class References:
    def __init__(self, resolver):
        self.r = resolver
        self.inventory = {}
        self.targets = defaultdict(set)
        self.edges = defaultdict(dict)
        self.type_uses = defaultdict(set)
        self.sites = {}
        self.callbacks = set()
        self.receivers = {}
        self.method_slots = set()
        self.recording = True

    def receiver(self, method, slot):
        # Keep the receiver outside semantic Ref identity/type compatibility.
        self.receivers[method] = normalized(slot)

    def called(self, method, scope, node):
        if not self.recording:
            return
        slot = self.receivers.get(method)
        origin = self.origin()
        if slot and origin:
            requirement = Ref(method.symbol, method.env, slot.instance, role_owner=slot)
            self.access(origin, requirement, scope, node, set())

    def context_methods(self):
        """Inventory methods per required context slot, even with one shared signature."""
        for ref, targets in list(self.inventory.values()):
            if ref.symbol.kind != 'host' or tokens(ref.symbol.node)[:2] != ['requires', 'context']:
                continue
            contract = self.r.value_type(ref, ref.symbol.scope, ref.symbol.node)
            if not contract or not contract.symbol.members:
                continue
            for name, declaration in contract.symbol.members.names.items():
                if declaration.symbol.kind != 'method':
                    continue
                method = self.r.members(contract, name, ref.symbol.scope, ref.symbol.node)
                requirement = normalized(Ref(method.symbol, method.env, ref.instance,
                                             role_owner=ref))
                key = requirement.identity()
                self.method_slots.add(ref.identity())
                self.inventory[key] = (requirement, set(targets))
                self.targets[key].update(targets)

    def component(self, ref, target):
        def visit(member):
            if unbound(member):
                return
            member = normalized(member)
            key = member.identity()
            self.targets[key].add(target)
            if key in self.inventory:
                # A second target still needs its membership on nested declarations.
                if target in self.inventory[key][1]:
                    return
                self.inventory[key][1].add(target)
            else:
                self.inventory[key] = (member, {target})
            if member.symbol.members and member.symbol.kind not in {'instance', 'shared',
                                                                      'name_alias'}:
                for child in member.symbol.members.names.values():
                    if child.symbol.kind in {'module', 'world', 'parameter', 'instance',
                                             'shared', 'name_alias'}:
                        continue
                    visit(Ref(child.symbol, member.env, member.instance,
                              provenance=member.provenance))
        visit(ref)

    def origin(self):
        return normalized(self.r.active_refs[-1]) if self.r.active_refs else None

    def typed(self, ref):
        if ref is None or not self.recording:
            return
        origin = self.origin()
        ref = normalized(ref)
        if origin and origin.identity() != ref.identity():
            self.type_uses[ref.identity()].add(origin.identity())
        for argument in ref.args:
            self.typed(argument)

    def expression(self, ref, scope, node):
        """Observe executable references, never annotations or dependency assertions."""
        if not self.recording:
            return
        origin = self.origin()
        if origin and node.get('node') == 'change_handler':
            self.callbacks.add(origin.identity())
        if not ref or node.get('node') not in {'name', 'identifier', 'path', 'callable_path',
                                              'postfix', 'postfix_part', 'expr_call'}:
            return
        if origin is None:
            return
        body = first(origin.symbol.node, 'read_body')
        assertion = first(body, 'depends_clause') if body else None
        if assertion:
            span, claimed = node.get('span', {}), assertion.get('span', {})
            if claimed.get('start', -1) <= span.get('start', -2) < claimed.get('end', -1):
                return
        self.access(origin, ref, scope, node, set())
        if ref in self.receivers:
            self.called(ref, scope, node)

    def access(self, origin, ref, scope, node, seen):
        if ref.identity() in seen:
            return
        seen.add(ref.identity())
        target = normalized(ref)
        key = target.identity()
        self.edges[origin.identity()][key] = target
        owner = scope.owner
        site = location(owner.file if owner else ref.symbol.file,
                        node.get('span', {}).get('line'), node.get('span', {}).get('column'))
        self.sites.setdefault((origin.identity(), key), site)
        if ref.role_owner:
            self.access(origin, ref.role_owner, scope, node, seen)
        # Reading/writing through an identity parameter accesses its exact relation.
        typed = value_type(self.r, ref, scope, node)
        if typed and typed is not ref:
            self.access(origin, typed, scope, node, seen)
        if ref.symbol.kind in {'builtin_type', 'type_expression'}:
            for argument in ref.args:
                self.access(origin, argument, scope, node, seen)

    def reachable(self, roots):
        pending, reached = list(roots), set()
        while pending:
            key = pending.pop()
            for target in self.edges.get(key, {}):
                if target not in reached:
                    reached.add(target)
                    pending.append(target)
        return reached

    def type_label(self, ref):
        arguments = ref.args or tuple(ref.env[f.uid] for f in ref.symbol.formals
                                      if f.uid in ref.env)
        if not arguments:
            return ref.symbol.name
        labels = [self.type_label(argument) for argument in arguments]
        if ref.symbol.name == 'type_union':
            return ' | '.join(labels)
        return ref.symbol.name+'<'+', '.join(labels)+'>'

    def bindings(self, ref):
        owners, scope = [ref.symbol], ref.symbol.scope
        while scope:
            if scope.owner:
                owners.append(scope.owner)
            scope = scope.parent
        return [dict(parameter=owner.name+'.'+formal.name,
                     label=self.type_label(ref.env[formal.uid]),
                     selection=selected(self.r, ref.env[formal.uid]))
                for owner in reversed(owners) for formal in owner.formals
                if formal.uid in ref.env]

    def signature(self, ref):
        from .model import CALLABLE_KINDS
        from .semantics import TYPE_NODES
        if ref.symbol.kind not in CALLABLE_KINDS | {'task'}:
            return None
        parameters = []
        for parameter in children(first(ref.symbol.node, 'parameters') or {}, 'parameter'):
            typed = declared_syntax(parameter)
            actual = self.r.declaration_type(ref, typed)
            parameters.append(dict(name=tokens(first(parameter, 'name'))[0],
                                   label=self.type_label(actual), selection=selected(self.r, actual)))
        result = self.r.declaration_type(ref, ref.symbol.declared_type) if (
            ref.symbol.declared_type) else None
        label = ref.symbol.name+'('+', '.join(p['name']+': '+p['label'] for p in parameters)+')'
        if result:
            label += ': '+self.type_label(result)
        return dict(label=label, parameters=parameters,
                    result=dict(label=self.type_label(result), selection=selected(self.r, result))
                    if result else None)

    def report(self, valid):
        if not valid:
            self.recording = False
            return dict(coverage_status='blocked_by_incomplete_analysis', coverage_complete=False,
                        reference_groups=[], reference_inventory=[], reference_edges=[])
        self.context_methods()
        self.recording = False
        executable = {key for key, (ref, _) in self.inventory.items()
                      if ref.symbol.kind in ENTRY_KINDS}
        callbacks = self.callbacks | {key for key, (ref, _) in self.inventory.items()
                                      if ref.symbol.kind == 'field' and self.edges.get(key)}
        targets = {target for _, names in self.inventory.values() for target in names}
        accessed = {target: self.reachable(key for key in executable
                                          if target in self.targets[key]) for target in targets}
        wired = {target: accessed[target] | self.reachable(
            {key for key in callbacks if target in self.targets[key]} |
            {key for key, (ref, _) in self.inventory.items()
             if ref.symbol.kind in {'type', 'intent'} and any(
                 target in self.targets[source] for source in self.type_uses[key])})
                 for target in targets}
        groups = {}
        for key, (ref, targets) in self.inventory.items():
            kind = ref.symbol.kind
            code = None
            severity = DiagnosticSeverity.ERROR
            missing = set(targets)
            if kind in RELATIONS:
                missing = {target for target in targets if key not in accessed[target]}
                code, message = 'E_REFERENCE_RELATION', 'relation has no query or mutation access'
            elif (kind in {'host', 'task'} or kind == 'method' and ref.role_owner) and (
                  tokens(ref.symbol.node)[:2] != ['requires', 'value']) and key not in self.method_slots:
                missing = {target for target in targets if key not in wired[target]}
                code, message = 'E_REFERENCE_FUNCTION', 'required callable slot has no executable use'
            elif kind in DATA_TYPES:
                missing = {target for target in targets if not any(
                    target in self.targets[source] for source in self.type_uses[key])}
                code, message = 'W_REFERENCE_TYPE', 'named data type has no incoming type reference'
                severity = DiagnosticSeverity.WARNING
            if not code or not missing:
                continue
            group_key = (code, ref.symbol.uid)
            if group_key not in groups:
                span = ref.symbol.node.get('span', {})
                diagnostic = record(code, message+': '+ref.symbol.name, ref.symbol.file,
                                    span.get('line'), span.get('column'), severity=severity)
                groups[group_key] = dict(diagnostic=diagnostic, occurrences=[])
            groups[group_key]['occurrences'].append(dict(selection=selected(self.r, ref),
                                                        targets=sorted(missing),
                                                        bindings=self.bindings(ref),
                                                        signature=self.signature(ref)))
        findings = list(groups.values()) if valid else []
        for group in findings:
            for occurrence in group['occurrences']:
                selection = occurrence['selection']
                owner = self.r.relation_references.get(selection['role_owner'])
                instance = '/'.join(part.rsplit(':', 1)[-1] for part in selection['instance'])
                bound = ', '.join(binding['parameter']+'='+binding['label']
                                  for binding in occurrence['bindings'])
                signature = occurrence['signature']
                group['diagnostic']['related'].append(dict(
                    location=group['diagnostic']['location'],
                    message=('context slot '+owner['name']+'; ' if owner else '')+
                            (signature['label']+'; ' if signature else '')+
                            'selected instance '+instance+('; '+bound if bound else '')+
                            '; targets '+', '.join(occurrence['targets'])))
        return dict(coverage_status='checked' if valid else 'blocked_by_semantic_errors',
                    coverage_complete=valid and not any(
                        group['diagnostic']['severity'] == 'error' for group in findings),
                    reference_groups=findings,
                    reference_inventory=[dict(selection=selected(self.r, ref),
                                              targets=sorted(targets),
                                              accessed=all(key in accessed[target]
                                                           for target in targets),
                                              accessed_targets=sorted(target for target in targets
                                                                      if key in accessed[target]))
                                         for key, (ref, targets) in self.inventory.items()
                                         if ref.symbol.kind in RELATIONS],
                    reference_edges=[dict(origin=selected(self.r, self.inventory[source][0]),
                                          target=selected(self.r, target),
                                          bindings=self.bindings(target),
                                          signature=self.signature(target) if valid else None,
                                          location=self.sites[(source, key)])
                                     for source, edges in self.edges.items()
                                     if source in self.inventory
                                     for key, target in edges.items()])

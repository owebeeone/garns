//! The library can visit a supplied component before it encounters any
//! world. Collect evidence in visit order and close only selected roots.
use super::*;

#[derive(Default)]
pub(super) struct Completion {
    storage: HashSet<EnvironmentId>,
    introduced_by: Map<EnvironmentId, Vec<EnvironmentId>>,
    unnamed: Vec<(SymbolId, EnvironmentId, (usize, usize))>,
    roots: Vec<InstanceId>,
    dependencies: Map<InstanceId, Vec<InstanceId>>,
    targets: Vec<(InstanceId, SymbolId, TermId)>,
}

impl<'a> Library<'a> {
    // Bases contribute declarations to the selected derived instance, while
    // retaining their own application bindings in both validation routes.
    pub(super) fn inherited_environment(
        &mut self,
        t: TermId,
        owner: SymbolId,
        mut bound: EnvironmentId,
        instance: InstanceId,
    ) -> EnvironmentId {
        let store = &mut self.session.store;
        if matches!(store.term(t), Term::Bound { .. } | Term::Nominal { .. }) {
            bound = store.owned_environment(bound, owner, vec![]);
        }
        store.component_environment(bound, owner, instance)
    }

    pub(super) fn visit_bound_base(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        t: TermId,
        site: &Value,
        depth: usize,
    ) {
        let store = &self.session.store;
        if store.environment_owner(env) != Some(id) {
            return;
        }
        let Some(instance) = store.environment_instance(env) else {
            return;
        };
        let Some((owner, bound)) = crate::application::context(&mut self.session, t) else {
            return;
        };
        let frame = self.inherited_environment(t, owner, bound, instance);
        self.completion.unnamed.push((id, frame, position(site)));
        self.completion
            .introduced_by
            .entry(frame)
            .or_default()
            .push(env);
        if self.selected || self.seen.contains(&(owner, frame)) {
            return;
        }
        if depth >= self.limit {
            self.fail(id, site, "E_LIMIT", "library binding depth exceeded");
            return;
        }
        self.queue.push_back((owner, frame, depth + 1));
    }

    pub(super) fn observe_component(&mut self, id: SymbolId, env: EnvironmentId) {
        let store = &self.session.store;
        let Some(instance) = store.environment_instance(env) else {
            return;
        };
        if store.environment_owner(env) == Some(id)
            && let Some(scope) = self.session.core.symbol(id).members()
            && self.session.core.names(scope).iter().any(|(_, child)| {
                self.session
                    .core
                    .symbol(child)
                    .declaration()
                    .is_some_and(|d| {
                        d.kind == Kind::Target
                            && !d
                                .modifiers
                                .contains(crate::declarations::kinds::Modifier::Extern)
                    })
            })
        {
            self.completion.storage.insert(env);
        }
        let key = store.instance_key(instance);
        if key.declaration != id {
            return;
        }
        if self.session.core.symbol(id).kind() == Kind::World {
            self.completion.roots.push(instance);
        }
        if let Some(parent) = key.role_owner {
            self.completion
                .dependencies
                .entry(parent)
                .or_default()
                .push(instance);
        }
        // Selected specializations retain primary bindings one frame up.
        let mut frame = Some(key.environment);
        while let Some(bound) = frame {
            for &(_, actual) in store.bindings(bound) {
                if let Term::Component {
                    instance: child, ..
                } = *store.term(store.unalias(actual))
                {
                    self.completion
                        .dependencies
                        .entry(instance)
                        .or_default()
                        .push(child);
                }
            }
            frame = store.parent_environment(bound);
        }
    }

    pub(super) fn observe_ownership(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        role: &str,
        term: TermId,
    ) {
        let store = &self.session.store;
        let Some(instance) = store.environment_instance(env) else {
            return;
        };
        if role == "alias"
            && let Some((target, _)) = self.row(store.unalias(term), env)
            && self.session.core.symbol(target).kind() == Kind::Target
            && let ScopeRole::Owned(owner) = self
                .session
                .core
                .scope(self.session.core.symbol(id).scope)
                .role
            && store.environment_owner(env) == Some(owner)
        {
            self.completion.storage.insert(env);
        }
        if matches!(role, "create" | "shared" | "alias" | "parameter")
            && let Term::Component {
                instance: child, ..
            } = *store.term(store.unalias(term))
        {
            let key = store.instance_key(child);
            let bound =
                self.session
                    .store
                    .component_environment(key.environment, key.declaration, child);
            self.completion
                .introduced_by
                .entry(bound)
                .or_default()
                .push(env);
        }
        let store = &self.session.store;
        if !matches!(role, "type" | "alias" | "shared" | "parameter") {
            return;
        }
        // The definition walk also inspects unused nested modules using the
        // enclosing bindings. Only the applied owner can close its members.
        let mut current = id;
        loop {
            let declaration = self.session.core.symbol(current);
            if declaration
                .formals
                .iter()
                .any(|&p| store.binding(env, p).is_none())
            {
                return;
            }
            if matches!(declaration.kind(), Kind::Module | Kind::World) {
                if store.environment_owner(env) != Some(current)
                    && store.instance_key(instance).declaration != current
                {
                    return;
                }
                break;
            }
            let ScopeRole::Owned(parent) = self.session.core.scope(declaration.scope).role else {
                return;
            };
            current = parent;
        }
        if role == "shared" {
            if let Term::Component {
                instance: shared, ..
            } = *store.term(store.unalias(term))
            {
                self.completion
                    .dependencies
                    .entry(instance)
                    .or_default()
                    .push(shared);
            }
            return;
        }
        let mut todo = vec![term];
        let mut visited = HashSet::new();
        while let Some(t) = todo.pop() {
            let t = store.unalias(t);
            if !visited.insert(t) {
                continue;
            }
            match *store.term(t) {
                Term::Declared { target, .. } => todo.push(target),
                Term::Pack(items) => todo.extend(store.elements(items)),
                Term::Application {
                    family, arguments, ..
                } => {
                    if let Term::Family { symbol, .. } = *store.term(store.unalias(family))
                        && Some(symbol) == self.session.core.intrinsic("identity")
                        && let Some(target) = store.element(arguments, 0)
                        && !store.contains_dependent(target)
                    {
                        self.completion.targets.push((instance, id, target));
                    }
                    todo.extend(store.elements(arguments));
                }
                _ => {}
            }
        }
    }

    pub(super) fn complete_worlds(&mut self) {
        // Propagate storage back along instantiated edges only. Unselected
        // nested definitions and other applications of the same family do
        // not make a bound base stateful.
        let mut storage = std::mem::take(&mut self.completion.storage);
        let mut todo: Vec<_> = storage.iter().copied().collect();
        while let Some(frame) = todo.pop() {
            if let Some(owners) = self.completion.introduced_by.get(&frame) {
                for &owner in owners {
                    if storage.insert(owner) {
                        todo.push(owner);
                    }
                }
            }
        }
        for (id, frame, site) in std::mem::take(&mut self.completion.unnamed) {
            if storage.contains(&frame) {
                let g = self.session.core.grammar();
                let at = self.session.core.symbol(id).origin.node().unwrap();
                let edge = g
                    .named(at, "base_spec")
                    .find(|s| position(s) == site)
                    .unwrap_or(at);
                self.fail(
                    id,
                    edge,
                    "E_INHERITANCE_NAME",
                    "inherited storage requires an explicit as name",
                );
            }
        }
        let mut pending = std::mem::take(&mut self.completion.roots);
        let mut closed = HashSet::new();
        while let Some(instance) = pending.pop() {
            if closed.insert(instance)
                && let Some(children) = self.completion.dependencies.get(&instance)
            {
                pending.extend(children);
            }
        }
        for (instance, id, target) in std::mem::take(&mut self.completion.targets) {
            if !closed.contains(&instance) {
                continue;
            }
            let store = &self.session.store;
            let Some((resource, bound)) = self.row(target, store.empty_environment()) else {
                continue;
            };
            if self.session.core.symbol(resource).kind() != Kind::Target {
                continue;
            }
            let selected = store.environment_instance(bound);
            let mut scope = self.session.core.symbol(resource).scope;
            let mut valid = false;
            while let ScopeRole::Owned(owner) = self.session.core.scope(scope).role {
                let declaration = self.session.core.symbol(owner);
                if matches!(declaration.kind(), Kind::Module | Kind::World) {
                    // A bound inherited base gets an explicit component frame
                    // over its definition. An uncreated nested module only
                    // propagates the enclosing instance through ordinary frames.
                    valid = selected.is_some_and(|actual| {
                        let origin = store.instance_key(actual).declaration;
                        origin == owner
                            || store.environment_owner(bound) == Some(owner)
                                && store
                                    .parent_environment(bound)
                                    .is_some_and(|p| store.environment_instance(p) != Some(actual))
                    });
                    break;
                }
                scope = declaration.scope;
            }
            let declaration = self.session.core.symbol(id);
            if !valid
                && let Some(site) = declaration
                    .declaration()
                    .and_then(|d| d.declared_type)
                    .or_else(|| declaration.origin.node())
            {
                self.fail(
                    id,
                    site,
                    "E_OWNER_REQUIRED",
                    "identity target needs a selected component owner",
                );
            }
        }
    }
}

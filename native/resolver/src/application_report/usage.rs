//! Source-observed usage over native identities, independent of type checking.
mod context;
mod report;
mod signature;

use super::*;
use crate::cst::position;
use crate::declarations::kinds::Kind;
use crate::declarations::model::ScopeRole;
use crate::templates::{InstanceId, Term};
use std::collections::{BTreeSet, HashMap};

/// Lexical environments can contain unrelated bindings. Retain only a
/// declaration's own and enclosing formals, plus its allocation identity.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Key {
    symbol: SymbolId,
    instance: Option<InstanceId>,
    bindings: Vec<(SymbolId, TermId)>,
    role_owner: Option<Box<Key>>,
}

struct Entry {
    term: TermId,
    environment: EnvironmentId,
    slot: Option<TermId>,
    targets: BTreeSet<String>,
}

struct Edge {
    term: TermId,
    slot: Option<TermId>,
    location: Json,
}

#[derive(Default)]
pub(super) struct Usage {
    inventory: HashMap<Key, Entry>,
    order: Vec<Key>,
    edges: HashMap<Key, HashMap<Key, Edge>>,
    type_uses: HashMap<Key, HashSet<Key>>,
    callbacks: HashSet<Key>,
    context_slots: HashSet<Key>,
}

impl State<'_, '_> {
    fn usage_context(&mut self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        if let Some((symbol, environment, instance)) = self.session.component_view_context(term) {
            let environment =
                self.session
                    .store
                    .component_environment(environment, symbol, instance);
            Some((symbol, environment))
        } else {
            self.context(term)
        }
    }

    fn usage_key(&self, symbol: SymbolId, environment: EnvironmentId) -> Key {
        let mut formals = self.session.core.symbol(symbol).formals.clone();
        let mut scope = Some(self.session.core.symbol(symbol).scope);
        while let Some(current) = scope {
            let view = self.session.core.scope(current);
            if let ScopeRole::Owned(owner) = view.role {
                formals.extend(self.session.core.symbol(owner).formals.iter().copied());
            }
            scope = view.parent;
        }
        formals.sort_unstable();
        formals.dedup();
        let bindings = formals
            .into_iter()
            .filter_map(|formal| {
                self.session
                    .store
                    .binding(environment, formal)
                    .map(|term| (formal, self.session.store.unalias(term)))
            })
            .collect();
        Key {
            symbol,
            instance: self.session.store.environment_instance(environment),
            bindings,
            role_owner: None,
        }
    }

    fn usage_term_key(&mut self, term: TermId) -> Option<Key> {
        let (symbol, environment) = self.usage_context(term)?;
        Some(self.usage_key(symbol, environment))
    }

    /// Traverse actual selected components. Each target gets independent
    /// membership even when it shares an already checked component.
    pub(super) fn usage_component(&mut self, target: &str, root: TermId) {
        let mut pending = vec![(root, None)];
        let mut visited = HashSet::new();
        let mut components = 0;
        while let Some((term, inherited)) = pending.pop() {
            let Some((symbol, mut environment)) = self.usage_context(term) else {
                continue;
            };
            // A stored field reference can be nominal even though its type
            // annotation belongs to this component occurrence. Membership is
            // a declaration occurrence, not the field's resolved value type.
            if self.session.core.symbol(symbol).kind() == Kind::Field
                && environment == self.session.store.empty_environment()
            {
                if let Some(inherited) = inherited {
                    environment = inherited;
                }
            }
            let key = self.usage_key(symbol, environment);
            if !visited.insert(key.clone()) {
                continue;
            }
            if let Term::Component { instance, .. } =
                *self.session.store.term(self.session.store.unalias(term))
            {
                components += 1;
                // Preserve the established Python check_world admission limit.
                // Declaration/field inventory is not a component closure.
                if components > 1000 {
                    let creation = self.session.store.instance_key(instance).creation;
                    let site = self
                        .session
                        .store
                        .creation_sites(creation)
                        .next()
                        .unwrap_or(symbol);
                    let note = self.session.core.note(site);
                    let mut diagnostic = error(
                        "E_ANALYZE_LIMIT",
                        "selected component closure exceeds 1000 references",
                        &note.file,
                    );
                    diagnostic.line = note.line;
                    diagnostic.column = note.column;
                    diagnostic.source_node = self
                        .session
                        .core
                        .symbol(site)
                        .origin
                        .node()
                        .map(|at| at as *const Value as usize);
                    self.diagnostics.record(diagnostic);
                    return;
                }
            }
            if let Some(entry) = self.usage.inventory.get_mut(&key) {
                entry.targets.insert(target.to_owned());
            } else {
                self.usage.order.push(key.clone());
                self.usage.inventory.insert(
                    key,
                    Entry {
                        term,
                        environment,
                        slot: None,
                        targets: BTreeSet::from([target.to_owned()]),
                    },
                );
            }
            // Edges are retained only after the checker validates composition.
            // Shared targets carry their provider's allocation; inherited views
            // carry the owner's allocation and their selected base definition.
            let owner = self.session.store.unalias(term);
            let composed = self
                .session
                .completed_composition_edges(owner)
                .into_iter()
                .flatten()
                .map(|edge| edge.target)
                .collect::<Vec<_>>();
            pending.extend(composed.into_iter().map(|target| (target, None)));
            let formals = self.session.core.symbol(symbol).formals.clone();
            for formal in formals {
                let parameter = self.session.core.symbol(formal);
                if matches!(
                    parameter.entity,
                    crate::declarations::model::Entity::Formal(
                        crate::declarations::model::Formal {
                            role: crate::declarations::model::FormalRole::Tagged(
                                crate::declarations::kinds::ParameterKind::Component
                            ),
                            ..
                        }
                    )
                ) {
                    if let Some(actual) = self.session.store.binding(environment, formal) {
                        let actual = self.session.store.unalias(actual);
                        if matches!(self.session.store.term(actual), Term::Component { .. }) {
                            pending.push((actual, None));
                        }
                    }
                }
            }
            let Some(scope) = self.session.core.symbol(symbol).members() else {
                continue;
            };
            let children = self
                .session
                .core
                .names(scope)
                .iter()
                .map(|(_, child)| child)
                .collect::<Vec<_>>();
            for child in children {
                let view = self.session.core.symbol(child);
                let kind = view.kind();
                // Uncreated definitions are not application graph nodes.
                if matches!(
                    kind,
                    Kind::Module | Kind::World | Kind::Parameter | Kind::NameAlias
                ) {
                    continue;
                }
                if view
                    .formals
                    .iter()
                    .any(|formal| self.session.store.binding(environment, *formal).is_none())
                {
                    continue;
                }
                let Some(at) = view.origin.node() else {
                    continue;
                };
                let grammar = self.session.core.grammar();
                let Some(name) = grammar
                    .first(at, "name")
                    .or_else(|| grammar.first(at, "path"))
                else {
                    self.unsupported(
                        child,
                        "native usage inventory requires an authored declaration name",
                    );
                    continue;
                };
                match self.session.resolve_scheduled(name, scope, environment) {
                    Ok(selected) => {
                        if !self.session.store.contains_dependent(selected) {
                            pending.push((selected, Some(environment)));
                        }
                    }
                    Err(diagnostic) => self.diagnostics.record(diagnostic),
                }
            }
        }
    }

    /// Record the actual annotation observation, never a replay of deduplicated
    /// canonical scheduler completion records.
    pub(super) fn usage_type(
        &mut self,
        origin: SymbolId,
        environment: EnvironmentId,
        target: TermId,
    ) {
        let origin = self.usage_key(origin, environment);
        let mut pending = vec![target];
        let mut seen = HashSet::new();
        while let Some(term) = pending.pop() {
            let term = self.session.store.unalias(term);
            if !seen.insert(term) {
                continue;
            }
            if let Some(key) = self.usage_term_key(term) {
                if key != origin {
                    self.usage
                        .type_uses
                        .entry(key)
                        .or_default()
                        .insert(origin.clone());
                }
            }
            if let Term::Application { arguments, .. } = *self.session.store.term(term) {
                pending.extend(self.session.store.elements(arguments));
            }
        }
    }

    pub(super) fn usage_callback(&mut self, origin: SymbolId, environment: EnvironmentId) {
        let key = self.usage_key(origin, environment);
        self.usage.callbacks.insert(key);
    }

    pub(super) fn usage_edge(
        &mut self,
        origin: SymbolId,
        environment: EnvironmentId,
        target: TermId,
        at: &Value,
    ) {
        let source = self.usage_key(origin, environment);
        let Some(key) = self.usage_term_key(target) else {
            return;
        };
        let (line, column) = position(at);
        let location = json!({"file":self.session.core.note(origin).file,"line":line,"column":column,"end_line":null,"end_column":null});
        self.usage
            .edges
            .entry(source)
            .or_default()
            .entry(key)
            .or_insert(Edge {
                term: target,
                slot: None,
                location,
            });
    }
}

//! Required context methods are usages of a particular authored provider slot.
//! The receiver stays outside the callable's semantic signature identity.
use super::*;

impl State<'_, '_> {
    fn usage_method_key(
        &mut self,
        slot: TermId,
        method: TermId,
        fallback: EnvironmentId,
    ) -> Option<(Key, EnvironmentId)> {
        let (slot_symbol, slot_environment) = self.usage_context(slot)?;
        let slot_environment = if slot_environment == self.session.store.empty_environment() {
            fallback
        } else {
            slot_environment
        };
        let owner = self.usage_key(slot_symbol, slot_environment);
        let (symbol, environment) = self.usage_context(method)?;
        let environment = if environment == self.session.store.empty_environment() {
            slot_environment
        } else {
            environment
        };
        let mut key = self.usage_key(symbol, environment);
        key.instance = owner.instance;
        key.role_owner = Some(Box::new(owner));
        Some((key, environment))
    }

    /// Source-authoritative receiver observation. Do not create a component or
    /// alter the method's native semantic identity to distinguish provider slots.
    pub(in crate::application_report) fn usage_context_method(
        &mut self,
        origin: SymbolId,
        environment: EnvironmentId,
        slot: TermId,
        method: TermId,
        at: &Value,
    ) {
        let Some((target, _)) = self.usage_method_key(slot, method, environment) else {
            self.unsupported(
                origin,
                "native context method usage has no retained receiver identity",
            );
            return;
        };
        let source = self.usage_key(origin, environment);
        let (line, column) = position(at);
        let location = json!({"file":self.session.core.note(origin).file,"line":line,"column":column,"end_line":null,"end_column":null});
        self.usage
            .edges
            .entry(source)
            .or_default()
            .entry(target)
            .or_insert(Edge {
                term: method,
                slot: Some(slot),
                location,
            });
        // Python observes both the semantic method reference and the exact
        // required provider occurrence; they have distinct report identities.
        self.usage_edge(origin, environment, method, at);
        self.usage_edge(origin, environment, slot, at);
    }

    pub(super) fn usage_context_inventory(&mut self) {
        let slots = self
            .usage
            .order
            .iter()
            .filter_map(|key| {
                if self.session.core.symbol(key.symbol).kind() != Kind::Host {
                    return None;
                }
                let at = self.session.core.symbol(key.symbol).origin.node()?;
                if !crate::cst::descendant_tokens(at)
                    .take(2)
                    .map(|token| token.text.as_str())
                    .eq(["requires", "context"])
                {
                    return None;
                }
                let entry = &self.usage.inventory[key];
                Some((
                    key.clone(),
                    entry.term,
                    entry.environment,
                    entry.targets.clone(),
                ))
            })
            .collect::<Vec<_>>();
        for (owner, slot, environment, targets) in slots {
            let view = self.session.core.symbol(owner.symbol);
            let scope = view.scope;
            let Some(typed) = view
                .declaration()
                .and_then(|declaration| declaration.declared_type)
            else {
                self.unsupported(
                    owner.symbol,
                    "required context slot has no native declared contract",
                );
                continue;
            };
            let contract = match self.session.resolve_scheduled(typed, scope, environment) {
                Ok(contract) => contract,
                Err(diagnostic) => {
                    self.diagnostics.record(diagnostic);
                    continue;
                }
            };
            let Some((signature, mut signature_environment)) = self.usage_context(contract) else {
                self.unsupported(
                    owner.symbol,
                    "required context contract has no selected native signature",
                );
                continue;
            };
            if self.session.core.symbol(signature).kind() != Kind::Signature {
                self.unsupported(
                    owner.symbol,
                    "required context contract must select a signature",
                );
                continue;
            }
            if signature_environment == self.session.store.empty_environment() {
                signature_environment = environment;
            }
            let Some(scope) = self.session.core.symbol(signature).members() else {
                self.unsupported(
                    owner.symbol,
                    "required context signature has no native member scope",
                );
                continue;
            };
            let methods = self
                .session
                .core
                .names(scope)
                .iter()
                .map(|(_, symbol)| symbol)
                .filter(|symbol| self.session.core.symbol(*symbol).kind() == Kind::Method)
                .collect::<Vec<_>>();
            for method in methods {
                let Some(at) = self.session.core.symbol(method).origin.node() else {
                    self.unsupported(
                        owner.symbol,
                        "required context method has no authored declaration",
                    );
                    continue;
                };
                let Some(name) = self.session.core.grammar().first(at, "name") else {
                    self.unsupported(owner.symbol, "required context method has no authored name");
                    continue;
                };
                let method_term =
                    match self
                        .session
                        .resolve_scheduled(name, scope, signature_environment)
                    {
                        Ok(method) => method,
                        Err(diagnostic) => {
                            self.diagnostics.record(diagnostic);
                            continue;
                        }
                    };
                let Some((key, method_environment)) =
                    self.usage_method_key(slot, method_term, environment)
                else {
                    self.unsupported(
                        owner.symbol,
                        "required context method has no retained identity",
                    );
                    continue;
                };
                self.usage.context_slots.insert(owner.clone());
                if let Some(entry) = self.usage.inventory.get_mut(&key) {
                    entry.targets.extend(targets.iter().cloned());
                } else {
                    self.usage.order.push(key.clone());
                    self.usage.inventory.insert(
                        key,
                        Entry {
                            term: method_term,
                            environment: method_environment,
                            slot: Some(slot),
                            targets: targets.clone(),
                        },
                    );
                }
            }
        }
    }
}

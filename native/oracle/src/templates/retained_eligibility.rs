//! Bounded source-shape helpers for expression planning, pack certificates and
//! declaration lookup. Production admission does not choose a legacy route.
use super::*;
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Entity, FormalRole, Id, ScopeId, SymbolId};
use crate::declarations::references::spine;
use garns_syntax::Value;

#[derive(Clone, Copy)]
struct PackCertificate {
    atomic: bool,
    elements: bool,
    arguments: bool,
}

pub(super) struct SupportGuard<'a> {
    pub primary: SymbolId,
    pub arguments: Vec<&'a Value>,
    pub source: &'a Value,
}

impl<'a> Session<'a> {
    pub(super) fn retained_preflight_node(&self) {
        let counter = &self.store.counters.retained_preflight_nodes;
        counter.set(counter.get() + 1);
    }

    pub(super) fn retained_support_guard(
        &self,
        mut node: &'a Value,
        scope: ScopeId,
    ) -> Option<SupportGuard<'a>> {
        loop {
            if self.core.grammar().is(node, "supports_expr") {
                break;
            }
            if crate::cst::child_tokens(node).any(|token| !matches!(token.text.as_str(), "(" | ")"))
            {
                return None;
            }
            let mut nodes = crate::cst::nodes(node);
            let only = nodes.next()?;
            if nodes.next().is_some() {
                return None;
            }
            node = only;
        }
        let source = crate::cst::nodes(node).next()?;
        let call = self.retained_call_spec(source, scope, true)?;
        Some(SupportGuard {
            primary: call.primary,
            arguments: call.arguments,
            source: call.source,
        })
    }

    /// I6: an application argument is atomic, or one already formed pack of
    /// atomic elements bound to a pack formal. Nested packs stay on the old route.
    /// I6b: or an already formed application of a lexical module family whose
    /// own arguments are admitted argument terms (a nested constructor).
    /// I7: packs are certified once per canonical array (`retained_pack_certificate`).
    pub(super) fn retained_argument_term(&self, term: TermId) -> bool {
        match self.store.term(term) {
            Term::Pack(pack) => self.retained_pack_certificate(*pack).elements,
            _ => self.retained_argument_element(term),
        }
    }

    /// A pack element: atomic, or a nested constructor application.
    fn retained_argument_element(&self, term: TermId) -> bool {
        match self.store.term(term) {
            Term::Application {
                family, arguments, ..
            } if self.retained_module_family(*family) => {
                self.retained_pack_certificate(*arguments).arguments
            }
            _ => self.retained_atomic_term(term),
        }
    }

    /// Whether every element of a pack is atomic, a pack element, or an
    /// application argument. Each immutable canonical array is certified once,
    /// counting one preflight node per element; any slice then reads two
    /// prefix entries, as `Store` does for pack dependence. Element shapes are
    /// context-free, so the array id is a sound key.
    fn retained_pack_certificate(&self, pack: PackId) -> PackCertificate {
        if let Some((a, b)) = self.store.pack_parts(pack) {
            let a = self.retained_pack_certificate(a);
            let b = self.retained_pack_certificate(b);
            return PackCertificate {
                atomic: a.atomic && b.atomic,
                elements: a.elements && b.elements,
                arguments: a.arguments && b.arguments,
            };
        }
        let (array, start, end) = self.store.pack_layout(pack);
        let cached = self
            .retained_pack_certificates
            .borrow()
            .get(&array)
            .cloned();
        let prefix = cached.unwrap_or_else(|| {
            let mut prefix = vec![[0u32; 3]];
            for index in 0..self.store.pack_array_len(array) {
                let element = self.store.pack_array_element(array, index);
                self.retained_preflight_node();
                let atomic = self.retained_atomic_term(element);
                let member = atomic || self.retained_argument_element(element);
                let argument = member
                    || matches!(self.store.term(element), Term::Pack(inner) if self.retained_pack_certificate(*inner).elements);
                let last = *prefix.last().unwrap();
                prefix.push([
                    last[0] + u32::from(!atomic),
                    last[1] + u32::from(!member),
                    last[2] + u32::from(!argument),
                ]);
            }
            let prefix: std::rc::Rc<[[u32; 3]]> = prefix.into();
            self.retained_pack_certificates
                .borrow_mut()
                .insert(array, prefix.clone());
            prefix
        });
        let (low, high) = (prefix[start], prefix[end]);
        PackCertificate {
            atomic: low[0] == high[0],
            elements: low[1] == high[1],
            arguments: low[2] == high[2],
        }
    }

    /// A module family term; family formals (variables) stay on the old route.
    fn retained_module_family(&self, family: TermId) -> bool {
        match self.store.term(family) {
            Term::Family { symbol, .. } => self.core.symbol(*symbol).kind() == Kind::Module,
            _ => false,
        }
    }

    pub(super) fn retained_atomic_term(&self, term: TermId) -> bool {
        match self.store.term(term) {
            Term::Constant { .. } => matches!(
                self.constant_value(term),
                Some(
                    garns_values::Constant::Integer(_)
                        | garns_values::Constant::Boolean(_)
                        | garns_values::Constant::Text(_)
                )
            ),
            Term::Nominal { symbol, .. } => matches!(
                self.core.symbol(*symbol).entity,
                Entity::Builtin(Kind::BuiltinType)
            ),
            Term::Variable { .. } => true,
            Term::PendingValue { syntax, .. } => {
                // Selection never evaluates this unresolved scalar: its
                // application completes Pending before candidate/body work.
                // Check shape without following symbolic binding chains.
                let (source, scope) = self.syntax_nodes[*syntax as usize];
                self.retained_scalar_syntax(source, scope, self.store.empty_environment())
            }
            _ => false,
        }
    }

    /// Whether any body of a family, or its primary's formals, declares `name`.
    pub(super) fn retained_member_declared(&self, primary: SymbolId, name: &str) -> bool {
        let declares = |symbol: SymbolId| {
            self.core
                .symbol(symbol)
                .members()
                .is_some_and(|members| self.core.names(members).get(name).is_some())
        };
        declares(primary)
            || self
                .core
                .symbol(primary)
                .formals
                .iter()
                .any(|&formal| self.core.symbol(formal).name == name)
            || self.registries.get(&primary).is_some_and(|registry| {
                registry
                    .candidates()
                    .iter()
                    .any(|candidate| declares(SymbolId::from_index(candidate.id as usize)))
            })
    }

    /// The public, unparameterized alias `name` declared directly in a body.
    pub(super) fn retained_member_alias(&self, body: SymbolId, name: &str) -> Option<SymbolId> {
        let members = self.core.symbol(body).members()?;
        let member = self.core.names(members).get(name)?;
        let view = self.core.symbol(member);
        (view.kind() == Kind::NameAlias
            && view.visibility == crate::declarations::kinds::Visibility::Public
            && view.formals.is_empty())
        .then_some(member)
    }

    /// I7: `pack_length[...]` and `pack_element[i, ...]` whose arguments are
    /// scalar or expansions of an admitted pack formal, and `Xs...[i]`. Returns
    /// the scalar sub-expressions still to certify, or None to keep the route.
    pub(super) fn retained_pack_reference(
        &self,
        reference: &crate::declarations::references::Spine<'a>,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Option<Vec<&'a Value>> {
        use crate::declarations::references::Step;
        let symbol = self.core.lookup(reference.name?, scope)?;
        let [step] = reference.steps.as_slice() else {
            return None;
        };
        match step {
            Step::PackIndex { index, .. } => (self.retained_pack_formal(symbol, environment)
                && self.retained_index_known(index, scope, environment))
            .then(|| vec![*index]),
            Step::Bracket { arguments, .. }
                if ["pack_length", "pack_element"]
                    .iter()
                    .any(|name| self.core.intrinsic(name) == Some(symbol)) =>
            {
                let mut scalars = Vec::new();
                for &argument in arguments {
                    let argument = self.retained_scalar_child(argument).unwrap_or(argument);
                    if self.core.grammar().is(argument, "pack_expansion") {
                        if !self.retained_pack_expansion(argument, scope, environment) {
                            return None;
                        }
                    } else {
                        // A pending index needs symbolic use selection, which the
                        // retained evaluator does not provide (I7 review P2-2).
                        if !self.retained_index_known(argument, scope, environment) {
                            return None;
                        }
                        scalars.push(argument);
                    }
                }
                Some(scalars)
            }
            _ => None,
        }
    }

    /// I7: `Xs...` where `Xs` names an admitted pack formal.
    pub(super) fn retained_pack_expansion(
        &self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> bool {
        let Some(operand) = crate::cst::nodes(node).next() else {
            return false;
        };
        let Ok(Some(operand)) = spine(self.core.grammar(), operand) else {
            return false;
        };
        operand.steps.is_empty()
            && operand
                .name
                .and_then(|name| self.core.lookup(name, scope))
                .is_some_and(|formal| self.retained_pack_formal(formal, environment))
    }

    /// An unconstrained, undefaulted pack formal, unbound or bound to a formed
    /// pack of atomic elements.
    fn retained_pack_formal(&self, symbol: SymbolId, environment: EnvironmentId) -> bool {
        let Entity::Formal(view) = &self.core.symbol(symbol).entity else {
            return false;
        };
        if view.role != FormalRole::Pack || view.default.is_some() || view.constraint.is_some() {
            return false;
        }
        // Unbound: only the certified family's own formal, which selection
        // captures. An unbound outer pack is pending and cannot be expanded by
        // retained execution (I7 review P2-1); a DependentPack likewise.
        // A bound pack holds what root certification admits for an argument
        // pack (atomic values or module constructor applications), so
        // execution-time planning agrees with preflight planning.
        match self.store.binding(environment, symbol) {
            None => self.retained_family_formal(symbol),
            Some(term) => match self.store.term(term) {
                Term::Pack(pack) => self.retained_pack_certificate(*pack).elements,
                _ => false,
            },
        }
    }

    /// A formal of the family being certified: its primary or a registered
    /// candidate declares it.
    pub(super) fn retained_family_formal(&self, symbol: SymbolId) -> bool {
        let Some(primary) = self.retained_preflight_family.get() else {
            return false;
        };
        let declares = |owner: SymbolId| self.core.symbol(owner).formals.contains(&symbol);
        declares(primary)
            || self.registries.get(&primary).is_some_and(|registry| {
                registry
                    .candidates()
                    .iter()
                    .any(|candidate| declares(SymbolId::from_index(candidate.id as usize)))
            })
    }

    /// Every formal an index expression reads is bound or captured by the
    /// certified family, so the index is known when the guard runs.
    fn retained_index_known(
        &self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> bool {
        let mut pending = vec![node];
        while let Some(node) = pending.pop() {
            self.retained_preflight_node();
            if let Ok(Some(reference)) = spine(self.core.grammar(), node)
                && let Some(symbol) = reference
                    .name
                    .and_then(|name| self.core.lookup(name, scope))
                && matches!(self.core.symbol(symbol).entity, Entity::Formal(_))
                && self.store.binding(environment, symbol).is_none()
                && !self.retained_family_formal(symbol)
            {
                return false;
            }
            pending.extend(crate::cst::nodes(node));
        }
        true
    }

    pub(super) fn retained_scalar_syntax(
        &self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> bool {
        let mut pending = vec![node];
        while let Some(node) = pending.pop() {
            self.retained_preflight_node();
            if let Some(child) = self.retained_scalar_child(node) {
                pending.push(child);
                continue;
            }
            if let Ok(Some(reference)) = spine(self.core.grammar(), node) {
                if !reference.steps.is_empty() {
                    // I7: pack builtins and pack indexing over a pack formal.
                    match self.retained_pack_reference(&reference, scope, environment) {
                        Some(children) => {
                            pending.extend(children);
                            continue;
                        }
                        None => {
                            return false;
                        }
                    }
                }
                if let Some(symbol) = reference
                    .name
                    .and_then(|name| self.core.lookup(name, scope))
                {
                    if !matches!(
                        self.core.symbol(symbol).entity,
                        Entity::Formal(_) | Entity::Builtin(_)
                    ) {
                        return false;
                    }
                    // Inspect only referenced outer bindings through the indexed
                    // lookup. Never flatten or rescan the enclosing environment.
                    if self
                        .store
                        .binding(environment, symbol)
                        // A bound formal holds any admitted argument term (I6b constructor
                        // applications included), so planning with the binding
                        // agrees with preflight planning without it.
                        .is_some_and(|term| !self.retained_argument_term(term))
                    {
                        return false;
                    }
                }
            }
            if matches!(
                self.core.grammar().rule(node),
                "supports_expr"
                    | "evaluate_expr"
                    | "list_literal"
                    | "set_literal"
                    | "object_literal"
            ) {
                return false;
            }
            if crate::cst::child_tokens(node).any(|token| token.text == "...") {
                return false;
            }
            pending.extend(crate::cst::nodes(node));
        }
        true
    }
}

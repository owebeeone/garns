//! Cycle-safe preflight for atomic selection and positive scalar support graphs.
//! Every required source path is checked before any retained producer starts.
use super::resolve::Answer;
use super::retained_expression_plan::{ExprId, ExpressionKind};
use super::*;
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::{Entity, FormalRole, Id, ScopeId, SymbolId};
use crate::declarations::references::spine;
use crate::intern::{Map, map};
use garns_syntax::Value;

#[derive(Clone, Copy)]
struct PackCertificate {
    atomic: bool,
    elements: bool,
    arguments: bool,
}

type EligibilityKey = (SymbolId, EnvironmentId, bool);

struct FamilyNode {
    key: EligibilityKey,
    parents: Vec<usize>,
    eligible: bool,
}

pub(super) struct SupportGuard<'a> {
    pub primary: SymbolId,
    pub arguments: Vec<&'a Value>,
    pub source: &'a Value,
}

impl<'a> Session<'a> {
    /// Eligibility is decided before creating any producer. A running migrated
    /// operation never falls back by restarting the old synchronous selection.
    pub(super) fn retained_selection_eligible(
        &mut self,
        primary: SymbolId,
        application: TermId,
        environment: EnvironmentId,
    ) -> Answer<bool> {
        // Registration may itself select applications while constructing patterns.
        // Never publish a retained decision against an incomplete registry.
        if !self.registered
            || !matches!(
                self.core.symbol(primary).kind(),
                Kind::Module | Kind::Concept
            )
        {
            return Ok(false);
        }
        // Plain modules keep their existing root route even if a concept/support
        // graph previously certified this family as an interface dependency.
        // M1b: a member read on one is a graph node and does not apply this.
        if !self.retained_member_application.get()
            && self.core.symbol(primary).kind() == Kind::Module
            && self
                .registries
                .get(&primary)
                .is_none_or(|registry| registry.candidates().is_empty())
            && self.guard_expression(primary, true)?.is_none()
            && self.guard_expression(primary, false)?.is_none()
        {
            return Ok(false);
        }
        let Term::Application { arguments, .. } = *self.store.term(application) else {
            return Ok(false);
        };
        if self
            .store
            .elements(arguments)
            .any(|term| !self.retained_argument_term(term))
        {
            return Ok(false);
        }
        if !self.retained_family_eligible(primary, environment)? {
            return Ok(false);
        }
        let names = self.retained_family_formal_names((primary, environment));
        self.retained_formal_universe(arguments, names)
    }

    fn retained_family_eligible(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> Answer<bool> {
        self.store.counters.retained_preflight_requests += 1;
        // The final component remains for cache compatibility; every certified
        // family now permits the same recursively positive support domain.
        let key = (primary, environment, true);
        if let Some(&eligible) = self.retained_family_eligibility.get(&key) {
            return Ok(eligible);
        }
        let mut indices: Map<EligibilityKey, usize> = map();
        indices.insert(key, 0);
        let mut nodes = vec![FamilyNode {
            key,
            parents: Vec::new(),
            eligible: true,
        }];
        let mut invalid = Vec::new();
        let mut cursor = 0;
        while cursor < nodes.len() {
            self.retained_preflight_node();
            let (family, environment, _) = nodes[cursor].key;
            if cursor != 0 {
                self.store.counters.retained_preflight_requests += 1;
            }
            let dependencies = match self.retained_family_eligibility.get(&nodes[cursor].key) {
                Some(true) => Some(Vec::new()),
                Some(false) => None,
                None => self.retained_family_dependencies(family, environment)?,
            };
            if let Some(dependencies) = dependencies {
                for (child, outer) in dependencies {
                    let child_key = (child, outer, true);
                    let child_index = *indices.entry(child_key).or_insert_with(|| {
                        let index = nodes.len();
                        nodes.push(FamilyNode {
                            key: child_key,
                            parents: Vec::new(),
                            eligible: true,
                        });
                        index
                    });
                    nodes[child_index].parents.push(cursor);
                }
            } else {
                nodes[cursor].eligible = false;
                invalid.push(cursor);
            }
            cursor += 1;
        }
        // Local success is provisional until every reachable header is known.
        // Propagate each invalid node once through its incoming edges, including
        // back edges. An SCC containing any unsupported dependency is all false.
        while let Some(index) = invalid.pop() {
            self.retained_preflight_node();
            for parent in std::mem::take(&mut nodes[index].parents) {
                self.store.counters.retained_preflight_propagations += 1;
                if nodes[parent].eligible {
                    nodes[parent].eligible = false;
                    invalid.push(parent);
                }
            }
        }
        let result = nodes[0].eligible;
        for node in nodes {
            self.retained_preflight_node();
            self.retained_family_eligibility
                .insert(node.key, node.eligible);
        }
        Ok(result)
    }

    pub(super) fn retained_preflight_node(&self) {
        let counter = &self.store.counters.retained_preflight_nodes;
        counter.set(counter.get() + 1);
    }

    fn retained_family_dependencies(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> Answer<Option<Vec<(SymbolId, EnvironmentId)>>> {
        let previous = self.retained_preflight_family.replace(Some(primary));
        let reads = std::mem::take(&mut self.retained_formal_reads_scratch);
        let bound = std::mem::take(&mut self.retained_bound_reads_scratch);
        let result = self.retained_family_dependencies_leaf(primary, environment);
        let own = std::mem::replace(&mut self.retained_formal_reads_scratch, reads);
        let own_bound = std::mem::replace(&mut self.retained_bound_reads_scratch, bound);
        self.retained_preflight_family.set(previous);
        let result = match result {
            Ok(Some(dependencies)) if !self.retained_bound_reads_certified(&own_bound)? => {
                let _ = dependencies;
                Ok(None)
            }
            other => other,
        };
        if let Ok(Some(dependencies)) = &result {
            self.retained_family_reads.insert(
                (primary, environment),
                (own.into(), dependencies.clone().into()),
            );
        }
        result
    }

    fn retained_family_dependencies_leaf(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> Answer<Option<Vec<(SymbolId, EnvironmentId)>>> {
        self.store.counters.retained_preflight_headers += 1;
        let mut dependencies = Vec::new();
        let kind = self.core.symbol(primary).kind();
        if !matches!(kind, Kind::Module | Kind::Concept) {
            return Ok(None);
        }
        let mut inspected = map();
        let entry = self.guard_expression(primary, true)?;
        let candidates = self
            .registries
            .get(&primary)
            .map(|registry| registry.candidates().to_vec())
            .unwrap_or_default();
        if let Some(guard) = entry {
            let view = self.core.symbol(primary);
            let scope = view.members().unwrap_or(view.scope);
            let Some(plan) = self.retained_expression_plan(guard, scope, environment, true)? else {
                return Ok(None);
            };
            if !self.retained_plan_dependencies(
                plan,
                None,
                environment,
                &mut inspected,
                &mut dependencies,
            ) {
                return Ok(None);
            }
        }
        for symbol in std::iter::once(primary).chain(
            candidates
                .iter()
                .map(|c| SymbolId::from_index(c.id as usize)),
        ) {
            self.retained_preflight_node();
            for &formal in &self.core.symbol(symbol).formals {
                self.retained_preflight_node();
                let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                    unreachable!()
                };
                match view.role {
                    FormalRole::Tagged(_) => {}
                    // I6: an unconstrained, undefaulted pack formal captures already
                    // formed atomic elements; nothing is formed or admitted per element.
                    FormalRole::Pack if view.default.is_none() && view.constraint.is_none() => {
                        continue;
                    }
                    // I6b: an unconstrained, undefaulted module formal admits by
                    // kind only; nested constructor patterns deduce through it.
                    FormalRole::Module if view.default.is_none() && view.constraint.is_none() => {
                        continue;
                    }
                    _ => {
                        return Ok(None);
                    }
                }
                // Default result recipes currently describe scalar values. Captured
                // type uses retain their original paths; defaulted types can carry
                // structural member contexts and stay on the existing route.
                if view.default.is_some() && view.role != FormalRole::Tagged(ParameterKind::Value) {
                    return Ok(None);
                }
                if let Some(constraint) = view.constraint {
                    let Some(reference) = spine(self.core.grammar(), constraint).map_err(|e| {
                        self.diagnostic(
                            Failure::new("E_INTERNAL", e.message),
                            e.at,
                            view.constraint_scope,
                        )
                    })?
                    else {
                        return Ok(None);
                    };
                    if !reference.steps.is_empty()
                        || reference
                            .name
                            .and_then(|name| self.core.lookup(name, view.constraint_scope))
                            .is_none_or(|symbol| {
                                !matches!(
                                    self.core.symbol(symbol).entity,
                                    Entity::Builtin(Kind::BuiltinType)
                                )
                            })
                    {
                        return Ok(None);
                    }
                }
                if view.default.is_some_and(|node| {
                    !self.retained_scalar_syntax(node, view.constraint_scope, environment)
                }) {
                    return Ok(None);
                }
            }
            let scope = self
                .core
                .symbol(symbol)
                .members()
                .unwrap_or(self.core.symbol(symbol).scope);
            let forbidden_owner = (symbol != primary).then_some(symbol);
            // Concept evaluation reaches the selected declaration's own clauses
            // as well as the primary selection interface.
            if kind == Kind::Concept && symbol != primary {
                if let Some(guard) = self.guard_expression(symbol, true)? {
                    let Some(plan) =
                        self.retained_expression_plan(guard, scope, environment, true)?
                    else {
                        return Ok(None);
                    };
                    if !self.retained_plan_dependencies(
                        plan,
                        forbidden_owner,
                        environment,
                        &mut inspected,
                        &mut dependencies,
                    ) {
                        return Ok(None);
                    }
                }
            }
            if let Some(guard) = self.guard_expression(symbol, false)? {
                let Some(plan) = self.retained_expression_plan(guard, scope, environment, true)?
                else {
                    return Ok(None);
                };
                if !self.retained_plan_dependencies(
                    plan,
                    forbidden_owner,
                    environment,
                    &mut inspected,
                    &mut dependencies,
                ) {
                    return Ok(None);
                }
            }
            if kind == Kind::Concept
                && !self
                    .core
                    .symbol(symbol)
                    .declaration()
                    .is_some_and(|d| d.declaration_only)
            {
                let Ok(body) = self.retained_concept_body(symbol) else {
                    return Ok(None);
                };
                let Some(plan) = self.retained_expression_plan(body, scope, environment, true)?
                else {
                    return Ok(None);
                };
                if !self.retained_plan_dependencies(
                    plan,
                    forbidden_owner,
                    environment,
                    &mut inspected,
                    &mut dependencies,
                ) {
                    return Ok(None);
                }
            }
        }
        for candidate in candidates {
            let mut pending = vec![candidate.pattern];
            while let Some(term) = pending.pop() {
                self.retained_preflight_node();
                match self.store.term(term) {
                    Term::Pack(pack) => pending.extend(self.store.elements(*pack)),
                    // I6: fixed atomic elements and one trailing pack formal.
                    Term::Sequence { fixed, tail } => {
                        pending.extend(self.store.elements(*fixed));
                        if let Some(tail) = *tail {
                            let pack_formal = match self.store.term(tail) {
                                Term::DependentPack(symbol) => matches!(
                                    &self.core.symbol(*symbol).entity,
                                    Entity::Formal(view) if view.role == FormalRole::Pack
                                ),
                                _ => false,
                            };
                            if !pack_formal {
                                return Ok(None);
                            }
                        }
                    }
                    // I6b: a nested constructor pattern of a lexical module family.
                    // Matching records its Family and Argument paths.
                    Term::Application {
                        family, arguments, ..
                    } if self.retained_module_family(*family) => {
                        pending.extend(self.store.elements(*arguments));
                    }
                    Term::Variable { .. } => {}
                    Term::Nominal { .. } | Term::Constant { .. }
                        if self.retained_atomic_term(term) => {}
                    Term::PendingValue { syntax, .. } => {
                        let (node, scope) = self.syntax_nodes[*syntax as usize];
                        if !self.retained_scalar_syntax(node, scope, environment) {
                            return Ok(None);
                        }
                    }
                    _ => return Ok(None),
                }
            }
        }
        Ok(Some(dependencies))
    }

    fn retained_plan_dependencies(
        &mut self,
        root: ExprId,
        forbidden_owner: Option<SymbolId>,
        environment: EnvironmentId,
        inspected: &mut Map<ExprId, ()>,
        dependencies: &mut Vec<(SymbolId, EnvironmentId)>,
    ) -> bool {
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            self.retained_preflight_node();
            if inspected.insert(id, ()).is_some() {
                continue;
            }
            let plan = self.retained_expression_plans.shared(id);
            let calls = match &plan.kind {
                ExpressionKind::SourceUse { .. } => return false,
                ExpressionKind::Scalar { calls } => calls.as_slice(),
                ExpressionKind::Concept(call) | ExpressionKind::Support(call) => {
                    std::slice::from_ref(call)
                }
                ExpressionKind::Not(child) => {
                    pending.push(*child);
                    continue;
                }
                ExpressionKind::Boolean { operands, .. } => {
                    pending.extend(operands.iter().copied());
                    continue;
                }
            };
            for call in calls {
                // M1b: a formal member read has no callee family here; its name
                // is certified at each root against the actual bound modules.
                if call.formal {
                    let name = self
                        .retained_member_names
                        .intern(call.member.unwrap().to_owned())
                        .0;
                    match self.store.binding(environment, call.primary) {
                        // Bound already (an outer or root binding): certify it here.
                        Some(term) => self.retained_bound_reads_scratch.push((term, name)),
                        None => self.retained_formal_reads_scratch.push(name),
                    }
                    continue;
                }
                // I6: retained support and concept proofs compose atomic Root paths
                // only. A callee with a pack formal yields Element/Slice paths, so
                // its caller keeps the existing route before any task starts.
                if forbidden_owner.is_some_and(|owner| {
                    self.core.scope(self.core.symbol(call.primary).scope).role
                        == crate::declarations::model::ScopeRole::Owned(owner)
                }) {
                    return false;
                }
                let outer = self.retained_proof_environment(call.primary, environment);
                self.store.counters.retained_preflight_edges += 1;
                dependencies.push((call.primary, outer));
            }
        }
        true
    }

    /// This context carries only already-known bindings for syntax certification;
    /// it is never used as the semantic environment of a child application. A
    /// future lexical owner has no layer yet. Keep known ambient bindings rather
    /// than treating them as absent: a referenced outer list must still exclude
    /// the route. New child scalar bindings are checked at their argument sites.
    fn retained_proof_environment(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> EnvironmentId {
        let lexical = self.declaration_environment(primary, environment);
        if lexical == self.store.empty_environment()
            && matches!(
                self.core.scope(self.core.symbol(primary).scope).role,
                crate::declarations::model::ScopeRole::Owned(_)
            )
        {
            environment
        } else {
            lexical
        }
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

    /// M1: whether `F[args].name` runs as one retained member node, with every
    /// nested member call joining the same graph. Certified before any task
    /// starts: the family is retained-eligible, and every implementing body
    /// declares `name` as a public, unparameterized alias whose right-hand side
    /// has a scalar plan, recursively for the member calls it makes.
    pub(super) fn retained_member_eligible(
        &mut self,
        primary: SymbolId,
        application: TermId,
        environment: EnvironmentId,
        name: &str,
    ) -> Answer<bool> {
        if self.core.symbol(primary).kind() != Kind::Module {
            return Ok(false);
        }
        let previous = self.retained_member_application.replace(true);
        let application_eligible =
            self.retained_selection_eligible(primary, application, environment);
        self.retained_member_application.set(previous);
        if !application_eligible? {
            return Ok(false);
        }
        let name = self.retained_member_names.intern(name.to_owned()).0;
        if !self.retained_member_family_eligible(primary, environment, name)? {
            return Ok(false);
        }
        let Term::Application { arguments, .. } = *self.store.term(application) else {
            return Ok(false);
        };
        let names = self.retained_member_formal_names((primary, environment, name));
        self.retained_formal_universe(arguments, names)
    }

    /// M1b: member names read on module formals anywhere in a certified
    /// family graph, interned as a set.
    fn retained_family_formal_names(&mut self, root: (SymbolId, EnvironmentId)) -> u32 {
        let mut names = Vec::new();
        let mut seen: Map<(SymbolId, EnvironmentId), ()> = map();
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            if seen.insert(node, ()).is_some() {
                continue;
            }
            self.retained_preflight_node();
            if let Some((own, edges)) = self.retained_family_reads.get(&node) {
                names.extend(own.iter().copied());
                pending.extend(edges.iter().copied());
            }
        }
        names.sort_unstable();
        names.dedup();
        self.retained_name_sets.intern(names).0
    }

    /// The same over a certified member graph and each member node's family.
    fn retained_member_formal_names(&mut self, root: (SymbolId, EnvironmentId, u32)) -> u32 {
        let mut names = Vec::new();
        let mut seen: Map<(SymbolId, EnvironmentId, u32), ()> = map();
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            if seen.insert(node, ()).is_some() {
                continue;
            }
            self.retained_preflight_node();
            if let Some((own, edges)) = self.retained_member_reads.get(&node) {
                names.extend(own.iter().copied());
                pending.extend(edges.iter().copied());
            }
            let family = self.retained_family_formal_names((node.0, node.1));
            names.extend(self.retained_name_sets.get(family).iter().copied());
        }
        names.sort_unstable();
        names.dedup();
        self.retained_name_sets.intern(names).0
    }

    /// M1b: a bound module can only come from the root application's
    /// arguments, since certified plans pass no written module terms and
    /// module formals have no defaults. Every module application reachable
    /// from `arguments` either declares none of `names` (a dynamic E_MEMBER)
    /// or is member-eligible for each declared one. Arrays are certified once
    /// per name set; any slice then reads two prefix entries.
    fn retained_formal_universe(&mut self, arguments: PackId, names: u32) -> Answer<bool> {
        if self.retained_name_sets.get(names).is_empty() {
            return Ok(true);
        }
        if let Some((a, b)) = self.store.pack_parts(arguments) {
            return Ok(self.retained_formal_universe(a, names)?
                && self.retained_formal_universe(b, names)?);
        }
        let (array, start, end) = self.store.pack_layout(arguments);
        let prefix = match self.retained_universe_certificates.get(&(array, names)) {
            Some(prefix) => prefix.clone(),
            None => {
                let mut prefix = vec![0u32];
                for index in 0..self.store.pack_array_len(array) {
                    let element = self.store.pack_array_element(array, index);
                    self.retained_preflight_node();
                    let ok = self.retained_universe_term(element, names)?;
                    let last = *prefix.last().unwrap();
                    prefix.push(last + u32::from(!ok));
                }
                let prefix: std::rc::Rc<[u32]> = prefix.into();
                self.retained_universe_certificates
                    .insert((array, names), prefix.clone());
                prefix
            }
        };
        Ok(prefix[start] == prefix[end])
    }

    fn retained_universe_term(&mut self, term: TermId, names: u32) -> Answer<bool> {
        match *self.store.term(self.store.unalias(term)) {
            Term::Pack(pack) => self.retained_formal_universe(pack, names),
            Term::Application {
                family, arguments, ..
            } => {
                let term = self.store.unalias(term);
                if let Term::Family { symbol, .. } = *self.store.term(family)
                    && self.core.symbol(symbol).kind() == Kind::Module
                {
                    let set = self.retained_name_sets.get(names).clone();
                    for name in set {
                        let text = self.retained_member_names.get(name).clone();
                        if !self.retained_member_declared(symbol, &text) {
                            continue;
                        }
                        let Some(&input) = self.application_environments.get(&term) else {
                            return Ok(false);
                        };
                        if !self.retained_member_eligible(symbol, term, input, &text)? {
                            return Ok(false);
                        }
                    }
                }
                self.retained_formal_universe(arguments, names)
            }
            _ => Ok(true),
        }
    }

    /// M1b: a member read on a formal already bound in the planning
    /// environment reads that bound module: it declares none of the names (a
    /// dynamic E_MEMBER) or is member-eligible for each one it declares.
    fn retained_bound_reads_certified(&mut self, reads: &[(TermId, u32)]) -> Answer<bool> {
        for &(term, name) in reads {
            self.retained_preflight_node();
            let term = self.store.unalias(term);
            let Term::Application { family, .. } = *self.store.term(term) else {
                return Ok(false);
            };
            let Term::Family { symbol, .. } = *self.store.term(family) else {
                return Ok(false);
            };
            let text = self.retained_member_names.get(name).clone();
            if !self.retained_member_declared(symbol, &text) {
                continue;
            }
            let Some(&input) = self.application_environments.get(&term) else {
                return Ok(false);
            };
            if !self.retained_member_eligible(symbol, term, input, &text)? {
                return Ok(false);
            }
        }
        Ok(true)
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

    pub(super) fn retained_member_family_eligible(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
        name: u32,
    ) -> Answer<bool> {
        let root = (primary, environment, name);
        if let Some(&eligible) = self.retained_member_eligibility.get(&root) {
            return Ok(eligible);
        }
        // Optimistic over cycles: a node in progress is assumed eligible. Any
        // failure makes the root ineligible; only a fully certified graph is
        // recorded as eligible.
        let mut visited: Map<(SymbolId, EnvironmentId, u32), ()> = map();
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            if visited.insert(node, ()).is_some() {
                continue;
            }
            match self.retained_member_eligibility.get(&node) {
                Some(true) => continue,
                Some(false) => {
                    self.retained_member_eligibility.insert(root, false);
                    return Ok(false);
                }
                None => {}
            }
            self.retained_preflight_node();
            match self.retained_member_dependencies(node.0, node.1, node.2)? {
                Some(dependencies) => pending.extend(dependencies),
                None => {
                    self.retained_member_eligibility.insert(node, false);
                    self.retained_member_eligibility.insert(root, false);
                    return Ok(false);
                }
            }
        }
        for node in visited.into_keys() {
            self.retained_member_eligibility.insert(node, true);
        }
        Ok(true)
    }

    fn retained_member_dependencies(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
        name: u32,
    ) -> Answer<Option<Vec<(SymbolId, EnvironmentId, u32)>>> {
        // Body formals are captured by this family's selection, as for guards.
        let previous = self.retained_preflight_family.replace(Some(primary));
        let reads = std::mem::take(&mut self.retained_formal_reads_scratch);
        let bound = std::mem::take(&mut self.retained_bound_reads_scratch);
        let result = self.retained_member_dependencies_leaf(primary, environment, name);
        let own = std::mem::replace(&mut self.retained_formal_reads_scratch, reads);
        let own_bound = std::mem::replace(&mut self.retained_bound_reads_scratch, bound);
        self.retained_preflight_family.set(previous);
        let result = match result {
            Ok(Some(dependencies)) if !self.retained_bound_reads_certified(&own_bound)? => {
                let _ = dependencies;
                Ok(None)
            }
            other => other,
        };
        if let Ok(Some(dependencies)) = &result {
            self.retained_member_reads.insert(
                (primary, environment, name),
                (own.into(), dependencies.clone().into()),
            );
        }
        result
    }

    fn retained_member_dependencies_leaf(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
        name: u32,
    ) -> Answer<Option<Vec<(SymbolId, EnvironmentId, u32)>>> {
        if !self.retained_family_eligible(primary, environment)? {
            return Ok(None);
        }
        let name = self.retained_member_names.get(name).clone();
        let mut bodies: Vec<SymbolId> = self
            .registries
            .get(&primary)
            .map(|registry| {
                registry
                    .candidates()
                    .iter()
                    .map(|candidate| SymbolId::from_index(candidate.id as usize))
                    .collect()
            })
            .unwrap_or_default();
        if !self
            .core
            .symbol(primary)
            .declaration()
            .is_some_and(|view| view.declaration_only)
        {
            bodies.push(primary);
        }
        let mut dependencies = Vec::new();
        for body in bodies {
            self.retained_preflight_node();
            let Some(member) = self.retained_member_alias(body, &name) else {
                return Ok(None);
            };
            let view = self.core.symbol(member);
            let Some(node) = view.origin.node() else {
                return Ok(None);
            };
            let (rhs, scope) = self.alias_target(member, node, view.scope)?;
            let Some(plan) = self.retained_member_plan(rhs, scope, environment)? else {
                return Ok(None);
            };
            let plan = self.retained_expression_plans.shared(plan);
            let ExpressionKind::Scalar { calls } = &plan.kind else {
                return Ok(None);
            };
            // Retained values are constants: a type-valued member stays on
            // the existing route.
            if !self.retained_constant_syntax(rhs, scope, calls) {
                return Ok(None);
            }
            for call in calls {
                self.store.counters.retained_preflight_edges += 1;
                if call.formal {
                    let name = self
                        .retained_member_names
                        .intern(call.member.unwrap().to_owned())
                        .0;
                    match self.store.binding(environment, call.primary) {
                        Some(term) => self.retained_bound_reads_scratch.push((term, name)),
                        None => self.retained_formal_reads_scratch.push(name),
                    }
                    continue;
                }
                // A family declared inside a body is formed in the selected
                // body's environment, unknown before selection: keep the route.
                if matches!(
                    self.core.scope(self.core.symbol(call.primary).scope).role,
                    crate::declarations::model::ScopeRole::Owned(_)
                ) {
                    return Ok(None);
                }
                let outer = self.retained_proof_environment(call.primary, environment);
                match call.member {
                    Some(member) => {
                        let member = self.retained_member_names.intern(member.to_owned()).0;
                        dependencies.push((call.primary, outer, member));
                    }
                    None => {
                        if !self.retained_family_eligible(call.primary, outer)? {
                            return Ok(None);
                        }
                    }
                }
            }
        }
        Ok(Some(dependencies))
    }

    /// Outside its member calls, a member body names only value formals,
    /// pack formals (through admitted pack forms) and non-type builtins.
    fn retained_constant_syntax(
        &self,
        source: &'a Value,
        scope: ScopeId,
        calls: &[super::retained_expression_plan::CallSpec<'a>],
    ) -> bool {
        let skip: Map<usize, ()> = calls
            .iter()
            .map(|call| (call.source as *const Value as usize, ()))
            .collect();
        let mut pending = vec![source];
        while let Some(mut node) = pending.pop() {
            self.retained_preflight_node();
            // Calls are recorded at the node left after scalar wrappers are
            // removed; a wrapper's spine names the same reference.
            while let Some(child) = self.retained_scalar_child(node) {
                node = child;
            }
            if skip.contains_key(&(node as *const Value as usize)) {
                continue;
            }
            if let Ok(Some(reference)) = spine(self.core.grammar(), node)
                && let Some(symbol) = reference
                    .name
                    .and_then(|name| self.core.lookup(name, scope))
            {
                // A pack's length is a value; its elements may be types, so a
                // pack is read only inside `pack_length[...]` here.
                if self.core.intrinsic("pack_length") == Some(symbol) {
                    continue;
                }
                let value = match &self.core.symbol(symbol).entity {
                    Entity::Formal(view) => {
                        matches!(view.role, FormalRole::Tagged(ParameterKind::Value))
                    }
                    Entity::Builtin(kind) => *kind != Kind::BuiltinType,
                    _ => false,
                };
                if !value {
                    return false;
                }
            }
            pending.extend(crate::cst::nodes(node));
        }
        true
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

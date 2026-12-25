//! Executable references are distinct from type uses and declared dependencies.
//! Resolve signatures in the selected owner's frame and retain the slot identity.
use super::*;
use crate::declarations::model::ScopeId;
use crate::declarations::references::{Step, spine};

pub(in crate::resolved_graph::build::library) fn is_call(
    session: &Session<'_>,
    at: &Value,
) -> bool {
    spine(session.core.grammar(), at)
        .ok()
        .flatten()
        .is_some_and(|s| matches!(s.steps.last(), Some(Step::Runtime { .. })))
}
// Calls to host slots and the transaction clock are runtime expressions.
// Leave ordinary constant constructors on the scheduled admission path.
pub(in crate::resolved_graph::build::library) fn runtime_default(
    session: &Session<'_>,
    scope: ScopeId,
    site: &Value,
) -> bool {
    let Ok(Some(path)) = spine(session.core.grammar(), site) else {
        return false;
    };
    matches!(path.steps.last(), Some(Step::Runtime { .. }))
        && path
            .name
            .and_then(|name| session.core.lookup(name, scope))
            .is_some_and(|id| {
                session.core.symbol(id).kind() == Kind::Host
                    || (session.core.symbol(id).kind() == Kind::BuiltinFunction
                        && path.name == Some("transaction_time"))
            })
}

pub(super) fn simple_derived(session: &Session<'_>, at: &Value) -> bool {
    session
        .core
        .grammar()
        .first(at, "path")
        .is_some_and(|p| nodes(p).count() == 1)
}

pub(in crate::resolved_graph::build::library) fn host_body<'a>(
    session: &Session<'a>,
    id: SymbolId,
) -> Option<&'a Value> {
    let symbol = session.core.symbol(id);
    let at = symbol.origin.node()?;
    let site = match symbol.kind() {
        Kind::Query => {
            let body = session.core.grammar().first(at, "read_body")?;
            if nodes(body).count() != 1 {
                return None;
            }
            after_token(body, "show")?
        }
        Kind::Derived if simple_derived(session, at) => after_token(at, "=")?,
        _ => return None,
    };
    let path = spine(session.core.grammar(), site).ok()??;
    let name = path.name?;
    if symbol.kind() == Kind::Query {
        let g = session.core.grammar();
        if g.first(at, "parameters").is_some_and(|ps| {
            g.named(ps, "parameter")
                .any(|p| first_text(p) == Some(name))
        }) {
            return None;
        }
    }
    let target = session.core.lookup(name, symbol.scope)?;
    // A call whose arguments themselves read runtime results needs the
    // expression checker. Keep ordinary constant arguments on admission.
    if symbol.kind() == Kind::Derived
        && path.steps.len() == 1
        && let Some(Step::Runtime { at }) = path.steps.last()
    {
        let g = session.core.grammar();
        for argument in g.named(at, "argument") {
            let Some(body) = nodes(argument).last() else {
                continue;
            };
            let composite = descendant_tokens(body).nth(1).is_some();
            let mut todo = vec![body];
            while let Some(node) = todo.pop() {
                if g.is(node, "path")
                    && (is_call(session, node)
                        || first_text(node)
                            .and_then(|n| session.core.names(symbol.scope).get(n))
                            .is_some_and(|s| match session.core.symbol(s).kind() {
                                Kind::Derived => true,
                                Kind::Field => composite,
                                _ => false,
                            }))
                {
                    return None;
                }
                todo.extend(nodes(node));
            }
        }
    }
    (matches!(path.steps.last(), Some(Step::Runtime { .. }))
        && session.core.symbol(target).kind() == Kind::Host)
        .then_some(site)
}

#[derive(Default)]
pub(in crate::resolved_graph::build::library) struct Calls {
    pub slots: BTreeMap<String, Json>,
    pub owners: BTreeMap<String, Json>,
    pub roots: HashSet<String>,
    pub(super) edges: Vec<Access>,
    pub view_sites: BTreeMap<String, SymbolId>,
    pub views: Vec<(String, String)>,
}
impl Calls {
    pub fn finish(&mut self) {
        loop {
            let count = self.roots.len();
            for (from, to) in &self.views {
                if self.roots.contains(from) {
                    self.roots.insert(to.clone());
                }
            }
            for Access {
                origin: from,
                target: to,
                ..
            } in &self.edges
            {
                if self.roots.contains(from["reference_id"].as_str().unwrap()) {
                    self.roots.insert(to.clone());
                }
            }
            if count == self.roots.len() {
                break;
            }
        }
    }
}
pub(super) fn key(s: &Json) -> String {
    s["reference_id"].as_str().unwrap().to_owned()
}

impl<'a> Library<'a> {
    pub(super) fn checked_term(
        &mut self,
        id: SymbolId,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
    ) -> Option<TermId> {
        match self.session.resolve_checked(at, scope, env) {
            Ok(t) => Some(self.session.store.unalias(t)),
            Err(d) => {
                self.record(id, d);
                None
            }
        }
    }
    pub(super) fn label(&self, t: TermId, env: EnvironmentId) -> String {
        self.row(t, env)
            .map(|(i, _)| self.session.core.symbol(i).name.clone())
            .unwrap_or_else(|| format!("{t:?}"))
    }
    // The engine's fallback category is Type even for operation declarations.
    // Verify the carrier kind too, including nested collection elements.
    fn inline_field_type(&self, term: TermId, env: EnvironmentId) -> bool {
        let mut todo = vec![term];
        let mut seen = HashSet::new();
        while let Some(t) = todo.pop() {
            if !seen.insert(t) {
                continue;
            }
            if let Term::Pack(arms) = *self.session.store.term(t) {
                todo.extend(self.session.store.elements(arms));
                continue;
            }
            let Some(operand) = self.runtime_operand(t, env) else {
                return false;
            };
            if let Some(symbol) = operand.symbol()
                && !matches!(self.session.core.symbol(symbol).kind(),
                    Kind::Record | Kind::Type | Kind::Intent | Kind::BuiltinType
                    | Kind::Format | Kind::Primitive | Kind::ValueType | Kind::Enum)
            {
                return false;
            }
            // Inspect every type argument, including object keys, values and
            // union arms. Identity and Patch take target and fields arguments.
            if let Some((family, args)) = self.builtin_application(t)
                && self.session.core.intrinsic("identity") != Some(family)
                && self.session.core.intrinsic("Patch") != Some(family)
            {
                todo.extend(self.session.store.elements(args));
            }
        }
        true
    }

    // Structural labels are local to this parameter. For operations and functions keep
    // each resolved field in declaration order for both checking and publication.
    // Other signature kinds still use their ordinary whole-term admission
    // after the existing checks for unresolved types and host evidence.
    fn check_inline_input(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        param: &'a Value,
        name: &'a str,
        record: &'a Value,
    ) -> bool {
        let symbol = self.session.core.symbol(id);
        let scope = symbol.scope;
        let retain_fields = matches!(symbol.kind(), Kind::Operation | Kind::Function);
        if retain_fields && (nodes(param).count() != 2 || crate::cst::has_token(param, "bounded")) {
            self.fail(
                id,
                param,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unchecked structural parameter modifier",
            );
        }
        let mut invalid = false;
        let mut fields = vec![];
        let mut labels = HashSet::new();
        for field in self.session.core.grammar().named(record, "field_decl") {
            let Some(site) = after_token(field, ":") else {
                self.fail(id, field, "E_TYPE", "missing field type");
                invalid = true;
                continue;
            };
            let Some(term) = self.checked_term(id, site, scope, env) else {
                invalid = true;
                continue;
            };
            if self.host_evidence(term, env) {
                self.fail(id, field, "E_HOST_EVIDENCE_INPUT", "host evidence cannot be ordinary input");
                invalid = true;
                continue;
            }
            if !retain_fields {
                continue;
            }
            if nodes(field).count() != 2
                || !crate::cst::child_tokens(field).map(|t| t.text.as_str()).eq([":"])
            {
                self.fail(
                    id,
                    field,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "unchecked structural field modifier",
                );
            }
            let label = first_text(field).unwrap();
            if !labels.insert(label) {
                self.fail(id, field, "E_DUPLICATE", "duplicate structural field");
            }
            if !self.inline_field_type(term, env) {
                self.fail(id, site, "E_TYPE", "expected a structural field type");
                continue;
            }
            if self.query_identity_target(term).is_some() {
                // A plain label carries no relationship declaration for import.
                self.fail(id, site, "E_NATIVE_REPORT_UNSUPPORTED", "structural identity needs relationship evidence");
                continue;
            }
            self.observe_ownership(id, env, "parameter", term);
            fields.push((label.to_owned(), term));
        }
        if retain_fields {
            let key = std::ptr::from_ref(param) as usize;
            self.inline_inputs.insert((id, env, name), key);
            self.retained.inline_fields.insert((id, env, key), fields);
        }
        retain_fields || invalid
    }

    pub(in crate::resolved_graph::build::library) fn parameters(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
    ) -> Vec<(String, TermId)> {
        let symbol = self.session.core.symbol(id);
        let g = self.session.core.grammar();
        let mut result = vec![];
        let scope = symbol.scope;
        let kind = symbol.kind();
        let releases = self.selected
            && kind == Kind::Operation
            && symbol.origin.node().is_some_and(|at| {
                descendant_tokens(at).any(|token| token.text == "release_objects")
            });
        if let Some(params) = symbol
            .origin
            .node()
            .and_then(|at| g.first(at, "parameters"))
        {
            let mut names = HashSet::new();
            for p in g.named(params, "parameter") {
                let name = first_text(p).unwrap_or("");
                if !names.insert(name) {
                    self.fail(id, p, "E_DUPLICATE", "duplicate parameter name");
                }
                if let Some(ty) = after_token(p, ":")
                    && g.is(self.default_atom(ty), "structural_type")
                    && (matches!(kind, Kind::Operation | Kind::Function)
                        || !self.selected
                            && matches!(kind, Kind::Query | Kind::Question | Kind::Workflow))
                    && self.check_inline_input(id, env, p, name, self.default_atom(ty))
                {
                    continue;
                }
                if let Some(ty) = after_token(p, ":")
                    && let Some(t) = self.checked_term(id, ty, scope, env)
                {
                    let mut defaults = after_token(p, "default").into_iter().collect::<Vec<_>>();
                    if let Some(block) = g.first(p, "field_block") {
                        for modifier in nodes(block) {
                            if let Some(value) = after_token(modifier, "default") {
                                defaults.push(value);
                            } else if !matches!(
                                first_text(modifier),
                                Some("optional" | "key" | "immutable")
                            ) {
                                self.fail(
                                    id,
                                    modifier,
                                    "E_NATIVE_REPORT_UNSUPPORTED",
                                    "unchecked parameter modifier",
                                );
                            }
                        }
                    }
                    for value in defaults {
                        if let Some(Err(d)) = self.default_value(value, scope, env, t) {
                            self.record(id, d);
                        }
                    }
                    if matches!(kind, Kind::Operation | Kind::Query | Kind::Question | Kind::Workflow)
                        && self.host_evidence(t, env)
                    {
                        self.fail(
                            id,
                            p,
                            "E_HOST_EVIDENCE_INPUT",
                            "host evidence cannot be ordinary input",
                        );
                    }
                    if self.selected
                        && (kind == Kind::Method
                            || releases && self.endpoint(t, env, false).is_some())
                    {
                        self.retained
                            .method_inputs
                            .insert((id, env, std::ptr::from_ref(p) as usize), t);
                    } else if self.selected
                        && matches!(kind, Kind::Operation | Kind::Query | Kind::Question)
                        && self.row(self.optional_payload(t).unwrap_or(t), env)
                            .is_some_and(|(s, _)| self.session.core.symbol(s).kind() == Kind::Intent)
                    {
                        // A legacy same-unit guard can name an intent absent from every signature.
                        self.retained.operator_inputs.insert((id, env, std::ptr::from_ref(p) as usize), t);
                    }
                    self.observe_ownership(id, env, "parameter", t);
                    result.push((name.to_owned(), t));
                }
            }
        }
        result
    }
    // A dependency names a provider but only an executable read uses it.
    pub(super) fn evidence_reads(
        &self,
        id: SymbolId,
        env: EnvironmentId,
        at: &Value,
        walk: &mut Walk,
    ) {
        let core = &self.session.core;
        let mut pending = match core.symbol(id).kind() {
            Kind::View => core
                .grammar()
                .named(at, "authority_section")
                .collect::<Vec<_>>(),
            Kind::Policy => after_token(at, ":").into_iter().collect(),
            Kind::Predicate => after_token(at, "=").into_iter().collect(),
            _ => return,
        };
        while let Some(site) = pending.pop() {
            if let Some(&(target, bound)) =
                self.retained
                    .references
                    .get(&(id, env, std::ptr::from_ref(site) as usize))
                && matches!(core.symbol(target).kind(), Kind::Host | Kind::Policy)
            {
                walk.calls.edges.push(Access {
                    origin: self.selection(id, env),
                    target: key(&self.selection(target, bound)),
                    position: references::access_position(site),
                });
            }
            pending.extend(nodes(site));
        }
    }
    fn slot(
        &mut self,
        host: SymbolId,
        member: SymbolId,
        env: EnvironmentId,
        signature_env: EnvironmentId,
        walk: &mut Walk,
    ) -> String {
        let mut selection = self.selection(member, env);
        let owner = self.selection(host, env);
        if host != member {
            selection["role_owner"] = json!(key(&owner));
            selection["reference_id"] = json!(format!("{}/{}", key(&owner), key(&selection)));
            self.references
                .methods
                .insert(key(&selection), (key(&owner), member, env));
            walk.calls.owners.insert(key(&owner), owner);
        }
        let k = key(&selection);
        if !walk.calls.slots.contains_key(&k) {
            let shape = self.structural_input(member, signature_env);
            let terms = if shape.is_some() {
                vec![]
            } else {
                self.parameters(member, signature_env)
            };
            let mut parameters=terms.iter().map(|(n,t)|json!({"name":n,"label":self.label(*t,signature_env),"selection":self.references.term(*t)})).collect::<Vec<_>>();
            if let Some(Ok((name, fields))) = shape {
                let handle = format!("projection:{k}");
                self.references.shapes.insert(handle.clone(), fields);
                parameters
                    .push(json!({"name":name,"label":"list","selection":{"reference_id":handle}}));
            }
            let mut result = Json::Null;
            let params = terms
                .into_iter()
                .map(|(n, t)| format!("{n}: {}", self.label(t, signature_env)))
                .collect::<Vec<_>>()
                .join(", ");
            let symbol = self.session.core.symbol(member);
            let mut label = format!("{}({params})", symbol.name);
            let scope = symbol.scope;
            if let Some(ty) = symbol.declaration().and_then(|d| d.declared_type)
                && let Some(t) = self.checked_term(member, ty, scope, signature_env)
            {
                result = json!({"label":self.label(t,signature_env),"selection":self.references.term(t)});
                label.push_str(&format!(": {}", self.label(t, signature_env)));
            }
            let mut bindings = vec![];
            let mut frame = Some(env);
            while let Some(f) = frame {
                let store = &self.session.store;
                for &(formal, t) in store.bindings(f) {
                    let sym = self.session.core.symbol(formal);
                    if let ScopeRole::Owned(parent) = self.session.core.scope(sym.scope).role {
                        bindings.push(json!({"parameter":format!("{}.{}",self.session.core.symbol(parent).name,sym.name),"label":self.label(t,env)}));
                    }
                }
                frame = store.parent_environment(f);
            }
            walk.calls.slots.insert(
                k.clone(),
                json!({"selection":selection,"signature":{"label":label,"parameters":parameters,"result":result},"bindings":bindings}),
            );
        }
        k
    }
    pub(in crate::resolved_graph::build::library) fn task_key(
        &mut self,
        id: SymbolId,
        path: &'a Value,
        mut ty: TermId,
        mut env: EnvironmentId,
        fact: &mut Json,
    ) {
        for step in nodes(path).skip(1) {
            if self.session.store.contains_dependent(ty) {
                self.obligation(id, step, "task key", None, fact);
                return;
            }
            let mut tokens = descendant_tokens(step).map(|t| t.text.as_str());
            if tokens.next() != Some(".") {
                self.fail(
                    id,
                    step,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected a task key field",
                );
                return;
            }
            let Some((row, field)) = self.row(ty, env).and_then(|row| {
                self.field_term(id, row, tokens.next()?)
                    .map(|field| (row, field))
            }) else {
                self.fail(id, step, "E_MEMBER", "unknown task key field");
                return;
            };
            ty = field;
            env = row.1;
        }
    }
    pub(super) fn host(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        walk: &mut Walk,
    ) -> Vec<(String, String, SymbolId, EnvironmentId)> {
        let sym = self.session.core.symbol(id);
        let at = sym.origin.node().unwrap();
        let scope = sym.scope;
        if descendant_tokens(at)
            .nth(1)
            .is_some_and(|t| t.text == "context")
        {
            let Some(t) = after_token(at, ":").and_then(|ty| self.checked_term(id, ty, scope, env))
            else {
                return vec![];
            };
            if let Some((owner, frame)) = self.row(t, env)
                && self.session.core.symbol(owner).kind() == Kind::Signature
                && let Some(members) = self.session.core.symbol(owner).members()
            {
                let children: Vec<_> = self
                    .session
                    .core
                    .names(members)
                    .iter()
                    .map(|(n, i)| (n.to_owned(), i))
                    .collect();
                return children
                    .into_iter()
                    .map(|(name, member)| {
                        (name, self.slot(id, member, env, frame, walk), member, frame)
                    })
                    .collect();
            }
            // Keep the checked type in the data slot's own frame. Signature
            // contexts above continue to publish their callable methods.
            if matches!(
                self.session.store.category(t),
                Some(Category::Record | Category::Type | Category::Intent)
            ) || self.row(t, env).is_some_and(|(owner, _)| self.session.core.symbol(owner).kind() == Kind::Context) {
                if self.selected {
                    self.retained.data_contexts.insert((id, env), t);
                    if self.row(t, env).is_some_and(|(owner, _)| self.session.core.symbol(owner).kind() == Kind::Context) {
                        self.slot(id, id, env, env, walk);
                    }
                }
                return vec![];
            }
            self.fail(
                id,
                at,
                "E_TYPE",
                "expected a context signature or data type",
            );
            return vec![];
        }
        vec![(String::new(), self.slot(id, id, env, env, walk), id, env)]
    }
    // A validated value may be consumed as its scalar carrier. The
    // reverse direction and conversions across distinct intents are unsafe.
    fn host_input_matches(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        actual: TermId,
        bound: EnvironmentId,
        expected: TermId,
    ) -> bool {
        if self.session.store.equivalent(actual, expected) {
            return true;
        }
        let Some((target, _)) = self.row(expected, bound) else {
            return false;
        };
        self.session.core.symbol(target).kind() == Kind::BuiltinType
            && self.builtin_application(expected).is_none()
            && self
                .rule_operand(id, actual, env)
                .is_some_and(|v| v.symbol() == Some(target))
    }

    pub(super) fn host_result_constraint(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        actual: TermId,
        required: TermId,
    ) -> TermId {
        let store = &self.session.store;
        let actual = store.unalias(actual);
        let mut required = store.unalias(required);
        if store.equivalent(actual, required) {
            return required;
        }
        while let Some(inner) = self.optional_payload(required) {
            required = store.unalias(inner);
            if store.equivalent(actual, required) {
                return required;
            }
        }
        // A host can supply the carrier to be validated by the field's
        // intent. Do not equate two distinct intents through a common base.
        let Some((owner, frame)) = self.row(required, env) else {
            return required;
        };
        let s = self.session.core.symbol(owner);
        if s.kind() != Kind::Intent {
            return required;
        }
        let scope = s.members().unwrap_or(s.scope);
        s.declaration()
            .and_then(|d| d.declared_type)
            .and_then(|base| self.checked_term(id, base, scope, frame))
            .unwrap_or(required)
    }
    // Dependence of an argument does not make a known constructor unknown.
    // Keep unresolved member and family projections open until substitution.
    pub(super) fn open_constructor(&self, mut term: TermId) -> bool {
        let store = &self.session.store;
        while store.contains_dependent(term) {
            match *store.term(store.unalias(term)) {
                Term::Declared { transparent: true, target, .. } => term = target,
                Term::Application { family, .. } | Term::PendingApplication { family, .. } => {
                    return !matches!(store.term(store.unalias(family)), Term::Family { symbol, .. }
                        if matches!(self.session.core.symbol(*symbol).kind(),
                            Kind::Record | Kind::BuiltinType | Kind::Intent | Kind::ValueType));
                }
                Term::Nominal { .. } | Term::Bound { .. } => return false,
                _ => return true,
            }
        }
        false
    }

    // A signature remains a collection of callable slots under an
    // optional, a collection or any alternative of a union.
    fn contains_signature(&self, ty: TermId) -> bool {
        let store = &self.session.store;
        let mut seen = HashSet::new();
        let mut todo = vec![ty];
        while let Some(ty) = todo.pop() {
            let ty = store.unalias(ty);
            if !seen.insert(ty) {
                continue;
            }
            match *store.term(ty) {
                Term::Declared { target, .. } => todo.push(target),
                Term::Pack(pack) => todo.extend(store.elements(pack)),
                Term::Nominal { symbol, .. } | Term::Bound { symbol, .. }
                    if self.session.core.symbol(symbol).kind() == Kind::Signature =>
                {
                    return true;
                }
                Term::Application { family, arguments, .. }
                    if matches!(store.term(family), Term::Family { symbol, .. }
                        if *symbol == self.session.core.type_union()
                        || self.session.core.symbol(*symbol).kind() == Kind::BuiltinType) =>
                {
                    todo.extend(store.elements(arguments));
                }
                _ => {}
            }
        }
        false
    }

    pub(super) fn validation_list(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        site: &'a Value,
        walk: &mut Walk,
    ) -> Result<Option<TermId>, &'static str> {
        let core = &self.session.core;
        let g = core.grammar();
        let path = spine(g, site).ok().flatten().ok_or("E_TYPE")?;
        let [Step::Member { name, .. }, Step::Runtime { at }] = path.steps.as_slice() else {
            return Err("E_NATIVE_REPORT_UNSUPPORTED");
        };
        let host = core
            .lookup(path.name.ok_or("E_NAME")?, core.symbol(id).scope)
            .ok_or("E_NAME")?;
        if core.symbol(host).kind() != Kind::Host {
            return Err("E_TYPE");
        }
        let (_, target, member, bound) = self
            .host(host, env, walk)
            .into_iter()
            .find(|(method, ..)| method == name)
            .ok_or("E_MEMBER")?;
        let slot = self.session.core.symbol(member);
        if slot.kind() != Kind::Method {
            return Err("E_TYPE");
        }
        if !descendant_tokens(at)
            .map(|t| t.text.as_str())
            .eq(["(", ")"])
            || slot
                .origin
                .node()
                .and_then(|n| g.first(n, "parameters"))
                .is_some_and(|n| g.named(n, "parameter").next().is_some())
        {
            return Err("E_ARGUMENT_KIND");
        }
        let ty = slot
            .declaration()
            .and_then(|d| d.declared_type)
            .ok_or("E_TYPE")?;
        let result = self
            .checked_term(id, ty, slot.scope, bound)
            .ok_or("E_TYPE")?;
        let item = match self.builtin_application(result) {
            Some((family, args)) if Some(family) == self.session.core.intrinsic("list") => {
                Some(self.session.store.elements(args).next().ok_or("E_TYPE")?)
            }
            // A formal result has no known constructor yet. A known non-list
            // fails even if its own payload is still dependent.
            None if !self.selected && self.open_constructor(result) => None,
            _ => return Err("E_TYPE"),
        };
        let origin = self.selection(id, env);
        walk.calls.roots.insert(key(&origin));
        self.retained
            .calls
            .insert((id, env, std::ptr::from_ref(*at) as usize), (member, bound));
        walk.calls.edges.push(Access {
            origin,
            target,
            position: references::access_position(site),
        });
        Ok(item)
    }

    pub(super) fn rule_call(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        host: SymbolId,
        site: &'a Value,
        call: &'a Value,
        walk: &mut Walk,
    ) {
        self.bound_rule_call(id, env, (host, env), site, call, walk);
    }

    pub(super) fn bound_rule_call(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        (host, bound): (SymbolId, EnvironmentId),
        site: &'a Value,
        call: &'a Value,
        walk: &mut Walk,
    ) {
        let origin = self.selection(id, env);
        if self.session.core.symbol(id).kind() != Kind::Predicate {
            walk.calls.roots.insert(key(&origin));
        }
        let target = self.slot(host, host, bound, bound, walk);
        self.retained
            .calls
            .insert((id, env, std::ptr::from_ref(call) as usize), (host, bound));
        walk.calls.edges.push(Access {
            origin,
            target,
            position: references::access_position(site),
        });
    }

    pub(in crate::resolved_graph::build::library) fn library_operation(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
    ) {
        self.call_sites(id, env, depth, &mut Walk::default());
    }

    pub(super) fn call_sites(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        walk: &mut Walk,
    ) {
        self.validate_calls(id, env, depth, walk, None);
    }

    // A selected policy contributes executable edges to its consumer.
    // Library admission validates the same call without a coverage walk.
    pub(in crate::resolved_graph::build::library) fn policy_call(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        site: &'a Value,
        expected: Option<TermId>,
        walk: Option<&mut Walk>,
    ) {
        let mut library;
        let walk = match walk {
            Some(walk) => walk,
            None => {
                library = Walk::default();
                &mut library
            }
        };
        self.validate_calls(id, env, depth, walk, Some((site, expected)));
    }

    // Explain calls only after the ordinary view checker rejected the
    // expression. A correct arity alone does not admit a new expression form.
    pub(super) fn view_call_issue(
        &self,
        id: SymbolId,
        expr: &'a Value,
        rows: Option<&super::rows::Rows<'_>>,
    ) -> Option<(&'a Value, String)> {
        let core = &self.session.core;
        if core.symbol(id).kind() != Kind::View {
            return None;
        }
        let g = core.grammar();
        let path = spine(g, expr).ok()??;
        let name = path.name?;
        if rows.is_some_and(|rows| rows.contains_key(name)) {
            return None;
        }
        let target = core.lookup(name, core.symbol(id).scope)?;
        let symbol = core.symbol(target);
        let parameters = symbol
            .origin
            .node()
            .and_then(|at| g.first(at, "parameters"));
        if path.steps.is_empty()
            && matches!(
                symbol.kind(),
                Kind::Policy | Kind::Host | Kind::Predicate | Kind::Function
            )
            && parameters.is_some_and(|ps| g.first(ps, "parameter").is_some())
        {
            return Some((
                expr,
                format!("parameterized helper '{name}' requires explicit arguments"),
            ));
        }
        let [Step::Runtime { at }] = path.steps.as_slice() else {
            return None;
        };
        let args = g.named(at, "argument").collect::<Vec<_>>();
        if let Some(arg) = args.iter().find(|arg| crate::cst::has_token(arg, "=")) {
            return Some((
                arg,
                format!("view calls to '{name}' require positional arguments"),
            ));
        }
        if symbol.kind() == Kind::BuiltinFunction {
            let arity = match name {
                "matches" => 2,
                "present" | "absent" | "length" | "trim" => 1,
                _ => return Some((expr, format!("builtin '{name}' has no pure view contract"))),
            };
            if args.len() != arity {
                let count = if arity == 1 {
                    "one argument"
                } else {
                    "two arguments"
                };
                return Some((
                    expr,
                    format!("view builtin '{name}' expects {count}, got {}", args.len()),
                ));
            }
            if matches!(name, "trim" | "matches") {
                for arg in args {
                    let value = self.default_atom(nodes(arg).last()?);
                    if matches!(
                        g.rule(value),
                        "true"
                            | "false"
                            | "number"
                            | "null"
                            | "list_literal"
                            | "set_literal"
                            | "object_literal"
                    ) {
                        return Some((
                            arg,
                            format!("view builtin '{name}' requires Text arguments"),
                        ));
                    }
                }
            }
            return None;
        }
        // Follow direct contextual helper calls in their declaration scope.
        // A local parameter can shadow an outer operation of the same name.
        let mut callee = target;
        let mut seen = HashSet::new();
        while seen.insert(callee) {
            let decl = core.symbol(callee);
            match decl.kind() {
                Kind::Operation => {
                    return Some((
                        expr,
                        format!(
                            "view calls must be pure, but '{name}' invokes operation '{}'",
                            decl.name
                        ),
                    ));
                }
                Kind::Function => {
                    let body = decl.origin.node()?;
                    let call = spine(g, after_token(body, "=")?).ok()??;
                    let next = call.name?;
                    if !matches!(call.steps.as_slice(), [Step::Runtime { .. }])
                        || g.first(body, "parameters").is_some_and(|ps| {
                            g.named(ps, "parameter")
                                .any(|p| first_text(p) == Some(next))
                        })
                    {
                        return None;
                    }
                    callee = core.lookup(next, decl.scope)?;
                }
                _ => return None,
            }
        }
        None
    }

    fn removal_target(&self, ty: TermId, env: EnvironmentId) -> Option<(SymbolId, EnvironmentId)> {
        let Term::Application {
            family, arguments, ..
        } = *self.session.store.term(ty)
        else {
            return None;
        };
        if self.label(family, env) != "identity" {
            return None;
        }
        let arg = self.session.store.elements(arguments).next()?;
        self.row(arg, env)
            .filter(|(relation, _)| self.session.core.symbol(*relation).kind() == Kind::Target)
    }

    // Mutation syntax binds only the targets before the filter or payload.
    // Parameters shadow module names, including aliases of a collection.
    fn read_only_mutation(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
        params: &[(String, TermId)],
    ) -> bool {
        let g = self.session.core.grammar();
        let Some(head) = nodes(effect).next() else {
            return false;
        };
        let targets = match g.rule(effect) {
            "set_effect" | "remove_effect" => nodes(head).collect::<Vec<_>>(),
            "upsert_effect" | "patch_effect" => vec![head],
            _ => return false,
        };
        let scope = self.session.core.symbol(id).scope;
        let mut rejected = false;
        let mut unresolved = vec![];
        let mut parameters = vec![];
        for target in targets {
            let path = self.default_atom(target);
            let Ok(Some(reference)) = spine(g, path) else {
                continue;
            };
            let Some(name) = reference.name else { continue };
            if !reference
                .steps
                .iter()
                .all(|s| matches!(s, Step::Member { .. }))
            {
                continue;
            }
            if self.inline_inputs.contains_key(&(id, env, name)) {
                self.fail(id, path, "E_TYPE", "expected an identity parameter");
                rejected = true;
                continue;
            }
            if let Some((_, ty)) = params.iter().find(|(n, _)| n == name) {
                parameters.push((path, *ty));
                continue;
            }
            let term = match self.session.resolve_checked(path, scope, env) {
                Ok(term) => term,
                Err(d) => {
                    if matches!(d.code, "E_NAME" | "E_MEMBER") {
                        unresolved.push(d);
                    }
                    continue;
                }
            };
            if let Some((relation, _)) = self.row(term, env)
                && matches!(
                    self.session.core.symbol(relation).kind(),
                    Kind::Source | Kind::View
                )
            {
                self.fail(
                    id,
                    path,
                    "E_COLLECTION_READ_ONLY",
                    "sources and views are read-only and cannot be mutation targets",
                );
                rejected = true;
            }
        }
        // When an effect has no read-only targets its normal checker owns
        // the diagnostic. Otherwise keep unrelated failures on sibling targets.
        if rejected {
            let update = g.is(effect, "set_effect");
            let filtered = crate::cst::has_token(effect, "where");
            for (path, ty) in parameters {
                if filtered {
                    let code = if update {
                        "E_NATIVE_REPORT_UNSUPPORTED"
                    } else {
                        "E_TYPE"
                    };
                    self.fail(
                        id,
                        path,
                        code,
                        "filtered mutation of an operation parameter",
                    );
                } else if update {
                    if self.endpoint(ty, env, false).is_none()
                        || self.optional_payload(ty).is_some()
                    {
                        self.fail(id, path, "E_TYPE", "expected a required identity parameter");
                    }
                } else if self.removal_target(ty, env).is_none() {
                    self.fail(id, path, "E_TYPE", "remove requires an identity parameter");
                }
            }
            for diagnostic in unresolved {
                self.record(id, diagnostic);
            }
        }
        rejected
    }

    fn validate_calls(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        walk: &mut Walk,
        assignment: Option<(&'a Value, Option<TermId>)>,
    ) {
        let sym = self.session.core.symbol(id);
        let kind = sym.kind();
        let at = sym.origin.node().unwrap();
        let g = self.session.core.grammar();
        let scope = sym.scope;
        let origin = self.selection(id, env);
        if matches!(kind, Kind::Host | Kind::Task) {
            self.host(id, env, walk);
            return;
        }
        if kind == Kind::View {
            if nodes(at).any(|n| {
                !matches!(
                    g.rule(n),
                    "name" | "type_ref" | "collection_key" | "query_block"
                )
            }) {
                let source = g
                    .first(at, "query_block")
                    .and_then(|b| g.first(b, "query_clauses"))
                    .and_then(|c| g.first(c, "path"));
                if let Err(code) = source
                    .ok_or("E_NATIVE_REPORT_UNSUPPORTED")
                    .and_then(|path| self.dependencies(id, env, at, path))
                {
                    for authority in g.named(at, "authority_section") {
                        if let Some(block) = g.first(authority, "condition_block") {
                            for expr in nodes(block) {
                                if let Some((site, message)) = self.view_call_issue(id, expr, None)
                                {
                                    self.fail(id, site, "E_COLLECTION_CALL", &message);
                                }
                            }
                        }
                    }
                    self.fail(
                        id,
                        at,
                        code,
                        if code == "E_VIEW_CONTEXT" {
                            "authority and dependency clauses require a contextual view"
                        } else {
                            "unchecked view dependency or authority clause"
                        },
                    );
                    return;
                }
            }
            let Some(clauses) = g
                .first(at, "query_block")
                .and_then(|b| g.first(b, "query_clauses"))
            else {
                self.fail(id, at, "E_COLLECTION_QUERY", "a view requires a from query in its select block");
                return;
            };
            if let Some(path) = g.first(clauses, "path")
                && let Some(t) = self.checked_term(id, path, scope, env)
                && let Some((dep, bound)) = self.row(t, env)
                && matches!(
                    self.session.core.symbol(dep).kind(),
                    Kind::Source | Kind::Target | Kind::View
                )
            {
                self.retained
                    .references
                    .insert((id, env, std::ptr::from_ref(path) as usize), (dep, bound));
                let source = self.session.core.symbol(dep);
                let row_type = source.declaration().and_then(|d| d.declared_type);
                let source_scope = source.scope;
                let row = row_type
                    .and_then(|ty| self.checked_term(id, ty, source_scope, bound))
                    .and_then(|t| self.row(t, bound));
                let output = after_token(at, "of")
                    .and_then(|ty| self.checked_term(id, ty, scope, env))
                    .and_then(|t| self.row(t, env));
                let alias = g
                    .first(clauses, "name")
                    .and_then(first_text)
                    .or(Some("row"));
                if nodes(clauses).any(|n| {
                    !matches!(
                        g.rule(n),
                        "path" | "name" | "projections" | "join_clause" | "boolean_sequence"
                    )
                }) || crate::cst::child_tokens(clauses)
                    .any(|t| !matches!(t.text.as_str(), "from" | "as" | "show" | "where"))
                {
                    self.fail(
                        id,
                        clauses,
                        "E_NATIVE_REPORT_UNSUPPORTED",
                        "unsupported view ordering or paging",
                    );
                    return;
                }
                self.schedule_relation(dep, bound, depth);
                walk.calls.view_sites.insert(key(&origin), id);
                self.view_input(&origin,dep,bound);
                let mut projected = BTreeMap::new();
                if let (Some((row, row_env)), Some((out, out_env)), Some(items)) =
                    (row, output, g.first(clauses, "projections"))
                {
                    let mut rows = super::rows::Rows::new();
                    if let Some(name) = alias {
                        rows.insert(name, (row, row_env));
                    }
                    let key_fields = |node: &'a Value| {
                        g.first(node, "collection_key")
                            .or_else(|| {
                                g.first(node, "resource_extent")
                                    .and_then(|e| g.first(e, "resource_body"))
                                    .and_then(|b| g.first(b, "identity_clause"))
                            })
                            .and_then(|k| g.first(k, "path_list"))
                            .map(|list| {
                                nodes(list)
                                    .map(|n| {
                                        descendant_tokens(n)
                                            .map(|t| t.text.as_str())
                                            .collect::<String>()
                                    })
                                    .collect::<Vec<_>>()
                            })
                            .unwrap_or_default()
                    };
                    let source_keys =
                        key_fields(self.session.core.symbol(dep).origin.node().unwrap());
                    let mut relations = BTreeMap::new();
                    let mut unique_resources = HashSet::new();
                    if let Some(name) = alias {
                        relations.insert(name, (dep, bound));
                        if self.session.core.symbol(dep).kind() == Kind::Target
                            && !source_keys.is_empty()
                        {
                            unique_resources.insert(name);
                        }
                    }
                    for join in g.named(clauses, "join_clause") {
                        let proof = match self.join_row(id, env, join, &mut rows) {
                            Ok(proof) => proof,
                            Err((site, message)) => {
                                self.fail(id, site, "E_COLLECTION_JOIN", message);
                                return;
                            }
                        };
                        let (other, frame) = proof.relation;
                        relations.insert(proof.alias, proof.relation);
                        // A unique right lookup never duplicates a left row. The
                        // reverse requires coverage of the entire left key too.
                        if self.session.core.symbol(other).kind() == Kind::Target
                            && let Some(name) = alias
                            && !source_keys.is_empty()
                            && source_keys.iter().all(|field| {
                                proof.left_columns.contains(&(name, field.as_str()))
                            })
                        {
                            unique_resources.insert(proof.alias);
                        }
                        self.schedule_relation(other, frame, depth);
                        self.view_input(&origin, other, frame);
                        walk.calls
                            .views
                            .push((key(&origin), key(&self.selection(other, frame))));
                    }
                    if let Some(expr) = after_token(clauses, "where") {
                        self.predicate(id, expr, &rows);
                    }
                    let outputs = self.session.core.symbol(out).members().map_or(0, |scope| {
                        self.session
                            .core
                            .names(scope)
                            .iter()
                            .filter(|(_, c)| self.session.core.symbol(*c).kind() == Kind::Field)
                            .count()
                    });
                    for item in nodes(items) {
                        let parts = descendant_tokens(item)
                            .map(|t| t.text.as_str())
                            .collect::<Vec<_>>();
                        let [target, "=", value @ ..] = parts.as_slice() else {
                            self.fail(
                                id,
                                item,
                                "E_COLLECTION_PROJECTION",
                                "expected a named projection",
                            );
                            continue;
                        };
                        let Some(expected) = self.field_term(id, (out, out_env), target) else {
                            self.fail(id, item, "E_COLLECTION_PROJECTION", "unknown output field");
                            continue;
                        };
                        if projected.contains_key(target) {
                            self.fail(id, item, "E_COLLECTION_PROJECTION", "duplicate projection");
                            continue;
                        }
                        let mut origin = None;
                        let valid = match value {
                            [base, ".", field] if rows.contains_key(base) => {
                                origin = Some((*base, *field));
                                self.field_term(id, rows[base], field)
                                    .is_some_and(|actual| {
                                        self.session.store.equivalent(actual, expected)
                                    })
                            }
                            [base] if relations.contains_key(base) => {
                                let relation = relations[base];
                                if self.session.core.symbol(relation.0).kind() == Kind::Target {
                                    origin = Some((*base, ""));
                                    self.query_identity_target(expected)
                                        .and_then(|term| self.endpoint(term, out_env, true))
                                        == Some(relation)
                                } else {
                                    self.transparent_row(expected, out_env) == Some(rows[base])
                                }
                            }
                            ["[", .., "]"] => nodes(item).last().is_some_and(|rhs| {
                                g.is(self.default_atom(rhs), "list_literal")
                                    && self.default_value(rhs, scope, env, expected).is_some_and(
                                        |result| {
                                            result.is_ok_and(|term| {
                                                !self.session.store.contains_dependent(term)
                                            })
                                        },
                                    )
                            }),
                            _ => false,
                        };
                        projected.insert(*target, origin);
                        if !valid {
                            if let Some((site, message)) = nodes(item)
                                .last()
                                .and_then(|rhs| self.view_call_issue(id, rhs, Some(&rows)))
                            {
                                self.fail(id, site, "E_COLLECTION_CALL", &message);
                                continue;
                            }
                            self.fail(
                                id,
                                item,
                                "E_COLLECTION_PROJECTION_TYPE",
                                "incompatible projection type",
                            );
                        }
                    }
                    if projected.len() != outputs {
                        self.fail(
                            id,
                            items,
                            "E_COLLECTION_PROJECTION",
                            "incomplete projection",
                        );
                    }
                    let target_keys = key_fields(at);
                    let preserved = !source_keys.is_empty()
                        && target_keys.len() == source_keys.len()
                        && target_keys.iter().zip(&source_keys).all(|(to, from)| {
                            projected.get(to.as_str()).copied().flatten()
                                == alias.map(|name| (name, from.as_str()))
                        });
                    let identity = matches!(target_keys.as_slice(), [field]
                        if matches!(projected.get(field.as_str()), Some(Some((name, "")))
                            if unique_resources.contains(name)));
                    if !preserved && !identity {
                        self.fail(
                            id,
                            at,
                            "E_COLLECTION_KEY_PRESERVATION",
                            "view must preserve its input key",
                        );
                    }
                } else {
                    self.fail(
                        id,
                        clauses,
                        "E_NATIVE_REPORT_UNSUPPORTED",
                        "unsupported view shape",
                    );
                }
                walk.calls
                    .views
                    .push((key(&origin), key(&self.selection(dep, bound))));
            } else {
                self.fail(id, clauses, "E_TYPE", "expected a relation");
            }
            return;
        }
        let host_body = host_body(&self.session, id);
        if host_body.is_none()
            && !matches!(
                kind,
                Kind::Operation
                    | Kind::Predicate
                    | Kind::Record
                    | Kind::Field
                    | Kind::Intent
                    | Kind::Type
            )
        {
            return;
        }
        if kind != Kind::Predicate {
            walk.calls.roots.insert(key(&origin));
        }
        let params = self.parameters(id, env);
        if kind == Kind::Operation
            && let Some(body) = g.first(at, "operation_body")
            && let Some(result) = self.extra_effects(id, env, body, &params, walk)
        {
            if let Err(code) = result {
                self.fail(id, body, code, "invalid operation body");
            }
            return;
        }
        let mut todo: Vec<_> = match kind {
            Kind::Query | Kind::Derived => host_body.into_iter().collect(),
            Kind::Record => g
                .first(at, "record_extent")
                .and_then(|n| g.first(n, "record_body"))
                .into_iter()
                .flat_map(|b| g.named(b, "change_handler"))
                .collect(),
            Kind::Field if assignment.is_some() => vec![],
            Kind::Field => g
                .named(at, "field_modifier")
                .filter_map(|n| after_token(n, "default"))
                .filter(|n| {
                    if self.selected {
                        is_call(&self.session, n)
                    } else {
                        runtime_default(&self.session, scope, n)
                    }
                })
                .collect(),
            Kind::Type | Kind::Intent => after_token(at, "requires")
                .filter(|n| is_call(&self.session, n))
                .into_iter()
                .collect(),
            Kind::Predicate => after_token(at, "=").into_iter().collect(),
            _ => g.first(at, "operation_body").into_iter().collect(),
        };
        // Nested assignment calls must supply the enclosing parameter,
        // independently of the result type of the field itself.
        let mut nested = assignment.into_iter().collect::<Vec<_>>();
        let field_type = self.session.core.symbol(id).declaration().and_then(|d| d.declared_type);
        // A block ends when the work list returns to its previous length.
        // Sibling branches inherit outer bindings, never each other's locals.
        let mut created = Vec::new();
        let mut blocks = Vec::new();
        let mut in_effects = false;
        while let Some((node, required_input)) = todo.pop().map(|n| (n, None)).or_else(|| nested.pop()) {
            while let Some(&(end, count)) = blocks.last() {
                if todo.len() >= end {
                    break;
                }
                blocks.pop();
                created.truncate(count);
            }
            if kind == Kind::Operation && self.read_only_mutation(id, env, node, &params) {
                continue;
            }
            let mut path = vec![];
            let mut call = node;
            match g.rule(node) {
                "operation_body" | "result_block" | "effects_block" | "change_handler" => {
                    let start = todo.len();
                    if g.is(node, "effects_block") {
                        blocks.push((start, created.len()));
                    }
                    todo.extend(nodes(node).filter(|n| !g.is(n, "event_list")));
                    todo[start..].reverse();
                    continue;
                }
                "require_section" if kind == Kind::Operation => {
                    let Some(block) = g.first(node, "condition_block") else {
                        self.fail(id, node, "E_TYPE", "missing operation precondition");
                        continue;
                    };
                    for condition in nodes(block) {
                        self.operation_condition(
                            id, env, condition, &mut Operation { params: &params, depth, walk },
                        );
                    }
                    continue;
                }
                "operation_section" if !self.selected && kind == Kind::Operation
                    && first_text(node) == Some("returns") =>
                {
                    self.fail(id, node, "E_NATIVE_REPORT_UNSUPPORTED", "unchecked operation result");
                    continue;
                }
                "operation_section"
                    if matches!(
                        first_text(node),
                        Some("effects" | "returns" | "after_commit")
                    ) =>
                {
                    let start = todo.len();
                    in_effects = first_text(node) == Some("effects");
                    todo.extend(nodes(node));
                    todo[start..].reverse();
                    continue;
                }
                "if_effect" if kind == Kind::Operation => {
                    let mut parts = nodes(node);
                    if let Some(condition) = parts.next() {
                        self.operation_condition(
                            id, env, condition, &mut Operation { params: &params, depth, walk },
                        );
                    }
                    let start = todo.len();
                    todo.extend(parts);
                    todo[start..].reverse();
                    continue;
                }
                "set_effect" | "remove_effect"
                    if kind == Kind::Operation && crate::cst::has_token(node, "where") =>
                {
                    self.filtered_mutation(
                        id,
                        env,
                        node,
                        &mut Operation {
                            params: &params,
                            depth,
                            walk,
                        },
                    );
                    continue;
                }
                "set_effect" if kind == Kind::Operation => {
                    self.operation_set(
                        id,
                        env,
                        node,
                        &mut Operation {
                            params: &params,
                            depth,
                            walk,
                        },
                    );
                    continue;
                }
                "set_effect" if kind == Kind::Record => {
                    if let Some(((resource, bound), site)) = self.clock_update(id, env, node) {
                        self.schedule_relation(resource, bound, depth);
                        walk.reads.push(Access {
                            origin: origin.clone(),
                            target: key(&self.selection(resource, bound)),
                            position: references::access_position(site),
                        });
                    } else {
                        self.fail(
                            id,
                            node,
                            "E_NATIVE_REPORT_UNSUPPORTED",
                            "unsupported executable reference",
                        );
                    }
                    continue;
                }
                "new_effect" | "let_effect" => {
                    let (node, binding) = if g.is(node, "let_effect") {
                        let (Kind::Operation, true, Some(name), Some(new)) = (
                            kind,
                            in_effects,
                            g.first(node, "name"),
                            g.first(node, "new_effect"),
                        ) else {
                            self.fail(
                                id,
                                node,
                                "E_NATIVE_REPORT_UNSUPPORTED",
                                "expected a bound resource construction in effects",
                            );
                            continue;
                        };
                        let label = first_text(name).unwrap_or_default();
                        if params.iter().any(|(n, _)| n == label)
                            || self.inline_inputs.contains_key(&(id, env, label))
                            || created.iter().any(|&(n, _)| n == label)
                            || self.session.core.lookup(label, scope).is_some()
                        {
                            self.fail(id, name, "E_DUPLICATE", "duplicate operation binding");
                            continue;
                        }
                        (new, Some((name, label)))
                    } else {
                        (node, None)
                    };
                    let before = self.errors.as_slice().len();
                    if let Some((relation, bound)) = self.construct(
                        id,
                        env,
                        node,
                        &created,
                        &mut Operation {
                            params: &params,
                            depth,
                            walk,
                        },
                    ) {
                        if let Some((name, label)) = binding {
                            if self.session.core.symbol(relation).is_keyless_resource() {
                                self.fail(
                                    id,
                                    name,
                                    "E_TYPE",
                                    "keyless construction has no identity",
                                );
                                continue;
                            }
                            created.push((label, (relation, bound)));
                            if self.selected {
                                self.retained.references.insert(
                                    (id, env, std::ptr::from_ref(name) as usize),
                                    (relation, bound),
                                );
                            }
                        }
                        self.schedule_relation(relation, bound, depth);
                        walk.reads.push(Access {
                            origin: origin.clone(),
                            target: key(&self.selection(relation, bound)),
                            position: references::access_position(
                                g.first(node, "type_ref").unwrap_or(node),
                            ),
                        });
                    } else if binding.is_some() && self.errors.as_slice().len() == before {
                        self.fail(id, node, "E_TYPE", "expected a keyed resource construction");
                    }
                    continue;
                }
                "remove_effect" if kind == Kind::Record => {
                    if let Some(((resource, bound), site)) = self.event_remove(id, env, node) {
                        self.schedule_relation(resource, bound, depth);
                        walk.reads.push(Access {
                            origin: origin.clone(),
                            target: key(&self.selection(resource, bound)),
                            position: references::access_position(site),
                        });
                    } else {
                        self.fail(id, node, "E_TYPE", "expected a matching event identity");
                    }
                    continue;
                }
                "remove_effect" => {
                    let words: Vec<_> = descendant_tokens(node).skip(1).collect();
                    if let [name] = words.as_slice()
                        && let Some((_, ty)) = params.iter().find(|(n, _)| *n == name.text)
                        && let Some((relation, bound)) = self.removal_target(*ty, env)
                    {
                        self.schedule_relation(relation, bound, depth);
                        let target = key(&self.selection(relation, bound));
                        // A remove reads the identity parameter. Its relation was
                        // supplied at the parameter type, not at the effect.
                        if let Some(param) = g.first(at, "parameters").and_then(|params| {
                            g.named(params, "parameter")
                                .find(|p| first_text(p) == Some(name.text.as_str()))
                        }) && let Some(ty) = after_token(param, ":")
                            && let Ok(Some(path)) = spine(g, ty)
                            && path.name == Some("identity")
                            && let [Step::Bracket { arguments, .. }] = path.steps.as_slice()
                            && let [argument] = arguments.as_slice()
                        {
                            self.references.actuals.insert((
                                target.clone(),
                                self.session.core.note(id).file,
                                position(argument).0,
                                "argument identity.T0".into(),
                            ));
                        }
                        walk.reads.push(Access {
                            origin: origin.clone(),
                            target,
                            position: descendant_tokens(node)
                                .nth(1)
                                .map(|t| (t.span.start.line, t.span.start.column))
                                .unwrap_or_else(|| position(node)),
                        });
                    } else {
                        self.fail(id, node, "E_TYPE", "remove requires an identity parameter");
                    }
                    continue;
                }
                "enqueue_effect" | "expr_call" => {
                    if let Some(callee) = nodes(node).next() {
                        path.extend(
                            descendant_tokens(callee)
                                .filter(|v| v.text != ".")
                                .map(|v| v.text.as_str()),
                        );
                    }
                }
                _ => {
                    if let Ok(Some(sp)) = spine(g, node)
                        && let Some(name) = sp.name
                        && let Some(Step::Runtime { at }) = sp.steps.last()
                    {
                        call = at;
                        path.push(name);
                        for step in &sp.steps[..sp.steps.len() - 1] {
                            if let Step::Member { name, .. } = step {
                                path.push(name);
                            } else {
                                path.clear();
                                break;
                            }
                        }
                    }
                }
            }
            let Some((name, mut rest)) = path.split_first() else {
                self.fail(
                    id,
                    node,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "unsupported executable reference",
                );
                continue;
            };
            if kind == Kind::Predicate && params.iter().any(|(param, _)| param == name) {
                self.fail(id, node, "E_TYPE", "predicate parameter is not callable");
                continue;
            }
            let Some(mut target) = self.session.core.lookup(name, scope) else {
                self.fail(id, node, "E_NAME", "unknown executable reference");
                continue;
            };
            if kind == Kind::Operation
                && (params.iter().any(|(n, _)| n == name)
                    || self.inline_inputs.contains_key(&(id, env, name)))
            {
                self.fail(id, node, "E_TYPE", "parameter is not callable");
                continue;
            }
            let mut bound = env;
            if self.session.core.symbol(target).kind() == Kind::Instance {
                let instance = self.session.core.symbol(target);
                let site = g.first(instance.origin.node().unwrap(), "name").unwrap();
                if let Some(t) = self.checked_term(id, site, instance.scope, env)
                    && let Some((owner, frame)) = context(&mut self.session, t)
                    && let Some((member, tail)) = rest.split_first()
                {
                    let result = match self.session.executable_member(t, node, scope, env, member) {
                        Ok(term) => term,
                        Err(d) => {
                            self.record(id, d);
                            continue;
                        }
                    };
                    let Some((child, child_env)) = self.row(result, frame) else {
                        self.fail(id, node, "E_MEMBER", "expected callable member");
                        continue;
                    };
                    self.queue.push_back((owner, frame, depth + 1));
                    target = child;
                    bound = child_env;
                    rest = tail;
                } else {
                    self.fail(id, node, "E_MEMBER", "unknown component slot");
                    continue;
                }
            }
            let target_kind = self.session.core.symbol(target).kind();
            if kind == Kind::Field
                && target_kind == Kind::BuiltinFunction
                && *name == "transaction_time"
            {
                if !rest.is_empty() || nodes(call).next().is_some() {
                    self.fail(
                        id,
                        node,
                        "E_ARGUMENT_KIND",
                        "transaction_time takes no arguments",
                    );
                } else if let Some(required) =
                    required_input.or_else(|| field_type.and_then(|ty| self.checked_term(id, ty, scope, env)))
                {
                    self.clock_result(id, node, env, required);
                }
                continue;
            }
            // The signature method can have a different frame from its provider.
            let provider_env = bound;
            let (target_key, callable) = if target_kind == Kind::Predicate && rest.is_empty() {
                (key(&self.selection(target, bound)), target)
            } else if matches!(target_kind, Kind::Host | Kind::Task) && rest.len() <= 1 {
                let slots = self.host(target, bound, walk);
                let Some((_, k, member, frame)) = slots
                    .into_iter()
                    .find(|(method, _, _, _)| method == rest.first().unwrap_or(&""))
                else {
                    self.fail(id, node, "E_MEMBER", "unknown context method");
                    continue;
                };
                bound = frame;
                (k, member)
            } else {
                self.fail(id, node, "E_TYPE", "expected callable");
                continue;
            };
            if matches!(kind, Kind::Predicate | Kind::Intent | Kind::Type)
                && target_kind == Kind::Host
                && !self
                    .session
                    .core
                    .symbol(callable)
                    .origin
                    .node()
                    .is_some_and(|at| {
                        crate::cst::has_token(at, "function")
                            && !crate::cst::has_token(at, "throws")
                    })
            {
                self.fail(
                    id,
                    node,
                    "E_TYPE",
                    "expected a nonthrowing validation function",
                );
                continue;
            }
            let expected = self.parameters(callable, bound);
            if host_body.is_some()
                && self
                    .session
                    .core
                    .symbol(callable)
                    .origin
                    .node()
                    .and_then(|n| g.first(n, "parameters"))
                    .is_some_and(|ps| g.named(ps, "parameter").count() != expected.len())
            {
                // Failures resolving formal types already have diagnostics.
                continue;
            }
            if kind == Kind::Field
                && target_kind == Kind::Host
                && !self.selected
                // Assignment arguments can read an identically typed sibling.
                // Check those terms individually in the argument walk below.
                && assignment.is_none()
                && expected
                    .iter()
                    .any(|(_, t)| self.session.store.contains_dependent(*t))
            {
                let note = self.session.core.note(id);
                self.obligation(
                    id,
                    node,
                    "callback arguments",
                    None,
                    &json!({"file":note.file}),
                );
            }
            let args: Vec<_> = if g.is(node, "enqueue_effect") {
                g.first(node, "object_literal")
                    .into_iter()
                    .flat_map(|o| g.named(o, "binding"))
                    .collect()
            } else {
                g.named(call, "argument").collect()
            };
            if args.len() != expected.len() {
                self.fail(id, node, "E_ARGUMENT_KIND", "wrong argument count");
                continue;
            }
            if g.is(node, "enqueue_effect") != (target_kind == Kind::Task) {
                self.fail(id, node, "E_TYPE", "task slots require enqueue");
                continue;
            }
            if matches!(kind, Kind::Query | Kind::Derived) && host_body.is_some() {
                let method = self.session.core.symbol(callable);
                if !method
                    .origin
                    .node()
                    .is_some_and(|at| crate::cst::has_token(at, "function"))
                {
                    self.fail(id, node, "E_TYPE", "expected a host function");
                    continue;
                }
                let outer = method.scope;
                let Some(result_type) = method.declaration().and_then(|d| d.declared_type) else {
                    self.fail(id, node, "E_TYPE", "expected a host result");
                    continue;
                };
                let Some(actual) = self.checked_term(id, result_type, outer, bound) else {
                    continue;
                };
                if kind == Kind::Query && target_kind == Kind::Host {
                    // Selected traversal can visit the call before the read body.
                    self.start_read(id, env);
                    self.dependency(id, env, (target, provider_env), "provider");
                }
                if kind == Kind::Derived {
                    if let Some(ty) = after_token(at, ":")
                        && let Some(required) = self.checked_term(id, ty, scope, env)
                    {
                        if !self.selected
                            && (self.session.store.contains_dependent(required)
                                || self.session.store.contains_dependent(actual))
                        {
                            let note = self.session.core.note(id);
                            self.obligation(
                                id,
                                node,
                                "derived result",
                                None,
                                &json!({"file":note.file}),
                            );
                        } else if !self.session.store.equivalent(actual, required) {
                            self.fail(id, node, "E_TYPE", "incompatible derived host result");
                        }
                    }
                    self.retained
                        .runtime
                        .entry((id, env))
                        .or_default()
                        .derived_result = Some(actual);
                }
            } else if kind == Kind::Field && target_kind == Kind::Host {
                let method = self.session.core.symbol(callable);
                if !method
                    .origin
                    .node()
                    .is_some_and(|n| crate::cst::has_token(n, "function"))
                {
                    self.fail(id, node, "E_TYPE", "expected a host function");
                    continue;
                }
                let result = method.declaration().and_then(|d| d.declared_type);
                let outer = method.scope;
                let actual = result.and_then(|ty| self.checked_term(id, ty, outer, bound));
                let required =
                    required_input.or_else(|| field_type.and_then(|ty| self.checked_term(id, ty, scope, env)));
                let constraint = actual
                    .zip(required)
                    .map(|(a, b)| self.host_result_constraint(id, env, a, b));
                match (actual, constraint) {
                    (Some(a), Some(b)) if self.session.store.equivalent(a, b) => {}
                    // A pending optional has a fixed constructor. Its symbolic
                    // payload must be exactly this result in the same provider.
                    (Some(a), Some(b)) if !self.selected
                        && self.session.store.contains_dependent(b)
                        && let Some((family, args)) = self.builtin_application(b)
                        && Some(family) == self.session.core.intrinsic("optional")
                        && let Some(inner) = self.session.store.element(args, 0)
                        && self.session.store.unalias(inner) == self.session.store.unalias(a)
                        && self.proved_declaration_type(id, env, b) => {}
                    (Some(a), Some(b))
                        if !self.selected
                            && (self.session.store.contains_dependent(a)
                                || self.session.store.contains_dependent(b)) =>
                    {
                        let note = self.session.core.note(id);
                        self.obligation(
                            id,
                            node,
                            "field default",
                            None,
                            &json!({"file":note.file}),
                        );
                    }
                    _ => self.fail(id, node, "E_TYPE", "incompatible callback result"),
                }
            } else if matches!(kind, Kind::Field | Kind::Type | Kind::Intent | Kind::Predicate) {
                // A predicate returns the intrinsic Boolean. An external result
                // named Boolean may be an entirely different declaration.
                let result = self.session.core.symbol(callable);
                let result_scope = result.scope;
                let ty = if kind == Kind::Field {
                    required_input.or_else(|| field_type.and_then(|ty| self.checked_term(id, ty, scope, env)))
                } else if target_kind == Kind::Predicate {
                    None
                } else {
                    result.declaration().and_then(|d| d.declared_type)
                        .and_then(|ty| self.checked_term(id, ty, result_scope, bound))
                };
                let valid = (kind != Kind::Field && target_kind == Kind::Predicate)
                    || ty.is_some_and(|ty| {
                        let store = &self.session.store;
                        let mut t = store.unalias(ty);
                        while let Term::Declared { transparent: true, target, .. } = *store.term(t) {
                            t = store.unalias(target);
                        }
                        matches!(store.term(t), Term::Nominal { symbol, .. }
                            if Some(*symbol) == self.session.core.intrinsic("Boolean"))
                    });
                if !valid {
                    self.fail(id, node, "E_TYPE", "incompatible callback result");
                }
            }
            let mut assigned = HashSet::new();
            for (index, arg) in args.iter().enumerate() {
                let value = nodes(arg).last().unwrap_or(arg);
                let Some((param, ty)) =
                    (if g.is(node, "enqueue_effect") || crate::cst::has_token(arg, "=") {
                        expected
                            .iter()
                            .find(|(n, _)| Some(n.as_str()) == first_text(arg))
                    } else {
                        expected.get(index)
                    })
                else {
                    self.fail(id, arg, "E_NAME", "unknown argument");
                    continue;
                };
                if !assigned.insert(param) {
                    self.fail(id, arg, "E_DUPLICATE", "duplicate argument");
                    continue;
                }
                if kind == Kind::Operation {
                    if g.is(node, "enqueue_effect")
                        && g.first(arg, "binding_head")
                            .is_none_or(|h| descendant_tokens(h).count() != 2)
                    {
                        self.fail(id, arg, "E_MEMBER", "expected one payload field");
                        continue;
                    }
                    if self.operation_value(
                        id,
                        env,
                        value,
                        *ty,
                        &mut Operation {
                            params: &params,
                            depth,
                            walk,
                        },
                        "E_ARGUMENT_KIND",
                    ) {
                        continue;
                    }
                }
                let value = if kind == Kind::Field {
                    self.default_atom(value)
                } else {
                    value
                };
                let parts = descendant_tokens(value)
                    .map(|t| t.text.as_str())
                    .collect::<Vec<_>>();
                let local =
                    match parts.as_slice() {
                        [name] if params.iter().any(|(p, _)| p == name) => {
                            params.iter().find(|(p, _)| p == name).map(|(_, t)| *t)
                        }
                        [name]
                            if matches!(kind, Kind::Field | Kind::Type | Kind::Intent | Kind::Predicate)
                                && target_kind == Kind::Host
                                && let Some(input) = self.session.core.lookup(name, scope)
                                && let source = self.session.core.symbol(input)
                                && source.kind() == Kind::Host
                                && source.origin.node().is_some_and(|n| crate::cst::has_token(n, "context")) =>
                        {
                            // A context may supply typed data directly. A
                            // signature describes slots and is not a data value.
                            let Some(site) = source.declaration().and_then(|d| d.declared_type) else {
                                self.fail(id, arg, "E_TYPE", "expected a typed context input");
                                continue;
                            };
                            let Some(actual) = self.checked_term(id, site, source.scope, env) else {
                                continue;
                            };
                            if self.contains_signature(actual) {
                                self.fail(id, arg, "E_ARGUMENT_KIND", "expected a data context");
                                continue;
                            }
                            if !self.selected && (self.session.store.contains_dependent(actual)
                                || self.session.store.contains_dependent(*ty))
                            {
                                let note = self.session.core.note(id);
                                self.obligation(id, arg, "context argument", None, &json!({"file":note.file}));
                                continue;
                            }
                            if !matches!(
                                self.session.store.category(actual),
                                Some(Category::Record | Category::Type | Category::Intent)
                            ) {
                                self.fail(id, arg, "E_ARGUMENT_KIND", "expected a data context");
                                continue;
                            }
                            Some(actual)
                        }
                        [name]
                            if matches!(kind, Kind::Derived | Kind::Field)
                                && self.session.core.names(scope).get(name).is_some_and(
                                    |field| self.session.core.symbol(field).kind() == Kind::Field,
                                ) =>
                        {
                            let field = self.session.core.names(scope).get(name).unwrap();
                            let symbol = self.session.core.symbol(field);
                            let Some(site) = symbol.declaration().and_then(|d| d.declared_type)
                            else {
                                self.fail(id, arg, "E_TYPE", "missing argument field type");
                                continue;
                            };
                            self.checked_term(id, site, scope, env)
                        }
                        ["$"] if matches!(kind, Kind::Intent | Kind::Type) => self
                            .session
                            .core
                            .symbol(id)
                            .declaration()
                            .and_then(|d| d.declared_type)
                            .and_then(|ty| self.checked_term(id, ty, scope, env)),
                        ["row", ".", field] if kind == Kind::Record => {
                            let child = self
                                .session
                                .core
                                .symbol(id)
                                .members()
                                .and_then(|m| self.session.core.names(m).get(field));
                            if let Some(child) = child {
                                let f = self.session.core.symbol(child);
                                let scope = f.scope;
                                f.declaration()
                                    .and_then(|d| d.declared_type)
                                    .and_then(|ty| self.checked_term(id, ty, scope, env))
                            } else {
                                self.fail(id, arg, "E_MEMBER", "unknown callback field");
                                continue;
                            }
                        }
                        _ => None,
                    };
                if let Some(actual) = local {
                    if (host_body.is_some() || kind == Kind::Field && actual != *ty)
                        && !self.selected
                        && (self.session.store.contains_dependent(actual)
                            || self.session.store.contains_dependent(*ty))
                        && !(kind == Kind::Query && actual == *ty
                            && self.public_identity_member(actual, env).is_some())
                    {
                        let note = self.session.core.note(id);
                        self.obligation(id, arg, "host argument", None, &json!({"file":note.file}));
                    } else if actual != *ty
                        && !(matches!(kind, Kind::Intent | Kind::Type | Kind::Predicate)
                            && target_kind == Kind::Host
                            && self
                                .session
                                .core
                                .symbol(callable)
                                .origin
                                .node()
                                .is_some_and(|n| crate::cst::has_token(n, "pure"))
                            && self.outward_scalar(id, (actual, env), (*ty, bound)))
                        && !((host_body.is_some() || kind == Kind::Field)
                            && self.host_input_matches(id, env, actual, bound, *ty))
                    {
                        self.fail(id, arg, "E_ARGUMENT_KIND", "wrong argument type");
                    }
                } else if kind == Kind::Field {
                    let note = self.session.core.note(id);
                    nested.extend(self.field_policy(
                        id, env, depth, value, "callback argument", Some(*ty),
                        &mut json!({"file":note.file}),
                    ));
                } else if let Some(result) = self.default_value(value, scope, env, *ty) {
                    if let Err(d) = result {
                        self.record(id, d);
                    }
                }
            }
            self.retained.calls.insert(
                (id, env, std::ptr::from_ref(call) as usize),
                (callable, bound),
            );
            let site = references::access_position(node);
            walk.calls.edges.push(Access {
                origin: origin.clone(),
                target: target_key,
                position: site,
            });
        }
    }
}

impl<'a> Library<'a> {
    // Only refine a failed call at this use. Keep failures from resolving
    // a provider or other operands at their original locations.
    pub(in crate::resolved_graph::build::library) fn record_expression(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        scope: ScopeId,
        role: &str,
        d: Diagnostic,
    ) {
        let core = &self.session.core;
        let g = core.grammar();
        if matches!(role, "type" | "expression")
            && d.code == "E_SCHEDULER_UNSUPPORTED"
            && let Some(origin) = d.source_node
        {
            let mut todo = vec![site];
            while let Some(node) = todo.pop() {
                if std::ptr::from_ref(node) as usize != origin {
                    todo.extend(nodes(node));
                    continue;
                }
                let Some(path) = spine(g, node).ok().flatten() else { break };
                let Some(Step::Runtime { at }) = path.steps.last() else { break };
                if !crate::cst::has_token(at, "(") {
                    break;
                }
                if role == "type" && is_call(&self.session, site) {
                    self.fail(id, node, "E_CONSTRAINT_FORM", "a runtime call cannot be used as a type");
                    return;
                }
                if role == "expression"
                    && matches!(core.symbol(id).kind(), Kind::Intent | Kind::Type)
                    && core.lookup("value", scope).is_none()
                    && core.symbol(id).origin.node().and_then(|decl| after_token(decl, "requires"))
                        .is_some_and(|body| std::ptr::eq(body, site))
                {
                    for arg in g.named(at, "argument") {
                        let Some(rhs) = nodes(arg).last() else { continue };
                        if let Some(input) = spine(g, rhs).ok().flatten()
                            && input.name == Some("value")
                        {
                            self.fail(
                                id,
                                input.root,
                                "E_NAME",
                                "unresolved identifier value, use $ for the validation input",
                            );
                            return;
                        }
                    }
                }
                break;
            }
        }
        self.record(id, d);
    }
}

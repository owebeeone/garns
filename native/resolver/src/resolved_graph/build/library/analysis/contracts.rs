//! Declaration contracts. Keep every lookup in the owning declaration
//! frame. Evidence dependencies name the provider slot, not the shape.
use super::*;
use crate::declarations::{
    kinds::Modifier,
    references::{Step, spine},
};

pub(super) fn words(at: &Value) -> Vec<&str> {
    descendant_tokens(at).map(|t| t.text.as_str()).collect()
}
type Check<T> = Result<T, &'static str>;
const UNSUPPORTED: &str = "E_NATIVE_REPORT_UNSUPPORTED";

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library) fn header_target(
        &self,
        node: &'a Value,
        scope: ScopeId,
    ) -> Option<&'a Value> {
        let g = self.session.core.grammar();
        let path = spine(g, node).ok()??;
        let [Step::Runtime { at }] = path.steps.as_slice() else {
            return None;
        };
        if !matches!(path.name?, "context" | "row")
            || self.session.core.lookup(path.name?, scope)
                != self.session.core.intrinsic(path.name?)
            || first_text(at) != Some("(")
        {
            return None;
        }
        let arg = g.first(at, "argument")?;
        if nodes(at).count() != 1 || nodes(arg).count() != 1 {
            return None;
        }
        nodes(arg).next()
    }
    pub(super) fn declared_row(&mut self, id: SymbolId, env: EnvironmentId) -> Option<rows::Row> {
        let s = self.session.core.symbol(id);
        let (ty, scope) = match &s.entity {
            Entity::Formal(f) => (f.constraint?, f.constraint_scope),
            _ => (s.declaration()?.declared_type?, s.scope),
        };
        let t = self.checked_term(id, ty, scope, env)?;
        self.row(t, env)
    }
    pub(super) fn context_shape(&mut self, id: SymbolId, env: EnvironmentId) -> Option<rows::Row> {
        let s = self.session.core.symbol(id);
        let g = self.session.core.grammar();
        let result = match s.kind() {
            Kind::Context => (id, env),
            Kind::Host if crate::cst::has_token(s.origin.node()?, "context") => {
                self.declared_row(id, env)?
            }
            Kind::ContextAlias => {
                let path = g.first(s.origin.node()?, "path")?;
                let t = self.checked_term(id, path, s.scope, env)?;
                self.row(t, env)?
            }
            _ => return None,
        };
        (self.session.core.symbol(result.0).kind() == Kind::Context).then_some(result)
    }
    fn authority_root(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
    ) -> Check<Option<SymbolId>> {
        let s = self.session.core.symbol(id);
        let g = self.session.core.grammar();
        let at = self.default_atom(expr);
        if matches!(g.rule(at), "true" | "false") {
            return Ok(None);
        }
        let path = spine(g, at).ok().flatten().ok_or(UNSUPPORTED)?;
        let name = path.name.ok_or(UNSUPPORTED)?;
        // A policy argument shadows outer evidence even if that outer
        // context would have provided the requested field.
        if s.kind() == Kind::Policy
            && let Some(parameters) = s.origin.node().and_then(|n| g.first(n, "parameters"))
            && g.named(parameters, "parameter")
                .any(|p| first_text(p) == Some(name))
        {
            return Err("E_TYPE");
        }
        let root = self.session.core.lookup(name, s.scope).ok_or("E_NAME")?;
        let decl = self.session.core.symbol(root);
        let key = (id, env, std::ptr::from_ref(at) as usize);
        if self.selected {
            self.retained.references.insert(key, (root, env));
        }
        if path.steps.is_empty() && s.kind() == Kind::View && decl.kind() == Kind::Policy {
            let node = decl.origin.node().ok_or(UNSUPPORTED)?;
            if g.first(node, "parameters")
                .is_some_and(|ps| nodes(ps).next().is_some())
            {
                return Err("E_ARITY");
            }
            return self.authority_root(root, env, after_token(node, ":").ok_or(UNSUPPORTED)?);
        }
        let [Step::Member { name: field, .. }] = path.steps.as_slice() else {
            return Err(UNSUPPORTED);
        };
        let shape = self.context_shape(root, env).ok_or("E_TYPE")?;
        let t = self.field_term(id, shape, field).ok_or("E_MEMBER")?;
        if self.row(t, shape.1).map(|r| r.0) != self.session.core.intrinsic("Boolean") {
            return Err("E_TYPE");
        }
        if self.selected {
            let core = &self.session.core;
            let member = core.symbol(shape.0).members()
                .and_then(|m| core.names(m).get(field)).ok_or("E_MEMBER")?;
            self.retained.projections.insert(key, (member, false));
        }
        Ok(Some(root))
    }
    pub(in crate::resolved_graph::build::library) fn contract_body(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> bool {
        let g = self.session.core.grammar();
        let result: Check<()> = match self.session.core.symbol(id).kind() {
            Kind::Policy
                if nodes(at)
                    .all(|n| matches!(g.rule(n), "name" | "parameters" | "boolean_sequence")) =>
            {
                self.parameters(id, env);
                after_token(at, ":")
                    .ok_or(UNSUPPORTED)
                    .and_then(|e| self.authority_root(id, env, e).map(|_| ()))
            }
            Kind::Context => {
                return g.first(at, "record_body").is_some_and(|b| {
                    nodes(b).all(|n| {
                        // Selected context identities retain their relationship edge.
                        // Other modifiers still need publication support.
                        if self.selected {
                            (g.is(n, "relationship_decl")
                                && nodes(n).count() == 3
                                && g.first(n, "field_block")
                                    .is_some_and(|block| words(block) == ["{", "optional", "}"]))
                                || g.is(n, "field_decl")
                                    && nodes(n).count() == 2
                                    && crate::cst::child_tokens(n)
                                        .map(|t| t.text.as_str())
                                        .eq([":"])
                        } else {
                            matches!(g.rule(n), "field_decl" | "relationship_decl")
                        }
                    })
                }) && nodes(at).all(|n| matches!(g.rule(n), "name" | "record_body"));
            }
            Kind::ContextAlias => self.context_shape(id, env).ok_or("E_TYPE").map(|_| ()),
            Kind::Member
                if nodes(at)
                    .map(|n| g.rule(n))
                    .eq(["name", "boolean_sequence"]) =>
            {
                let member = self.session.core.symbol(id);
                let scope = member.scope;
                let term = member.declaration().and_then(|d| d.declared_type)
                    .and_then(|ty| self.checked_term(id, ty, scope, env));
                if let Some(t) = term
                    && let Some((owner, _)) = self.row(t, env)
                    && self.session.core.symbol(owner).kind() == Kind::Signature
                {
                    if self.selected {
                        self.retained.data_contexts.insert((id, env), t);
                    }
                    Ok(())
                } else {
                    Err("E_TYPE")
                }
            }
            Kind::Workflow => self.workflow(id, env, at),
            Kind::Coordination => self.coordination(id, env, at),
            Kind::Function => self.contextual_function(id, env, at),
            Kind::Catalogue => self.catalogue_row(id, env).map(|_| ()),
            _ => return false,
        };
        if let Err(code) = result {
            self.fail(id, at, code, "invalid declaration contract");
        }
        true
    }
    fn contextual_function(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> Check<()> {
        let g = self.session.core.grammar();
        if !nodes(at)
            .map(|n| g.rule(n))
            .eq(["name", "parameters", "boolean_sequence"])
        {
            return Err(UNSUPPORTED);
        }
        let params = g.first(at, "parameters").ok_or(UNSUPPORTED)?;
        let param = g.first(params, "parameter").ok_or(UNSUPPORTED)?;
        if nodes(params).count() != 1 || nodes(param).count() != 2 {
            return Err(UNSUPPORTED);
        }
        let record = self.default_atom(after_token(param, ":").ok_or(UNSUPPORTED)?);
        if !g.is(record, "structural_type") {
            return Err(UNSUPPORTED);
        }
        let path = words(after_token(at, "=").ok_or(UNSUPPORTED)?);
        let [root, ".", field] = path.as_slice() else {
            return Err(UNSUPPORTED);
        };
        if Some(*root) != first_text(param) {
            return Err("E_NAME");
        }
        let mut seen = HashSet::new();
        for f in nodes(record) {
            if !g.is(f, "field_decl")
                || nodes(f).count() != 2
                || !crate::cst::child_tokens(f)
                    .map(|t| t.text.as_str())
                    .eq([":"])
            {
                return Err(UNSUPPORTED);
            }
            if !seen.insert(first_text(f).ok_or("E_NAME")?) {
                return Err("E_DUPLICATE");
            }
            self.checked_term(
                id,
                after_token(f, ":").ok_or(UNSUPPORTED)?,
                self.session.core.symbol(id).scope,
                env,
            )
            .ok_or("E_TYPE")?;
        }
        if !seen.contains(field) {
            return Err("E_MEMBER");
        }
        if self.selected {
            self.parameters(id, env);
        }
        Ok(())
    }
    pub(super) fn catalogue_row(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
    ) -> Check<(rows::Row, TermId)> {
        let core = &self.session.core;
        let s = core.symbol(id);
        let at = s.origin.node().ok_or(UNSUPPORTED)?;
        let ScopeRole::Owned(owner) = core.scope(s.scope).role else {
            return Err(UNSUPPORTED);
        };
        if s.kind() != Kind::Catalogue || core.symbol(owner).kind() != Kind::Target {
            return Err("E_TYPE");
        }
        let row = self.resource_record((owner, env)).ok_or("E_TYPE")?;
        let mut keys = HashSet::new();
        let mut field = None;
        for prop in nodes(at).skip(1) {
            if !keys.insert(first_text(prop)) {
                return Err("E_DUPLICATE");
            }
            match words(prop).as_slice() {
                ["domain", "(", name, ")"] => {
                    field = Some(self.field_term(id, row, name).ok_or("E_MEMBER")?)
                }
                ["value", "row"] | ["membership", "all"] | ["cardinality", "partial_function"] => {}
                _ => return Err(UNSUPPORTED),
            }
        }
        if keys.len() != 4 {
            return Err(UNSUPPORTED);
        }
        Ok((row, field.ok_or(UNSUPPORTED)?))
    }

    pub(in crate::resolved_graph::build::library) fn dependencies(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        source: &'a Value,
    ) -> Check<()> {
        let s = self.session.core.symbol(id);
        let scope = s.scope;
        let g = self.session.core.grammar();
        let view = s.kind() == Kind::View;
        let mut required = HashSet::new();
        if view {
            if !crate::cst::has_token(at, "contextual") {
                return Err("E_VIEW_CONTEXT");
            }
            if nodes(at).any(|n| {
                !matches!(
                    g.rule(n),
                    "name"
                        | "type_ref"
                        | "collection_key"
                        | "depends_clause"
                        | "authority_section"
                        | "query_block"
                )
            }) {
                return Err(UNSUPPORTED);
            }
            let clause = g
                .first(
                    g.first(at, "query_block").ok_or(UNSUPPORTED)?,
                    "query_clauses",
                )
                .ok_or(UNSUPPORTED)?;
            if g.first(clause, "join_clause").is_some() {
                return Err(UNSUPPORTED);
            }
            for a in g.named(at, "authority_section") {
                let conditions = g.first(a, "condition_block").ok_or(UNSUPPORTED)?;
                for expr in nodes(conditions) {
                    if let Some(root) = self.authority_root(id, env, expr)? {
                        required.insert((root, env));
                    }
                }
            }
        }
        let t = self
            .checked_term(id, source, scope, env)
            .ok_or("E_DEPENDS_ROOT")?;
        let target = self.row(t, env).ok_or("E_DEPENDS_ROOT")?;
        if !matches!(
            self.session.core.symbol(target.0).kind(),
            Kind::Source | Kind::View | Kind::Target
        ) {
            return Err("E_DEPENDS_ROOT");
        }
        required.insert(target);
        for clause in g.named(at, "depends_clause") {
            for path in g.named(clause, "path") {
                if !plain_path(g, path) {
                    return Err("E_DEPENDS_ROOT");
                }
                let t = self
                    .checked_term(id, path, scope, env)
                    .ok_or("E_DEPENDS_ROOT")?;
                let root = self.row(t, env).ok_or("E_DEPENDS_ROOT")?;
                if !matches!(
                    self.session.core.symbol(root.0).kind(),
                    Kind::Source | Kind::View | Kind::Target
                ) && self.context_shape(root.0, root.1).is_none()
                {
                    return Err("E_DEPENDS_ROOT");
                }
                if self.selected {
                    self.retained.references.insert((id, env, std::ptr::from_ref(path) as usize), root);
                }
                required.remove(&root);
            }
        }
        if !required.is_empty() {
            return Err("E_DEPENDS_MISSING");
        }
        Ok(())
    }

    pub(in crate::resolved_graph::build::library) fn adoption(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> Check<()> {
        if self.selected
            || self
                .session
                .core
                .grammar()
                .named(at, "adopt_property")
                .count()
                != 2
        {
            return Err(UNSUPPORTED);
        }
        let g = self.session.core.grammar();
        let scope = self.session.core.symbol(id).members().ok_or(UNSUPPORTED)?;
        let target = g
            .first(at, "name")
            .and_then(first_text)
            .ok_or(UNSUPPORTED)?;
        let resource = self.session.core.lookup(target, scope).ok_or("E_NAME")?;
        if self.session.core.symbol(resource).kind() != Kind::Target {
            return Err("E_TYPE");
        }
        let site = g.first(at, "type_ref").ok_or(UNSUPPORTED)?;
        let path = spine(g, site).ok().flatten().ok_or(UNSUPPORTED)?;
        let Some(Step::Bracket { arguments, .. }) = path.steps.last() else {
            return Err(UNSUPPORTED);
        };
        if arguments.len() != 1 || words(arguments[0]) != [target] {
            return Err("E_CONSTRAINT");
        }
        let t = self.checked_term(id, site, scope, env).ok_or("E_TYPE")?;
        let (profile, frame) = self.row(t, env).ok_or("E_TYPE")?;
        let p = self.session.core.symbol(profile);
        if p.kind() != Kind::Profile {
            return Err("E_TYPE");
        }
        let parent = p.scope;
        let mut props = g.named(at, "adopt_property");
        let binding = props.next().ok_or(UNSUPPORTED)?;
        if words(props.next().ok_or(UNSUPPORTED)?) != ["export", "none"] || props.next().is_some() {
            return Err(UNSUPPORTED);
        }
        let parts = words(binding);
        let ["context", slot, "=", provider] = parts.as_slice() else {
            return Err(UNSUPPORTED);
        };
        let expected = self.session.core.names(parent).get(slot).ok_or("E_NAME")?;
        let chosen = self.session.core.lookup(provider, scope).ok_or("E_NAME")?;
        let alias = self.session.core.lookup(slot, scope).ok_or("E_NAME")?;
        let shape = self.context_shape(expected, frame).ok_or("E_TYPE")?;
        let actual = self.context_shape(chosen, env).ok_or("E_TYPE")?;
        if !self
            .session
            .core
            .symbol(actual.0)
            .declaration()
            .is_some_and(|d| d.modifiers.contains(Modifier::Extern))
        {
            return Err("E_CONTEXT_TRUST");
        }
        if Some(actual) != self.context_shape(alias, env) {
            return Err("E_CONTEXT_IDENTITY");
        }
        let members = self
            .session
            .core
            .symbol(shape.0)
            .members()
            .ok_or(UNSUPPORTED)?;
        let names = self
            .session
            .core
            .names(members)
            .iter()
            .map(|(n, _)| n.to_owned())
            .collect::<Vec<_>>();
        for name in names {
            let a = self.field_term(id, actual, &name).ok_or("E_MEMBER")?;
            let b = self.field_term(id, shape, &name).ok_or("E_MEMBER")?;
            if !self.session.store.equivalent(a, b) {
                return Err("E_CONSTRAINT");
            }
        }
        Ok(())
    }
}

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library) fn check_collection_data(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) {
        let s = self.session.core.symbol(id);
        let Some(ty) = s.declaration().and_then(|d| d.declared_type) else {
            return;
        };
        let Ok(t) = self.session.resolve_scheduled(ty, s.scope, env) else {
            return;
        };
        let payload = self.payload(t, env);
        if payload.host {
            self.fail(
                id,
                at,
                "E_COLLECTION_DATA",
                "collection rows cannot contain host evidence",
            );
        }
        if payload.refined {
            self.fail(
                id,
                at,
                "E_COLLECTION_CONTRACT",
                "collection graphs cannot preserve primitive bounds, format limits or subsets",
            );
        }
    }

    pub(super) fn host_evidence(&mut self, t: TermId, env: EnvironmentId) -> bool {
        self.payload(t, env).host
    }

    // Inspect payloads recursively, stopping at identity references.
    fn payload(&mut self, t: TermId, env: EnvironmentId) -> Payload {
        let mut result = Payload::default();
        let g = self.session.core.grammar();
        let mut todo = vec![(t, env)];
        let mut seen = HashSet::new();
        while let Some((term, frame)) = todo.pop() {
            let term = self.session.store.unalias(term);
            if !seen.insert((term, frame)) {
                continue;
            }
            if let Term::Declared { target, .. } = *self.session.store.term(term) {
                todo.push((target, frame));
                continue;
            }
            // A union's constructor has one variadic pack of arms. Packs
            // can themselves be nested inside other constructor arguments.
            if let Term::Pack(pack) = *self.session.store.term(term) {
                todo.extend(self.session.store.elements(pack).map(|t| (t, frame)));
                continue;
            }
            if let Some((family, args)) = self.builtin_application(term) {
                if Some(family) != self.session.core.intrinsic("identity") {
                    todo.extend(self.session.store.elements(args).map(|t| (t, frame)));
                }
                continue;
            }
            let Some((id, bound)) = self.row(term, frame) else {
                continue;
            };
            let s = self.session.core.symbol(id);
            match s.kind() {
                Kind::Context | Kind::ContextAlias => result.host = true,
                Kind::Signature
                    if s.declaration()
                        .is_some_and(|d| d.modifiers.contains(Modifier::Extern)) =>
                {
                    result.host = true;
                }
                Kind::Primitive | Kind::Format | Kind::Intent => {
                    if let Some(site) = s.origin.node() {
                        result.refined |= crate::cst::has_token(site, "subset")
                            || nodes(site).any(|n| {
                                matches!(g.rule(n), "primitive_property" | "format_property")
                                    && matches!(
                                        first_text(n),
                                        Some(
                                            "minimum"
                                                | "maximum"
                                                | "max_bytes"
                                                | "max_depth"
                                                | "max_number_digits"
                                                | "max_abs_exponent"
                                        )
                                    )
                            });
                    }
                    if let Some(ty) = s.declaration().and_then(|d| d.declared_type)
                        && let Ok(base) = self.session.resolve_scheduled(
                            ty,
                            s.members().unwrap_or(s.scope),
                            bound,
                        )
                    {
                        todo.push((base, bound));
                    }
                }
                Kind::Record | Kind::ValueType | Kind::Trait => {
                    let members = s.members();
                    let scope = members.unwrap_or(s.scope);
                    if let Some(site) = s.origin.node() {
                        let extent = g.first(site, "record_extent").unwrap_or(site);
                        let body = g.first(extent, "conformed_record_extent").unwrap_or(extent);
                        let inherited = g
                            .first(body, "record_body")
                            .into_iter()
                            .flat_map(nodes)
                            .map(|item| g.first(item, "conformance").unwrap_or(item))
                            .filter(|item| g.is(item, "conformance"))
                            .filter_map(|item| g.first(item, "type_ref"));
                        for ty in g.first(extent, "type_ref").into_iter().chain(inherited) {
                            if let Ok(parent) = self.session.resolve_scheduled(ty, scope, bound)
                                && self.row(parent, bound).is_some_and(|(base, _)| {
                                    self.session.core.symbol(base).kind() == Kind::Trait
                                })
                            {
                                todo.push((parent, bound));
                            }
                        }
                    }
                    if let Some(scope) = members {
                        for child in self
                            .session
                            .core
                            .names(scope)
                            .iter()
                            .map(|(_, child)| child)
                            .collect::<Vec<_>>()
                        {
                            let field = self.session.core.symbol(child);
                            if field.kind() == Kind::Field
                                && let Some(ty) = field.declaration().and_then(|d| d.declared_type)
                                && let Ok(t) =
                                    self.session.resolve_scheduled(ty, field.scope, bound)
                            {
                                todo.push((t, bound));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        result
    }
}

#[derive(Default)]
struct Payload {
    host: bool,
    refined: bool,
}

// Resolve both parameter lists at their own declaration scopes with the
// actual base bindings. Name shadowing must not change the base contract.
impl<'a> Library<'a> {
    // A dependent application does not select a body. For a fixed
    // type-only base its admitted arguments can still substitute into
    // the declared parameter types. Keep this frame local to comparison.
    pub(in crate::resolved_graph::build::library) fn override_base(
        &mut self,
        t: TermId,
    ) -> Option<rows::Row> {
        use crate::declarations::{kinds::ParameterKind, model::FormalRole};
        use crate::templates::Segment;
        let t = self.session.store.unalias(t);
        if let Some(pair) = crate::application::context(&mut self.session, t) {
            return Some(pair);
        }
        let store = &self.session.store;
        let Term::PendingApplication {
            family,
            ref segments,
        } = *store.term(t)
        else {
            return None;
        };
        let [Segment::Known(pack)] = segments.as_slice() else {
            return None;
        };
        let Term::Family {
            symbol,
            environment,
            ..
        } = *store.term(family)
        else {
            return None;
        };
        let base = self.session.core.symbol(symbol);
        if base.kind() != Kind::Module
            || base.declaration()?.declaration_only
            || !nominal_base(&self.session, symbol)
            || pending_input(&self.session, t)
            || store.len(*pack) != base.formals.len()
            || !base.formals.iter().all(|&f| {
                matches!(&self.session.core.symbol(f).entity, Entity::Formal(param)
                    if param.role == FormalRole::Tagged(ParameterKind::Type)
                        && param.constraint.is_none())
            })
            || !store
                .elements(*pack)
                .any(|arg| store.contains_dependent(arg))
        {
            return None;
        }
        let bindings = base
            .formals
            .iter()
            .copied()
            .zip(store.elements(*pack))
            .collect();
        Some((
            symbol,
            self.session
                .store
                .owned_environment(environment, symbol, bindings),
        ))
    }

    // A symbolic or named intermediate base may not have been visited in
    // the inherited frame. Resolve its header under that substitution.
    fn override_parents(
        &mut self,
        base: SymbolId,
        bound: EnvironmentId,
        collection: bool,
        include_labels: bool,
    ) -> Option<Vec<rows::Row>> {
        let store = &self.session.store;
        if !collection
            && !store
                .bindings(bound)
                .iter()
                .any(|&(_, term)| store.contains_dependent(term))
        {
            return None;
        }
        let owner = self.session.core.symbol(base);
        let at = owner.origin.node()?;
        let scope = owner.members()?;
        let g = self.session.core.grammar();
        let mut parents = vec![];
        for clause in g.named(at, "base_spec") {
            // The engine allocates a named provider beneath the derived
            // instance. Use that exact component, as inherited lookup does.
            let selected = self.session.store.environment_instance(bound).is_some();
            if collection
                && (include_labels || selected)
                && let Some(name) = g.first(clause, "name")
            {
                let component = self.session.resolve_scheduled(name, scope, bound).ok()?;
                parents.push(context(&mut self.session, component)?);
                // In a declaration frame the first written label may belong
                // to any ancestor. Keep following the lexical edge until then.
                // Once selected, all deeper edges use that same instance's
                // providers, whether or not their labels were written.
                if selected {
                    continue;
                }
            }
            let site = g.first(clause, "type_ref")?;
            let t = self.session.resolve_scheduled(site, scope, bound).ok()?;
            let (parent, mut frame) = self.override_base(t)?;
            if collection {
                let t = self.session.store.unalias(t);
                if let Some(instance) = self.session.store.environment_instance(bound) {
                    frame = self.inherited_environment(t, parent, frame, instance);
                } else if matches!(
                    self.session.store.term(t),
                    Term::Nominal { .. } | Term::Bound { .. }
                ) {
                    // Member lookup enters the module's own lexical frame
                    // even for a declaration without a selected instance.
                    frame = self.session.store.owned_environment(frame, parent, vec![]);
                }
            }
            parents.push((parent, frame));
        }
        Some(parents)
    }

    pub(in crate::resolved_graph::build::library) fn override_contract(
        &mut self,
        owner: SymbolId,
        child: SymbolId,
    ) -> Result<(), &'static str> {
        use crate::declarations::kinds::Visibility;
        let name = self.session.core.symbol(child).name.clone();
        let collection = matches!(
            self.session.core.symbol(child).kind(),
            Kind::Source | Kind::View
        );
        let roots = if collection {
            let frames = self
                .seen
                .iter()
                .filter_map(|&(declaration, frame)| (declaration == owner).then_some(frame))
                .collect::<Vec<_>>();
            if self.selected && frames.is_empty() {
                return Ok(());
            }
            let mut roots = vec![];
            for frame in frames {
                let bases = self
                    .override_parents(owner, frame, true, false)
                    .ok_or("E_OVERRIDE_CONTRACT")?;
                roots.push((frame, bases));
            }
            roots
        } else {
            self.override_bases
                .iter()
                .filter_map(|(&(declaration, frame), parents)| {
                    (declaration == owner).then(|| (frame, parents.clone()))
                })
                .collect::<Vec<_>>()
        };
        let missing = if collection {
            "E_OVERRIDE_MISSING"
        } else {
            "E_OVERRIDE_CONTRACT"
        };
        let mut pairs = Vec::new();
        for (frame, mut work) in roots {
            let before = pairs.len();
            let mut seen = HashSet::new();
            while let Some((base, bound)) = work.pop() {
                if !seen.insert((base, bound)) {
                    continue;
                }
                let core = &self.session.core;
                if let Some(parent) = core
                    .symbol(base)
                    .members()
                    .and_then(|scope| core.names(scope).get(&name))
                    && core.symbol(parent).visibility != Visibility::Private
                {
                    if collection && pairs.len() != before {
                        return Err("E_AMBIGUOUS");
                    }
                    pairs.push((frame, parent, bound));
                    if collection {
                        // This branch stops at its nearest declaration, while
                        // other branches can still introduce a distinct origin.
                        continue;
                    }
                    break;
                }
                if !collection && let Some(more) = self.override_bases.get(&(base, bound)) {
                    work.extend(more);
                } else if seen.len() < self.limit
                    && let Some(more) = self.override_parents(base, bound, collection, false)
                {
                    work.extend(more);
                }
            }
            if pairs.len() == before {
                return Err(missing);
            }
        }
        if pairs.is_empty() {
            return Err(missing);
        }
        for (frame, parent, bound) in pairs {
            if collection {
                let core = &self.session.core;
                let inherited = core.symbol(parent);
                let decl = inherited.declaration().ok_or(missing)?;
                if !decl.modifiers.contains(Modifier::Replaceable)
                    || decl.modifiers.contains(Modifier::Final)
                {
                    return Err("E_OVERRIDE_FORBIDDEN");
                }
                if decl.kind != core.symbol(child).kind() {
                    return Err("E_OVERRIDE_KIND");
                }
                let at = core.symbol(child).origin.node().ok_or(missing)?;
                let base = inherited.origin.node().ok_or(missing)?;
                let key = |node| core.grammar().first(node, "collection_key").map(words);
                if key(at) != key(base)
                    || (crate::cst::has_token(at, "contextual")
                        && !crate::cst::has_token(base, "contextual"))
                {
                    return Err("E_OVERRIDE_CONTRACT");
                }
            }
            // Open collection rows are checked again under each creation.
            if collection && (!self.concrete(child, frame) || !self.concrete(parent, bound)) {
                continue;
            }
            let Some(actual) = self.parameter_contract(child, frame) else {
                return Err("E_OVERRIDE_CONTRACT");
            };
            let Some(required) = self.parameter_contract(parent, bound) else {
                return Err("E_OVERRIDE_CONTRACT");
            };
            let mut required = vec![required];
            // Without a derived instance, unqualified lookup enters a lexical
            // frame but a written base label selects a component. The traversal
            // above has already proved one bound origin. Admit only that same
            // declaration reached via its named inheritance edges.
            if collection
                && self.session.store.environment_instance(frame).is_none()
                && actual
                    .iter()
                    .zip(&required[0])
                    .any(|((_, a), (_, b))| !self.session.store.equivalent(*a, *b))
            {
                // Visit each declaration or selected frame once. The depth
                // bound applies to an inheritance path, not to sibling frames.
                let mut work = self
                    .override_parents(owner, frame, true, true)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|row| (row, 1))
                    .collect::<VecDeque<_>>();
                let mut seen = HashSet::new();
                while let Some(((base, env), depth)) = work.pop_front() {
                    if !seen.insert((base, env)) {
                        continue;
                    }
                    let core = &self.session.core;
                    if let Some(candidate) = core
                        .symbol(base)
                        .members()
                        .and_then(|scope| core.names(scope).get(&name))
                        && core.symbol(candidate).visibility != Visibility::Private
                    {
                        if candidate == parent
                            && let Some(key) = self.parameter_contract(parent, env)
                        {
                            required.push(key);
                        }
                        continue;
                    }
                    if depth < self.limit
                        && let Some(more) = self.override_parents(base, env, true, true)
                    {
                        work.extend(more.into_iter().map(|row| (row, depth + 1)));
                    }
                }
            }
            if actual.len() != required[0].len()
                || actual.iter().enumerate().any(|(i, (a, left))| {
                    !required.iter().any(|key| {
                        key.get(i).is_some_and(|(b, right)| {
                            a == b && self.session.store.equivalent(*left, *right)
                        })
                    })
                })
            {
                return Err("E_OVERRIDE_CONTRACT");
            }
        }
        Ok(())
    }

    fn parameter_contract(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
    ) -> Option<Vec<(Vec<&'a str>, TermId)>> {
        let s = self.session.core.symbol(id);
        let scope = s.scope;
        let g = self.session.core.grammar();
        let mut result = Vec::new();
        // The key is an ordered list of paths. Resolve each terminal field
        // under its own row's bindings, starting in this declaration's frame.
        if matches!(s.kind(), Kind::Source | Kind::View) {
            let ty = s.declaration()?.declared_type?;
            let key = g.first(s.origin.node()?, "collection_key")?;
            let row = self.session.resolve_scheduled(ty, scope, env).ok()?;
            for path in nodes(g.first(key, "path_list")?) {
                let mut term = row;
                let mut frame = env;
                let mut signature = vec![];
                for token in descendant_tokens(path).filter(|t| t.text != ".") {
                    let (owner, bound) = self.row(term, frame)?;
                    let members = self.session.core.symbol(owner).members()?;
                    let field = self.session.core.names(members).get(&token.text)?;
                    let symbol = self.session.core.symbol(field);
                    let ty = symbol.declaration()?.declared_type?;
                    term = self
                        .session
                        .resolve_scheduled(ty, symbol.scope, bound)
                        .ok()?;
                    frame = bound;
                    signature.push(token.text.as_str());
                }
                result.push((signature, term));
            }
            return Some(result);
        }
        if let Some(params) = g.first(s.origin.node()?, "parameters") {
            for param in g.named(params, "parameter") {
                let ty = after_token(param, ":")?;
                let term = self.session.resolve_scheduled(ty, scope, env).ok()?;
                // Only the type expression is transparent. Retain the
                // parameter name, modifiers, bounds and default expression.
                let signature = crate::cst::children(param)
                    .iter()
                    .filter(|part| !std::ptr::eq(*part, ty))
                    .flat_map(descendant_tokens)
                    .map(|token| token.text.as_str())
                    .collect();
                result.push((signature, term));
            }
        }
        Some(result)
    }
}

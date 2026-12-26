//! Select arena identities before filling their edges. Only the checked
//! component walk owns these declarations, never an output consumer.
use super::*;
use crate::cst::{after_token, first_text};
mod field_types;
mod evidence;

impl<'a> Builder<'_, 'a> {
    pub(super) fn allocate_owned(&mut self, symbol: SymbolId, owner: usize) -> usize {
        if let Some(&node) = self.owned.get(&(symbol, owner)) {
            return node;
        }
        let view = match self.session.core.symbol(symbol).kind() {
            Kind::Context | Kind::Primitive | Kind::Trait | Kind::Signature | Kind::Format | Kind::Enum | Kind::Type | Kind::Intent | Kind::ValueType => View::Type { fields: vec![] },
            _ => View::Base,
        };
        let node = self.append(symbol, view);
        let mut path = self.nodes[owner].path.clone();
        if self.nodes[owner].context.role != "definition" {
            path.pop();
        }
        path.push(self.nodes[node].name.clone());
        self.nodes[node].path = path;
        self.nodes[node].context = Context {
            role: "owned_member",
            identity_owner: Some(owner),
            definition: self.header(symbol),
            ..Context::default()
        };
        self.owned.insert((symbol, owner), node);
        let decl = self.session.core.symbol(symbol);
        if decl.kind() == Kind::Enum && let Some(scope) = decl.members() {
            let members: Vec<_> = self.session.core.names(scope).iter().map(|(_, id)| id).collect();
            for member in members {
                let variant = self.append(member, View::Base);
                let mut path = self.nodes[node].path.clone();
                path.push(self.nodes[variant].name.clone());
                self.nodes[variant].path = path;
                self.nodes[variant].context = Context {
                    role: "owned_member",
                    identity_owner: Some(node),
                    definition: self.header(member),
                    ..Context::default()
                };
                self.owned.insert((member, node), variant);
                self.nodes[node].facts.variants.push(variant);
            }
        }
        node
    }
    // Static module members have a lexical definition, but no created
    // component. Keep their identity independent of the first reader.
    pub(super) fn static_type(&mut self, symbol: SymbolId, env: EnvironmentId) -> Result<usize, Error> {
        let decl = self.session.core.symbol(symbol);
        let crate::declarations::model::ScopeRole::Owned(module) = self.session.core.scope(decl.scope).role else {
            return Err(self.unsupported(symbol, "expected a static module member"));
        };
        let parent = self.session.core.symbol(module);
        if parent.kind() != Kind::Module || !parent.formals.is_empty()
            || !decl.formals.is_empty() || self.session.store.environment_instance(env).is_some()
        {
            return Err(self.unsupported(symbol, "expected an unparameterized static module"));
        }
        let owner = self.definition(module);
        let node = self.allocate_owned(symbol, owner);
        if self.nodes[node].kind == Kind::Intent && !self.completed.contains(&node) {
            // Allocate the signature closure before populating any cyclic edges.
            let mut work = vec![symbol];
            let mut queue = vec![];
            let mut seen = std::collections::BTreeSet::new();
            while let Some(left) = work.pop() {
                if !seen.insert(left) { continue; }
                queue.push((left, self.allocate_owned(left, owner)));
                for &(a, _, right, result) in &self.session.core.operators {
                    if a == left { work.extend([right, result]); }
                }
            }
            for (id, target) in queue {
                self.populate(id, env, owner, target)?;
            }
        }
        Ok(node)
    }

    fn checked_type(&mut self, symbol: SymbolId, env: EnvironmentId, owner: usize) -> Result<usize, Error> {
        if let Some(instance) = self.session.store.environment_instance(env) {
            let provider = self.component_node(instance)?;
            return self.owned.get(&(symbol, provider)).copied()
                .ok_or_else(|| self.unsupported(symbol, "missing checked type owner"));
        }
        if let Some(&node) = self.owned.get(&(symbol, owner)) {
            return Ok(node);
        }
        self.static_type(symbol, env)
    }

    pub(super) fn applied_builtin(&mut self, name: &str, arg: usize) -> Result<usize, Error> {
        if name == "identity" && self.nodes[arg].view.is_keyless() {
            return Err(error(
                "E_GRAPH_UNSUPPORTED",
                "keyless resource has no row identity",
                self.nodes[arg].origin.clone(),
            ));
        }
        let symbol = self
            .session
            .core
            .intrinsic(name)
            .ok_or_else(|| error("E_INTERNAL", "missing projection type", None))?;
        if let Some(&ty) = self.unary_types.get(&(symbol, arg)) {
            return Ok(ty);
        }
        let ty = self.append(symbol, View::Type { fields: vec![] });
        self.nodes[ty].context.role = "application";
        self.nodes[ty]
            .context
            .arguments
            .push(Target::Declaration(arg));
        self.unary_types.insert((symbol, arg), ty);
        Ok(ty)
    }

    fn builtin(&mut self, symbol: SymbolId) -> usize {
        if let Some(&node) = self.identities.get(&symbol) {
            return node;
        }
        let view = if self.session.core.symbol(symbol).kind() == Kind::BuiltinType {
            View::Type { fields: vec![] }
        } else {
            View::Base
        };
        self.insert(symbol, view)
    }
    fn constant_node(&mut self, value: Constant) -> usize {
        if let Some(&n) = self.value_ids.get(&value) {
            return n;
        }
        let n = self.values.len();
        self.values.push(value.clone());
        self.value_ids.insert(value, n);
        n
    }
    pub(super) fn selected_target(
        &mut self,
        t: TermId,
        site: SymbolId,
        owner: usize,
    ) -> Result<Target, Error> {
        let t = self.session.store.unalias(t);
        if let Some(&result) = self.terms.get(&t) {
            return Ok(result);
        }
        match *self.session.store.term(t) {
            Term::Component { instance, .. } => {
                return Ok(Target::Declaration(self.component_node(instance)?));
            }
            Term::Declared { reference, .. } => {
                return self.selected_target(reference, site, owner);
            }
            Term::Bound {
                symbol,
                environment,
                ..
            } if self.session.core.symbol(symbol).kind() == Kind::Target => {
                let provider = match self.session.store.environment_instance(environment) {
                    Some(instance) => self.component_node(instance)?,
                    None => owner,
                };
                let resource = self
                    .owned
                    .get(&(symbol, provider))
                    .ok_or_else(|| self.unsupported(site, "missing checked resource provider"))?;
                return Ok(Target::Declaration(*resource));
            }
            Term::Bound { symbol, environment, .. }
                if self.session.core.symbol(symbol).kind() == Kind::Intent
                    && let Some(instance) = self.session.store.environment_instance(environment)
                    && self.retained.selected_operators && self.session.core.symbol(symbol).formals.is_empty() =>
            {
                let provider = self.component_node(instance)?;
                let intent = self.owned.get(&(symbol, provider)).ok_or_else(|| self.unsupported(site, "missing operator type"))?;
                return Ok(Target::Declaration(*intent));
            }
            Term::Bound { symbol, environment, .. }
                if self.session.core.symbol(symbol).kind() == Kind::Enum
                    && self.session.store.environment_instance(environment).is_some() =>
            {
                return self.publish_term(t, site);
            }
            Term::Bound { symbol, .. } | Term::Nominal { symbol, .. } => {
                if let Some(&node) = self.owned.get(&(symbol, owner)) {
                    return Ok(Target::Declaration(node));
                }
            }
            Term::Application {
                family, arguments, ..
            } => {
                if let Term::Family { symbol, .. } = *self.session.store.term(family)
                    && Some(symbol) == self.session.core.intrinsic("identity")
                    && let Some(arg) = self.session.store.element(arguments, 0)
                {
                    if let Target::Declaration(resource) = self.selected_target(arg, site, owner)?
                        && matches!(self.nodes[resource].view, View::Resource { .. })
                    {
                        let ty = Target::Declaration(self.applied_builtin("identity", resource)?);
                        self.terms.insert(t, ty);
                        return Ok(ty);
                    }
                }
                if let Term::Family { symbol, .. } = *self.session.store.term(family)
                    && matches!(
                        self.session.core.symbol(symbol).kind(),
                        Kind::Concept | Kind::Type | Kind::Intent
                    )
                {
                    let (selected, bound) =
                        self.session.published_application(t).ok_or_else(|| {
                            self.unsupported(site, "no selected body for application")
                        })?;
                    let args = self
                        .session
                        .store
                        .elements(arguments)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .map(|v| self.selected_target(v, site, owner))
                        .collect::<Result<Vec<_>, _>>()?;
                    let result = self.contextual(t, selected, bound, "application", args, site)?;
                    if let Target::Declaration(node) = result {
                        self.populate(selected, bound, owner, node)?;
                    }
                    return Ok(result);
                }
            }
            Term::Variable { symbol, .. } => return Ok(Target::Declaration(self.formal(symbol))),
            _ => {}
        }
        self.publish_term(t, site)
    }
    pub(super) fn populate(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        owner: usize,
        node: usize,
    ) -> Result<(), Error> {
        if !self.completed.insert(node) {
            return Ok(());
        }
        let s = self.session.core.symbol(id);
        let at = s.origin.node().unwrap();
        let g = self.session.core.grammar();
        let terms = self
            .retained
            .terms
            .get(&(id, env))
            .cloned()
            .unwrap_or_default();
        let observed = |role: &str| terms.iter().find(|(k, _)| k == role).map(|(_, t)| *t);
        let kind = s.kind();
        let scope = s.members().unwrap_or(s.scope);
        if kind == Kind::Value && g.is(at, "constant_decl") {
            let (term, value) = self.retained.constants.get(&(id,env)).cloned()
                .ok_or_else(|| self.unsupported(id, "missing checked constant"))?;
            let Target::Declaration(ty) = self.selected_target(term, id, owner)? else {
                return Err(self.unsupported(id, "missing constant type"));
            };
            self.nodes[node].view = View::Type { fields: vec![] };
            self.nodes[node].facts.base = Some(ty);
            self.nodes[node].facts.value = Some(self.constant_node(value));
            return Ok(());
        }
        if kind == Kind::Intent {
            for &(left, token, right, result) in &self.session.core.operators {
                if left == id {
                    let rhs = self.owned.get(&(right, owner)).copied()
                        .ok_or_else(|| self.unsupported(id, "missing operator operand"))?;
                    let output = self.owned.get(&(result, owner)).copied()
                        .ok_or_else(|| self.unsupported(id, "missing operator result"))?;
                    self.nodes[node].facts.operators.push((token.to_owned(), rhs, output));
                }
            }
        }
        let mut body = None;
        match kind {
            Kind::Format | Kind::Type | Kind::Intent | Kind::ValueType => {
                if let Some(ty) = s
                    .declaration()
                    .and_then(|d| d.declared_type)
                    .or_else(|| after_token(at, "="))
                {
                    let t = match observed("type") {
                        Some(t) => t,
                        None => self
                            .session
                            .resolve_scheduled(ty, scope, env)
                            .map_err(|d| semantic(vec![d]))?,
                    };
                    // Keep the generic declaration in inventory. Its open
                    // constructor has no concrete base until application.
                    let s = self.session.core.symbol(id);
                    let open = matches!(kind, Kind::Type | Kind::ValueType)
                        && !s.formals.is_empty()
                        && s.formals.iter().all(|&p| self.session.store.binding(env, p).is_none())
                        && (kind == Kind::ValueType
                            || matches!(self.session.store.term(t), Term::PendingApplication { .. }));
                    // A proved identity constructor can retain its formal as
                    // symbolic evidence. A fixed identity has a concrete base.
                    if kind == Kind::Intent
                        && let Term::PendingApplication { family, segments } = self.session.store.term(t)
                        && let Term::Family { symbol, .. } = *self.session.store.term(*family)
                        && Some(symbol) == self.session.core.intrinsic("identity")
                        && let [crate::templates::Segment::Known(pack)] = segments.as_slice()
                        && let Some(arg) = self.session.store.element(*pack, 0)
                        && let Term::Variable { symbol, .. } = *self.session.store.term(arg)
                        && s.formals.contains(&symbol)
                    {
                        let formal = self.formal(symbol);
                        self.nodes[node].facts.base = Some(self.applied_builtin("identity", formal)?);
                    } else if !open && let Target::Declaration(base) = self.selected_target(t, id, owner)? {
                        self.nodes[node].facts.base = Some(base);
                    }
                }
                if kind == Kind::Format {
                    for prop in g.named(at, "format_property").filter(|p| first_text(p) == Some("canonical")) {
                        let tree = self.expression(id, env, owner, node, prop)?;
                        self.nodes[node].facts.requires.push(tree);
                    }
                }
                if let Some(expr) = after_token(at, "requires") {
                    let tree = self.expression(id, env, owner, node, expr)?;
                    self.nodes[node].facts.requires.push(tree);
                }
            }
            Kind::Source | Kind::View => {
                let row =
                    observed("type").ok_or_else(|| self.unsupported(id, "missing relation row"))?;
                let target = self.record_reference(self.session.store.unalias(row), id, env, owner, 0)?
                    .ok_or_else(|| self.unsupported(id, "unpublished relation row"))?;
                self.nodes[node].facts.relation_row = Some(target);
                self.nodes[node].facts.keys = g
                    .named(at, "collection_key")
                    .map(|k| application::syntax(g, k, self.session.core.scope_file(scope)))
                    .collect::<Result<Vec<_>, _>>()?;
                // A contextual view needs the dependency and authority sections too.
                body = if g.first(at, "authority_section").is_some() || g.first(at,"depends_clause").is_some() {
                    Some(at)
                } else {
                    g.first(at, "query_block")
                };
            }
            Kind::NameAlias => {
                if let Some(t) = observed("alias") {
                    self.nodes[node].view = match self.selected_target(t, id, owner)? {
                        Target::Declaration(target) => View::Alias { target },
                        Target::Value(value) => View::ValueAlias { value },
                        _ => return Err(self.unsupported(id, "unpublished pack alias")),
                    };
                }
            }
            Kind::Policy
            | Kind::Predicate
            | Kind::Derived
            | Kind::Host
            | Kind::Query
            | Kind::Recipe
            | Kind::Function
            | Kind::Method
            | Kind::Workflow
            | Kind::Coordination
            | Kind::Operation => {
                if let Some(params) = g.first(at, "parameters") {
                    for p in g.named(params, "parameter") {
                        let param = self.append(id, View::Base);
                        let name = first_text(p).unwrap().to_owned();
                        self.nodes[param].name = name.clone();
                        self.nodes[param].path = self.nodes[node].path.clone();
                        self.nodes[param].path.push(name);
                        self.nodes[param].kind = Kind::Parameter;
                        self.nodes[param].origin = Some(
                            application::syntax(g, p, self.session.core.scope_file(scope))?.origin,
                        );
                        self.nodes[param].context = Context {
                            role: "argument",
                            identity_owner: Some(node),
                            ..Context::default()
                        };
                        // The anonymous shape belongs to this argument, never to the
                        // enclosing module's declaration namespace.
                        let site = (id, env, std::ptr::from_ref(p) as usize);
                        if let Some(&term) = self.retained.method_inputs.get(&site) {
                            let Target::Declaration(ty) = self.selected_target(term, id, owner)? else {
                                return Err(self.unsupported(id, "missing method argument type"));
                            };
                            self.nodes[param].facts.base = Some(ty);
                            self.nodes[param].view = View::Type { fields: vec![] };
                        }
                        if let Some(shape) = self.retained.inline_fields.get(&site).cloned() {
                            let mut fields = Vec::with_capacity(shape.len());
                            for (label, term) in shape {
                                let Target::Declaration(declared_type) = self.selected_target(term, id, owner)? else {
                                    return Err(self.unsupported(id, "missing structural input field type"));
                                };
                                let field = self.append(id, View::Field { declared_type });
                                self.nodes[field].name = label.clone();
                                self.nodes[field].kind = Kind::Field;
                                self.nodes[field].path = self.nodes[param].path.clone();
                                self.nodes[field].path.push(label);
                                self.nodes[field].origin = self.nodes[param].origin.clone();
                                self.nodes[field].context = Context {
                                    role: "field",
                                    identity_owner: Some(param),
                                    ..Context::default()
                                };
                                fields.push(field);
                            }
                            self.nodes[param].view = View::Type { fields };
                        }
                        self.nodes[node].facts.parameters.push(param);
                    }
                }
                body = if matches!(kind, Kind::Workflow | Kind::Coordination) {
                    Some(at)
                } else if kind == Kind::Policy {
                    after_token(at, ":")
                } else {
                    after_token(at, "=")
                    .or_else(|| g.first(at, "read_body"))
                    .or_else(|| g.first(at, "operation_body"))
                };
            }
            Kind::Concept => body = after_token(at, "="),
            _ => {}
        }
        if let Some(reason) = self
            .retained
            .runtime
            .get(&(id, env))
            .and_then(|f| f.unsupported)
        {
            return Err(self.unsupported(id, reason));
        }
        if kind == Kind::Derived && !self.retained.runtime.contains_key(&(id, env)) {
            return Err(self.unsupported(id, "missing derived expression facts"));
        }
        if let Some(expr) = body {
            self.nodes[node].facts.body = Some(self.expression(id, env, owner, node, expr)?);
        }
        self.requirements(id, env, owner, node)
    }
    pub(super) fn requirements(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        owner: usize,
        node: usize,
    ) -> Result<(), Error> {
        let g = self.session.core.grammar();
        let mut frames = vec![];
        if let Some(instance) = self.session.store.environment_instance(env)
            && let Some(def) = self.session.published_component(instance)
            && let Term::Application { family, .. } = *self.session.store.term(def)
            && let Term::Family { symbol, .. } = *self.session.store.term(family)
            && symbol != id
            && self.session.store.instance_key(instance).declaration == id
            && let Some(primary) = self.session.published_application_environment(def)
        {
            frames.push((symbol, primary, true));
        }
        frames.push((id, env, false));
        for (decl, bound, only_family) in frames {
            let sym = self.session.core.symbol(decl);
            let source = self.session.core.scope_file(sym.scope).to_owned();
            let at = sym.origin.node().unwrap();
            for clause in nodes(at) {
                let role = match g.rule(clause) {
                    "template_requires_all_clause" => "family",
                    "template_requires_clause" if !only_family => "local",
                    _ => continue,
                };
                let Some(expr) = nodes(clause).next() else {
                    continue;
                };
                let origin = application::syntax(g, clause, &source)?.origin;
                let tree = self.expression(decl, bound, owner, node, expr)?;
                self.nodes[node]
                    .facts
                    .requirements
                    .push((role, origin, tree));
            }
        }
        Ok(())
    }
    fn contextual_callable(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        if let Some(&node) = self.probes.get(&(id, env)) {
            return Ok(node);
        }
        let node = self.append(id, View::Base);
        self.probes.insert((id, env), node);
        self.nodes[node].context = Context {
            role: "probe",
            bindings: self.captured_bindings(env, id)?,
            definition: self.header(id),
            ..Context::default()
        };
        self.populate(id, env, owner, node)?;
        Ok(node)
    }
    fn source_bindings(
        &mut self,
        id: SymbolId,
        owner: usize,
        provider: usize,
        expr: &mut Expr,
        bindings: Vec<SourceBinding>,
    ) -> Result<(), Error> {
        // Keep an owner edge separate from the resource. A
        // detached alias or share carries its own target.
        expr.children
            .last_mut()
            .ok_or_else(|| self.unsupported(id, "missing source name"))?
            .link = Link::Name(provider);
        for binding in bindings {
            let (pos, marker) = match binding {
                SourceBinding::Component(pos, selected) => (pos, self.component_node(selected)?),
                SourceBinding::Alias(pos, instance, symbol, term) => {
                    let Target::Declaration(target) = self.selected_target(term, id, owner)? else {
                        return Err(self.unsupported(id, "missing source alias target"));
                    };
                    let marker = if let Some(instance) = instance {
                        let receiver = self.component_node(instance)?;
                        let marker = self.allocate_owned(symbol, receiver);
                        self.nodes[marker].view = View::Alias { target };
                        marker
                    } else if let Some(&marker) = self.identities.get(&symbol) {
                        marker
                    } else {
                        self.insert(symbol, View::Alias { target })
                    };
                    (pos, marker)
                }
                SourceBinding::Shared(pos, receiver, selected) => {
                    let module = self.component_node(receiver)?;
                    let target = self.component_node(selected)?;
                    let marker = if let Some(&marker) =
                        self.retained.shared_markers.get(&(module, target))
                    {
                        marker
                    } else {
                        let symbol = self.session.store.instance_key(receiver).declaration;
                        let marker = self.append(symbol, View::Alias { target });
                        let name = self.nodes[target]
                            .path
                            .iter()
                            .rev()
                            .nth(1)
                            .ok_or_else(|| self.unsupported(id, "missing shared provider"))?
                            .clone();
                        let mut path = self.nodes[module].path.clone();
                        path.pop();
                        path.push(name.clone());
                        self.nodes[marker].kind = Kind::Shared;
                        self.nodes[marker].name = name;
                        self.nodes[marker].path = path;
                        self.nodes[marker].context = Context {
                            role: "shared",
                            identity_owner: Some(module),
                            ..Context::default()
                        };
                        self.retained
                            .shared_markers
                            .insert((module, target), marker);
                        marker
                    };
                    (pos, marker)
                }
            };
            expr.children[pos].link = Link::Name(marker);
        }
        Ok(())
    }

    pub(super) fn record_rules(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        node: usize,
    ) -> Result<(), Error> {
        let g = self.session.core.grammar();
        let at = self.session.core.symbol(id).origin.node().unwrap();
        let extent = g.first(at, "record_extent").unwrap_or(at);
        let Some(body) = g.first(extent, "record_body") else {
            return Ok(());
        };
        let owner = self.nodes[node].context.identity_owner.unwrap_or(node);
        for clause in nodes(body).filter(|c| g.is(c, "rule_decl")) {
            let tree = self.expression(id, env, owner, node, clause)?;
            if !super::super::import::record_rule(&self.nodes, node, &tree) {
                return Err(self.unsupported(id, "unpublished record rule binding"));
            }
            self.nodes[node].facts.rules.push(tree);
        }
        Ok(())
    }

    fn expression(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        owner: usize,
        node: usize,
        at: &'a Value,
    ) -> Result<Expression, Error> {
        let s = self.session.core.symbol(id);
        let syntax = application::syntax(
            self.session.core.grammar(),
            at,
            self.session.core.scope_file(s.scope),
        )?;
        // Resolve checked lexical uses before considering an outer declaration.
        let bindings = super::super::extended::bindings(&self.nodes, node, &syntax, |name| {
            let target = self.session.core.lookup(name, s.scope)?;
            self.owned.get(&(target, owner)).copied()
        })?;
        let root = self.expr(id, env, owner, node, at, false, &syntax, &bindings)?;
        Ok(Expression { syntax, root })
    }
    fn expr(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        owner: usize,
        node: usize,
        at: &'a Value,
        raw: bool,
        syntax: &Syntax,
        bindings: &super::super::extended::Edges,
    ) -> Result<Expr, Error> {
        let g = self.session.core.grammar();
        let sym = self.session.core.symbol(id);
        let scope = sym.members().unwrap_or(sym.scope);
        let key = std::ptr::from_ref(at) as usize;
        let kind = g.rule(at);
        if kind == "exists_expr" && sym.kind() == Kind::Predicate
            && !g.first(at, "path").is_some_and(|path| {
                let site = (id, env, std::ptr::from_ref(path) as usize);
                self.retained.references.contains_key(&site) && self.retained.sources.contains_key(&site)
            })
        {
            return Err(self.unsupported(id, "missing checked predicate source"));
        }
        let raw = raw || kind == "binding_head";
        let mut expr = Expr::default();
        let mut parts = syntax.children.iter().filter(|part| part.text.is_none());
        for (i, child) in nodes(at).enumerate() {
            let part = parts
                .next()
                .ok_or_else(|| self.unsupported(id, "missing selected syntax"))?;
            let label = kind == "projection_item" && i == 0 && after_token(at, "=").is_some();
            expr.children.push(self.expr(
                id,
                env,
                owner,
                node,
                child,
                raw || label,
                part,
                bindings,
            )?);
        }
        if parts.next().is_some() {
            return Err(self.unsupported(id, "extra selected syntax"));
        }
        if let Some(steps) = self.retained.arithmetic.get(&(id, env, key)).cloned() {
            for (frame, left, token, right, result, check_result) in steps {
                let mut resolve = |symbol| self.checked_type(symbol, frame, owner);
                expr.arithmetic.push(ArithmeticStep {
                    token, left: resolve(left)?, right: resolve(right)?, result: resolve(result)?, check_result,
                });
            }
            expr.ty = expr.arithmetic.last().map(|step| step.result);
        }
        // A local constructor binding and its uses name the same selected
        // resource. Its identity type differs from the constructed record.
        if !raw && kind == "name" && self.nodes[node].kind == Kind::Operation
            && let Some(&(target, bound)) = self.retained.references.get(&(id, env, key))
            && self.session.core.symbol(target).kind() == Kind::Target
        {
            let provider = match self.session.store.environment_instance(bound) {
                Some(instance) => self.component_node(instance)?,
                None => owner,
            };
            let dest = *self.owned.get(&(target, provider))
                .ok_or_else(|| self.unsupported(target, "missing inserted resource"))?;
            expr.link = Link::Name(dest);
            expr.ty = Some(self.applied_builtin("identity", dest)?);
            return Ok(expr);
        }
        if let Some(link) = bindings.link(syntax) {
            expr.link = link;
            return Ok(expr);
        }
        if raw {
            return Ok(expr);
        }
        if let Some(&(variant, enumeration, frame)) = self.retained.enum_values.get(&(id, env, key)) {
            let ty = self.checked_type(enumeration, frame, owner)?;
            let member = *self.owned.get(&(variant, ty))
                .ok_or_else(|| self.unsupported(id, "missing checked enum variant"))?;
            // A package alias names a lexical module, not a selected
            // instance. Carry its definition separately from the variant.
            if let Some(module) = self.nodes[ty].context.identity_owner
                && self.nodes[module].context.role == "definition"
            {
                expr.children[0].link = Link::Name(module);
            }
            expr.link = Link::Name(member);
            expr.ty = Some(ty);
            return Ok(expr);
        }
        if let Some(&term) = self.retained.runtime.get(&(id, env))
            .and_then(|facts| facts.argument_terms.get(&key))
        {
            let Target::Declaration(ty) = self.selected_target(term, id, owner)? else {
                return Err(self.unsupported(id, "missing argument type"));
            };
            expr.ty = Some(ty);
        } else if let Some(ty) = self
            .retained
            .runtime
            .get(&(id, env))
            .and_then(|m| m.types.get(&key))
            .copied()
        {
            let component = if matches!(self.nodes[owner].kind, Kind::Record | Kind::Trait) {
                self.nodes[owner].context.identity_owner.unwrap_or(owner)
            } else {
                owner
            };
            expr.ty = Some(if let Some(&owned) = self.owned.get(&(ty, component)) {
                owned
            } else if self.session.core.symbol(ty).kind() == Kind::BuiltinType {
                self.builtin(ty)
            } else {
                return Err(self.unsupported(id, "missing checked expression type"));
            });
        }
        match kind {
            "validation_input" => expr.link = Link::Input(node),
            "true" | "false" => {
                expr.link = Link::Literal(self.constant_node(Constant::Boolean(kind == "true")))
            }
            "number" => {
                if let Ok(n) = first_text(at).unwrap_or("").parse() {
                    expr.link = Link::Literal(self.constant_node(Constant::Integer(n)));
                }
            }
            "string" => {
                // A string can never be published as bare structural syntax.
                // Non-predicate contexts may lack runtime type annotations.
                let value = self
                    .retained
                    .runtime
                    .get(&(id, env))
                    .and_then(|m| m.strings.get(&key))
                    .cloned()
                    .or_else(|| string_constant(at))
                    .ok_or_else(|| self.unsupported(id, "invalid string literal"))?;
                expr.link = Link::Literal(self.constant_node(value));
            }
            "path" => {
                let name = first_text(at).unwrap_or("");
                if matches!(self.session.core.symbol(id).kind(), Kind::Record | Kind::Trait) && nodes(at).count() == 1 {
                    // A lexical every binder has no declaration node. Validate
                    // structural paths against their scope in record_rule.
                    let Some(field) = field_path(&self.nodes, node, &[name.to_owned()]) else {
                        return Ok(expr);
                    };
                    let View::Field { declared_type } = self.nodes[field].view else {
                        return Err(self.unsupported(id, "missing rule field type"));
                    };
                    expr.link = Link::Name(field);
                    expr.ty = Some(declared_type);
                } else if matches!(self.session.core.symbol(id).kind(), Kind::Record | Kind::Trait) && nodes(at).count() == 2
                    && let Some(part) = nodes(at).nth(1)
                    && first_text(part) == Some(".")
                {
                    let (field, member, ty) = g.first(part, "name").and_then(first_text)
                        .and_then(|suffix| super::super::import::relationship_key(&self.nodes, node, name, suffix))
                        .ok_or_else(|| self.unsupported(id, "missing record relationship key"))?;
                    expr.link = Link::Name(field);
                    expr.children[1].link = Link::Name(member);
                    expr.ty = Some(ty);
                } else if let Some(&(target, bound)) = self.retained.references.get(&(id, env, key)) {
                    let provider = match self.session.store.environment_instance(bound) {
                        Some(instance) => self.component_node(instance)?,
                        None => owner,
                    };
                    let dest = *self
                        .owned
                        .get(&(target, provider))
                        .ok_or_else(|| self.unsupported(target, "missing selected relation"))?;
                    expr.link = Link::Name(dest);
                    if self.nodes[node].kind == Kind::Operation
                        && let [local] = expr.children.as_slice()
                        && matches!(local.link, Link::Name(t) if t == dest)
                        && local.ty.is_some()
                    {
                        expr.ty = local.ty;
                    }
                    if self.evidence_path(id, env, at, dest, &mut expr)? {
                        return Ok(expr);
                    }
                    if let Some(bindings) = self.retained.sources.get(&(id, env, key)).cloned() {
                        self.source_bindings(id, owner, provider, &mut expr, bindings)?;
                    } else if self.nodes[node].kind == Kind::Query
                        && matches!(self.nodes[dest].kind, Kind::Target | Kind::View | Kind::Source)
                        && expr.children.len() > 1
                        && !self.retained.projections.contains_key(&(id, env, key))
                    {
                        // The selected owner disambiguates visible shared providers.
                        // Direct names already have an unambiguous inventory path.
                        let path = &self.nodes[dest].path;
                        let qualifier = nodes(at).nth(expr.children.len() - 2)
                            .and_then(|part| crate::cst::descendant_tokens(part).last())
                            .map(|t| t.text.as_str());
                        let lexical = self.session.core.lookup(name, scope)
                            .map(|head| self.session.core.symbol(head).kind());
                        if matches!(lexical, Some(Kind::Package | Kind::NameAlias)) {
                            // The namespace is local to the importing file. Keep both
                            // its provider and the exact member selected at the use.
                            expr.children[0].link = Link::Name(provider);
                            let terminal = expr.children.last_mut().unwrap();
                            terminal.link = Link::Name(dest);
                            // A member's declaring instance can have the same creation
                            // path, source span and bindings as another instance. Keep
                            // its receiver independently of the query's chosen head.
                            let [label] = terminal.children.as_mut_slice() else {
                                return Err(self.unsupported(id, "missing qualified member label"));
                            };
                            label.link = Link::Name(provider);
                        } else if !path.iter().rev().skip(1).any(|n| Some(n.as_str()) == qualifier) {
                            self.source_bindings(id, owner, provider, &mut expr, vec![])?;
                        }
                    }
                    if let Some(&(field, inverse)) = self.retained.projections.get(&(id, env, key))
                    {
                        let name = self.session.core.symbol(field).name.clone();
                        let mut current = dest;
                        for (pos, step) in nodes(at).enumerate().skip(1) {
                            if pos + 1 == expr.children.len() {
                                break;
                            }
                            let site = (id, env, std::ptr::from_ref(step) as usize);
                            let Some(&(target, frame)) = self.retained.references.get(&site) else {
                                continue;
                            };
                            let label = self
                                .session
                                .core
                                .grammar()
                                .first(step, "name")
                                .and_then(first_text)
                                .ok_or_else(|| self.unsupported(id, "missing path label"))?;
                            let via = field_path(&self.nodes, current, &[label.to_owned()])
                                .ok_or_else(|| {
                                    self.unsupported(id, "missing intermediate field")
                                })?;
                            expr.children[pos].link = Link::Name(via);
                            let provider = match self.session.store.environment_instance(frame) {
                                Some(instance) => self.component_node(instance)?,
                                None => owner,
                            };
                            current = *self.owned.get(&(target, provider)).ok_or_else(|| {
                                self.unsupported(id, "missing intermediate target")
                            })?;
                        }
                        let member =
                            field_path(&self.nodes, current, &[name]).ok_or_else(|| {
                                self.unsupported(field, "missing checked projection field")
                            })?;
                        let View::Field { declared_type } = self.nodes[member].view else {
                            return Err(self.unsupported(field, "expected projection field"));
                        };
                        if let Some(&parameter) = self.nodes[node]
                            .facts
                            .parameters
                            .iter()
                            .find(|&&p| self.nodes[p].name == first_text(at).unwrap_or(""))
                        {
                            expr.children[0].link = Link::Name(parameter);
                            if self.session.core.symbol(id).kind() == Kind::Operation {
                                // Preserve the checked identity separately from the
                                // field result and its enclosing resource reference.
                                let identity = self.applied_builtin("identity", dest)?;
                                expr.children[0].ty = Some(identity);
                                if self.retained.selected_operators {
                                    self.nodes[parameter].facts.base = Some(identity);
                                    self.nodes[parameter].view = View::Type { fields: vec![] };
                                }
                            }
                        }
                        let suffix = expr
                            .children
                            .last_mut()
                            .ok_or_else(|| self.unsupported(field, "missing projection suffix"))?;
                        suffix.link = Link::Name(member);
                        let receiver = if inverse {
                            self.nodes[member]
                                .facts
                                .relationship
                                .as_ref()
                                .ok_or_else(|| self.unsupported(field, "missing inverse endpoint"))?
                                .target
                        } else {
                            dest
                        };
                        expr.projection = Some((receiver, inverse));
                        expr.ty = Some(if inverse {
                            let identity = self.applied_builtin("identity", dest)?;
                            self.applied_builtin("list", identity)?
                        } else {
                            declared_type
                        });
                    }
                } else if let Some((pos, call, (callee, bound))) =
                    nodes(at).enumerate().find_map(|(pos, part)| {
                        self.retained
                            .calls
                            .get(&(id, env, std::ptr::from_ref(part) as usize))
                            .copied()
                            .or_else(|| self.session.published_probe(part, env))
                            .map(|target| (pos, part, target))
                    })
                {
                    let provider = match self.session.store.environment_instance(bound) {
                        Some(instance) => self.component_node(instance)?,
                        None => owner,
                    };
                    let provider = if matches!(self.nodes[provider].kind, Kind::Record | Kind::Trait) {
                        self.nodes[provider]
                            .context
                            .identity_owner
                            .unwrap_or(provider)
                    } else {
                        provider
                    };
                    let dest = match self.owned.get(&(callee, provider)) {
                        Some(&n) => n,
                        None => self.contextual_callable(callee, bound, provider)?,
                    };
                    let args = nodes(call)
                        .enumerate()
                        .map(|(k, arg)| {
                            let label = after_token(arg, "=")
                                .and_then(|_| first_text(arg))
                                .map(str::to_owned);
                            (label, vec![pos, k, nodes(arg).count() - 1])
                        })
                        .collect();
                    expr.link = Link::Call(dest, args);
                    if self.session.core.symbol(callee).kind() == Kind::Predicate {
                        expr.ty = self
                            .session
                            .core
                            .intrinsic("Boolean")
                            .map(|s| self.builtin(s));
                    }
                } else if let Some((app, result)) = std::iter::once(at)
                    .chain(nodes(at))
                    .chain(nodes(at).flat_map(nodes))
                    .find_map(|part| self.session.published_concept(part, env))
                {
                    if let Target::Declaration(concept) = self.selected_target(app, id, owner)? {
                        if let Some(v) = self.session.constant_value(result).cloned() {
                            self.nodes[concept].facts.value = Some(self.constant_node(v));
                        }
                        expr.link = Link::Concept(concept);
                        expr.ty = self
                            .session
                            .core
                            .intrinsic("Boolean")
                            .map(|s| self.builtin(s));
                    }
                } else if let Some(&param) = self.nodes[node]
                    .facts
                    .parameters
                    .iter()
                    .find(|&&n| self.nodes[n].name == name)
                {
                    expr.link = Link::Name(param);
                    if let Some(&term) = self.retained.patch_inputs.get(&(id,env,key)) {
                        let Target::Declaration(ty) = self.selected_target(term,id,owner)? else {
                            return Err(self.unsupported(id, "missing patch identity"));
                        };
                        self.nodes[param].facts.base = Some(ty);
                        self.nodes[param].view = View::Type {fields: vec![]};
                    }
                    if matches!(&self.nodes[param].view, View::Type { fields } if !fields.is_empty()) && nodes(at).count() > 1 {
                        let member = nodes(at).nth(1)
                            .and_then(|step| g.first(step, "name"))
                            .and_then(first_text)
                            .and_then(|label| field_path(&self.nodes, param, &[label.to_owned()]))
                            .ok_or_else(|| self.unsupported(id, "unknown structural input field"))?;
                        let View::Field { declared_type } = self.nodes[member].view else {
                            return Err(self.unsupported(id, "missing structural input field"));
                        };
                        expr.children[0].link = Link::Name(param);
                        expr.children[1].link = Link::Name(member);
                        expr.ty = Some(declared_type);
                    } else if let Some(&(row, frame, field)) = self
                        .retained
                        .runtime
                        .get(&(id, env))
                        .and_then(|facts| facts.predicate_fields.get(&key))
                    {
                        let provider = match self.session.store.environment_instance(frame) {
                            Some(instance) => self.component_node(instance)?,
                            None => owner,
                        };
                        let record = *self
                            .owned
                            .get(&(row, provider))
                            .ok_or_else(|| self.unsupported(id, "missing predicate record"))?;
                        let member = field_path(
                            &self.nodes,
                            record,
                            std::slice::from_ref(&self.session.core.symbol(field).name),
                        )
                        .ok_or_else(|| self.unsupported(id, "missing predicate field"))?;
                        let View::Field { declared_type } = self.nodes[member].view else {
                            return Err(self.unsupported(field, "expected predicate field"));
                        };
                        expr.children[0].link = Link::Name(param);
                        expr.children[0].ty = Some(record);
                        expr.children[1].link = Link::Name(member);
                        expr.ty = Some(declared_type);
                    }
                } else if let Some(target) = self
                    .retained
                    .runtime
                    .get(&(id, env))
                    .and_then(|m| m.targets.get(&key))
                    .copied()
                    .or_else(|| {
                        // A checked predicate records nonlocal path targets.
                        // Every elements have no declaration edge and shadow
                        // outer names. Direct host calls use a separate walk.
                        if self.session.core.symbol(id).kind() == Kind::Predicate
                            && nodes(at).count() == 1
                            && self.retained.runtime.contains_key(&(id, env))
                        {
                            return None;
                        }
                        self.session.core.lookup(name, scope)
                    })
                {
                    let view = self.session.core.symbol(target);
                    if view.kind() == Kind::Value && nodes(at).count() == 1
                        && view.origin.node().is_some_and(|n| g.is(n, "constant_decl")) {
                        let dest = self.owned.get(&(target, owner)).copied()
                            .ok_or_else(|| self.unsupported(id, "missing constant owner"))?;
                        expr.link = Link::Name(dest);
                    } else if view.kind() == Kind::Derived && nodes(at).count() == 1 {
                        let component = self.nodes[owner].context.identity_owner.unwrap_or(owner);
                        let dest = self.owned.get(&(target, component)).copied()
                            .ok_or_else(|| self.unsupported(id, "missing derived sibling"))?;
                        expr.link = Link::Name(dest);
                    } else if view.kind() == Kind::Host
                        && nodes(at).count() == 1
                        && view
                            .origin
                            .node()
                            .is_some_and(|n| crate::cst::has_token(n, "context"))
                    {
                        let Some(&dest) = self.owned.get(&(target, owner)) else {
                            return Err(self.unsupported(id, "missing lexical context declaration"));
                        };
                        let View::Field { declared_type } = self.nodes[dest].view else {
                            return Err(self.unsupported(id, "missing typed data context"));
                        };
                        expr.link = Link::Name(dest);
                        expr.ty = Some(declared_type);
                    } else if let Some(t) = self.session.store.binding(env, target) {
                        match self.selected_target(t, id, owner)? {
                            Target::Value(value) => expr.link = Link::Value(value),
                            Target::Declaration(d) if nodes(at).count() == 1 => {
                                expr.link = Link::Name(d)
                            }
                            _ => {}
                        }
                    } else if matches!(view.entity, Entity::Formal(_)) && nodes(at).count() == 1 {
                        expr.link = Link::Name(self.formal(target));
                    } else {
                        let dest = if view.kind() == Kind::BuiltinFunction {
                            Some(self.builtin(target))
                        } else {
                            self.owned.get(&(target, owner)).copied()
                        };
                        if let Some(dest) = dest {
                            if let Some((pos, call)) = nodes(at).enumerate().find(|(_, n)| {
                                g.is(n, "postfix_part") && first_text(n) == Some("(")
                            }) {
                                let args = nodes(call)
                                    .enumerate()
                                    .map(|(k, arg)| {
                                        let label = after_token(arg, "=")
                                            .and_then(|_| first_text(arg))
                                            .map(str::to_owned);
                                        (label, vec![pos, k, nodes(arg).count() - 1])
                                    })
                                    .collect();
                                expr.link = Link::Call(dest, args);
                            } else if nodes(at).count() == 1 {
                                expr.link = Link::Name(dest);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        if self.session.core.symbol(id).kind() == Kind::Derived {
            // Keep the exact published field type, including application
            // arguments and the identity of the field's provider.
            match (&expr.link, kind) {
                (Link::Literal(_), "string" | "number" | "true" | "false") => {
                    let name = match kind {
                        "string" => "Text",
                        "number" => "Integer",
                        _ => "Boolean",
                    };
                    let scalar = self
                        .session
                        .core
                        .intrinsic(name)
                        .ok_or_else(|| self.unsupported(id, "missing scalar type"))?;
                    expr.ty = Some(self.builtin(scalar));
                }
                (Link::Structural, "negate" | "sum" | "product") if expr.ty.is_none() => {
                    let scalar = self
                        .session
                        .core
                        .intrinsic("Integer")
                        .ok_or_else(|| self.unsupported(id, "missing Integer"))?;
                    expr.ty = Some(self.builtin(scalar));
                }
                (Link::Structural, "null") => {
                    let result = self.retained.runtime[&(id, env)]
                        .derived_result
                        .ok_or_else(|| self.unsupported(id, "missing optional result"))?;
                    let component = self.nodes[owner]
                        .context
                        .identity_owner
                        .filter(|_| matches!(self.nodes[owner].kind, Kind::Record | Kind::Trait))
                        .unwrap_or(owner);
                    let Target::Declaration(ty) = self.selected_target(result, id, component)?
                    else {
                        return Err(self.unsupported(id, "unpublished optional result"));
                    };
                    expr.ty = Some(ty);
                }
                (Link::Call(callee, _), "path") if self.nodes[*callee].kind == Kind::Query => {
                    // The called query describes the result projection. A
                    // structural projection need not have a named record type.
                    return Ok(expr);
                }
                (Link::Call(callee, _), "path") if self.nodes[*callee].kind == Kind::BuiltinFunction
                    && self.nodes[*callee].name == "present" => {
                    let boolean = self.session.core.intrinsic("Boolean").unwrap();
                    expr.ty = Some(self.builtin(boolean));
                }
                (Link::Call(..), "path") => {
                    let facts = &self.retained.runtime[&(id, env)];
                    let result = facts
                        .call_results
                        .get(&key)
                        .copied()
                        .or(facts.derived_result)
                        .ok_or_else(|| self.unsupported(id, "missing derived host result"))?;
                    let component = self.nodes[owner]
                        .context
                        .identity_owner
                        .filter(|_| matches!(self.nodes[owner].kind, Kind::Record | Kind::Trait))
                        .unwrap_or(owner);
                    let Target::Declaration(ty) = self.selected_target(result, id, component)?
                    else {
                        return Err(self.unsupported(id, "unpublished host result"));
                    };
                    expr.ty = Some(ty);
                }
                (Link::Name(field), "path") => {
                    if let View::Field { declared_type } = self.nodes[*field].view {
                        expr.ty = Some(declared_type);
                        if self.retained.runtime[&(id, env)].present_fields.contains_key(&key)
                            && self.nodes[declared_type].name == "optional"
                            && self.nodes[declared_type].kind == Kind::BuiltinType
                            && let [Target::Declaration(inner)] = self.nodes[declared_type].context.arguments.as_slice()
                        {
                            expr.ty = Some(*inner);
                        }
                    }
                }
                (Link::Structural, "set_literal") => {
                    let text = self
                        .session
                        .core
                        .intrinsic("Text")
                        .ok_or_else(|| self.unsupported(id, "missing Text"))?;
                    let ty = self.builtin(text);
                    expr.ty = Some(self.applied_builtin("set", ty)?);
                }
                (Link::Structural, "conditional") if expr.children.len() == 3 => {
                    // Branches already have compatible carriers. Preserve
                    // each field's identity, including transparent aliases.
                    if !expr.ty.is_some_and(|t| self.nodes[t].kind == Kind::BuiltinType
                        && self.nodes[t].name == "Float64")
                    {
                        expr.ty = expr.children[1].ty;
                    }
                }
                (Link::Structural, "boolean_sequence" | "grouped") if expr.children.len() == 1 => {
                    expr.ty = expr.children[0].ty;
                    if kind == "boolean_sequence"
                        && matches!(expr.children[0].link, Link::Call(c, _) if self.nodes[c].kind == Kind::Query)
                    {
                        return Ok(expr);
                    }
                }
                _ => {}
            }
            if expr.ty.is_none() && !matches!(kind, "name" | "argument" | "postfix_part") {
                return Err(self.unsupported(id, "unpublished derived argument"));
            }
        }
        Ok(expr)
    }
}

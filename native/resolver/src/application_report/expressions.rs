//! Runtime type checking. Locals carry types, never runtime values; semantic
//! references and signature dependencies are completed scheduler requests.
use super::*;
use crate::cst::{first_text, nodes, position};
use crate::declarations::kinds::Kind;
use crate::declarations::model::ScopeId;
use crate::declarations::references::{Step, spine};
use crate::templates::{Category, Term};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExpressionResultRole {
    DataType,
    ResolvedReference,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExpressionViewRole {
    Structural,
    Name,
    Call,
    ConceptApplication,
}
#[derive(Clone)]
pub(crate) struct ExpressionFact<'a> {
    pub syntax: &'a Value,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub owner: SymbolId,
    pub children: Vec<usize>,
    pub reference: Option<TermId>,
    pub application: Option<TermId>,
    pub application_frame: Option<usize>,
    pub role_owner: Option<TermId>,
    pub result_type: Option<TermId>,
    pub result_role: ExpressionResultRole,
    pub view_role: ExpressionViewRole,
    pub local: Option<&'a Value>,
}
#[derive(Clone, Copy)]
pub(super) struct LocalSlot<'a> {
    pub syntax: &'a Value,
    pub ty: TermId,
}
pub(super) struct RuntimeChecker<'r, 's, 'a> {
    pub state: &'r mut State<'s, 'a>,
    pub owner: SymbolId,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub locals: HashMap<String, LocalSlot<'a>>,
    pub relation_locals: HashMap<String, (TermId, TermId)>,
    depth: usize,
    parameters: Vec<super::callable_checks::ParameterFact<'a>>,
    first_fact: usize,
}
impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub fn new(
        state: &'r mut State<'s, 'a>,
        owner: SymbolId,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Self {
        let first_fact = state.runtime_facts.len();
        Self {
            state,
            owner,
            scope,
            environment,
            locals: HashMap::new(),
            relation_locals: HashMap::new(),
            depth: 0,
            parameters: Vec::new(),
            first_fact,
        }
    }
    pub fn finish(&mut self, result_type: TermId) -> TermId {
        let body_root = self
            .state
            .runtime_facts
            .iter()
            .enumerate()
            .skip(self.first_fact)
            .filter(|(_, fact)| fact.owner == self.owner && fact.environment == self.environment)
            .last()
            .map(|(id, _)| id);
        let body_root = if matches!(
            self.state.session.core.symbol(self.owner).kind(),
            Kind::Host | Kind::Method | Kind::Function
        ) {
            None
        } else {
            body_root
        };
        self.state.callable_facts.insert(
            (self.owner, self.environment),
            super::callable_checks::CallableFact {
                result_type: Some(result_type),
                body_root,
                parameters: std::mem::take(&mut self.parameters),
            },
        );
        result_type
    }
    pub fn structural_fact(&mut self, at: &'a Value, children: Vec<usize>) -> usize {
        let id = self.state.runtime_facts.len();
        self.state.runtime_facts.push(ExpressionFact {
            syntax: at,
            scope: self.scope,
            environment: self.environment,
            owner: self.owner,
            children,
            reference: None,
            application: None,
            application_frame: None,
            role_owner: None,
            result_type: None,
            result_role: ExpressionResultRole::DataType,
            view_role: ExpressionViewRole::Structural,
            local: None,
        });
        id
    }
    pub fn finish_void(&mut self, body_root: usize) {
        self.state
            .callable_void
            .insert((self.owner, self.environment));
        self.state.callable_facts.insert(
            (self.owner, self.environment),
            super::callable_checks::CallableFact {
                result_type: None,
                body_root: Some(body_root),
                parameters: std::mem::take(&mut self.parameters),
            },
        );
    }
    pub fn fail(&mut self, at: &Value, code: &'static str, message: &str) {
        let mut diagnostic = error(
            code,
            message,
            self.state.session.core.scope_file(self.scope),
        );
        (diagnostic.line, diagnostic.column) = position(at);
        self.remember_failure(&diagnostic);
        self.state.diagnostics.record(diagnostic);
    }
    pub fn builtin(&mut self, name: &str) -> TermId {
        let symbol = self
            .state
            .session
            .core
            .intrinsic(name)
            .expect("registered builtin type");
        self.state.session.store.intern(Term::Nominal {
            symbol,
            category: Category::Type,
        })
    }
    pub fn list_type(&mut self, element: TermId) -> TermId {
        self.unary_type("list", element)
    }
    pub fn identity_type(&mut self, target: TermId) -> TermId {
        self.unary_type("identity", target)
    }
    pub fn optional_type(&mut self, element: TermId) -> TermId {
        self.unary_type("optional", element)
    }
    pub fn bind_relation(
        &mut self,
        name: String,
        syntax: &'a Value,
        relation: TermId,
        row: TermId,
    ) {
        let target = self.state.context(relation).is_some_and(|(symbol, _)| {
            self.state.session.core.symbol(symbol).kind() == Kind::Target
        });
        let ty = if target {
            self.identity_type(relation)
        } else {
            row
        };
        self.locals.insert(name.clone(), LocalSlot { syntax, ty });
        self.relation_locals.insert(name, (relation, row));
    }
    fn unary_type(&mut self, name: &str, element: TermId) -> TermId {
        use crate::templates::{Domain, Formal, Signature, Slot};
        let symbol = self
            .state
            .session
            .core
            .intrinsic(name)
            .expect("registered unary type intrinsic");
        let formals = self
            .state
            .session
            .core
            .symbol(symbol)
            .formals
            .iter()
            .map(|symbol| Formal {
                symbol: *symbol,
                slot: Slot::Fixed {
                    domain: if name == "identity" {
                        Domain::only(Category::Target)
                    } else {
                        Domain::only(Category::Type)
                            .union(Domain::only(Category::Intent))
                            .union(Domain::only(Category::Record))
                    },
                    constraint: None,
                    default: None,
                    family: None,
                },
                constraint_spelling: None,
            })
            .collect();
        let signature = self.state.session.store.signature(Signature { formals });
        let family = self.state.session.store.intern(Term::Family {
            symbol,
            environment: self.state.session.store.empty_environment(),
            signature,
        });
        let arguments = self.state.session.store.pack([element]);
        self.state.session.store.intern(Term::Application {
            family,
            arguments,
            category: Category::Type,
        })
    }
    pub fn same(&self, a: TermId, b: TermId) -> bool {
        self.state.session.store.equivalent(a, b)
    }
    pub fn typed(&mut self, at: &'a Value) -> Option<TermId> {
        let ty = self.resolve_type_at(at, self.scope, self.environment)?;
        if self.state.session.store.contains_dependent(ty) {
            if self.state.abstract_schema_type(ty) {
                self.state.usage_type(self.owner, self.environment, ty);
                return Some(ty);
            }
            self.defer(ty, at, "<runtime type>");
            return None;
        }
        let canonical = self.state.canonical_type(ty);
        if self
            .state
            .context(canonical)
            .is_some_and(|(symbol, _)| self.state.session.core.symbol(symbol).kind() == Kind::Null)
        {
            self.state.usage_type(self.owner, self.environment, ty);
            return Some(ty);
        }
        if !matches!(
            self.state.session.store.category(ty),
            Some(Category::Type | Category::Record | Category::Intent)
        ) {
            self.fail(
                at,
                "E_SCHEMA_TYPE",
                "runtime signature requires a schema type",
            );
            return None;
        }
        if !self.state.supported_resource_type_in(ty, self.environment) {
            self.fail(
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "runtime signature type contract is not supported",
            );
            return None;
        }
        self.state.usage_type(self.owner, self.environment, ty);
        Some(ty)
    }
    pub fn parameters(&mut self, at: &'a Value) -> bool {
        let g = self.state.session.core.grammar();
        let mut valid = true;
        for param in nodes(at).filter(|p| g.rule(p) == "parameter") {
            let parts: Vec<_> = nodes(param).collect();
            if parts.len() < 2 {
                self.fail(
                    param,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "parameter lacks a type",
                );
                valid = false;
                continue;
            }
            let Some(ty) = self.typed(parts[1]) else {
                valid = false;
                continue;
            };
            let name = first_text(parts[0]).unwrap_or_default().to_owned();
            let parameter_name = name.clone();
            let mut default_root = None;
            for extra in parts.into_iter().skip(2) {
                if g.rule(extra) == "field_block" {
                    self.fail(
                        extra,
                        "E_NATIVE_REPORT_UNSUPPORTED",
                        "runtime parameter field policies are not supported",
                    );
                    valid = false;
                } else if let Some((_, id)) = self.expression_expected(extra, ty) {
                    default_root = Some(id);
                } else {
                    valid = false;
                }
            }
            self.locals.insert(name, LocalSlot { syntax: param, ty });
            self.parameters.push(super::callable_checks::ParameterFact {
                syntax: param,
                name: parameter_name,
                declared_type: ty,
                default_root,
            });
        }
        valid
    }
    fn remember_failure(&mut self, diagnostic: &Diagnostic) {
        self.state
            .callable_failures
            .entry((self.owner, self.environment))
            .or_insert_with(|| std::rc::Rc::new(diagnostic.clone()));
    }
    fn resolve_type_at(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Option<TermId> {
        let result = self
            .state
            .session
            .resolve_type_scheduled(at, scope, environment);
        if let Err(diagnostic) = &result {
            self.remember_failure(diagnostic);
        }
        self.state.observe_resolution(at, scope, result)
    }
    fn inherit_failure(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        if let Some(cause) = self
            .state
            .callable_failures
            .get(&(symbol, environment))
            .cloned()
        {
            self.state
                .callable_failures
                .entry((self.owner, self.environment))
                .or_insert(cause);
        }
    }
    fn resolve_runtime(&mut self, at: &'a Value) -> Option<TermId> {
        let mut result = self
            .state
            .session
            .resolve_scheduled(at, self.scope, self.environment);
        let validation_name = self.locals.contains_key("$")
            && spine(self.state.session.core.grammar(), at)
                .ok()
                .flatten()
                .and_then(|view| view.name)
                == Some("value");
        if validation_name {
            if let Err(diagnostic) = &mut result {
                if diagnostic.code == "E_NAME"
                    && diagnostic.message == "unresolved identifier value"
                {
                    diagnostic
                        .message
                        .push_str("; use $ for the validation input");
                }
            }
        }
        if let Err(diagnostic) = &result {
            self.remember_failure(diagnostic);
        }
        self.state.observe_resolution(at, self.scope, result)
    }
    fn defer(&mut self, term: TermId, at: &Value, role: &str) {
        self.state.defer_reference(self.owner, term, at, role);
        self.state
            .callable_deferred
            .insert((self.owner, self.environment));
    }
    pub fn boolean(&mut self, at: &'a Value) -> Option<(TermId, usize)> {
        self.expression(at)
    }
    pub fn expression(&mut self, at: &'a Value) -> Option<(TermId, usize)> {
        self.expression_with_expected(at, None)
    }
    pub fn expression_expected(
        &mut self,
        at: &'a Value,
        expected: TermId,
    ) -> Option<(TermId, usize)> {
        self.expression_with_expected(at, Some(expected))
    }
    fn expression_with_expected(
        &mut self,
        at: &'a Value,
        expected: Option<TermId>,
    ) -> Option<(TermId, usize)> {
        if self.depth >= self.state.session.store.max_depth {
            self.fail(at, "E_DEPTH", "runtime expression depth exceeded");
            return None;
        }
        self.depth += 1;
        let result = self.inner(at, expected);
        self.depth -= 1;
        result
    }
    pub(super) fn fact(
        &mut self,
        at: &'a Value,
        ty: TermId,
        children: Vec<usize>,
        reference: Option<TermId>,
        local: Option<&'a Value>,
    ) -> (TermId, usize) {
        let id = self.state.runtime_facts.len();
        let kind = self.state.session.core.grammar().rule(at);
        let application_frame =
            self.state
                .concept_application_frame_for_owner(at, self.environment, self.owner);
        let application = application_frame
            .and_then(|frame| self.state.session.source_application_frame(frame))
            .and_then(|frame| frame.application)
            .or_else(|| self.state.concept_application_witness(at, self.environment));
        let view_role = if application.is_some() {
            ExpressionViewRole::ConceptApplication
        } else if reference.is_some() && kind == "postfix_part" && crate::cst::has_token(at, "(") {
            ExpressionViewRole::Call
        } else if (reference.is_some() || local.is_some())
            && matches!(kind, "path" | "identifier" | "type_ref" | "callable_path")
        {
            ExpressionViewRole::Name
        } else {
            ExpressionViewRole::Structural
        };
        let result_role = if reference == Some(ty) {
            ExpressionResultRole::ResolvedReference
        } else {
            ExpressionResultRole::DataType
        };
        self.state.runtime_facts.push(ExpressionFact {
            syntax: at,
            scope: self.scope,
            environment: self.environment,
            owner: self.owner,
            children,
            reference,
            application,
            application_frame,
            role_owner: None,
            result_type: Some(ty),
            result_role,
            view_role,
            local,
        });
        (ty, id)
    }
    fn value_type(&mut self, term: TermId, at: &'a Value) -> Option<TermId> {
        if let Term::Constant { ty, .. } = *self
            .state
            .session
            .store
            .term(self.state.session.store.unalias(term))
        {
            return Some(ty);
        }
        if let Term::Variable { symbol, .. } = *self
            .state
            .session
            .store
            .term(self.state.session.store.unalias(term))
        {
            if let crate::declarations::model::Entity::Formal(formal) =
                &self.state.session.core.symbol(symbol).entity
            {
                if formal.role
                    == crate::declarations::model::FormalRole::Tagged(
                        crate::declarations::kinds::ParameterKind::Value,
                    )
                {
                    if let Some(typed) = formal.constraint {
                        return self.resolve_type_at(
                            typed,
                            formal.constraint_scope,
                            self.environment,
                        );
                    }
                    self.defer(term, at, "<runtime value type>");
                    return None;
                }
            }
        }
        if let Some(ty) = self.state.session.pending_concept_result_type(term) {
            return Some(ty);
        }
        if self.state.session.store.contains_dependent(term)
            && !self.state.abstract_schema_type(term)
        {
            self.defer(term, at, "<runtime reference>");
            return None;
        }
        let Some((symbol, env)) = self.state.context(term) else {
            return Some(term);
        };
        let env = if env == self.state.session.store.empty_environment() {
            self.state
                .session
                .declaration_environment(symbol, self.environment)
        } else {
            env
        };
        if let Some(ty) = self.state.session.synthetic_field_type(symbol, env) {
            return Some(ty);
        }
        let view = self.state.session.core.symbol(symbol);
        let kind = view.kind();
        let scope = view.scope;
        if kind == Kind::EnumVariant {
            return self.state.enum_type(term, self.environment);
        }
        let typed = view.declaration().and_then(|d| d.declared_type);
        let optional = kind == Kind::Field
            && view
                .origin
                .node()
                .is_some_and(|node| self.state.field_optional(node));
        if let Some(typed) = typed {
            let ty = self.resolve_type_at(typed, scope, env)?;
            return Some(if optional { self.optional_type(ty) } else { ty });
        }
        if matches!(
            kind,
            Kind::Predicate
                | Kind::Policy
                | Kind::Derived
                | Kind::Operation
                | Kind::Query
                | Kind::Question
                | Kind::Method
                | Kind::Function
        ) {
            self.state.check(symbol, env);
            if self.state.check_failures.contains(&(symbol, env))
                || self.state.callable_failures.contains_key(&(symbol, env))
            {
                self.inherit_failure(symbol, env);
            }
        }
        Some(term)
    }
    fn inner(&mut self, at: &'a Value, expected: Option<TermId>) -> Option<(TermId, usize)> {
        let g = self.state.session.core.grammar();
        let kind = g.rule(at);
        if kind == "every_expr" {
            let parts: Vec<_> = nodes(at).collect();
            if parts.len() != 3 {
                self.fail(
                    at,
                    "E_UNSUPPORTED_REFERENCE_CONTEXT",
                    "every expression has unsupported syntax",
                );
                return None;
            }
            let name = first_text(parts[0]).unwrap_or_default().to_owned();
            let (container, container_root) = self.expression(parts[1])?;
            let container_shape = self.state.resource_shape_type(container, self.environment);
            let constructor = match self.state.session.store.term(container_shape) {
                Term::Application {
                    family, arguments, ..
                } => Some((
                    *family,
                    self.state.session.store.elements(*arguments).next(),
                )),
                Term::PendingApplication { family, segments } if segments.len() == 1 => {
                    match segments[0] {
                        crate::templates::Segment::Known(pack) => {
                            Some((*family, self.state.session.store.elements(pack).next()))
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            let element = constructor.and_then(|(family, element)| {
                self.state
                    .resource_family_context(family)
                    .filter(|(symbol, _)| {
                        matches!(
                            self.state.session.core.symbol(*symbol).name.as_str(),
                            "list" | "set" | "optional" | "identity"
                        )
                    })
                    .and(element)
            });
            let relation = self.state.context(container_shape).filter(|(symbol, _)| {
                matches!(
                    self.state.session.core.symbol(*symbol).kind(),
                    Kind::Target | Kind::Source | Kind::View
                )
            });
            let previous = self.locals.remove(&name);
            let previous_relation = self.relation_locals.remove(&name);
            let bound = if relation.is_some() {
                if let Some(fact) = self.state.relation_fact(container_shape, parts[1]) {
                    self.bind_relation(name.clone(), parts[0], container_shape, fact.row);
                    true
                } else {
                    false
                }
            } else if let Some(element) = element {
                self.locals.insert(
                    name.clone(),
                    LocalSlot {
                        syntax: parts[0],
                        ty: element,
                    },
                );
                true
            } else {
                false
            };
            let body = if bound {
                self.expression(parts[2])
            } else {
                None
            };
            self.locals.remove(&name);
            self.relation_locals.remove(&name);
            if let Some(previous) = previous {
                self.locals.insert(name.clone(), previous);
            }
            if let Some(previous) = previous_relation {
                self.relation_locals.insert(name, previous);
            }
            if !bound {
                if self.state.session.store.contains_dependent(container) {
                    self.defer(container, at, "<iteration element>");
                } else {
                    self.fail(
                        parts[1],
                        "E_BINDER_TYPE",
                        "cannot determine iteration element type",
                    );
                }
                return None;
            }
            let (_, body_root) = body?;
            let boolean = self.builtin("Boolean");
            return Some(self.fact(at, boolean, vec![container_root, body_root], None, None));
        }
        if kind == "validation_input" {
            if let Some(local) = self.locals.get("$").copied() {
                return Some(self.fact(at, local.ty, vec![], None, Some(local.syntax)));
            }
            self.fail(
                at,
                "E_VALIDATION_INPUT",
                "$ is only available in a type or intent validation expression",
            );
            return None;
        }
        if matches!(kind, "query_block" | "query_selection" | "query_clauses") {
            return self.relation_query(at, None, &[]);
        }
        if kind == "null" {
            let symbol = self
                .state
                .session
                .core
                .intrinsic("null")
                .expect("registered runtime null intrinsic");
            let ty = self.state.session.store.intern(Term::Nominal {
                symbol,
                category: Category::Value,
            });
            return Some(self.fact(at, ty, vec![], None, None));
        }
        if matches!(kind, "number" | "string" | "true" | "false") {
            let ty = self.builtin(match kind {
                "number" => "Integer",
                "string" => "Text",
                _ => "Boolean",
            });
            return Some(self.fact(at, ty, vec![], None, None));
        }
        if matches!(
            kind,
            "name" | "identifier" | "path" | "postfix" | "type_ref"
        ) {
            let view = match spine(g, at) {
                Ok(Some(view)) => view,
                _ => {
                    self.fail(
                        at,
                        "E_NATIVE_REPORT_UNSUPPORTED",
                        "unsupported runtime reference shape",
                    );
                    return None;
                }
            };
            let contextual_root = if let (Some(expected), Some(name)) = (expected, view.name) {
                if let Some(enum_type) = self.state.enum_type(expected, self.environment) {
                    let result = self.state.session.resolve_member_scheduled(
                        enum_type,
                        name,
                        view.root,
                        self.scope,
                        self.environment,
                    );
                    match result {
                        Ok(term) => {
                            let term =
                                self.state
                                    .observe_resolution(view.root, self.scope, Ok(term))?;
                            self.state
                                .usage_edge(self.owner, self.environment, term, view.root);
                            Some((term, enum_type))
                        }
                        Err(diagnostic) if diagnostic.code == "E_MEMBER" => None,
                        Err(diagnostic) => {
                            self.remember_failure(&diagnostic);
                            self.state
                                .observe_resolution(view.root, self.scope, Err(diagnostic));
                            return None;
                        }
                    }
                } else {
                    None
                }
            } else {
                None
            };
            let root_reference = if let Some((reference, _)) = contextual_root {
                Some(reference)
            } else if !view.name.is_some_and(|name| self.locals.contains_key(name))
                && view
                    .steps
                    .iter()
                    .any(|step| matches!(step, Step::Member { .. }))
            {
                Some(self.resolve_runtime(view.root)?)
            } else {
                None
            };
            let root_context_slot = root_reference.filter(|root| {
                self.state
                    .context(*root)
                    .is_some_and(|(symbol, _)| self.state.is_required_context(symbol))
            });
            let plain_members = !view.steps.is_empty()
                && view
                    .steps
                    .iter()
                    .all(|step| matches!(step, Step::Member { .. }));
            // Entire static/template references go through the scheduler intact.
            if !view.steps.iter().any(|s| matches!(s, Step::Runtime { .. }))
                && !view.name.is_some_and(|name| self.locals.contains_key(name))
                && root_context_slot.is_none()
                && !plain_members
                && contextual_root.is_none()
            {
                let reference = self.resolve_runtime(at)?;
                self.state
                    .usage_edge(self.owner, self.environment, reference, at);
                let ty = self.value_type(reference, at)?;
                return Some(self.fact(at, ty, vec![], Some(reference), None));
            }
            let scheduled_root = if let Some((reference, _)) = contextual_root {
                Some(reference)
            } else if view.name.is_some_and(|name| self.locals.contains_key(name)) {
                None
            } else if let Some(root) = root_reference {
                Some(root)
            } else {
                Some(self.resolve_runtime(view.root)?)
            };
            if let Some(mut pending) = scheduled_root.filter(|term| {
                self.state.session.store.contains_dependent(*term)
                    && !self.state.abstract_schema_type(*term)
            }) {
                for step in &view.steps {
                    match step {
                        Step::Member { at: part, name } => {
                            let result = self.state.session.resolve_member_scheduled(
                                pending,
                                name,
                                part,
                                self.scope,
                                self.environment,
                            );
                            if let Err(diagnostic) = &result {
                                self.remember_failure(diagnostic);
                            }
                            pending = self.state.observe_resolution(part, self.scope, result)?;
                        }
                        Step::Runtime { at: part } => {
                            for argument in nodes(part) {
                                self.expression(argument);
                            }
                        }
                        _ => {}
                    }
                }
                self.defer(pending, at, "<runtime reference>");
                return None;
            }
            let root_local = if contextual_root.is_none() {
                view.name
                    .and_then(|name| self.locals.get(name))
                    .map(|slot| slot.syntax)
            } else {
                None
            };
            let mut final_callee = None;
            let mut role_owner = None;
            let (mut current, mut child, mut reference) = if let Some((reference, ty)) =
                contextual_root
            {
                let (_, id) = self.fact(view.root, ty, vec![], Some(reference), None);
                (ty, id, Some(reference))
            } else if let Some(local) = view.name.and_then(|name| self.locals.get(name)).copied() {
                let reference = view
                    .name
                    .and_then(|name| self.relation_locals.get(name))
                    .map(|(relation, _)| *relation);
                let (ty, id) =
                    self.fact(view.root, local.ty, vec![], reference, Some(local.syntax));
                (ty, id, reference)
            } else {
                let term = scheduled_root?;
                self.state
                    .usage_edge(self.owner, self.environment, term, view.root);
                let ty = self.value_type(term, view.root)?;
                let (_, id) = self.fact(view.root, ty, vec![], Some(term), None);
                (ty, id, Some(term))
            };
            for step in &view.steps {
                match step {
                    Step::Member { at: part, .. } => {
                        let slot = reference.filter(|term| {
                            self.state
                                .context(*term)
                                .is_some_and(|(symbol, _)| self.state.is_required_context(symbol))
                        });
                        role_owner = slot;
                        let receiver = if let Some(reference) = reference {
                            let relation_row = view
                                .name
                                .and_then(|name| self.relation_locals.get(name))
                                .filter(|(relation, _)| *relation == reference)
                                .map(|(_, row)| *row);
                            if let Some(row) = relation_row {
                                if self.state.context(reference).is_some_and(|(symbol, _)| {
                                    matches!(
                                        self.state.session.core.symbol(symbol).kind(),
                                        Kind::Target | Kind::Source | Kind::View
                                    )
                                }) {
                                    reference
                                } else {
                                    row
                                }
                            } else if self.state.context(reference).is_some_and(|(symbol, _)| {
                                matches!(
                                    self.state.session.core.symbol(symbol).kind(),
                                    Kind::Field
                                        | Kind::Member
                                        | Kind::Derived
                                        | Kind::Host
                                        | Kind::EnumVariant
                                )
                            }) {
                                current
                            } else {
                                reference
                            }
                        } else {
                            current
                        };
                        let receiver = self.state.resource_shape_type(receiver, self.environment);
                        let receiver_application = match *self.state.session.store.term(receiver) {
                            Term::Application {
                                family, arguments, ..
                            } => Some((family, arguments)),
                            _ => None,
                        };
                        let receiver = if let Some((family, arguments)) = receiver_application {
                            if self.state.resource_family_context(family).is_some_and(
                                |(symbol, _)| {
                                    self.state.session.core.symbol(symbol).name == "identity"
                                },
                            ) {
                                self.state
                                    .session
                                    .store
                                    .elements(arguments)
                                    .next()
                                    .unwrap_or(receiver)
                            } else {
                                receiver
                            }
                        } else {
                            receiver
                        };
                        let Step::Member { name, .. } = step else {
                            unreachable!()
                        };
                        let result = self.state.session.resolve_member_scheduled(
                            receiver,
                            name,
                            part,
                            self.scope,
                            self.environment,
                        );
                        if let Err(diagnostic) = &result {
                            self.remember_failure(diagnostic);
                        }
                        let term = self.state.observe_resolution(part, self.scope, result)?;
                        if !self.state.context(term).is_some_and(|(symbol, _)| {
                            self.state.session.core.symbol(symbol).kind() == Kind::Method
                        }) {
                            role_owner = None;
                        }
                        if let Some(slot) = role_owner {
                            self.state.usage_context_method(
                                self.owner,
                                self.environment,
                                slot,
                                term,
                                part,
                            );
                        } else {
                            self.state
                                .usage_edge(self.owner, self.environment, term, part);
                        }
                        if self.state.session.store.contains_dependent(term)
                            && !self.state.abstract_schema_type(term)
                        {
                            for suffix in &view.steps {
                                if let Step::Runtime { at: call } = suffix {
                                    for argument in nodes(call) {
                                        self.expression(argument);
                                    }
                                }
                            }
                            self.defer(term, at, "<runtime reference>");
                            return None;
                        }
                        current = self.value_type(term, part)?;
                        (_, child) = self.fact(part, current, vec![child], Some(term), None);
                        self.state.runtime_facts[child].role_owner = role_owner;
                        reference = Some(term);
                    }
                    Step::Runtime { at: part } => {
                        if !crate::cst::has_token(part, "(") {
                            self.fail(
                                part,
                                "E_NATIVE_REPORT_UNSUPPORTED",
                                "runtime suffix is not supported",
                            );
                            return None;
                        }
                        let Some(callee) = reference else {
                            self.fail(part, "E_CALL_KIND", "local runtime values are not callable");
                            return None;
                        };
                        let Some((symbol, env)) = self.state.context(callee) else {
                            self.fail(part, "E_CALL_KIND", "runtime target is not callable");
                            return None;
                        };
                        let env = if env == self.state.session.store.empty_environment() {
                            self.state
                                .session
                                .declaration_environment(symbol, self.environment)
                        } else {
                            env
                        };
                        let args: Vec<_> = nodes(part).collect();
                        let children = self.arguments(symbol, env, &args, part, child)?;
                        final_callee = Some((callee, symbol, env));
                        current = match self.state.callable_result(symbol, env, part) {
                            Some(ty) => ty,
                            None if self.state.callable_void.contains(&(symbol, env)) => {
                                self.fail(
                                    part,
                                    "E_CALL_VALUE",
                                    "operation does not return a value",
                                );
                                return None;
                            }
                            None => {
                                self.inherit_failure(symbol, env);
                                return None;
                            }
                        };
                        (_, child) = self.fact(part, current, children, Some(callee), None);
                        self.state.runtime_facts[child].result_role =
                            self.call_result_role(symbol, env);
                        self.state.runtime_facts[child].role_owner = role_owner;
                        if let Some(slot) = role_owner {
                            self.state.usage_context_method(
                                self.owner,
                                self.environment,
                                slot,
                                callee,
                                part,
                            );
                        }
                        reference = None;
                    }
                    _ => {
                        self.fail(
                            at,
                            "E_NATIVE_REPORT_UNSUPPORTED",
                            "runtime template/index suffix after a local or call is not supported",
                        );
                        return None;
                    }
                }
            }
            let terminal_call = matches!(view.steps.last(), Some(Step::Runtime { .. }));
            let local = if view.steps.is_empty() {
                root_local
            } else {
                None
            };
            let result = self.fact(at, current, vec![child], reference, local);
            self.state.runtime_facts[result.1].role_owner = role_owner;
            if terminal_call {
                if let Some((callee, symbol, env)) = final_callee {
                    self.state.runtime_facts[result.1].reference = Some(callee);
                    self.state.runtime_facts[result.1].view_role = ExpressionViewRole::Call;
                    self.state.runtime_facts[result.1].result_role =
                        self.call_result_role(symbol, env);
                    self.state.runtime_facts[child].view_role = ExpressionViewRole::Structural;
                }
            } else if reference.is_none() && local.is_none() {
                self.state.runtime_facts[result.1].result_role =
                    self.state.runtime_facts[child].result_role;
            }
            return Some(result);
        }
        if kind == "list_literal" {
            let mut checked = Vec::new();
            for item in nodes(at) {
                checked.push(self.expression_with_expected(item, expected)?);
            }
            let Some((element, _)) = checked.first().copied() else {
                self.fail(
                    at,
                    "E_INFERENCE",
                    "empty list needs an expected element contract",
                );
                return None;
            };
            let ty = self.list_type(element);
            return Some(self.fact(
                at,
                ty,
                checked.into_iter().map(|(_, id)| id).collect(),
                None,
                None,
            ));
        }
        let parts: Vec<_> = nodes(at).collect();
        if matches!(
            kind,
            "boolean_sequence" | "grouped" | "argument" | "ordered_expr" | "filtered_expr"
        ) && parts.len() == 1
        {
            let (ty, id) = self.expression_with_expected(parts[0], expected)?;
            let result = self.fact(at, ty, vec![id], None, None);
            self.state.runtime_facts[result.1].result_role =
                self.state.runtime_facts[id].result_role;
            return Some(result);
        }
        if kind == "argument" && !parts.is_empty() {
            let (ty, id) = self.expression_with_expected(*parts.last()?, expected)?;
            let result = self.fact(at, ty, vec![id], None, None);
            self.state.runtime_facts[result.1].result_role =
                self.state.runtime_facts[id].result_role;
            return Some(result);
        }
        if matches!(
            kind,
            "sum"
                | "product"
                | "negate"
                | "concatenation"
                | "comparison"
                | "not_expr"
                | "boolean_sequence"
                | "condition_block"
                | "conditional"
        ) {
            let mut checked = Vec::new();
            for part in parts {
                if g.rule(part) != "boolean_operator" {
                    let context = if kind == "comparison" {
                        checked.first().map(|(ty, _)| *ty)
                    } else if kind == "conditional" && checked.is_empty()
                        || kind == "boolean_sequence"
                    {
                        None
                    } else {
                        expected
                    };
                    checked.push(self.expression_with_expected(part, context)?);
                }
            }
            if checked.is_empty() {
                self.fail(
                    at,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "empty runtime expression",
                );
                return None;
            }
            let boolean = self.builtin("Boolean");
            let ty = match kind {
                "comparison" => boolean,
                "not_expr" | "boolean_sequence" | "condition_block" => boolean,
                "conditional" => {
                    if checked.len() != 3 {
                        self.fail(
                            at,
                            "E_UNSUPPORTED_REFERENCE_CONTEXT",
                            "conditional expression has unsupported shape",
                        );
                        return None;
                    }
                    checked[1].0
                }
                _ => checked.last()?.0,
            };
            let result_role = match kind {
                "comparison" | "not_expr" | "boolean_sequence" | "condition_block" => {
                    ExpressionResultRole::DataType
                }
                "conditional" => self.state.runtime_facts[checked[1].1].result_role,
                _ => self.state.runtime_facts[checked.last()?.1].result_role,
            };
            let result = self.fact(
                at,
                ty,
                checked.into_iter().map(|(_, id)| id).collect(),
                None,
                None,
            );
            self.state.runtime_facts[result.1].result_role = result_role;
            return Some(result);
        }
        self.fail(
            at,
            "E_UNSUPPORTED_REFERENCE_CONTEXT",
            &format!("runtime reference semantics not implemented for {kind}"),
        );
        None
    }
    fn call_result_role(&self, symbol: SymbolId, env: EnvironmentId) -> ExpressionResultRole {
        let view = self.state.session.core.symbol(symbol);
        if matches!(
            view.kind(),
            Kind::Predicate | Kind::Policy | Kind::BuiltinFunction | Kind::Query | Kind::Question
        ) || view
            .declaration()
            .is_some_and(|d| d.declared_type.is_some())
        {
            return ExpressionResultRole::DataType;
        }
        self.state
            .callable_facts
            .get(&(symbol, env))
            .and_then(|fact| fact.body_root)
            .map(|root| self.state.runtime_facts[root].result_role)
            .unwrap_or(ExpressionResultRole::DataType)
    }
    fn arguments(
        &mut self,
        symbol: SymbolId,
        env: EnvironmentId,
        args: &[&'a Value],
        at: &'a Value,
        receiver: usize,
    ) -> Option<Vec<usize>> {
        let view = self.state.session.core.symbol(symbol);
        let scope = view.scope;
        if view.kind() == Kind::BuiltinFunction {
            let mut children = vec![receiver];
            for argument in args {
                children.push(self.expression(argument)?.1);
            }
            return Some(children);
        }
        let Some(node) = view.origin.node() else {
            self.fail(at, "E_RETURN_CONTRACT", "callable has no source signature");
            return None;
        };
        let g = self.state.session.core.grammar();
        let formals: Vec<_> = g
            .first(node, "parameters")
            .map(|p| nodes(p).collect())
            .unwrap_or_default();
        let mut bound = vec![false; formals.len()];
        let mut children = vec![receiver];
        for (position, arg) in args.iter().enumerate() {
            let label = g.first(arg, "name").and_then(first_text);
            let index = if let Some(label) = label {
                let Some(index) = formals
                    .iter()
                    .position(|formal| nodes(formal).next().and_then(first_text) == Some(label))
                else {
                    self.fail(arg, "E_CONSTRAINT", "unknown named call argument");
                    return None;
                };
                index
            } else {
                position
            };
            if index >= formals.len() {
                self.fail(arg, "E_CONSTRAINT", "too many call arguments");
                return None;
            }
            if bound[index] {
                self.fail(arg, "E_CONSTRAINT", "duplicate call argument");
                return None;
            }
            bound[index] = true;
            let formal = formals[index];
            let typed = nodes(formal).nth(1)?;
            let expected = self.resolve_type_at(typed, scope, env)?;
            // Ordinary calls retain the admitted frontend contract: resolve the
            // signature and type every operand. Assignability enforcement belongs
            // to the separately specified provider/support/typed collection checks.
            let (_, id) = self.expression_expected(arg, expected)?;
            children.push(id);
        }
        for (index, formal) in formals.iter().enumerate() {
            if !bound[index] && !crate::cst::has_token(formal, "default") {
                self.fail(at, "E_CONSTRAINT", "missing call argument");
                return None;
            }
        }
        Some(children)
    }
}

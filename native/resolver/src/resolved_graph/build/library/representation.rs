//! Numeric representation admission. No codec or runtime guarantees.
use super::*;
use crate::cst::{child_tokens, first_text, has_token};
use garns_values::grid::Grid;

struct Domain {
    grid: Grid,
    epoch: String,
}

impl<'a> Library<'a> {
    pub(super) fn exact_primitive(&self, symbol: SymbolId) -> bool {
        self.primitive_domain(symbol)
            .is_some_and(|domain| !domain.grid.empty())
    }

    fn primitive_domain(&self, symbol: SymbolId) -> Option<Domain> {
        let g = self.session.core.grammar();
        let s = self.session.core.symbol(symbol);
        if s.kind() != Kind::Primitive {
            return None;
        }
        let mut props = std::collections::HashMap::new();
        for prop in g.named(s.origin.node()?, "primitive_property") {
            let mut tokens = descendant_tokens(prop).map(|t| t.text.as_str());
            if props
                .insert(tokens.next()?, tokens.collect::<String>())
                .is_some()
            {
                return None;
            }
        }
        if props.get("precision")? != "exact" {
            return None;
        }
        let tick = match props.get("unit")?.as_str() {
            "second" => 1_000_000_000,
            "millisecond" => 1_000_000,
            "microsecond" => 1_000,
            "nanosecond" => 1,
            _ => return None,
        };
        Some(Domain {
            grid: Grid::new(props.get("minimum")?, props.get("maximum")?, tick)?,
            epoch: props.remove("epoch")?,
        })
    }

    pub(super) fn catalogue(&mut self, id: SymbolId, env: EnvironmentId, at: &'a Value) {
        let g = self.session.core.grammar();
        for backend in g.named(at, "backend_decl") {
            let label = words(g.first(backend, "path").unwrap());
            for mapping in g.named(backend, "representation_default") {
                if self.selected || g.first(mapping, "expr_call").is_some() {
                    self.fail(
                        id,
                        mapping,
                        "E_NATIVE_REPORT_UNSUPPORTED",
                        "unchecked representation placement",
                    );
                    continue;
                }
                self.mapping(
                    id,
                    env,
                    g.first(mapping, "type_ref").unwrap(),
                    g.first(mapping, "path").unwrap(),
                    &label,
                );
            }
        }
    }

    pub(super) fn mapping(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        logical: &'a Value,
        implementation: &'a Value,
        backend: &str,
    ) {
        let scope = self
            .session
            .core
            .symbol(id)
            .members()
            .unwrap_or(self.session.core.symbol(id).scope);
        let result = (|| {
            let wanted = self.session.resolve_checked(logical, scope, env)?;
            let term = self.session.resolve_checked(implementation, scope, env)?;
            Ok::<_, QueryDiagnostics>((wanted, self.session.store.unalias(term)))
        })();
        let (wanted, mut offered) = match result {
            Ok(pair) => pair,
            Err(d) => {
                self.record(id, d);
                return;
            }
        };
        if crate::application::context(&mut self.session, offered)
            .is_some_and(|(s, _)| self.session.core.symbol(s).kind() == Kind::Module)
        {
            let support = (|| {
                let promised = self.session.executable_member(
                    offered,
                    implementation,
                    scope,
                    env,
                    "Logical",
                )?;
                let carrier = self.session.executable_member(
                    offered,
                    implementation,
                    scope,
                    env,
                    "Carrier",
                )?;
                let tag = self.session.executable_member(
                    offered,
                    implementation,
                    scope,
                    env,
                    "Backend",
                )?;
                let mut tag = self.session.store.unalias(tag);
                while let Term::Declared {
                    target,
                    transparent: true,
                    ..
                } = *self.session.store.term(tag)
                {
                    tag = self.session.store.unalias(target);
                }
                let field = self.session.executable_member(
                    tag,
                    implementation,
                    scope,
                    env,
                    "backend_name",
                )?;
                Ok::<_, QueryDiagnostics>((promised, carrier, field))
            })();
            let (promised, carrier, field) = match support {
                Ok(parts) => parts,
                Err(d) => {
                    self.record(id, d);
                    return;
                }
            };
            if !self.session.store.equivalent(wanted, promised) {
                self.fail(
                    id,
                    implementation,
                    "E_REPRESENTATION_TYPE",
                    "support logical type does not cover selected type",
                );
                return;
            }
            let g = self.session.core.grammar();
            let name = self.row(field, env).and_then(|(f, _)| {
                let s = self.session.core.symbol(f);
                if s.kind() != Kind::Field {
                    return None;
                }
                let mut defaults = g
                    .named(s.origin.node()?, "field_modifier")
                    .filter(|m| has_token(m, "default"));
                let literal = after_token(defaults.next()?, "default")?;
                if defaults.next().is_some() || descendant_tokens(literal).count() != 1 {
                    return None;
                }
                serde_json::from_str::<String>(first_text(literal)?).ok()
            });
            if name.as_deref() != Some(backend) {
                self.fail(
                    id,
                    implementation,
                    "E_REPRESENTATION_BACKEND",
                    "support requires a matching literal backend_name",
                );
                return;
            }
            offered = carrier;
        }
        let proof = (|| {
            let wanted = self.numeric_domain(wanted, env)?;
            let offered = self.numeric_domain(offered, env)?;
            if wanted.epoch != offered.epoch {
                return Err((
                    "E_REPRESENTATION_EPOCH",
                    "different epochs require a codec proof",
                ));
            }
            if !offered.grid.covers_range(&wanted.grid) {
                return Err((
                    "E_REPRESENTATION_RANGE",
                    "carrier does not cover the logical range",
                ));
            }
            if !offered.grid.aligned(&wanted.grid) {
                return Err((
                    "E_REPRESENTATION_PRECISION",
                    "carrier quantum loses logical values",
                ));
            }
            Ok(())
        })();
        if let Err((code, message)) = proof {
            self.fail(id, implementation, code, message);
        }
    }

    fn numeric_domain(
        &mut self,
        mut term: TermId,
        mut env: EnvironmentId,
    ) -> Result<Domain, Reason> {
        let g = self.session.core.grammar();
        let mut seen = HashSet::new();
        let mut declarations = HashSet::new();
        let mut revisits = 0usize;
        let mut constraints = vec![];
        let mut domain = loop {
            term = self.session.store.unalias(term);
            if !seen.insert((term, env)) {
                return Err(INVALID);
            }
            let (reference, target) = match *self.session.store.term(term) {
                Term::Declared {
                    reference, target, ..
                } => (reference, Some(target)),
                _ => (term, None),
            };
            let (owner, bound) = self.row(reference, env).ok_or(UNKNOWN)?;
            let s = self.session.core.symbol(owner);
            if s.kind() == Kind::Primitive {
                break self.primitive_domain(owner).ok_or(UNKNOWN)?;
            }
            if !matches!(s.kind(), Kind::Type | Kind::Intent | Kind::Format) {
                return Err(UNKNOWN);
            }
            let scope = s.members().unwrap_or(s.scope);
            let at = s.origin.node().ok_or(UNKNOWN)?;
            if has_token(at, "subset") {
                return Err(UNKNOWN);
            }
            let next = if let Some(target) = target {
                target
            } else {
                // A nominal intent can select another instantiation of
                // itself. The scheduler has already expanded declared aliases.
                // Bound fresh requests even when bindings never repeat.
                if !declarations.insert(owner) {
                    revisits += 1;
                    if revisits >= self.limit {
                        return Err(("E_LIMIT", "numeric domain expansion depth exceeded"));
                    }
                }
                let base = s
                    .declaration()
                    .and_then(|d| d.declared_type)
                    .ok_or(UNKNOWN)?;
                self.session
                    .resolve_scheduled(base, scope, bound)
                    .map_err(|_| INVALID)?
            };
            if let Some(req) = after_token(at, "requires") {
                if descendant_tokens(req).any(|t| t.text == "$") {
                    constraints.push((req, "$"));
                } else {
                    let predicate = self
                        .session
                        .resolve_scheduled(req, scope, bound)
                        .map_err(|_| UNKNOWN)?;
                    let (function, frame) = self.row(predicate, bound).ok_or(UNKNOWN)?;
                    let decl = self.session.core.symbol(function);
                    if decl.kind() != Kind::Predicate {
                        return Err(UNKNOWN);
                    }
                    let node = decl.origin.node().ok_or(UNKNOWN)?;
                    let mut params =
                        g.named(g.first(node, "parameters").ok_or(UNKNOWN)?, "parameter");
                    let arg = params.next().ok_or(UNKNOWN)?;
                    if params.next().is_some() {
                        return Err(UNKNOWN);
                    }
                    let arg_type = after_token(arg, ":").ok_or(UNKNOWN)?;
                    let input = self
                        .session
                        .resolve_scheduled(arg_type, decl.members().unwrap_or(decl.scope), frame)
                        .map_err(|_| UNKNOWN)?;
                    if !self.session.store.equivalent(next, input) {
                        return Err(UNKNOWN);
                    }
                    constraints.push((
                        after_token(node, "=").ok_or(UNKNOWN)?,
                        first_text(g.first(arg, "name").ok_or(UNKNOWN)?).ok_or(UNKNOWN)?,
                    ));
                }
            }
            term = next;
            env = bound;
        };
        while let Some((expr, variable)) = constraints.pop() {
            let mut todo = vec![expr];
            while let Some(node) = todo.pop() {
                match g.rule(node) {
                    "grouped" => todo.extend(nodes(node)),
                    "boolean_sequence" => {
                        for part in nodes(node) {
                            if !g.is(part, "boolean_operator") {
                                todo.push(part);
                            } else if first_text(part) != Some("and") {
                                return Err(UNKNOWN);
                            }
                        }
                    }
                    "comparison" => {
                        let mut parts = nodes(node);
                        let left = parts.next().ok_or(UNKNOWN)?;
                        let right = parts.next().ok_or(UNKNOWN)?;
                        if parts.next().is_some() {
                            return Err(UNKNOWN);
                        }
                        let op = child_tokens(node).next().ok_or(UNKNOWN)?.text.as_str();
                        let (op, value) = if words(left) == variable {
                            (op, right)
                        } else if words(right) == variable {
                            (
                                match op {
                                    "<" => ">",
                                    ">" => "<",
                                    "<=" => ">=",
                                    ">=" => "<=",
                                    "==" => "==",
                                    _ => return Err(UNKNOWN),
                                },
                                left,
                            )
                        } else {
                            return Err(UNKNOWN);
                        };
                        if !(g.is(value, "number")
                            || (g.is(value, "negate") && nodes(value).any(|n| g.is(n, "number"))))
                        {
                            return Err(UNKNOWN);
                        }
                        domain.grid.intersect(op, &words(value)).ok_or(UNKNOWN)?;
                    }
                    _ => return Err(UNKNOWN),
                }
            }
        }
        if domain.grid.empty() {
            return Err(INVALID);
        }
        Ok(domain)
    }
}
fn words(node: &Value) -> String {
    descendant_tokens(node).map(|t| t.text.as_str()).collect()
}
type Reason = (&'static str, &'static str);
const INVALID: Reason = ("E_REPRESENTATION_DOMAIN", "cyclic or empty numeric domain");
const UNKNOWN: Reason = (
    "E_UNPROVEN_DOMAIN",
    "exact numeric bounds require a separate proof",
);

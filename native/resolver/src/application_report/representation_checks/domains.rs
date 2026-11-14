use super::*;
impl<'s, 'a> State<'s, 'a> {
    pub(super) fn numeric_domain(
        &mut self,
        owner: SymbolId,
        term: TermId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> Option<NumericDomain> {
        let mut seen = HashSet::new();
        let mut declarations = HashSet::new();
        match self.numeric_domain_inner(term, env, &mut seen, &mut declarations, 0) {
            Ok(domain) => Some(domain),
            Err(error) => {
                let related = self
                    .context(term)
                    .map(|(symbol, _)| vec![symbol])
                    .unwrap_or_default();
                self.representation_error(owner, at, error, &related);
                None
            }
        }
    }
    fn numeric_domain_inner(
        &mut self,
        term: TermId,
        inherited: EnvironmentId,
        seen: &mut HashSet<(SymbolId, EnvironmentId)>,
        declarations: &mut HashSet<SymbolId>,
        mut revisits: usize,
    ) -> Result<NumericDomain, DomainError> {
        let Some((symbol, mut env)) = self.context(term) else {
            return Err(DomainError::new(
                "E_UNPROVEN_DOMAIN",
                "no declared numeric domain for this reference",
            ));
        };
        if env == self.session.store.empty_environment() {
            env = self.session.declaration_environment(symbol, inherited);
        }
        if !declarations.insert(symbol) {
            revisits += 1;
        }
        if !seen.insert((symbol, env)) || revisits >= 32 {
            return Err(DomainError::new(
                "E_REPRESENTATION_DOMAIN",
                "cyclic or unproved numeric domain",
            ));
        }
        let view = self.session.core.symbol(symbol);
        let kind = view.kind();
        let name = view.name.clone();
        let scope = view.members().unwrap_or(view.scope);
        let Some(at) = view.origin.node() else {
            return Err(DomainError::new(
                "E_UNPROVEN_DOMAIN",
                format!("no declared numeric domain for {name}"),
            ));
        };
        if kind == Kind::Primitive {
            if let Some(domain) = self.numeric_domains.get(&(symbol, env)) {
                return Ok(domain.clone());
            }
            return primitive_domain(self.session.core.grammar(), at);
        }
        if !matches!(kind, Kind::Type | Kind::Intent | Kind::Format) {
            return Err(DomainError::new(
                "E_UNPROVEN_DOMAIN",
                format!("no declared numeric domain for {name}"),
            ));
        }
        let carrier = if let Some(fact) = self.type_facts.get(&(symbol, env)) {
            Some(fact.carrier)
        } else {
            self.check(symbol, env);
            self.type_facts.get(&(symbol, env)).map(|fact| fact.carrier)
        };
        let carrier = if let Some(carrier) = carrier {
            carrier
        } else {
            let declared = self
                .session
                .core
                .symbol(symbol)
                .declaration()
                .and_then(|d| d.declared_type)
                .ok_or_else(|| {
                    DomainError::new("E_UNPROVEN_DOMAIN", "numeric type lacks a declared carrier")
                })?;
            self.resolve_type(declared, scope, env).ok_or_else(|| {
                DomainError::new(
                    "E_REPRESENTATION_DOMAIN",
                    "cyclic or unproved numeric domain",
                )
            })?
        };
        let mut domain = self.numeric_domain_inner(carrier, env, seen, declarations, revisits)?;
        if let Some(constraint) = after_token(at, "requires") {
            let g = self.session.core.grammar();
            let bounds = if let Ok(Some(view)) =
                crate::declarations::references::spine(g, constraint)
            {
                if view.steps.iter().all(|step| {
                    matches!(step, crate::declarations::references::Step::Member { .. })
                }) {
                    let predicate = self.resolve(constraint, scope, env).ok_or_else(|| {
                        DomainError::new("E_UNPROVEN_DOMAIN", "domain predicate cannot be resolved")
                    })?;
                    let (predicate, penv) = self.context(predicate).ok_or_else(|| {
                        DomainError::new("E_UNPROVEN_DOMAIN", "domain predicate has no declaration")
                    })?;
                    self.check(predicate, penv);
                    let p = self
                        .session
                        .core
                        .symbol(predicate)
                        .origin
                        .node()
                        .ok_or_else(|| {
                            DomainError::new("E_UNPROVEN_DOMAIN", "domain predicate has no body")
                        })?;
                    let parameters = g
                        .first(p, "parameters")
                        .map(|n| nodes(n).collect::<Vec<_>>())
                        .unwrap_or_default();
                    if parameters.len() != 1 {
                        return Err(DomainError::new(
                            "E_UNPROVEN_DOMAIN",
                            "domain predicate is not unary",
                        ));
                    }
                    let name = nodes(parameters[0])
                        .next()
                        .and_then(first_text)
                        .unwrap_or_default();
                    let body = nodes(p).last().ok_or_else(|| {
                        DomainError::new("E_UNPROVEN_DOMAIN", "domain predicate has no body")
                    })?;
                    interval(g, body, name, &domain.quantum)
                } else {
                    interval(g, constraint, "$", &domain.quantum)
                }
            } else {
                interval(g, constraint, "$", &domain.quantum)
            };
            let (low, high) = bounds.ok_or_else(|| {
                DomainError::new(
                    "E_UNPROVEN_DOMAIN",
                    "numeric predicate requires a separate proof",
                )
            })?;
            if let Some(low) = low {
                domain.minimum = domain.minimum.max(low);
            }
            if let Some(high) = high {
                domain.maximum = domain.maximum.min(high);
            }
        }
        if domain.minimum > domain.maximum {
            return Err(DomainError::new(
                "E_REPRESENTATION_DOMAIN",
                "numeric domain is empty",
            ));
        }
        Ok(domain)
    }
}
type Bounds = (Option<Rational>, Option<Rational>);
fn interval(
    g: crate::cst::Grammar<'_>,
    at: &Value,
    name: &str,
    quantum: &Rational,
) -> Option<Bounds> {
    let parts = nodes(at).collect::<Vec<_>>();
    let rule = g.rule(at);
    if matches!(rule, "boolean_sequence" | "plain_and") && parts.len() > 1 {
        let mut lo: Option<Rational> = None;
        let mut hi: Option<Rational> = None;
        for part in parts {
            if g.rule(part) == "boolean_operator" {
                if tokens(part) != "and" {
                    return None;
                }
                continue;
            }
            let (a, b) = interval(g, part, name, quantum)?;
            if let Some(a) = a {
                lo = Some(lo.map_or(a.clone(), |old| old.max(a)));
            }
            if let Some(b) = b {
                hi = Some(hi.map_or(b.clone(), |old| old.min(b)));
            }
        }
        return Some((lo, hi));
    }
    if rule == "comparison" && parts.len() == 2 {
        let mut operator = child_tokens(at)
            .find(|t| matches!(t.text.as_str(), "<" | "<=" | ">" | ">=" | "==" | "!="))
            .map(|t| t.text.as_str())?;
        let value = if tokens(parts[0]) == name {
            Rational::parse(&tokens(parts[1]))?
        } else if tokens(parts[1]) == name {
            operator = match operator {
                "<" => ">",
                ">" => "<",
                "<=" => ">=",
                ">=" => "<=",
                "==" => "==",
                _ => return None,
            };
            Rational::parse(&tokens(parts[0]))?
        } else {
            return None;
        };
        return match operator {
            ">=" => Some((Some(value.ceil().mul(quantum)), None)),
            ">" => Some((Some(value.floor().plus_one().mul(quantum)), None)),
            "<=" => Some((None, Some(value.floor().mul(quantum)))),
            "<" => Some((None, Some(value.ceil().minus_one().mul(quantum)))),
            "==" if value.is_integer() => {
                let value = value.mul(quantum);
                Some((Some(value.clone()), Some(value)))
            }
            "==" => Some((Some(quantum.clone()), Some(Rational::whole(0)))),
            _ => None,
        };
    }
    if parts.len() == 1 {
        return interval(g, parts[0], name, quantum);
    }
    None
}

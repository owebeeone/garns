//! Override parameter types are ordinary type-use and compatibility dependencies.
use super::*;

fn retain_final_clauses(
    s: &Session<'_>,
    own: &Value,
    base: &Value,
    site: u32,
) -> std::result::Result<(), UseFailure> {
    let tokens: Vec<_> = crate::cst::descendant_tokens(own)
        .map(|token| token.text.as_str())
        .collect();
    let mut pending = vec![base];
    while let Some(node) = pending.pop() {
        if matches!(
            s.core.grammar().rule(node),
            "authority_section" | "filter_section" | "rule_decl"
        ) {
            let clause: Vec<_> = crate::cst::descendant_tokens(node)
                .map(|token| token.text.as_str())
                .collect();
            if clause.first() == Some(&"final")
                && !tokens.windows(clause.len()).any(|window| window == clause)
            {
                return Err(error(
                    s,
                    site,
                    "E_FINAL_CLAUSE",
                    "override does not retain a final clause",
                ));
            }
        }
        pending.extend(nodes(node));
    }
    Ok(())
}

pub(in crate::templates::retained_selection) struct ContractPair {
    pub(in crate::templates::retained_selection) actual: TermId,
    pub(in crate::templates::retained_selection) expected: TermId,
    pub(super) evidence: crate::templates::uses::EvidenceId,
}

pub(in crate::templates::retained_selection) async fn validate<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    own: TermId,
    base: TermId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> std::result::Result<(), UseFailure> {
    for pair in requirements(context, key, host, own, base, site, uc, depth).await? {
        let compatible = super::super::source_contract::compatible(
            context,
            key,
            host,
            pair.actual,
            pair.expected,
            site,
            depth + 1,
        )
        .await
        .map_err(|diagnostic| UseFailure {
            diagnostic,
            cause: FailureCause::Ordinary(pair.evidence),
        })?;
        if !compatible {
            let mut failure = error(
                &host.borrow(),
                site,
                "E_OVERRIDE_CONTRACT",
                "incompatible override type contract",
            );
            failure.cause = FailureCause::Ordinary(pair.evidence);
            return Err(failure);
        }
    }
    Ok(())
}

pub(in crate::templates::retained_selection) async fn requirements<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    own: TermId,
    base: TermId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> std::result::Result<Vec<ContractPair>, UseFailure> {
    let kind = {
        let s = host.borrow();
        let Term::Bound { symbol, .. } = *s.store.term(own) else {
            unreachable!()
        };
        s.core.symbol(symbol).kind()
    };
    let mut obligations = Vec::new();
    if matches!(kind, Kind::Source | Kind::View) {
        obligations.extend(
            super::collection_contract::requirements(
                context,
                key,
                host,
                own,
                base,
                site,
                uc,
                depth + 1,
            )
            .await?,
        );
    }
    if kind == Kind::Type {
        let mut types = Vec::with_capacity(2);
        let mut evidence = Vec::with_capacity(2);
        for term in [own, base] {
            let (symbol, environment) = {
                let s = host.borrow();
                let Term::Bound {
                    symbol,
                    environment,
                    ..
                } = *s.store.term(term)
                else {
                    unreachable!()
                };
                (symbol, environment)
            };
            if !host.borrow().core.symbol(symbol).formals.is_empty() {
                let output = super::super::source_task::request(
                    context,
                    key,
                    host,
                    super::super::source_task::Source::Signature(symbol, site),
                    environment,
                    depth + 1,
                )
                .await
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(host.borrow().uses.closed()),
                })?;
                let Output::Signature(result) = output.as_ref() else {
                    unreachable!()
                };
                result.clone().map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(host.borrow().uses.closed()),
                })?;
            }
            let id = request(
                context,
                key,
                host,
                UseOp::Alias(symbol, site),
                environment,
                uc,
                depth + 1,
            )
            .await?;
            let value = host.borrow().uses.get(id);
            types.push(value.term);
            evidence.push(value.type_evidence);
        }
        let evidence = host.borrow_mut().uses.join(evidence[0], evidence[1]);
        obligations.push(ContractPair {
            actual: types[0],
            expected: types[1],
            evidence,
        });
        return Ok(obligations);
    }
    let (left, right) = {
        let s = host.borrow();
        let signature = |term| {
            let Term::Bound {
                symbol,
                environment,
                ..
            } = *s.store.term(term)
            else {
                unreachable!()
            };
            let view = s.core.symbol(symbol);
            let node = view.origin.node().expect("authored override");
            let parameters = s.core.grammar().first(node, "parameters");
            let mut types = Vec::new();
            if let Some(parameters) = parameters {
                for parameter in
                    nodes(parameters).filter(|node| s.core.grammar().rule(node) == "parameter")
                {
                    types.push(nodes(parameter).nth(1));
                }
            }
            (
                environment,
                view.members().unwrap_or(view.scope),
                parameters.is_some(),
                types,
                crate::cst::after_token(node, "throws"),
                view.declaration()
                    .and_then(|declaration| declaration.declared_type),
                node,
            )
        };
        (signature(own), signature(base))
    };
    if left.2 != right.2 || left.3.len() != right.3.len() || left.4.is_some() != right.4.is_some() {
        return Err(error(
            &host.borrow(),
            site,
            "E_OVERRIDE_CONTRACT",
            "incompatible override parameter or throws contract",
        ));
    }
    if left.5.is_some() != right.5.is_some() {
        return Err(error(
            &host.borrow(),
            site,
            "E_OVERRIDE_CONTRACT",
            "override changes result contract presence",
        ));
    }
    let mut pairs = Vec::new();
    if let (Some(a), Some(b)) = (left.5, right.5) {
        pairs.push((a, b, false));
    }
    for (a, b) in left.3.into_iter().zip(right.3) {
        let (Some(a), Some(b)) = (a, b) else {
            return Err(error(
                &host.borrow(),
                site,
                "E_OVERRIDE_CONTRACT",
                "override parameter has no declared type",
            ));
        };
        pairs.push((a, b, true));
    }
    if let (Some(a), Some(b)) = (left.4, right.4) {
        pairs.push((a, b, true));
    }
    for (a, b, symmetric) in pairs {
        let mut types = Vec::with_capacity(2);
        for (node, scope, environment) in [(a, left.1, left.0), (b, right.1, right.0)] {
            let child = host.borrow_mut().source_site(node, scope);
            let id = request(
                context,
                key,
                host,
                UseOp::TypeReference(child),
                environment,
                uc,
                depth + 1,
            )
            .await?;
            let value = host.borrow().uses.get(id);
            types.push((value.term, value.type_evidence));
        }
        let evidence = host.borrow_mut().uses.join(types[0].1, types[1].1);
        let directions = if symmetric { 2 } else { 1 };
        for (actual, expected) in [(types[0].0, types[1].0), (types[1].0, types[0].0)]
            .into_iter()
            .take(directions)
        {
            obligations.push(ContractPair {
                actual,
                expected,
                evidence,
            });
        }
    }
    retain_final_clauses(&host.borrow(), left.6, right.6, site)?;
    Ok(obligations)
}

//! Numeric representation admission proves declared domains, never codec laws.
use super::*;
use crate::cst::{after_token, child_tokens, descendant_tokens, first_text, nodes, position};
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Origin, ScopeId};
mod catalogue;
mod configuration;
mod domains;
mod formats;
mod rational;
use rational::Rational;
#[derive(Clone)]
pub(crate) struct PrimitiveFact {
    pub base: Option<TermId>,
}

#[derive(Clone, Debug)]
pub(super) struct NumericDomain {
    minimum: Rational,
    maximum: Rational,
    quantum: Rational,
    epoch: String,
}
#[derive(Clone)]
struct DomainError {
    code: &'static str,
    message: String,
}
impl DomainError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}
impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_representation(&mut self, symbol: SymbolId, env: EnvironmentId) -> bool {
        let view = self.session.core.symbol(symbol);
        let kind = view.kind();
        let Some(at) = view.origin.node() else {
            return false;
        };
        let scope = view.scope;
        if kind == Kind::Primitive {
            let mut base = None;
            let mut valid = true;
            for property in nodes(at)
                .filter(|node| self.session.core.grammar().rule(node) == "primitive_property")
                .collect::<Vec<_>>()
            {
                if first_text(property) == Some("base") {
                    if let Some(path) = nodes(property).next() {
                        base = self.resolve_type(path, scope, env);
                        valid &= base.is_some();
                    }
                }
            }
            // Primitive identity is authored. Numeric coverage is a separate,
            // demand-driven fact and is never inferred from this marker.
            if !valid {
                return true;
            }
            self.opaque_types.insert((symbol, env));
            self.primitive_facts
                .insert((symbol, env), PrimitiveFact { base });
            if let Ok(domain) = primitive_domain(self.session.core.grammar(), at) {
                self.numeric_domains.insert((symbol, env), domain);
            }
            return true;
        }
        if kind == Kind::Format {
            self.check_format(symbol, env);
            return true;
        }
        if kind == Kind::RepresentationCatalogue {
            self.check_catalogue(symbol, env);
            return true;
        }
        if matches!(kind, Kind::Replica | Kind::Projection) {
            self.check_representation_copy(symbol, env);
            return true;
        }
        false
    }
    fn representation_error(
        &mut self,
        owner: SymbolId,
        at: &Value,
        failure: DomainError,
        related: &[SymbolId],
    ) {
        let mut diagnostic = error(
            failure.code,
            &failure.message,
            &self.session.core.note(owner).file,
        );
        (diagnostic.line, diagnostic.column) = position(at);
        diagnostic
            .related
            .extend(related.iter().map(|symbol| self.session.core.note(*symbol)));
        self.diagnostics.record(diagnostic);
    }
}
fn uid(session: &Session<'_>, symbol: SymbolId) -> String {
    let view = session.core.symbol(symbol);
    let (file, offset) = match view.origin {
        Origin::Builtin => ("<builtin>".to_owned(), 0),
        Origin::Node { node, .. } => (
            session.core.note(symbol).file,
            match node {
                Value::Tree(tree) => tree.span.map_or(0, |span| span.start.offset),
                Value::Token(token) => token.span.start.offset,
            },
        ),
    };
    format!("{file}:{offset}:{}:{}", view.kind().as_str(), view.name)
}
fn tokens(at: &Value) -> String {
    descendant_tokens(at)
        .map(|token| token.text.as_str())
        .collect()
}
fn primitive_domain(g: crate::cst::Grammar<'_>, at: &Value) -> Result<NumericDomain, DomainError> {
    let properties = nodes(at)
        .filter(|node| g.rule(node) == "primitive_property")
        .map(|node| {
            let mut texts = descendant_tokens(node);
            let name = texts.next().map(|t| t.text.as_str()).unwrap_or_default();
            (name, texts.map(|t| t.text.as_str()).collect::<String>())
        })
        .collect::<std::collections::HashMap<_, _>>();
    let fail = || {
        DomainError::new(
            "E_UNPROVEN_DOMAIN",
            "numeric carrier needs epoch/unit/minimum/maximum facts",
        )
    };
    let unit = properties.get("unit").ok_or_else(fail)?;
    let denominator = match unit.as_str() {
        "second" => "1",
        "millisecond" => "1000",
        "microsecond" => "1000000",
        "nanosecond" => "1000000000",
        _ => return Err(fail()),
    };
    let quantum = Rational::parse(&format!("1e-{}", denominator.len() - 1)).unwrap();
    let low = Rational::parse(properties.get("minimum").ok_or_else(fail)?).ok_or_else(fail)?;
    let high = Rational::parse(properties.get("maximum").ok_or_else(fail)?).ok_or_else(fail)?;
    let epoch = properties.get("epoch").ok_or_else(fail)?.clone();
    if properties.get("precision").map(String::as_str) != Some("exact") {
        return Err(DomainError::new(
            "E_UNPROVEN_DOMAIN",
            "numeric domain needs declared exact precision",
        ));
    }
    if !low.is_integer() || !high.is_integer() {
        return Err(DomainError::new(
            "E_UNPROVEN_DOMAIN",
            "numeric bounds must align with the declared unit",
        ));
    }
    if low > high {
        return Err(DomainError::new(
            "E_REPRESENTATION_DOMAIN",
            "numeric domain is empty",
        ));
    }
    Ok(NumericDomain {
        minimum: low.mul(&quantum),
        maximum: high.mul(&quantum),
        quantum,
        epoch,
    })
}

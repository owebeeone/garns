//! Closed proofs for stored constants. Unknown predicates, unresolved arms and
//! competing numeric destinations retain the normal admission path.
use super::*;
use std::cmp::Ordering;

// Signed significant digits times a symbolic power of ten. Never expand
// exponents or round to a machine float.
struct Exact {
    negative: bool,
    digits: String,
    shift: i128,
}

impl Exact {
    fn new(token: &str, negative: bool) -> Option<Self> {
        let (mantissa, exp) = token.split_once(['e', 'E']).unwrap_or((token, "0"));
        let (a, b) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let raw = [a, b].concat();
        let significant = raw.trim_start_matches('0');
        let digits = significant.trim_end_matches('0');
        if digits.is_empty() {
            return Some(Self {
                negative: false,
                digits: String::new(),
                shift: 0,
            });
        }
        let shift = exp
            .parse::<i128>()
            .ok()?
            .checked_sub(b.len() as i128)?
            .checked_add((significant.len() - digits.len()) as i128)?;
        Some(Self {
            negative,
            digits: digits.to_owned(),
            shift,
        })
    }

    fn compare(&self, other: &Self) -> Option<Ordering> {
        if self.negative != other.negative {
            return Some(other.negative.cmp(&self.negative));
        }
        let cmp = if self.digits.is_empty() || other.digits.is_empty() {
            self.digits.cmp(&other.digits)
        } else {
            self.shift
                .checked_add(self.digits.len() as i128)?
                .cmp(&other.shift.checked_add(other.digits.len() as i128)?)
                .then_with(|| self.digits.cmp(&other.digits))
        };
        Some(if self.negative { cmp.reverse() } else { cmp })
    }
}

impl<'a> Library<'a> {
    fn literal_decimal(&self, at: &'a Value) -> Option<Exact> {
        let (s, neg) = self.number_token(at)?;
        Exact::new(s, neg)
    }

    fn default_bound(&self, at: &'a Value, value: &Exact, text: bool) -> Option<bool> {
        let g = self.session.core.grammar();
        let mut work = vec![at];
        let mut valid = true;
        while let Some(next) = work.pop() {
            let expr = self.default_atom(next);
            if g.is(expr, "boolean_sequence") {
                for (i, child) in nodes(expr).enumerate() {
                    if i % 2 == 0 {
                        work.push(child);
                    } else if first_text(child) != Some("and") {
                        return None;
                    }
                }
                continue;
            }
            if !g.is(expr, "comparison") || nodes(expr).count() != 2 {
                return None;
            }
            let op = crate::cst::child_tokens(expr).next()?.text.as_str();
            let mut args = nodes(expr);
            let left = self.default_atom(args.next()?);
            let right = self.default_atom(args.next()?);
            let input = |v| {
                if text {
                    descendant_tokens(v)
                        .map(|t| t.text.as_str())
                        .eq(["length", "(", "$", ")"])
                } else {
                    g.is(v, "validation_input")
                }
            };
            let cmp = if input(left) {
                value.compare(&self.literal_decimal(right)?)?
            } else if input(right) {
                self.literal_decimal(left)?.compare(value)?
            } else if !text
                && g.is(left, "product")
                && nodes(left).count() == 2
                && crate::cst::child_tokens(left)
                    .map(|t| t.text.as_str())
                    .eq(["%"])
                && op == "=="
                && self.literal_decimal(right)?.digits.is_empty()
            {
                let mut parts = nodes(left);
                if !input(self.default_atom(parts.next()?)) {
                    return None;
                }
                let step = self.literal_decimal(parts.next()?)?;
                // For a power-of-ten divisor, divisibility depends only on
                // the least significant nonzero digit of the dividend.
                if step.digits != "1" {
                    return None;
                }
                valid &= value.digits.is_empty() || value.shift >= step.shift;
                continue;
            } else {
                return None;
            };
            valid &= match op {
                "==" => cmp.is_eq(),
                "!=" => !cmp.is_eq(),
                ">" => cmp.is_gt(),
                ">=" => cmp.is_ge(),
                "<" => cmp.is_lt(),
                "<=" => cmp.is_le(),
                _ => return None,
            };
        }
        Some(valid)
    }

    pub(in crate::resolved_graph::build::library::analysis) fn proven_default(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        ty: TermId,
    ) -> Option<Option<TermId>> {
        let atom = self.default_atom(site);
        let text = matches!(
            self.session.core.grammar().rule(atom),
            "string" | "sum" | "concatenation" | "path"
        );
        if !text && self.number_token(atom).is_none() {
            return None;
        }
        let mut dest = ty;
        let mut seen = HashSet::new();
        loop {
            dest = self.session.store.unalias(dest);
            if !seen.insert(dest) {
                return None;
            }
            match *self.session.store.term(dest) {
                Term::Declared {
                    transparent: true,
                    target,
                    ..
                } => dest = target,
                Term::Declared { .. } => return None,
                _ => match self.optional_payload(dest) {
                    Some(inner) => dest = inner,
                    None => break,
                },
            }
        }
        if text {
            let (owner, frame) = self.transparent_row(dest, env)?;
            let decl = self.session.core.symbol(owner);
            if decl.kind() != Kind::Intent {
                return None;
            }
            let node = decl.origin.node()?;
            let local = decl.members().unwrap_or(decl.scope);
            if crate::cst::has_token(node, "subset")
                || self
                    .session
                    .core
                    .symbol(self.session.core.lookup("length", local)?)
                    .kind()
                    != Kind::BuiltinFunction
            {
                return None;
            }
            let req = after_token(node, "requires")?;
            let base = self.checked_term(id, decl.declaration()?.declared_type?, local, frame)?;
            let (owner, bound) = self.transparent_row(base, frame)?;
            let scalar = if Some(owner) == self.session.core.intrinsic("Text") {
                base
            } else {
                let format = self.session.core.symbol(owner);
                // Logical length cannot prove independent format restrictions.
                if format.kind() != Kind::Format
                    || self
                        .session
                        .core
                        .grammar()
                        .named(format.origin.node()?, "format_property")
                        .any(|prop| first_text(prop) != Some("canonical"))
                {
                    return None;
                }
                let scalar = self.checked_term(
                    id,
                    format.declaration()?.declared_type?,
                    format.members().unwrap_or(format.scope),
                    bound,
                )?;
                if Some(self.transparent_row(scalar, bound)?.0)
                    != self.session.core.intrinsic("Text")
                {
                    return None;
                }
                scalar
            };
            // Use the evaluated, normalized value in this instance. A pending
            // term carries its dependencies back to the default checker.
            let value = self.session.field_default(site, scope, env, scalar).ok()?;
            if self.session.store.contains_dependent(value) {
                return Some(Some(value));
            }
            let Constant::Text(s) = self.session.constant_value(value)? else {
                return None;
            };
            let len = Exact::new(&s.as_str().chars().count().to_string(), false)?;
            if !self.default_bound(req, &len, true)? {
                self.fail(
                    id,
                    site,
                    "E_CONSTRAINT",
                    "text default violates length requirement",
                );
                return Some(None);
            }
            return Some(Some(value));
        }

        let (options, rule) = if let Some(options) = self.alternatives(dest, false) {
            (options, None)
        } else {
            let (owner, frame) = self.transparent_row(dest, env)?;
            let decl = self.session.core.symbol(owner);
            if decl.kind() != Kind::Intent {
                return None;
            }
            let node = decl.origin.node()?;
            if crate::cst::has_token(node, "subset") {
                return None;
            }
            let base = self.checked_term(
                id,
                decl.declaration()?.declared_type?,
                decl.members().unwrap_or(decl.scope),
                frame,
            )?;
            let options = self.alternatives(base, false)?;
            let rule = match after_token(node, "requires") {
                Some(req) => Some(self.guarded_exact(owner, frame, req, base)?),
                None => None,
            };
            (options, rule)
        };
        let mut exact = false;
        for arm in options.arms {
            if self.session.store.contains_dependent(arm) {
                return None;
            }
            if let Some((family, _)) = self.builtin_application(arm)
                && [
                    self.session.core.intrinsic("list"),
                    self.session.core.intrinsic("object"),
                ]
                .contains(&Some(family))
            {
                continue;
            }
            let (symbol, _) = self.transparent_row(arm, env)?;
            if Some(symbol) == self.session.core.intrinsic("ExactNumber") {
                exact = true;
            } else if ![
                self.session.core.intrinsic("Text"),
                self.session.core.intrinsic("Boolean"),
            ]
            .contains(&Some(symbol))
                && !matches!(
                    self.session.core.symbol(symbol).kind(),
                    Kind::Enum | Kind::Record
                )
            {
                return None;
            }
        }
        if !exact {
            return None;
        }
        if let Some(req) = rule
            && !self.default_bound(req, &self.literal_decimal(atom)?, false)?
        {
            self.fail(
                id,
                site,
                "E_CONSTRAINT",
                "numeric default violates intent requirement",
            );
        }
        Some(None)
    }
}

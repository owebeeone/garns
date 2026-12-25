//! Link checked expressions against their exact, ordered syntax children.
use super::*;

pub(super) struct Reader<'a> {
    pub records: &'a r::GraphDocument,
    pub sources: &'a BTreeMap<&'a String, &'a String>,
    pub ids: &'a BTreeMap<&'a str, usize>,
    pub values: &'a BTreeMap<&'a str, usize>,
    pub seen: BTreeSet<String>,
}

impl<'a> Reader<'a> {
    fn part(&self, id: &r::NodeRef) -> Result<&'a r::ExpressionRecord, Error> {
        self.records
            .nodes
            .get(&id.node_id)
            .and_then(|n| n.expression.as_ref())
            .ok_or_else(|| bad("expected expression"))
    }
    pub fn decl(&self, id: &r::NodeRef, kinds: &[Kind]) -> Result<usize, Error> {
        let n = lookup(self.ids, id)?;
        let d = self.records.nodes[&id.node_id]
            .declaration
            .as_ref()
            .unwrap();
        if !kinds.is_empty() && !Kind::parse(&d.kind).is_some_and(|k| kinds.contains(&k)) {
            return Err(bad("wrong declaration category"));
        }
        Ok(n)
    }
    pub fn tree(
        &mut self,
        id: &r::NodeRef,
        syntax_ids: &mut BTreeSet<String>,
        validator: Option<usize>,
    ) -> Result<Expression, Error> {
        let expr = self.part(id)?;
        let at = self
            .records
            .nodes
            .get(&expr.syntax.node_id)
            .and_then(|n| n.syntax.as_ref())
            .and_then(|s| s.origin.as_ref())
            .ok_or_else(|| bad("missing expression origin"))?;
        let parent = import_origin(at, self.sources)?;
        let syntax = import_syntax(
            self.records,
            &expr.syntax,
            self.sources,
            syntax_ids,
            &parent,
            0,
        )?;
        let root = self.read(id, &expr.syntax, &syntax, validator)?;
        Ok(Expression { syntax, root })
    }
    fn children(&self, id: &r::NodeRef) -> Result<&'a [r::NodeRef], Error> {
        sequence(self.records, &self.part(id)?.children)
    }
    fn read(
        &mut self,
        id: &r::NodeRef,
        expected: &r::NodeRef,
        syntax: &Syntax,
        validator: Option<usize>,
    ) -> Result<Expr, Error> {
        let part = self.part(id)?;
        if &part.syntax != expected
            || part.syntax_kind != syntax.kind
            || syntax.text.is_some()
            || !self.seen.insert(id.node_id.clone())
        {
            return Err(bad("expression syntax mismatch"));
        }
        let raw = self.records.nodes[&expected.node_id]
            .syntax
            .as_ref()
            .unwrap();
        let parts = self.children(id)?;
        let sites = sequence(self.records, &raw.children)?
            .iter()
            .zip(&syntax.children)
            .filter(|(_, s)| s.text.is_none())
            .collect::<Vec<_>>();
        if parts.len() != sites.len() {
            return Err(bad("expression children disagree with syntax"));
        }
        let children = parts
            .iter()
            .zip(&sites)
            .map(|(child, (site, s))| self.read(child, site, s, validator))
            .collect::<Result<Vec<_>, _>>()?;
        let ty = part
            .result_type
            .as_ref()
            .map(|t| {
                self.decl(
                    t,
                    &[
                        Kind::BuiltinType,
                        Kind::Type,
                        Kind::Enum,
                        Kind::Intent,
                        Kind::Record, Kind::Context,
                        Kind::ValueType,
                        Kind::Primitive,
                        Kind::Format,
                        Kind::Signature,
                        Kind::Trait,
                        Kind::Parameter,
                    ],
                )
            })
            .transpose()?;
        let value = |v: &r::NodeRef| {
            self.values
                .get(v.node_id.as_str())
                .copied()
                .ok_or_else(|| bad("expected literal value"))
        };
        use r::ExpressionView as E;
        let mut projection = None;
        let link = match part.view {
            E::Projection if syntax.kind == "path" => {
                let p = part
                    .projection
                    .as_ref()
                    .ok_or_else(|| bad("missing projection"))?;
                projection = Some((self.decl(&p.receiver, &[Kind::Target, Kind::Source, Kind::View])?, p.inverse));
                Link::Name(self.decl(&p.resource, &[Kind::Target, Kind::Source, Kind::View])?)
            }
            E::Structural if syntax.kind != "validation_input" => Link::Structural,
            E::Name
                if matches!(
                    syntax.kind.as_str(),
                    "path" | "name" | "postfix_part" | "callable_path"
                ) =>
            {
                let target = &part
                    .name_details
                    .as_ref()
                    .ok_or_else(|| bad("missing name"))?
                    .referenced_declaration;
                if let Ok(v) = value(target) {
                    Link::Value(v)
                } else {
                    Link::Name(lookup(self.ids, target)?)
                }
            }
            E::Literal
                if matches!(syntax.kind.as_str(), "number" | "string" | "true" | "false") =>
            {
                Link::Literal(value(
                    &part
                        .literal
                        .as_ref()
                        .ok_or_else(|| bad("missing literal"))?
                        .value,
                )?)
            }
            E::ValidationInput if syntax.kind == "validation_input" => {
                let input = part
                    .validation_input
                    .as_ref()
                    .ok_or_else(|| bad("missing input"))?;
                let owner = self.decl(
                    &input.validation_owner,
                    &[Kind::Type, Kind::Intent, Kind::ValueType],
                )?;
                if Some(owner) != validator {
                    return Err(bad("foreign validation owner"));
                }
                Link::Input(owner)
            }
            E::ConceptApplication if syntax.kind == "path" => {
                let c = part
                    .concept_application
                    .as_ref()
                    .ok_or_else(|| bad("missing concept"))?;
                let target = self.decl(&c.concept, &[Kind::Concept])?;
                let d = self.records.nodes[&c.concept.node_id]
                    .declaration
                    .as_ref()
                    .unwrap();
                if sequence(self.records, &d.arguments)? != sequence(self.records, &c.arguments)? {
                    return Err(bad("concept argument mismatch"));
                }
                Link::Concept(target)
            }
            E::Call if syntax.kind == "path" => {
                let c = part.call.as_ref().ok_or_else(|| bad("missing call"))?;
                let dest = self.decl(
                    &c.callee,
                    &[
                        Kind::BuiltinFunction,
                        Kind::Predicate,
                        Kind::Host,
                        Kind::Method,
                        Kind::Function,
                        Kind::Operation,
                        Kind::Recipe,
                        Kind::Query,
                    ],
                )?;
                let pos = sites
                    .iter()
                    .position(|(_, s)| {
                        s.kind == "postfix_part"
                            && s.children.first().and_then(|t| t.text.as_deref()) == Some("(")
                    })
                    .ok_or_else(|| bad("missing argument syntax"))?;
                let mut args = vec![];
                let actual = self.children(&parts[pos])?;
                let refs = sequence(self.records, &c.arguments)?;
                if actual.len() != refs.len() {
                    return Err(bad("wrong argument count"));
                }
                for (k, (reference, site)) in refs.iter().zip(actual).enumerate() {
                    let arg = self
                        .records
                        .nodes
                        .get(&reference.node_id)
                        .and_then(|n| n.call_argument.as_ref())
                        .ok_or_else(|| bad("expected call argument"))?;
                    self.seen.insert(reference.node_id.clone());
                    let nested = self.children(site)?;
                    if nested.last() != Some(&arg.expression) {
                        return Err(bad("argument expression mismatch"));
                    }
                    let source = sites[pos]
                        .1
                        .children
                        .iter()
                        .filter(|s| s.text.is_none())
                        .nth(k)
                        .ok_or_else(|| bad("missing argument site"))?;
                    let label = if source
                        .children
                        .iter()
                        .any(|s| s.text.as_deref() == Some("="))
                    {
                        let mut first = source;
                        while let Some(child) = first.children.first() {
                            first = child;
                        }
                        first.text.clone()
                    } else {
                        None
                    };
                    if label != arg.label {
                        return Err(bad("call label disagrees with syntax"));
                    }
                    args.push((arg.label.clone(), vec![pos, k, nested.len() - 1]));
                }
                Link::Call(dest, args)
            }
            _ => return Err(bad("inconsistent expression view")),
        };
        let mut arithmetic = Vec::new();
        if let Some(steps) = &part.arithmetic {
            for step in steps {
                arithmetic.push(ArithmeticStep {
                    token: step.token.clone(),
                    left: self.decl(&step.left, &[Kind::Intent])?,
                    right: self.decl(&step.right, &[Kind::Intent])?,
                    result: self.decl(&step.result, &[Kind::Intent])?,
                    check_result: step.check_result,
                });
            }
        }
        Ok(Expr {
            arithmetic,
            children,
            ty,
            link,
            projection,
        })
    }
}

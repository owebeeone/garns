use super::*;

#[derive(Debug)]
pub(super) enum SyntaxIdentity {
    Body(usize),
    Facet {
        owner: usize,
        role: &'static str,
        ordinal: usize,
    },
    Child {
        parent: usize,
        ordinal: usize,
    },
}
#[derive(Debug)]
pub(super) struct SyntaxNode {
    pub(super) identity: Option<SyntaxIdentity>,
    pub(super) kind: String,
    pub(super) text: Option<String>,
    pub(super) children: Vec<usize>,
    pub(super) origin: Option<Origin>,
}
#[derive(Debug)]
pub(super) enum ExpressionDetails {
    Structural,
    Name(usize),
    ValidationInput(usize),
    Call {
        callee: usize,
        arguments: Vec<(Option<String>, usize)>,
    },
    ConceptApplication {
        concept: usize,
        arguments: Vec<usize>,
    },
    Literal(usize),
    RuntimeLiteral(usize),
}
#[derive(Debug)]
pub(super) struct ExpressionNode {
    pub(super) identity_owner: Option<usize>,
    pub(super) syntax: usize,
    pub(super) children: Vec<usize>,
    pub(super) result_type: Option<usize>,
    pub(super) details: ExpressionDetails,
}
#[derive(Clone, Debug)]
pub struct Expression {
    pub(super) data: Arc<Data>,
    pub(super) index: usize,
}
impl Expression {
    pub fn identity(&self) -> Identity {
        Identity {
            owner: self.data.identity.clone(),
            node: self.data.nodes.len()
                + self.data.values.len()
                + self.data.packs.len()
                + self.index,
        }
    }
    pub fn syntax_kind(&self) -> &str {
        &self.data.syntax[self.data.expressions[self.index].syntax].kind
    }
    pub fn children(&self) -> impl ExactSizeIterator<Item = Expression> + '_ {
        self.data.expressions[self.index]
            .children
            .iter()
            .map(|&index| Expression {
                data: self.data.clone(),
                index,
            })
    }
    pub fn result_type(&self) -> Option<Declaration> {
        self.data.expressions[self.index]
            .result_type
            .map(|node| Declaration {
                data: self.data.clone(),
                node,
            })
    }
    pub fn view(&self) -> &'static str {
        match self.data.expressions[self.index].details {
            ExpressionDetails::Structural => "structural",
            ExpressionDetails::Name(_) => "name",
            ExpressionDetails::ValidationInput(_) => "validation_input",
            ExpressionDetails::Call { .. } => "call",
            ExpressionDetails::ConceptApplication { .. } => "concept_application",
            ExpressionDetails::Literal(_) | ExpressionDetails::RuntimeLiteral(_) => "literal",
        }
    }
    pub fn validation_owner(&self) -> Option<Declaration> {
        let ExpressionDetails::ValidationInput(node) = self.data.expressions[self.index].details
        else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node,
        })
    }
    pub fn referenced_declaration(&self) -> Option<Declaration> {
        let ExpressionDetails::Name(node) = self.data.expressions[self.index].details else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node,
        })
    }
    pub fn callee(&self) -> Option<Declaration> {
        let ExpressionDetails::Call { callee: node, .. } =
            self.data.expressions[self.index].details
        else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node,
        })
    }
    pub fn concept(&self) -> Option<Declaration> {
        let ExpressionDetails::ConceptApplication { concept, .. } =
            self.data.expressions[self.index].details
        else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node: concept,
        })
    }
    pub fn concept_arguments(&self) -> impl ExactSizeIterator<Item = Declaration> + '_ {
        let arguments = match &self.data.expressions[self.index].details {
            ExpressionDetails::ConceptApplication { arguments, .. } => arguments.as_slice(),
            _ => &[],
        };
        arguments.iter().map(|&node| Declaration {
            data: self.data.clone(),
            node,
        })
    }
    pub fn arguments(&self) -> impl Iterator<Item = (Option<&str>, Expression)> + '_ {
        let args = match &self.data.expressions[self.index].details {
            ExpressionDetails::Call { arguments, .. } => arguments.as_slice(),
            _ => &[],
        };
        args.iter().map(|(label, index)| {
            (
                label.as_deref(),
                Expression {
                    data: self.data.clone(),
                    index: *index,
                },
            )
        })
    }
    pub fn value(&self) -> Option<&Constant> {
        let ExpressionDetails::Literal(index) = self.data.expressions[self.index].details else {
            return None;
        };
        Some(&self.data.values[index])
    }
    /// Decode the preserved runtime STRING token without compile-time NFC
    /// normalization. The linked constant still certifies its normalized value.
    pub fn literal_string_value(&self) -> Result<Option<String>, Error> {
        literal_string_value(&self.data, &self.data.expressions[self.index])
    }
    pub fn runtime_literal(&self) -> Option<&RuntimeLiteral> {
        let ExpressionDetails::RuntimeLiteral(index) = self.data.expressions[self.index].details
        else {
            return None;
        };
        Some(&self.data.runtime_literals[index])
    }
    pub fn syntax(&self) -> Syntax {
        Syntax {
            data: self.data.clone(),
            index: self.data.expressions[self.index].syntax,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Syntax {
    pub(super) data: Arc<Data>,
    pub(super) index: usize,
}
impl Syntax {
    pub fn kind(&self) -> &str {
        &self.data.syntax[self.index].kind
    }
    pub fn text(&self) -> Option<&str> {
        self.data.syntax[self.index].text.as_deref()
    }
    pub fn origin(&self) -> Option<&Origin> {
        self.data.syntax[self.index].origin.as_ref()
    }
    pub fn children(&self) -> impl ExactSizeIterator<Item = Syntax> + '_ {
        self.data.syntax[self.index]
            .children
            .iter()
            .map(|&index| Syntax {
                data: self.data.clone(),
                index,
            })
    }
}

// A lexical consistency check over immutable syntax, shared by getter/import.
pub(super) fn literal_string_value(data: &Data, expression: &ExpressionNode) -> Result<Option<String>, Error> {
    if let ExpressionDetails::RuntimeLiteral(index) = expression.details {
        let literal = &data.runtime_literals[index];
        let kind = data.syntax[expression.syntax].kind.as_str();
        let mut pending = vec![expression.syntax];
        let mut token = None;
        while let Some(index) = pending.pop() {
            let syntax = &data.syntax[index];
            if let Some(text) = &syntax.text {
                if token.replace(text).is_some() {
                    return Err(super::json_profile::bad("runtime literal has multiple tokens"));
                }
            }
            pending.extend(&syntax.children);
        }
        let token = token.ok_or_else(|| super::json_profile::bad("runtime literal lacks its token"))?;
        let expected = match kind {
            "number" => RuntimeLiteral::parse_number(token).map_err(super::json_profile::bad)?,
            "null" if token == "null" => RuntimeLiteral::Null,
            _ => return Err(super::json_profile::bad("runtime literal has incompatible syntax")),
        };
        if *literal != expected {
            return Err(super::json_profile::bad("runtime literal payload does not match its token"));
        }
        return Ok(None);
    }
    let ExpressionDetails::Literal(index) = expression.details else {
        return Ok(None);
    };
    let Constant::Text(value) = &data.values[index] else {
        return Ok(None);
    };
    if data.syntax[expression.syntax].kind != "string" {
        return Ok(None);
    }
    let mut pending = vec![expression.syntax];
    let mut token = None;
    while let Some(index) = pending.pop() {
        let syntax = &data.syntax[index];
        if let Some(text) = &syntax.text {
            if token.replace(text).is_some() {
                return Err(super::json_profile::bad("string literal has multiple tokens"));
            }
        }
        pending.extend(&syntax.children);
    }
    let token = token.ok_or_else(|| super::json_profile::bad("string literal lacks its token"))?;
    let decoded: String = serde_json::from_str(token).map_err(|error| super::json_profile::bad(error.to_string()))?;
    let normalized = Constant::text(&decoded).map_err(|error| super::json_profile::bad(error.to_string()))?;
    if normalized != Constant::Text(value.clone()) {
        return Err(super::json_profile::bad("string literal payload does not match its token"));
    }
    Ok(Some(decoded))
}

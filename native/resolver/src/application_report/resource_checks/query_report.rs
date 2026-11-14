//! Portable report trees serialize checked facts and retained query proofs only.
use super::*;

#[derive(Clone)]
pub(crate) struct QueryRowFact {
    pub row: TermId,
    pub carrier: TermId,
    pub symbol: SymbolId,
    pub environment: EnvironmentId,
    pub fields: Vec<QueryFieldFact>,
}
#[derive(Clone)]
pub(crate) struct QueryFieldFact {
    pub declaration: TermId,
    pub symbol: SymbolId,
    pub value_type: TermId,
    pub expression: usize,
}
#[derive(Clone)]
pub(crate) struct QueryLocalFact {
    pub declaration: TermId,
    pub value_type: TermId,
    pub binding: Option<TermId>,
    pub binder_root: usize,
}

#[derive(Clone)]
pub(crate) struct QueryFact {
    pub result_row: TermId,
    pub locals: Vec<LocalKey>,
    pub from_relation: TermId,
    pub alias: String,
    pub joins: Vec<JoinFact>,
    pub filters: Vec<usize>,
    pub projection: Vec<ProjectionFact>,
    pub key_preservation: Vec<(String, Vec<String>)>,
}
#[derive(Clone)]
pub(crate) struct ProjectionFact {
    pub field: String,
    pub expression: usize,
    pub value_type: TermId,
    pub declaration: Option<TermId>,
}
#[derive(Clone)]
pub(crate) struct JoinFact {
    pub relation: TermId,
    pub alias: String,
    pub equalities: Vec<JoinEquality>,
    pub right_unique_key: Vec<Vec<String>>,
    pub left_unique: bool,
}
#[derive(Clone)]
pub(crate) struct JoinEquality {
    pub left: (String, Vec<String>),
    pub right: (String, Vec<String>),
    pub value_type: TermId,
}
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct LocalKey {
    pub owner: SymbolId,
    pub environment: EnvironmentId,
    pub syntax: usize,
    pub name: String,
}

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn portable_query(&mut self, root: usize) -> Option<Json> {
        let Some(query) = self.query_facts.get(&root).cloned() else {
            if let Some(fact) = self.runtime_facts.get(root).cloned() {
                self.resource_error(
                    fact.owner,
                    fact.syntax,
                    "E_INTERNAL",
                    "checked query proof is missing",
                );
            }
            return None;
        };
        let mut filters = Vec::new();
        for root in query.filters {
            filters.push(self.portable_expression(root)?);
        }
        let mut projection = Vec::new();
        for field in query.projection {
            projection.push(json!({"field":field.field,"expression":self.portable_expression(field.expression)?,"value_type":self.describe_authored_type(field.value_type)}));
        }
        let mut joins = Vec::new();
        for join in query.joins {
            let equalities=join.equalities.into_iter().map(|equality|json!({"left":{"alias":equality.left.0,"path":equality.left.1},"right":{"alias":equality.right.0,"path":equality.right.1},"value_type":self.describe(equality.value_type)})).collect::<Vec<_>>();
            joins.push(json!({"kind":"inner","relation":self.describe(join.relation),"alias":join.alias,"equalities":equalities,"right_unique_key":join.right_unique_key,"left_unique":join.left_unique}));
        }
        let proof = query
            .key_preservation
            .into_iter()
            .map(|(alias, path)| json!({"alias":alias,"path":path}))
            .collect::<Vec<_>>();
        Some(
            json!({"from_relation":self.describe(query.from_relation),"alias":query.alias,"joins":joins,"filters":filters,"projection":projection,"key_preservation":proof}),
        )
    }
}

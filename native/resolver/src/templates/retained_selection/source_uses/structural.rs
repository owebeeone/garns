//! Authored anonymous records retain real Core records/fields. Field type
//! dependencies are ordinary type-use jobs; no anonymous body is skipped.
use super::*;
use crate::cst::{first_text, nodes};
use crate::declarations::model::Entity;

pub(super) async fn resolve<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (row, fields, environment, term) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let fields: Vec<_> = nodes(at)
            .filter(|node| s.core.grammar().is(node, "field_decl"))
            .map(|node| {
                (
                    s.core
                        .grammar()
                        .first(node, "name")
                        .and_then(first_text)
                        .unwrap_or_default(),
                    node,
                )
            })
            .collect();
        let mut names = crate::intern::map();
        for &(name, node) in &fields {
            if names.insert(name, ()).is_some() {
                return Err(UseFailure {
                    diagnostic: s.diagnostic(
                        Failure::new("E_DUPLICATE", format!("duplicate declaration {name}")),
                        node,
                        scope,
                    ),
                    cause: FailureCause::Ordinary(s.uses.closed()),
                });
            }
        }
        let row = if let Some(&row) = s.structural_declarations.get(&site) {
            row
        } else {
            let allocated = s
                .core
                .allocate_structural_record(None, scope, at, &fields)
                .ok_or_else(|| {
                    failure(
                        &s,
                        site,
                        "E_INTERNAL",
                        "authored structural record could not be retained",
                    )
                })?;
            s.structural_declarations.insert(site, allocated.row);
            allocated.row
        };
        let environment = s.store.owned_environment(key.environment, row, Vec::new());
        let term = s.store.intern(Term::Bound {
            symbol: row,
            environment: key.environment,
            category: Category::Record,
        });
        (row, fields, environment, term)
    };
    let mut types = Vec::with_capacity(fields.len());
    let mut evidence = host.borrow().uses.closed();
    for (name, node) in fields {
        let (field, child) = {
            let mut s = host.borrow_mut();
            let members = s.core.symbol(row).members().expect("retained record scope");
            let field = s
                .core
                .names(members)
                .get(name)
                .expect("retained structural field");
            let declared = match &s.core.symbol(field).entity {
                Entity::Declaration(declaration) => declaration.declared_type,
                _ => None,
            }
            .or_else(|| crate::cst::after_token(node, ":"))
            .expect("authored field type");
            (field, s.source_site(declared, members))
        };
        let value = request(
            context,
            key,
            host,
            UseOp::TypeReference(child),
            environment,
            uc,
            depth + 1,
        )
        .await?;
        let mut s = host.borrow_mut();
        let value = s.uses.get(value);
        evidence = s.uses.join(evidence, value.evidence);
        types.push((field, value.term));
    }
    let mut s = host.borrow_mut();
    for (field, ty) in types {
        s.register_synthetic_field_type(field, environment, ty);
    }
    let (at, scope) = s.syntax_nodes[site as usize];
    let origin = s.use_site(at, scope);
    let closed = s.uses.closed();
    let result = s.uses.argument(term, origin, evidence);
    let value = s.uses.get(result);
    Ok(s.uses.derived(ArgumentUse {
        kind_evidence: closed,
        member_evidence: closed,
        shape_evidence: closed,
        environment: uc.environment,
        ..value
    }))
}

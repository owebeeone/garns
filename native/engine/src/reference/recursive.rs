//! Finite links for collection recursion in declaration type positions.
//! A syntax address is local to this immutable Core. It identifies a use
//! site, never a type instance. The binder still supplies the actual term.
use super::{Category, Db, Entity, Fact, FormalRole, Kind, P, Step, SymbolId, Term, after_token, members, spine};
use garns_decl::cst::nodes;
use garns_syntax::Value;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Types {
    nulls: HashSet<usize>,
    empty_records: std::cell::OnceCell<HashSet<usize>>,
    links: HashSet<(usize, SymbolId)>,
}

fn key(at: &Value) -> usize {
    std::ptr::from_ref(at) as usize
}

// A direct identity[instance.Resource] projects an existing creation.
// A user family named identity does not guard a recursive definition.
pub(super) fn identity_owner(db: &Db<'_>, id: SymbolId) -> Option<SymbolId> {
    let decl = db.symbol(id);
    if decl.kind() != Kind::Type || !decl.formals.is_empty() {
        return None;
    }
    let scope = decl.members().unwrap_or(decl.scope);
    let path = spine(db.g(), decl.declaration()?.declared_type?).ok()??;
    if path.name != Some("identity") {
        return None;
    }
    let head = db.core.lookup("identity", scope)?;
    if Some(head) != db.core.intrinsic("identity") && members::pattern_instance(db, head).is_none() {
        return None;
    }
    let [Step::Bracket { arguments, .. }] = path.steps.as_slice() else { return None };
    let [arg] = arguments.as_slice() else { return None };
    let target = spine(db.g(), arg).ok()??;
    if target.steps.is_empty() || !target.steps.iter().all(|s| matches!(s, Step::Member { .. })) {
        return None;
    }
    members::pattern_instance(db, db.core.lookup(target.name?, scope)?)
}

impl Types {
    // The grammar shares object syntax between declarations and values.
    // Index only type positions, and only if an empty literal was reached.
    pub(crate) fn declared_empty_record(&self, db: &Db<'_>, at: &Value) -> bool {
        if !empty_literal(db, at) {
            return false;
        }
        self.empty_records.get_or_init(|| {
            let g = db.g();
            let mut sites = HashSet::new();
            for (_, symbol) in db.core.symbols() {
                if let Entity::Formal(f) = &symbol.entity {
                    if matches!(f.role, FormalRole::Tagged(P::Type | P::Record)) {
                        sites.extend(f.constraint.map(key));
                        sites.extend(f.default.map(key));
                    }
                    continue;
                }
                if let Some(ty) = symbol.declaration().and_then(|d| d.declared_type) {
                    sites.insert(key(ty));
                }
                if let Some(args) = symbol.origin.node().and_then(|node| g.first(node, "parameters")) {
                    for param in g.named(args, "parameter") {
                        sites.extend(after_token(param, ":").map(key));
                    }
                }
            }
            sites
        }).contains(&key(at))
    }

    pub(crate) fn null_type(&self, at: &Value) -> bool {
        self.nulls.contains(&key(at))
    }

    pub(crate) fn links_empty(&self) -> bool {
        self.links.is_empty()
    }
    pub(crate) fn back_edge(&self, at: &Value, id: SymbolId) -> bool {
        self.links.contains(&(key(at), id))
    }

    pub(crate) fn collect(db: &Db<'_>) -> Self {
        let mut index = Self::default();
        let mut edges: HashMap<SymbolId, Vec<SymbolId>> = HashMap::new();
        let mut guarded = Vec::new();
        let g = db.g();
        for (owner, symbol) in db.core.symbols() {
            if symbol.kind() == Kind::Instance {
                creation_edges(db, owner, &mut edges, &mut guarded);
                continue;
            }
            let Some(body) = symbol.declaration().and_then(|d| d.declared_type) else {
                continue;
            };
            let scope = symbol.members().unwrap_or(symbol.scope);
            let mut todo = vec![(body, false)];
            while let Some((at, descent)) = todo.pop() {
                match g.rule(at) {
                    "type_expr" | "argument_type_expr" => {
                        todo.extend(nodes(at).map(|child| (child, descent)));
                        continue;
                    }
                    "prefix_optional" | "argument_optional" | "boolean_sequence" | "grouped"
                    | "type_ref" | "argument" | "argument_boolean" => {
                        if let Some(inner) = crate::scalar::singleton(at) {
                            todo.push((inner, descent));
                        }
                        continue;
                    }
                    "optional_generic" => {
                        if let Some(args) = g.first(at, "bracket_arguments") {
                            todo.extend(nodes(args).map(|child| (child, descent)));
                        }
                        continue;
                    }
                    "null" => {
                        index.nulls.insert(key(at));
                        continue;
                    }
                    _ => {}
                }
                let Ok(Some(path)) = spine(g, at) else {
                    continue;
                };
                let Some(id) = path.name.and_then(|name| db.core.lookup(name, scope)) else {
                    continue;
                };
                if let [Step::Bracket { arguments, .. }] = path.steps.as_slice() {
                    if Some(id) == db.core.intrinsic("list") && arguments.len() == 1 {
                        todo.push((arguments[0], true));
                    } else if Some(id) == db.core.intrinsic("optional") && arguments.len() == 1 {
                        todo.push((arguments[0], descent));
                    } else if Some(id) == db.core.intrinsic("object")
                        && arguments.len() == 2
                        && let Ok(Some(k)) = spine(g, arguments[0])
                        && k.steps.is_empty()
                        && k.name.and_then(|n| db.core.lookup(n, scope))
                            == db.core.intrinsic("Text")
                    {
                        todo.push((arguments[1], true));
                    }
                }
                let target = db.symbol(id);
                // Only an unchanged application of this very declaration
                // repeats its binding. Selection still validates the inputs.
                if descent && owner == id && matches!(symbol.kind(), Kind::Type | Kind::ValueType)
                    && !db.candidates.contains_key(&id)
                    && let [Step::Bracket { at: call, arguments }] = path.steps.as_slice()
                    && !symbol.formals.is_empty() && symbol.formals.len() == arguments.len()
                    && arguments.iter().zip(&symbol.formals).all(|(arg, &formal)| {
                        matches!(&db.symbol(formal).entity, Entity::Formal(f) if matches!(f.role, FormalRole::Tagged(P::Type)))
                        && spine(g, arg).ok().flatten().is_some_and(|p| p.steps.is_empty()
                            && p.name.and_then(|n| db.core.lookup(n, scope)) == Some(formal))
                    })
                {
                    index.links.insert((key(call), id));
                }
                if !matches!(symbol.kind(), Kind::Type | Kind::ValueType)
                    || !matches!(target.kind(), Kind::Type | Kind::ValueType)
                    || target.scope != symbol.scope
                    || !target.formals.is_empty()
                    || !symbol.formals.is_empty()
                    || !path.steps.is_empty()
                {
                    continue;
                }
                edges.entry(owner).or_default().push(id);
                if descent {
                    guarded.push((owner, id, at, path.root));
                }
            }
        }
        // Leave acyclic uses fully expanded. A hard, unguarded cycle
        // still reaches AliasBody and its normal diagnostic.
        for (owner, target, at, root) in guarded {
            let mut todo = vec![target];
            let mut visited = HashSet::new();
            while let Some(next) = todo.pop() {
                if next == owner {
                    index.links.insert((key(at), target));
                    index.links.insert((key(root), target));
                    break;
                }
                if visited.insert(next)
                    && let Some(children) = edges.get(&next)
                {
                    todo.extend(children);
                }
            }
        }
        index
    }
}

pub(crate) fn empty_literal(db: &Db<'_>, mut at: &Value) -> bool {
    while matches!(db.g().rule(at), "boolean_sequence" | "grouped" | "type_expr") {
        let Some(inner) = crate::scalar::singleton(at) else {
            return false;
        };
        at = inner;
    }
    db.g().is(at, "object_literal") && nodes(at).next().is_none()
}

pub(crate) fn empty_record(db: &Db<'_>) -> Fact {
    let symbol = db.core.intrinsic("{}").expect("empty record intrinsic");
    Fact::closed(db.intern(Term::Nominal { symbol, category: Category::Record }))
}

// A creation may pass a type that refers to the resource
// supplied by that creation (possibly through other creations).
// Only close the argument edge under a real identity constructor.
fn creation_edges<'a>(
    db: &Db<'a>,
    owner: SymbolId,
    edges: &mut HashMap<SymbolId, Vec<SymbolId>>,
    guarded: &mut Vec<(SymbolId, SymbolId, &'a Value, &'a Value)>,
) {
    let g = db.g();
    let symbol = db.symbol(owner);
    let Some(body) = symbol.origin.node().and_then(|n| g.first(n, "type_ref")) else {
        return;
    };
    let Ok(Some(path)) = spine(g, body) else { return };
    let Some(Step::Bracket { arguments, .. }) = path.steps.last() else { return };
    for &arg in arguments {
        let Ok(Some(input)) = spine(g, arg) else { continue };
        let Some(id) = input.name.and_then(|name| db.core.lookup(name, symbol.scope)) else {
            continue;
        };
        if !input.steps.is_empty() || db.symbol(id).scope != symbol.scope {
            continue;
        }
        if db.symbol(id).kind() == Kind::Instance {
            edges.entry(owner).or_default().push(id);
        } else if let Some(instance) = identity_owner(db, id) {
            edges.entry(id).or_default().push(instance);
            guarded.push((owner, id, arg, input.root));
        }
    }
}

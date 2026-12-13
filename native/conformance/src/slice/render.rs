//! Render the returned term before applying any alias equivalence rule.
use garns_cases::render::{Doc, LIMIT};
use garns_decl::cst::{descendant_tokens, position};
use garns_engine::{
    catalogue::Site,
    db::{Db, Scalar},
};
use garns_kernel as k;
use k::declarations::model::{Entity, Origin, ScopeRole, SymbolId};
use k::{Category, Term, TermId};

macro_rules! node {
    ($tag:ident, $($field:ident: $value:expr),+ $(,)?) => {
        Doc::Node(stringify!($tag), vec![$((stringify!($field), $value)),+])
    };
}

pub(super) fn render(db: &Db<'_>, term: TermId) -> Result<String, String> {
    finish(View { db, budget: LIMIT }.term(term))
}

pub(super) fn symbol(db: &Db<'_>, id: SymbolId) -> String {
    View { db, budget: LIMIT }.symbol(id).render()
}

pub(super) fn context(db: &Db<'_>, id: k::EnvironmentId) -> Result<String, String> {
    finish(View { db, budget: LIMIT }.context(id))
}

fn finish(out: Out) -> Result<String, String> {
    match out {
        Ok(doc) if bytes(&doc) <= LIMIT => Ok(doc.render()),
        Ok(_) | Err(Issue::Oversize) => Ok(format!("Oversize(limit={LIMIT})")),
        Err(Issue::Missing(what)) => Err(format!("cannot render missing {what}")),
    }
}

// A Doc list renders each element with its own cap. Check the whole document
// first so an oversized child cannot turn into an ordinary short list item.
// Sets here contain distinct categories or one binding per distinct formal.
fn bytes(doc: &Doc) -> usize {
    match doc {
        Doc::Atom(s) => s.len(),
        Doc::Text(s) => serde_json::Value::from(s.as_str()).to_string().len(),
        Doc::Node(tag, fields) => {
            tag.len()
                + 2
                + fields.len().saturating_sub(1)
                + fields.iter().map(|(k, v)| k.len() + 1 + bytes(v)).sum::<usize>()
        }
        Doc::List(items) | Doc::Set(items) => {
            2 + items.len().saturating_sub(1) + items.iter().map(bytes).sum::<usize>()
        }
    }
}

enum Issue {
    Oversize,
    Missing(&'static str),
}
type Out = Result<Doc, Issue>;
struct View<'s, 'a> {
    db: &'s Db<'a>,
    budget: usize,
}

fn pos(file: String, line: usize, column: usize) -> Doc {
    node!(Pos, file: Doc::Text(file), line: Doc::atom(line), column: Doc::atom(column))
}

fn category(c: Category) -> Doc {
    Doc::atom(format!("{c:?}").to_ascii_lowercase())
}

fn domain(d: k::Domain) -> Doc {
    use Category::*;
    let first = [Type, Intent, Target, Policy, Component, Value, Record];
    let rest = [Role, Projection, Order, Fields, Assignments, Module, Family, Concept];
    Doc::Set(first.into_iter().chain(rest).filter(|&c| d.accepts(c)).map(category).collect())
}

impl View<'_, '_> {
    // Charge a conservative byte count before expanding a shared subtree.
    // The full document is checked separately when expansion completes.
    fn charge(&mut self, bytes: usize) -> Result<(), Issue> {
        self.budget = self.budget.checked_sub(bytes).ok_or(Issue::Oversize)?;
        Ok(())
    }

    fn symbol(&self, id: SymbolId) -> Doc {
        let symbol = self.db.symbol(id);
        let mut path = vec![symbol.name.as_str()];
        let mut scope = symbol.scope;
        while let ScopeRole::Owned(owner) = self.db.core.scope(scope).role {
            let parent = self.db.symbol(owner);
            path.push(&parent.name);
            scope = parent.scope;
        }
        path.reverse();
        let at = match symbol.origin {
            Origin::Builtin => Doc::atom("builtin"),
            Origin::Node { .. } => {
                let note = self.db.core.note(id);
                pos(note.file, note.line, note.column)
            }
        };
        node!(Sym, path: Doc::Text(path.join(".")), kind: Doc::atom(symbol.kind().as_str()), at: at)
    }

    fn at(&self, syntax: u32) -> Doc {
        let site = self.db.loc(Site(syntax));
        let (line, column) = position(site.at);
        let core = &self.db.core;
        let file = match core.scope(site.scope).role {
            ScopeRole::Owned(owner) => core.note(owner).file,
            ScopeRole::Builtins => "<builtin>".into(),
            ScopeRole::File(_) => core
                .file_scopes()
                .find(|(_, scope)| *scope == site.scope)
                .map_or_else(String::new, |(name, _)| name.to_owned()),
        };
        pos(file, line, column)
    }

    fn context(&mut self, id: k::EnvironmentId) -> Out {
        self.charge(40)?;
        let s = self.db.store();
        let (owner, instance) = (s.environment_owner(id), s.environment_instance(id));
        let (bindings, parent) = (s.bindings(id).to_vec(), s.parent_environment(id));
        drop(s);
        let mut entries = Vec::new();
        for (formal, value) in bindings {
            entries.push(node!(Bind, formal: self.symbol(formal), value: self.term(value)?));
        }
        Ok(node!(Context, owner: Doc::opt(owner.map(|s| self.symbol(s))),
            instance: Doc::opt(instance.map(|i| self.instance(i)).transpose()?),
            bindings: Doc::Set(entries), parent: Doc::opt(parent.map(|p| self.context(p)).transpose()?)))
    }

    fn instance(&mut self, id: k::InstanceId) -> Out {
        self.charge(64)?;
        let key = self.db.store().instance_key(id);
        let mut creation: Vec<_> =
            self.db.store().creation_sites(key.creation).map(|s| self.symbol(s)).collect();
        creation.reverse();
        Ok(node!(Instance, declaration: self.symbol(key.declaration),
            environment: self.context(key.environment)?, creation: Doc::List(creation),
            surface: Doc::atom(key.surface),
            role_owner: Doc::opt(key.role_owner.map(|i| self.instance(i)).transpose()?)))
    }

    fn signature(&mut self, id: k::SignatureId) -> Out {
        self.charge(18)?;
        let signature = self.db.store().signature_of(id).clone();
        let mut formals = Vec::new();
        for f in signature.formals {
            self.charge(18)?;
            let symbol = self.symbol(f.symbol);
            let k::Slot::Fixed { domain: d, constraint, default, family } = f.slot else {
                formals.push(node!(PackFormal, symbol: symbol));
                continue;
            };
            let constraint = if f.constraint_spelling.is_some() {
                let Entity::Formal(decl) = &self.db.symbol(f.symbol).entity else {
                    return Err(Issue::Missing("formal"));
                };
                let syntax = decl.constraint.ok_or(Issue::Missing("constraint"))?;
                let tokens = descendant_tokens(syntax).map(|t| Doc::Text(t.text.clone())).collect();
                node!(Spelling, tokens: Doc::List(tokens))
            } else {
                self.optional(constraint)?
            };
            formals.push(node!(Fixed, symbol: symbol, domain: domain(d), constraint: constraint,
                default: self.optional(default)?,
                family: Doc::opt(family.map(|s| self.signature(s)).transpose()?)));
        }
        Ok(node!(Signature, formals: Doc::List(formals)))
    }

    fn optional(&mut self, id: Option<TermId>) -> Out {
        id.map(|t| self.term(t)).transpose().map(Doc::opt)
    }

    fn value(&mut self, id: TermId) -> Out {
        self.charge(1)?;
        Ok(match self.db.scalar(id).ok_or(Issue::Missing("constant"))? {
            Scalar::Bool(b) => Doc::atom(b),
            Scalar::Text(s) => {
                self.charge(s.len())?;
                Doc::Text(s)
            }
            Scalar::List(xs) => Doc::List(xs.into_iter().map(|x| self.value(x)).collect::<Result<_, _>>()?),
            n => Doc::atom(n.integer_text().ok_or(Issue::Missing("integer"))?),
        })
    }

    fn pack(&mut self, id: k::PackId) -> Out {
        if self.db.store().len(id) > self.budget / 12 {
            return Err(Issue::Oversize);
        }
        let ids: Vec<_> = self.db.store().elements(id).collect();
        ids.into_iter().map(|t| self.term(t)).collect::<Result<_, _>>().map(Doc::List)
    }

    fn term(&mut self, id: TermId) -> Out {
        use Term::*;
        // Every term prints at least twelve bytes of tag and field names.
        self.charge(12)?;
        Ok(match self.db.node(id) {
            Component { instance, definition } => node!(Component, instance: self.instance(instance)?,
                definition: self.term(definition)?),
            Alias { reference, target } => node!(Alias, reference: self.term(reference)?,
                target: self.term(target)?),
            Declared { reference, target, transparent } => {
                node!(Declared, reference: self.term(reference)?, target: self.term(target)?,
                    transparent: Doc::atom(transparent))
            }
            Surface(t) => node!(Surface, term: self.term(t)?),
            PackBuiltin(b) => {
                node!(PackBuiltin, builtin: Doc::atom(format!("{b:?}").to_ascii_lowercase()))
            }
            Nominal { symbol, category: c } => {
                node!(Nominal, symbol: self.symbol(symbol), category: category(c))
            }
            Bound { symbol, environment, category: c } => {
                node!(Bound, symbol: self.symbol(symbol), environment: self.context(environment)?,
                    category: category(c))
            }
            Constant { ty, .. } => node!(Constant, value: self.value(id)?, type: self.term(ty)?),
            Variable { symbol, domain: d } => {
                node!(Variable, symbol: self.symbol(symbol), domain: domain(d))
            }
            FamilyVariable { symbol, signature } => node!(FamilyVariable, symbol: self.symbol(symbol),
                signature: self.signature(signature)?),
            Family { symbol, environment, signature } => {
                node!(Family, symbol: self.symbol(symbol), environment: self.context(environment)?,
                    signature: self.signature(signature)?)
            }
            FamilyView { family, formal, signature, environment } => {
                node!(FamilyView, family: self.term(family)?, formal: self.symbol(formal),
                    signature: self.signature(signature)?, environment: self.context(environment)?)
            }
            Application { family, arguments, category: c } => {
                node!(Application, family: self.term(family)?, arguments: self.pack(arguments)?,
                    category: category(c), selected: Doc::opt(self.db.selected(id).map(|s| self.symbol(s))))
            }
            Member { receiver, name } => node!(Member, receiver: self.term(receiver)?,
                name: Doc::Text(self.db.store().name_text(name).to_owned())),
            Pack(p) => node!(Pack, elements: self.pack(p)?),
            Sequence { fixed, tail } => {
                node!(Sequence, fixed: self.pack(fixed)?, tail: self.optional(tail)?)
            }
            DependentPack(f) => node!(DependentPack, formal: self.symbol(f)),
            PendingApplication { family, segments } => {
                let mut parts = Vec::new();
                for segment in segments {
                    parts.push(match segment {
                        k::Segment::Known(p) => node!(Known, elements: self.pack(p)?),
                        k::Segment::Pending(t) => node!(Pending, term: self.term(t)?),
                    });
                }
                node!(PendingApplication, family: self.term(family)?, segments: Doc::List(parts))
            }
            PendingReference { syntax, steps, template } => {
                node!(PendingReference, at: self.at(syntax), steps: Doc::atom(steps),
                    template: self.term(template)?)
            }
            PendingExpansion { syntax, environment } => node!(PendingExpansion, at: self.at(syntax),
                environment: self.context(environment)?),
            PendingValue { syntax, environment } => node!(PendingValue, at: self.at(syntax),
                environment: self.context(environment)?),
            PendingIndex { receiver, index } => node!(PendingIndex, receiver: self.term(receiver)?,
                index: self.term(index)?),
            PendingPackIndex { syntax, environment } => node!(PendingPackIndex, at: self.at(syntax),
                environment: self.context(environment)?),
        })
    }
}

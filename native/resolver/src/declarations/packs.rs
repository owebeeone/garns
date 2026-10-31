//! Declaration-time pack rules (variadic plan D2, D3, D4), checked once per file and
//! independent of any application:
//!
//! - header shape (D2): a primary or family-formal header declares at most one pack,
//!   last; no pack formal is `public`. A specialization's own header may declare
//!   several packs anywhere, since they are deduced rather than bound by position.
//! - expansion sites (D3): a pack name appears only in the pattern of `...` or of
//!   `...[I]`; every such pattern names a pack; a pack already expanded inside a
//!   pattern is not expanded again by an outer `...` or `...[`.
//! - specialization pattern shape (D4): each sequence of a specialization pattern ends
//!   in at most one expansion, which is last and expands a bare pack name.
//!
//! Whether a name is a pack is decided lexically: a name refers to its nearest
//! enclosing binding among declaration and specialization formals, declaration members,
//! operation parameters and local binders (`let`, `for each`, `every`, `exists`). A
//! `let` binds for its whole block, so a use before it is not reported (a missed
//! diagnostic rather than a false one).
//!
//! Checked later, with resolution: an expansion inside an index bracket
//! (`E_PACK_EXPANSION_CONTEXT`, receiver dispatch H3) and specialization packs that
//! occur in no sequence (`E_UNBOUND_SPECIALIZATION_PARAMETER`, at registration). A pack
//! default (`E_PACK_DEFAULT`) has no syntax under the D1 grammar: it is a parse error.

use std::collections::BTreeSet;

use garns_syntax::Value;

use super::kinds::{FormalCategory, Modifiers, Visibility};
use super::model::*;
use super::syntax::{declared_name, declaring_nodes, definition, member_nodes, Declaring, FormalView};
use super::Core;
use crate::cst::{child_tokens, children, descendant_tokens, first_text, nodes, position, Grammar};
use crate::intern::{map, Map};

/// A pack formal of the file.
struct Pack<'a> {
    name: String,
    node: &'a Value,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SiteKind {
    /// `Pattern...`
    Expansion,
    /// `Pattern...[I]`
    Index,
}

/// An open `...` or `...[` whose pattern is being walked.
struct Site<'a> {
    kind: SiteKind,
    /// The `...` or `...[` token.
    at: &'a Value,
    /// Packs named in the pattern itself.
    direct: BTreeSet<usize>,
    /// Packs named under an inner `...` of the pattern.
    inner: BTreeSet<usize>,
    /// Inside a specialization pattern (a deduction context).
    deduced: bool,
    /// The pattern is a bare name.
    bare: bool,
}

/// The state of one file's walk.
struct PackWalk<'a> {
    file: FileId,
    /// The file's root scope, for diagnostic provenance.
    scope: ScopeId,
    packs: Vec<Pack<'a>>,
    /// Lexical frames, innermost last: each name a frame binds, and the pack it is.
    frames: Vec<Map<String, Option<usize>>>,
    /// How many frames bind each name to a pack. Only these names need a lookup.
    pack_names: Map<String, usize>,
    sites: Vec<Site<'a>>,
}

const PUBLIC: Declaring = Declaring { visibility: Visibility::Public, modifiers: Modifiers::NONE };

/// Whether a child of `node` is still in a deduced (pattern) position: type references,
/// applications and their arguments, and single-child wrappers around them.
fn keeps_deduction(g: Grammar<'_>, node: &Value) -> bool {
    matches!(g.rule(node), "type_ref" | "path" | "postfix_part" | "bracket_arguments" | "pack_expansion")
        || (nodes(node).count() == 1 && child_tokens(node).next().is_none())
}

/// The name of a pattern that is a bare name (`Args`), under single-child wrappers.
fn bare_name<'a>(g: Grammar<'a>, mut value: &'a Value) -> Option<&'a Value> {
    loop {
        if g.is(value, "path") {
            let mut parts = nodes(value);
            return match (parts.next(), parts.next()) {
                (Some(name), None) if g.is(name, "name") => Some(name),
                _ => None,
            };
        }
        let mut parts = nodes(value);
        match (parts.next(), parts.next(), child_tokens(value).next()) {
            (Some(only), None, None) => value = only,
            _ => return None,
        }
    }
}

/// The first token child of a node (`...` of an expansion, `...[` of an index).
fn first_token(value: &Value) -> &Value {
    children(value).iter().find(|c| matches!(c, Value::Token(_))).unwrap_or(value)
}

impl<'a> Core<'a> {
    /// Check the pack rules of the file whose root is `root`.
    pub(super) fn check_packs(&mut self, root: &'a Value, scope: ScopeId, file: FileId) -> Result<(), Malformed> {
        let mut walk = PackWalk { file, scope, packs: Vec::new(), frames: Vec::new(), pack_names: map(), sites: Vec::new() };
        self.walk_packs(&mut walk, root, false)
    }

    fn walk_packs(&mut self, w: &mut PackWalk<'a>, node: &'a Value, deduced: bool) -> Result<(), Malformed> {
        let g = self.grammar;
        let rule = g.rule(node);
        if definition(rule).is_some() || rule == "specialization_decl" {
            return self.walk_declaration(w, node, rule);
        }
        if rule == "template_parameter"
            && let Some(header) = g.first(node, "template_parameters")
        {
            // The result-surface contract of a family formal can name its own
            // nested pack. That pack is local to the formal, not the outer body.
            let formals = FormalView::decode_header(g, header)?;
            let pushed = formals.iter().any(|formal| formal.category == FormalCategory::Pack) || !w.pack_names.is_empty();
            if pushed {
                let names = formals.iter().map(|formal| {
                    let pack = (formal.category == FormalCategory::Pack).then(|| {
                        w.packs.push(Pack { name: formal.name.clone(), node: formal.node });
                        w.packs.len() - 1
                    });
                    (formal.name.clone(), pack)
                }).collect();
                push_frame(w, names);
            }
            for child in nodes(node) {
                self.walk_packs(w, child, false)?;
            }
            if pushed { pop_frame(w); }
            return Ok(());
        }
        match rule {
            "pack_expansion" => return self.walk_expansion(w, node, deduced),
            "path" => return self.walk_path(w, node, deduced),
            "callable_path" => {
                if let Some(root) = child_tokens(node).next() {
                    self.use_name(w, &root.text, node);
                }
                return Ok(());
            }
            "every_expr" | "for_effect" | "exists_expr" => return self.walk_binder(w, node, rule),
            _ => {}
        }
        if deduced && rule == "bracket_arguments" {
            self.check_sequence(w, node);
        }
        let lets: Vec<(String, Option<usize>)> = g
            .named(node, "let_effect")
            .filter_map(|binding| g.first(binding, "name").and_then(first_text))
            .map(|name| (name.to_owned(), None))
            .collect();
        let pushed = !lets.is_empty() && !w.pack_names.is_empty();
        if pushed {
            push_frame(w, lets);
        }
        let deduced = deduced && keeps_deduction(g, node);
        for child in nodes(node) {
            self.walk_packs(w, child, deduced)?;
        }
        if pushed {
            pop_frame(w);
        }
        Ok(())
    }

    /// A declaration or specialization: check its header, then walk it with a frame of
    /// the names it binds.
    fn walk_declaration(&mut self, w: &mut PackWalk<'a>, node: &'a Value, rule: &str) -> Result<(), Malformed> {
        let g = self.grammar;
        let specialization = rule == "specialization_decl";
        let formals = match g.first(node, "template_parameters") {
            Some(header) => FormalView::decode_header(g, header)?,
            None => Vec::new(),
        };
        self.check_header(w, &formals, !specialization);
        let declares_pack = formals.iter().any(|f| f.category == FormalCategory::Pack);
        let pushed = declares_pack || !w.pack_names.is_empty();
        if pushed {
            let mut names = Vec::new();
            for formal in &formals {
                let pack = (formal.category == FormalCategory::Pack).then(|| {
                    w.packs.push(Pack { name: formal.name.clone(), node: formal.node });
                    w.packs.len() - 1
                });
                names.push((formal.name.clone(), pack));
            }
            let members = if specialization {
                g.first(node, "module_body").or_else(|| g.first(node, "world_body")).map_or_else(Vec::new, |b| nodes(b).collect())
            } else {
                member_nodes(g, node, rule)
            };
            let mut found = Vec::new();
            for member in members {
                declaring_nodes(g, member, PUBLIC, &mut found)?;
            }
            for (declaring, _) in found {
                if let Some(name) = declared_name(g, declaring)? {
                    names.push((name, None));
                }
            }
            if let Some(parameters) = g.first(node, "parameters") {
                for parameter in g.named(parameters, "parameter") {
                    if let Some(name) = g.first(parameter, "name").and_then(first_text) {
                        names.push((name.to_owned(), None));
                    }
                }
            }
            for variant in g.named(node, "enum_name") {
                names.push((descendant_tokens(variant).map(|t| t.text.as_str()).collect(), None));
            }
            push_frame(w, names);
        }
        for child in nodes(node) {
            let deduced = specialization && g.is(child, "type_ref");
            self.walk_packs(w, child, deduced)?;
        }
        if pushed {
            pop_frame(w);
        }
        Ok(())
    }

    /// `every x in ... {..}`, `for each x in ... {..}`, `exists P x where ...`: the bound
    /// name is visible in the body only.
    fn walk_binder(&mut self, w: &mut PackWalk<'a>, node: &'a Value, rule: &str) -> Result<(), Malformed> {
        let g = self.grammar;
        let name = g.first(node, "name").and_then(first_text).map(str::to_owned);
        let body = match rule {
            "every_expr" => g.first(node, "condition_block"),
            "for_effect" => g.first(node, "effects_block"),
            _ => nodes(node).last(),
        };
        for child in nodes(node) {
            let is_body = body.is_some_and(|b| std::ptr::eq(b, child));
            let pushed = is_body && !w.pack_names.is_empty() && name.is_some();
            if pushed {
                push_frame(w, vec![(name.clone().unwrap_or_default(), None)]);
            }
            self.walk_packs(w, child, false)?;
            if pushed {
                pop_frame(w);
            }
        }
        Ok(())
    }

    /// A reference: its root name, then its steps. A `...[I]` step closes an index site
    /// whose pattern is everything before it; its index expression is outside that site.
    fn walk_path(&mut self, w: &mut PackWalk<'a>, node: &'a Value, deduced: bool) -> Result<(), Malformed> {
        let g = self.grammar;
        let parts: Vec<&'a Value> = nodes(node).collect();
        let Some((&root, steps)) = parts.split_first() else { return Ok(()) };
        for index in steps.iter().rev().filter(|s| g.is(s, "pack_index")) {
            w.sites.push(Site { kind: SiteKind::Index, at: first_token(index), direct: BTreeSet::new(), inner: BTreeSet::new(), deduced, bare: false });
        }
        if g.is(root, "name") {
            if let Some(text) = first_text(root) {
                self.use_name(w, text, root);
            }
        } else {
            self.walk_packs(w, root, deduced)?;
        }
        for &step in steps {
            if g.is(step, "pack_index") {
                self.close_site(w);
                for child in nodes(step) {
                    self.walk_packs(w, child, false)?;
                }
            } else {
                self.walk_packs(w, step, deduced)?;
            }
        }
        Ok(())
    }

    fn walk_expansion(&mut self, w: &mut PackWalk<'a>, node: &'a Value, deduced: bool) -> Result<(), Malformed> {
        let g = self.grammar;
        let bare = nodes(node).next().and_then(|pattern| bare_name(g, pattern)).is_some();
        w.sites.push(Site { kind: SiteKind::Expansion, at: first_token(node), direct: BTreeSet::new(), inner: BTreeSet::new(), deduced, bare });
        for child in nodes(node) {
            self.walk_packs(w, child, deduced)?;
        }
        self.close_site(w);
        Ok(())
    }

    /// A use of `name` at `at`: a pack belongs to the innermost open site, or is unexpanded.
    fn use_name(&mut self, w: &mut PackWalk<'a>, name: &str, at: &'a Value) {
        if !w.pack_names.contains_key(name) {
            return;
        }
        self.counters.pack_lookups.bump();
        let Some(pack) = w.frames.iter().rev().find_map(|frame| frame.get(name)).copied().flatten() else { return };
        if let Some(site) = w.sites.last_mut() {
            site.direct.insert(pack);
            return;
        }
        let message = format!("pack {name} must be expanded with {name}... or indexed with {name}...[I]");
        let note = self.pack_note(w, pack);
        let _ = self.report("E_PACK_UNEXPANDED", message, at, w.scope, vec![note]);
    }

    fn close_site(&mut self, w: &mut PackWalk<'a>) {
        let Some(site) = w.sites.pop() else { return };
        let what = if site.kind == SiteKind::Expansion { "`...`" } else { "`...[`" };
        let again = site.direct.intersection(&site.inner).next().or_else(|| site.inner.iter().next()).copied();
        let failure = if site.direct.is_empty() || site.direct.intersection(&site.inner).next().is_some() {
            match again {
                Some(pack) => Some(("E_PACK_NESTED_EXPANSION", format!("pack {} is already expanded inside the pattern of this {what}", w.packs[pack].name), Some(pack))),
                None => Some(("E_EXPANSION_NOT_PACK", format!("the pattern of this {what} names no pack"), None)),
            }
        } else if site.deduced && site.kind == SiteKind::Expansion && !site.bare {
            let pack = site.direct.iter().next().copied();
            Some(("E_PACK_PATTERN", "a specialization pattern may expand only a bare pack name".to_owned(), pack))
        } else {
            None
        };
        match failure {
            Some((code, message, pack)) => {
                let notes = pack.map(|p| vec![self.pack_note(w, p)]).unwrap_or_default();
                let _ = self.report(code, message, site.at, w.scope, notes);
            }
            None if site.kind == SiteKind::Expansion => {
                if let Some(parent) = w.sites.last_mut() {
                    parent.inner.extend(site.direct);
                    parent.inner.extend(site.inner);
                }
            }
            None => {}
        }
    }

    /// D2: one trailing pack per primary or family-formal header, and no public pack.
    fn check_header(&mut self, w: &mut PackWalk<'a>, formals: &[FormalView<'a>], primary: bool) {
        for formal in formals.iter().filter(|f| f.category == FormalCategory::Pack && f.public) {
            let message = format!("pack formal {0} cannot be public: packs are not members (index it with {0}...[I])", formal.name);
            let _ = self.report("E_PACK_PUBLIC", message, formal.node, w.scope, Vec::new());
        }
        if primary {
            let packs: Vec<usize> = (0..formals.len()).filter(|&i| formals[i].category == FormalCategory::Pack).collect();
            if let Some(&first) = packs.first() {
                let note = self.formal_note(w, formals[first].node, &formals[first].name);
                for &extra in &packs[1..] {
                    let message = format!("a header declares at most one pack formal; {} is a second", formals[extra].name);
                    let _ = self.report("E_PACK_MULTIPLE", message, formals[extra].node, w.scope, vec![note.clone()]);
                }
                if formals[first + 1..].iter().any(|f| f.category != FormalCategory::Pack) {
                    let message = format!("pack formal {} must be the last formal of its header", formals[first].name);
                    let _ = self.report("E_PACK_POSITION", message, formals[first].node, w.scope, Vec::new());
                }
            }
        }
        for formal in formals.iter().filter(|f| f.category == FormalCategory::Family) {
            self.check_header(w, &formal.nested, true);
        }
    }

    /// D4: a sequence of a specialization pattern ends in at most one expansion, last.
    fn check_sequence(&mut self, w: &mut PackWalk<'a>, arguments: &'a Value) {
        let g = self.grammar;
        let elements: Vec<&'a Value> = nodes(arguments).collect();
        let expansions: Vec<usize> = (0..elements.len()).filter(|&i| g.is(elements[i], "pack_expansion")).collect();
        let failure = match expansions.as_slice() {
            [] => None,
            [only] if only + 1 == elements.len() => None,
            [only] => Some((*only, "a pack expansion must be the last element of a specialization pattern sequence")),
            [_, second, ..] => Some((*second, "a specialization pattern sequence ends in at most one pack expansion")),
        };
        if let Some((element, message)) = failure {
            let _ = self.report("E_PACK_PATTERN", message.to_owned(), first_token(elements[element]), w.scope, Vec::new());
        }
    }

    fn formal_note(&self, w: &PackWalk<'a>, node: &Value, name: &str) -> Note {
        let (line, column) = position(node);
        Note { file: self.files[w.file].path.clone(), line, column, declaration: name.to_owned() }
    }

    fn pack_note(&self, w: &PackWalk<'a>, pack: usize) -> Note {
        self.formal_note(w, w.packs[pack].node, &w.packs[pack].name)
    }
}

fn push_frame(w: &mut PackWalk<'_>, names: Vec<(String, Option<usize>)>) {
    let mut frame: Map<String, Option<usize>> = map();
    for (name, pack) in names {
        frame.entry(name).or_insert(pack);
    }
    for (name, pack) in frame.iter() {
        if pack.is_some() {
            *w.pack_names.entry(name.clone()).or_insert(0) += 1;
        }
    }
    w.frames.push(frame);
}

fn pop_frame(w: &mut PackWalk<'_>) {
    let Some(frame) = w.frames.pop() else { return };
    for (name, pack) in frame {
        if pack.is_none() {
            continue;
        }
        if let Some(count) = w.pack_names.get_mut(&name) {
            *count -= 1;
            if *count == 0 {
                w.pack_names.remove(&name);
            }
        }
    }
}

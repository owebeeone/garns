//! Gate 0 prototype (Rust resolver plan, Phase 1).
//!
//! One program shape, end to end, on the plan's data model:
//! - module families with `type`, `value` and pack formals (`...Xs`);
//! - full and partial specializations, with sequence patterns for packs (variadic D4);
//! - application with pack expansion (`F[Rest...]`) and pack-aware binding (D2);
//! - member aliases (`public alias T = C[N-1].T`), integer arithmetic, `create`.
//!
//! Identities are interned (terms, packs, instances), each instance member is resolved
//! once, and depth is plain recursion counted against `max_depth` (R4) on a thread the
//! caller sizes. Work counters (R2) and the deepest stack position are recorded.
//! Each creation is rendered as part of resolution, on that thread, so callers only read
//! strings (Gate 0 Safety P2-6); `resolve` times parsing and resolution separately
//! (Consistency P3-1).
//!
//! Prototype limits: integers are `i128`; only the forms above are understood; anything
//! else is `E_UNSUPPORTED` with a position.

use std::time::{Duration, Instant};

use garns_syntax::{Parser, Value};

use crate::cst::{child_tokens, first_text, nodes, position, Syntax};
use crate::intern::{map, Interner, Map};
use crate::packs::Packs;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Term {
    Builtin(u32),  // interned name
    Int(i128),
    Family(u32),   // an unapplied family
    Instance(u32), // an applied family
    Pack(u32),     // an interned pack
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FormalKind {
    Type,
    Value,
    Pack,
}

struct Formal {
    name: u32,
    kind: FormalKind,
}

struct Family<'a> {
    name: u32,
    formals: Vec<Formal>,
    body: Option<&'a Value>,
    specializations: Vec<usize>,
}

struct Specialization<'a> {
    formals: Vec<Formal>,
    patterns: Vec<&'a Value>, // bracket argument nodes of the header's type_ref
    body: &'a Value,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct InstanceKey {
    family: u32,
    arguments: Vec<u32>, // term IDs, one per primary formal (a pack formal's is a Pack)
}

#[derive(Clone)]
struct Selected<'a> {
    body: &'a Value,
    bindings: Vec<(u32, u32)>, // (name, term ID)
}

#[derive(Default, Clone, Debug)]
pub struct Counters {
    pub lookups: u64,
    pub pattern_comparisons: u64,
    pub pack_comparisons: u64,
    pub terms: u64,
    pub instances: u64,
    pub selections: u64,
    pub member_resolutions: u64,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub line: usize,
    pub column: usize,
}

/// Pack elements shown when a creation is rendered (`Outcome::render`).
pub const SHOWN_PACK_ELEMENTS: usize = 4;

#[derive(Clone, Debug)]
pub struct Creation {
    pub name: String,
    pub instance: u32,
    /// The created instance's term.
    pub term: u32,
    /// `Outcome::render` of `term`, made during resolution.
    pub rendered: String,
}

/// Wall-clock durations of one `resolve` call (Gate 0 measurements, Consistency P3-1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Timings {
    /// Parsing the source into a syntax tree, on the caller's thread.
    pub parse: Duration,
    /// Resolution: starting the sized thread, resolving and rendering on it, and joining
    /// it. The basis of the time per level and of the handoff percentages.
    pub resolution: Duration,
    /// Rendering for the Python summary, included in `resolution` and reported
    /// separately so moving it to this thread does not hide handoff work (D-13).
    pub rendering: Duration,
    /// The part of `resolution` before the work starts on the new thread.
    pub thread_start: Duration,
    /// The part of `resolution` after the work ends: the thread exits and is joined.
    pub join: Duration,
    /// Releasing the syntax tree after resolution, on the caller's thread. Part of
    /// neither `parse` nor `resolution`.
    pub release: Duration,
}

pub struct Outcome {
    pub diagnostics: Vec<Diagnostic>,
    pub creations: Vec<Creation>,
    pub counters: Counters,
    pub deepest: usize,
    pub stack_bytes: usize,
    pub terms: Vec<Term>,
    pub instances: Vec<(u32, Vec<u32>)>, // (family name, argument term IDs)
    pub pack_arrays: Vec<Vec<u32>>,
    pub pack_layouts: Vec<(u32, u32, u32)>,
    pub names: Vec<String>,
    /// Set by `resolve`; zero when `Resolver::run` is called directly.
    pub timings: Timings,
}

/// A piece of rendered text still to be written.
enum Piece {
    Term(u32),
    Text(&'static str),
    More(usize),
}

/// Queue `items` on the pending stack so they are written in order, separated by commas.
fn push_list(pending: &mut Vec<Piece>, items: &[u32]) {
    for (index, &item) in items.iter().enumerate().rev() {
        pending.push(Piece::Term(item));
        if index > 0 {
            pending.push(Piece::Text(", "));
        }
    }
}

impl Outcome {
    /// A readable rendering of a term (packs abbreviated beyond `limit` elements). The
    /// pieces still to be written are kept on the heap instead of recursing, so a term
    /// nested as deeply as resolution can build needs no stack, and the cost is linear in
    /// the length of the text.
    pub fn render(&self, term: u32, limit: usize) -> String {
        let mut text = String::new();
        let mut pending = vec![Piece::Term(term)];
        while let Some(piece) = pending.pop() {
            match piece {
                Piece::Text(literal) => text.push_str(literal),
                Piece::More(count) => text.push_str(&format!(", … {count} more")),
                Piece::Term(term) => match self.terms[term as usize] {
                    Term::Builtin(name) | Term::Family(name) => text.push_str(&self.names[name as usize]),
                    Term::Int(value) => text.push_str(&value.to_string()),
                    Term::Instance(instance) => {
                        let (family, arguments) = &self.instances[instance as usize];
                        text.push_str(&self.names[*family as usize]);
                        text.push('[');
                        pending.push(Piece::Text("]"));
                        push_list(&mut pending, arguments);
                    }
                    Term::Pack(pack) => {
                        let (array, start, end) = self.pack_layouts[pack as usize];
                        let elements = &self.pack_arrays[array as usize][start as usize..end as usize];
                        text.push('(');
                        pending.push(Piece::Text(")"));
                        if elements.len() > limit {
                            pending.push(Piece::More(elements.len() - limit));
                        }
                        push_list(&mut pending, &elements[..elements.len().min(limit)]);
                    }
                },
            }
        }
        text
    }
}

/// Raised after a diagnostic is recorded; unwinds to the enclosing declaration.
struct Stop;

struct Context {
    bindings: Vec<(u32, u32)>,
}

struct Kinds {
    start: usize,
    module_decl: usize,
    specialization_decl: usize,
    create_decl: usize,
    template_parameters: usize,
    template_parameter: usize,
    pack_parameter: usize,
    parameter_kind: usize,
    name: usize,
    type_ref: usize,
    module_body: usize,
    declaration: usize,
    alias_template_decl: usize,
    boolean_sequence: usize,
    path: usize,
    bracket_arguments: usize,
    pack_expansion: usize,
    number: usize,
    sum: usize,
    kw_type: usize,
    kw_value: usize,
}

impl Kinds {
    fn new(syntax: &Syntax<'_>) -> Self {
        Self {
            start: syntax.id("start"),
            module_decl: syntax.id("module_decl"),
            specialization_decl: syntax.id("specialization_decl"),
            create_decl: syntax.id("create_decl"),
            template_parameters: syntax.id("template_parameters"),
            template_parameter: syntax.id("template_parameter"),
            pack_parameter: syntax.id("pack_parameter"),
            parameter_kind: syntax.id("parameter_kind"),
            name: syntax.id("name"),
            type_ref: syntax.id("type_ref"),
            module_body: syntax.id("module_body"),
            declaration: syntax.id("declaration"),
            alias_template_decl: syntax.id("alias_template_decl"),
            boolean_sequence: syntax.id("boolean_sequence"),
            path: syntax.id("path"),
            bracket_arguments: syntax.id("bracket_arguments"),
            pack_expansion: syntax.id("pack_expansion"),
            number: syntax.id("number"),
            sum: syntax.id("sum"),
            kw_type: syntax.id("KW_TYPE"),
            kw_value: syntax.id("KW_VALUE"),
        }
    }
}

enum Actual {
    One(u32),
    Splice(u32), // a pack's elements, in order
}

pub struct Resolver<'a, 'p> {
    syntax: Syntax<'p>,
    k: Kinds,
    max_depth: usize,
    names: Interner<String>,
    terms: Interner<Term>,
    packs: Packs,
    instances: Interner<InstanceKey>,
    families: Vec<Family<'a>>,
    family_by_name: Map<u32, usize>,
    specializations: Vec<Specialization<'a>>,
    selected: Map<u32, Option<Selected<'a>>>,
    members: Map<(u32, u32), Option<u32>>,
    in_progress: Map<(u32, u32), ()>,
    builtins: Map<u32, ()>,
    depth: usize,
    top_marker: usize,
    pub deepest: usize,
    pub stack_bytes: usize,
    pub counters: Counters,
    pub diagnostics: Vec<Diagnostic>,
}

impl<'a, 'p> Resolver<'a, 'p> {
    pub fn new(parser: &'p Parser, max_depth: usize) -> Self {
        let syntax = Syntax::new(parser);
        let k = Kinds::new(&syntax);
        let mut resolver = Self {
            syntax,
            k,
            max_depth,
            names: Interner::default(),
            terms: Interner::default(),
            packs: Packs::new(),
            instances: Interner::default(),
            families: Vec::new(),
            family_by_name: map(),
            specializations: Vec::new(),
            selected: map(),
            members: map(),
            in_progress: map(),
            builtins: map(),
            depth: 0,
            top_marker: 0,
            deepest: 0,
            stack_bytes: 0,
            counters: Counters::default(),
            diagnostics: Vec::new(),
        };
        for builtin in ["Integer", "Text", "Boolean"] {
            let id = resolver.name(builtin);
            resolver.builtins.insert(id, ());
        }
        resolver
    }

    fn name(&mut self, text: &str) -> u32 {
        self.names.intern(text.to_owned()).0
    }

    fn term(&mut self, term: Term) -> u32 {
        let (id, new) = self.terms.intern(term);
        if new {
            self.counters.terms += 1;
        }
        id
    }

    fn error(&mut self, code: &'static str, message: String, at: &Value) -> Stop {
        let (line, column) = position(at);
        self.diagnostics.push(Diagnostic { code, message, line, column });
        Stop
    }

    fn scalar(&self, mut value: &'a Value) -> &'a Value {
        while self.syntax.is(value, self.k.boolean_sequence) {
            let mut children = nodes(value);
            match (children.next(), children.next()) {
                (Some(only), None) => value = only,
                _ => break,
            }
        }
        value
    }

    fn child(&self, value: &'a Value, kind: usize) -> Option<&'a Value> {
        nodes(value).find(|child| self.syntax.is(child, kind))
    }

    fn text_name(&mut self, value: &'a Value) -> u32 {
        let text = first_text(value).unwrap_or("").to_owned();
        self.name(&text)
    }

    fn formals(&mut self, parameters: Option<&'a Value>) -> Result<Vec<Formal>, Stop> {
        let mut formals = Vec::new();
        let Some(parameters) = parameters else { return Ok(formals) };
        for parameter in nodes(parameters) {
            let name_node = self.child(parameter, self.k.name).ok_or(Stop)?;
            let name = self.text_name(name_node);
            if self.syntax.is(parameter, self.k.pack_parameter) {
                formals.push(Formal { name, kind: FormalKind::Pack });
                continue;
            }
            if !self.syntax.is(parameter, self.k.template_parameter) {
                return Err(self.error("E_UNSUPPORTED", "unsupported formal".into(), parameter));
            }
            let kind_node = self.child(parameter, self.k.parameter_kind);
            let kind = match kind_node.and_then(|n| child_tokens(n).next()).map(|t| t.kind) {
                Some(kind) if kind == self.k.kw_type => FormalKind::Type,
                Some(kind) if kind == self.k.kw_value => FormalKind::Value,
                _ => return Err(self.error("E_UNSUPPORTED", "unsupported formal kind".into(), parameter)),
            };
            formals.push(Formal { name, kind });
        }
        Ok(formals)
    }

    /// The root name and bracket argument nodes of a `type_ref` header such as `C[N]`.
    fn header(&mut self, type_ref: &'a Value) -> Result<(u32, Vec<&'a Value>), Stop> {
        let path = self.child(type_ref, self.k.path).ok_or(Stop)?;
        let mut parts = nodes(path);
        let root = parts.next().ok_or(Stop)?;
        let name = self.text_name(root);
        let mut arguments = Vec::new();
        for part in parts {
            match self.child(part, self.k.bracket_arguments) {
                Some(brackets) if arguments.is_empty() => arguments.extend(nodes(brackets)),
                _ => return Err(self.error("E_UNSUPPORTED", "unsupported specialization header".into(), part)),
            }
        }
        Ok((name, arguments))
    }

    // ---- Collection ------------------------------------------------------------------

    fn collect(&mut self, root: &'a Value) -> Vec<&'a Value> {
        let mut creations = Vec::new();
        let mut pending = Vec::new();
        for item in nodes(root) {
            let kind = self.syntax.kind(item);
            if kind == self.k.module_decl {
                let name_node = self.child(item, self.k.name);
                let Some(name_node) = name_node else { continue };
                let name = self.text_name(name_node);
                let Ok(formals) = self.formals(self.child(item, self.k.template_parameters)) else { continue };
                let body = self.child(item, self.k.module_body);
                self.family_by_name.insert(name, self.families.len());
                self.families.push(Family { name, formals, body, specializations: Vec::new() });
            } else if kind == self.k.specialization_decl {
                pending.push(item);
            } else if kind == self.k.create_decl {
                creations.push(item);
            } else {
                let _ = self.error("E_UNSUPPORTED", format!("unsupported declaration {}", self.syntax.name_of(item)), item);
            }
        }
        for item in pending {
            let Ok(formals) = self.formals(self.child(item, self.k.template_parameters)) else { continue };
            let (Some(type_ref), Some(body)) = (self.child(item, self.k.type_ref), self.child(item, self.k.module_body)) else { continue };
            let Ok((family_name, patterns)) = self.header(type_ref) else { continue };
            let Some(&family) = self.family_by_name.get(&family_name) else {
                let _ = self.error("E_SPECIALIZATION_FAMILY", "unknown specialization family".into(), type_ref);
                continue;
            };
            let id = self.specializations.len();
            self.specializations.push(Specialization { formals, patterns, body });
            self.families[family].specializations.push(id);
        }
        creations
    }

    // ---- Evaluation ------------------------------------------------------------------

    fn integer(&mut self, value: &'a Value, context: &Context) -> Result<i128, Stop> {
        let term = self.eval(value, context)?;
        match *self.terms.get(term) {
            Term::Int(n) => Ok(n),
            _ => Err(self.error("E_CONSTANT_OPERAND_TYPE", "integer expected".into(), value)),
        }
    }

    fn eval(&mut self, value: &'a Value, context: &Context) -> Result<u32, Stop> {
        let value = self.scalar(value);
        let kind = self.syntax.kind(value);
        if kind == self.k.number {
            let text = first_text(value).unwrap_or("0");
            return match text.parse::<i128>() {
                Ok(n) => Ok(self.term(Term::Int(n))),
                Err(_) => Err(self.error("E_UNSUPPORTED", "integer beyond the prototype's range".into(), value)),
            };
        }
        if kind == self.k.sum {
            let mut operands = nodes(value);
            let left = operands.next().ok_or(Stop)?;
            let mut total = self.integer(left, context)?;
            let operators: Vec<String> = child_tokens(value).map(|t| t.text.clone()).collect();
            for (operator, operand) in operators.iter().zip(operands) {
                let right = self.integer(operand, context)?;
                total = match operator.as_str() {
                    "+" => total.checked_add(right),
                    "-" => total.checked_sub(right),
                    _ => None,
                }
                .ok_or_else(|| self.error("E_CONSTANT_INVALID_VALUE", "integer overflow".into(), value))?;
            }
            return Ok(self.term(Term::Int(total)));
        }
        if kind == self.k.path {
            return self.path(value, context);
        }
        Err(self.error("E_UNSUPPORTED", format!("unsupported expression {}", self.syntax.name_of(value)), value))
    }

    fn lookup(&mut self, name: u32, context: &Context, at: &'a Value) -> Result<u32, Stop> {
        self.counters.lookups += 1;
        if let Some(&(_, term)) = context.bindings.iter().rev().find(|(n, _)| *n == name) {
            return Ok(term);
        }
        if let Some(&family) = self.family_by_name.get(&name) {
            return Ok(self.term(Term::Family(family as u32)));
        }
        if self.builtins.contains_key(&name) {
            return Ok(self.term(Term::Builtin(name)));
        }
        Err(self.error("E_NAME", format!("unknown name {}", self.names.get(name)), at))
    }

    fn path(&mut self, path: &'a Value, context: &Context) -> Result<u32, Stop> {
        let mut parts = nodes(path);
        let root = parts.next().ok_or(Stop)?;
        let name = self.text_name(root);
        let mut current = self.lookup(name, context, root)?;
        for part in parts {
            if let Some(brackets) = self.child(part, self.k.bracket_arguments) {
                let Term::Family(family) = *self.terms.get(current) else {
                    return Err(self.error("E_UNSUPPORTED", "indexing is outside the prototype".into(), part));
                };
                current = self.apply(family as usize, brackets, context)?;
            } else if let Some(member_name) = self.child(part, self.k.name) {
                let member = self.text_name(member_name);
                let Term::Instance(instance) = *self.terms.get(current) else {
                    return Err(self.error("E_MEMBER", "member of a non-instance".into(), part));
                };
                current = self.member(instance, member, part)?;
            } else {
                return Err(self.error("E_UNSUPPORTED", "unsupported reference step".into(), part));
            }
        }
        Ok(current)
    }

    // ---- Application and binding (D2, D3) --------------------------------------------

    fn actuals(&mut self, brackets: &'a Value, context: &Context) -> Result<Vec<Actual>, Stop> {
        let mut actuals = Vec::new();
        for argument in nodes(brackets) {
            if self.syntax.is(argument, self.k.pack_expansion) {
                let pattern = nodes(argument).next().ok_or(Stop)?;
                let term = self.eval(pattern, context)?;
                match *self.terms.get(term) {
                    Term::Pack(pack) => actuals.push(Actual::Splice(pack)),
                    _ => return Err(self.error("E_EXPANSION_NOT_PACK", "`...` applied to a non-pack".into(), argument)),
                }
            } else {
                actuals.push(Actual::One(self.eval(argument, context)?));
            }
        }
        Ok(actuals)
    }

    fn apply(&mut self, family: usize, brackets: &'a Value, context: &Context) -> Result<u32, Stop> {
        let actuals = self.actuals(brackets, context)?;
        let formals: Vec<FormalKind> = self.families[family].formals.iter().map(|f| f.kind).collect();
        let fixed = formals.iter().filter(|k| **k != FormalKind::Pack).count();
        let has_pack = formals.last() == Some(&FormalKind::Pack);
        // Flatten only what must be: a single trailing splice binds the pack in O(1).
        let mut arguments = Vec::with_capacity(formals.len());
        let mut iter = actuals.into_iter().peekable();
        for _ in 0..fixed {
            match iter.next() {
                Some(Actual::One(term)) => arguments.push(term),
                _ => return Err(self.error("E_ARITY", "too few template arguments".into(), brackets)),
            }
        }
        if has_pack {
            let rest: Vec<Actual> = iter.collect();
            let pack = match rest.as_slice() {
                [Actual::Splice(pack)] => *pack,
                _ => {
                    let mut elements = Vec::new();
                    for actual in &rest {
                        match actual {
                            Actual::One(term) => elements.push(*term),
                            Actual::Splice(pack) => elements.extend_from_slice(self.packs.elements(*pack)),
                        }
                    }
                    self.packs.pack(elements)
                }
            };
            arguments.push(self.term(Term::Pack(pack)));
        } else if iter.next().is_some() {
            return Err(self.error("E_ARITY", "too many template arguments".into(), brackets));
        }
        let key = InstanceKey { family: family as u32, arguments };
        let (instance, new) = self.instances.intern(key);
        if new {
            self.counters.instances += 1;
        }
        Ok(self.term(Term::Instance(instance)))
    }

    // ---- Selection (D4) --------------------------------------------------------------

    fn match_one(&mut self, pattern: &'a Value, actual: u32, own: &[Formal], bindings: &mut Vec<(u32, u32)>) -> bool {
        self.counters.pattern_comparisons += 1;
        let pattern = self.scalar(pattern);
        if self.syntax.is(pattern, self.k.number) {
            let text = first_text(pattern).unwrap_or("");
            return matches!(*self.terms.get(actual), Term::Int(n) if Some(n) == text.parse::<i128>().ok());
        }
        if self.syntax.is(pattern, self.k.path) && nodes(pattern).count() == 1 {
            let name = self.text_name(pattern);
            if own.iter().any(|f| f.name == name && f.kind != FormalKind::Pack) {
                if let Some(&(_, bound)) = bindings.iter().find(|(n, _)| *n == name) {
                    return bound == actual;
                }
                bindings.push((name, actual));
                return true;
            }
            if self.builtins.contains_key(&name) {
                let builtin = self.term(Term::Builtin(name));
                return builtin == actual;
            }
        }
        false
    }

    /// Match a sequence pattern (fixed patterns, then at most one trailing pack) to a pack.
    fn match_sequence(&mut self, patterns: &[&'a Value], pack: u32, own: &[Formal], bindings: &mut Vec<(u32, u32)>) -> bool {
        let tail = patterns.last().filter(|p| self.syntax.is(p, self.k.pack_expansion)).copied();
        let fixed = &patterns[..patterns.len() - usize::from(tail.is_some())];
        let length = self.packs.len(pack);
        if (tail.is_none() && length as usize != fixed.len()) || (length as usize) < fixed.len() {
            return false;
        }
        for (index, pattern) in fixed.iter().enumerate() {
            let element = self.packs.elements(pack)[index];
            if !self.match_one(pattern, element, own, bindings) {
                return false;
            }
        }
        if let Some(tail) = tail {
            let Some(inner) = nodes(tail).next() else { return false };
            let name = self.text_name(self.scalar(inner));
            if !own.iter().any(|f| f.name == name && f.kind == FormalKind::Pack) {
                return false;
            }
            let rest = self.packs.sub(pack, fixed.len() as u32, length);
            let rest = self.term(Term::Pack(rest));
            if let Some(&(_, bound)) = bindings.iter().find(|(n, _)| *n == name) {
                return bound == rest;
            }
            bindings.push((name, rest));
        }
        true
    }

    fn select(&mut self, instance: u32, at: &'a Value) -> Result<Selected<'a>, Stop> {
        if let Some(found) = self.selected.get(&instance) {
            return found.clone().ok_or(Stop);
        }
        self.counters.selections += 1;
        let key = self.instances.get(instance).clone();
        let family = key.family as usize;
        let mut matches = Vec::new();
        for &candidate in &self.families[family].specializations.clone() {
            let patterns = self.specializations[candidate].patterns.clone();
            let own: Vec<Formal> = self.specializations[candidate]
                .formals
                .iter()
                .map(|f| Formal { name: f.name, kind: f.kind })
                .collect();
            let formals: Vec<FormalKind> = self.families[family].formals.iter().map(|f| f.kind).collect();
            let mut bindings = Vec::new();
            let fixed = formals.iter().filter(|k| **k != FormalKind::Pack).count();
            let ok = if formals.last() == Some(&FormalKind::Pack) {
                let Term::Pack(pack) = *self.terms.get(key.arguments[fixed]) else { continue };
                patterns.len() >= fixed
                    && (0..fixed).all(|i| self.match_one(patterns[i], key.arguments[i], &own, &mut bindings))
                    && self.match_sequence(&patterns[fixed..], pack, &own, &mut bindings)
            } else {
                patterns.len() == fixed
                    && (0..fixed).all(|i| self.match_one(patterns[i], key.arguments[i], &own, &mut bindings))
            };
            if ok {
                matches.push((candidate, bindings));
            }
        }
        let chosen = match matches.len() {
            0 => self.families[family].body.map(|body| {
                let bindings = self.families[family]
                    .formals
                    .iter()
                    .zip(key.arguments.iter())
                    .map(|(formal, &term)| (formal.name, term))
                    .collect();
                Selected { body, bindings }
            }),
            1 => {
                let (candidate, bindings) = matches.pop().unwrap();
                Some(Selected { body: self.specializations[candidate].body, bindings })
            }
            _ => {
                // The prototype's programs never have several matches; the full ordering
                // relation (D4 subsumption) is Phase 3 work.
                self.selected.insert(instance, None);
                return Err(self.error("E_SPECIALIZATION_AMBIGUOUS", "several specializations match".into(), at));
            }
        };
        if chosen.is_none() {
            self.selected.insert(instance, None);
            let name = self.families[family].name;
            return Err(self.error("E_NO_SPECIALIZATION", format!("no matching implementation for {}", self.names.get(name)), at));
        }
        self.selected.insert(instance, chosen.clone());
        Ok(chosen.unwrap())
    }

    // ---- Members (memoized; the depth-counted recursion) -----------------------------

    fn member(&mut self, instance: u32, name: u32, at: &'a Value) -> Result<u32, Stop> {
        if let Some(found) = self.members.get(&(instance, name)) {
            return found.ok_or(Stop);
        }
        if self.in_progress.contains_key(&(instance, name)) {
            return Err(self.error("E_ALIAS_CYCLE", format!("cyclic alias {}", self.names.get(name)), at));
        }
        if self.depth >= self.max_depth {
            return Err(self.error(
                "E_ALIAS_LIMIT",
                format!("alias expansion exceeds the template depth limit of {} (raise it with --max-template-depth)", self.max_depth),
                at,
            ));
        }
        self.depth += 1;
        if self.depth > self.deepest {
            self.deepest = self.depth;
            self.stack_bytes = self.top_marker.saturating_sub(crate::stack::position());
        }
        self.in_progress.insert((instance, name), ());
        let result = self.member_body(instance, name, at);
        self.in_progress.remove(&(instance, name));
        self.depth -= 1;
        self.members.insert((instance, name), result.as_ref().ok().copied());
        result
    }

    fn member_body(&mut self, instance: u32, name: u32, at: &'a Value) -> Result<u32, Stop> {
        self.counters.member_resolutions += 1;
        let selected = self.select(instance, at)?;
        let declaration = nodes(selected.body)
            .filter(|d| self.syntax.is(d, self.k.declaration))
            .filter_map(|d| self.child(d, self.k.alias_template_decl))
            .find(|alias| {
                self.child(alias, self.k.name)
                    .and_then(first_text)
                    .is_some_and(|text| self.names.get(name) == text)
            });
        let Some(alias) = declaration else {
            return Err(self.error("E_MEMBER", format!("no member {}", self.names.get(name)), at));
        };
        let target = nodes(alias).filter(|n| !self.syntax.is(n, self.k.name)).last().ok_or(Stop)?;
        let context = Context { bindings: selected.bindings };
        self.eval(target, &context)
    }

    // ---- Entry ------------------------------------------------------------------------

    pub fn run(mut self, root: &'a Value) -> Outcome {
        self.top_marker = crate::stack::position();
        if !self.syntax.is(root, self.k.start) {
            let _ = self.error("E_INPUT", "not a GARNS document".into(), root);
        }
        let mut creations = Vec::new();
        for create in self.collect(root) {
            let (Some(type_ref), Some(name)) = (self.child(create, self.k.type_ref), self.child(create, self.k.name)) else { continue };
            let context = Context { bindings: Vec::new() };
            let Some(path) = self.child(type_ref, self.k.path) else { continue };
            if let Ok(term) = self.path(path, &context) {
                if let Term::Instance(instance) = *self.terms.get(term) {
                    let name = first_text(name).unwrap_or("").to_owned();
                    creations.push(Creation { name, instance, term, rendered: String::new() });
                }
            }
        }
        self.counters.pack_comparisons = self.packs.comparisons;
        let mut diagnostics = self.diagnostics.clone();
        diagnostics.sort_by(|a, b| (a.line, a.column, a.code, &a.message).cmp(&(b.line, b.column, b.code, &b.message)));
        let mut outcome = Outcome {
            diagnostics,
            creations,
            counters: self.counters.clone(),
            deepest: self.deepest,
            stack_bytes: self.stack_bytes,
            terms: (0..self.terms.len() as u32).map(|i| *self.terms.get(i)).collect(),
            instances: (0..self.instances.len() as u32)
                .map(|i| {
                    let key = self.instances.get(i);
                    (self.families[key.family as usize].name, key.arguments.clone())
                })
                .collect(),
            pack_arrays: (0..self.packs.array_count() as u32).map(|a| self.packs.array(a).to_vec()).collect(),
            pack_layouts: (0..self.packs.count() as u32).map(|p| self.packs.layout(p)).collect(),
            names: (0..self.names.len() as u32).map(|i| self.names.get(i).clone()).collect(),
            timings: Timings::default(),
        };
        // Rendering is part of resolution: it runs on this thread, the sized one under
        // `resolve`, and callers only read the strings.
        let render_start = Instant::now();
        let rendered: Vec<String> =
            outcome.creations.iter().map(|c| outcome.render(c.term, SHOWN_PACK_ELEMENTS)).collect();
        for (creation, text) in outcome.creations.iter_mut().zip(rendered) {
            creation.rendered = text;
        }
        outcome.timings.rendering = render_start.elapsed();
        outcome
    }
}

pub use crate::stack::STACK_BYTES_PER_LEVEL;

/// Parse `source` on the caller's thread, then resolve it on a thread whose stack is
/// sized from `max_depth` (R4). Rendering the creations is part of resolution and runs on
/// that thread. `Outcome::timings` holds the parse and resolution durations.
///
/// Errors: a syntax error or an over-deep syntax tree is bad input; an `E_INTERNAL`
/// error is an internal failure (the parser's, a panic, or a resolution thread that
/// cannot start).
pub fn resolve(parser: &Parser, source: &str, max_depth: usize) -> Result<Outcome, String> {
    let parse_start = Instant::now();
    let (root, _) = parser.parse(source).map_err(|failure| match failure {
        garns_syntax::Failure::Syntax { message, .. } => format!("syntax error: {message}"),
        garns_syntax::Failure::Internal(message) => format!("E_INTERNAL: internal parser error: {message}"),
        garns_syntax::Failure::Limit => "syntax tree exceeds the depth limit".to_owned(),
    })?;
    let parse = parse_start.elapsed();
    let resolution_start = Instant::now();
    let (mut outcome, work_start, work_end) = crate::stack::run(max_depth, || {
        let work_start = resolution_start.elapsed();
        let outcome = Resolver::new(parser, max_depth).run(&root);
        (outcome, work_start, resolution_start.elapsed())
    })?;
    let resolution = resolution_start.elapsed();
    let release_start = Instant::now();
    drop(root);
    let release = release_start.elapsed();
    outcome.timings = Timings {
        parse,
        resolution,
        rendering: outcome.timings.rendering,
        thread_start: work_start,
        join: resolution.saturating_sub(work_end),
        release,
    };
    Ok(outcome)
}

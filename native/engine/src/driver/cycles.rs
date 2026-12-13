//! Collapse waiting syntax tasks to the application calls that caused them.
//! Only edges of this stalled component participate in the projection.
use super::{Answer, Db, Key, q};
use garns_kernel::{
    FaultKind,
    execution::{Abort, Component, Cut, Edge},
    intern::{Map, map},
};
use q::{EdgeLabel, Phase, Term};
type Stalled = Component<Key, EdgeLabel>;
type Link = Edge<Key, EdgeLabel>;
type Diagnostic = (FaultKind, q::Site);

fn application(key: Key) -> Option<Term> {
    match key {
        Key::Concept(k) => Some(k.application),
        Key::Selection(k) => Some(k.application),
        _ => None,
    }
}

fn shared(db: &Db<'_>, c: &Stalled, kind: FaultKind) -> Result<Cut<Answer>, Abort> {
    // The authored reference starts at the head of the path. A postfix
    // identifies the operation but isn't a separate source reference.
    let site = c
        .edges
        .iter()
        .filter_map(|edge| {
            let mut label = edge.label;
            if let Key::Reference(r) = edge.requester {
                if matches!(r.mode, q::ReferenceMode::Symbol(_)) {
                    return None;
                }
                label.rank = q::SourceRank::Reference;
                let loc = db.loc(r.site);
                let (line, column) = garns_decl::cst::position(loc.at);
                label.line = line as u32;
                label.column = column as u32;
                label.anchor = r.site;
            } else if matches!(edge.requester, Key::Apply(_)) && application(edge.requested).is_some() {
                // This is an application demand, including signature defaults.
                // Entering an alias body instead continues the source path.
                label.rank = q::SourceRank::Application;
            } else {
                label.rank = q::SourceRank::Other;
            }
            Some(label)
        })
        .min_by_key(|e| e.source_order())
        .ok_or(Abort::InvalidCut)?
        .anchor;
    let report = db.cycle_report(c.id, kind, site);
    Ok(Cut::Shared(c.members.iter().map(|&key| Answer::fail(key, report.clone())).collect()))
}

#[derive(Clone, Copy)]
struct Call {
    target: Term,
    label: EdgeLabel,
}

#[derive(Default)]
struct Graph {
    calls: Map<Term, Call>,
    cuts: Map<Key, Term>,
    concepts: Map<Term, ()>,
}

impl Graph {
    fn collect(c: &Stalled) -> Result<Self, Abort> {
        let mut graph = Self::default();
        let mut outgoing: Map<Key, Vec<&Link>> = map();
        for edge in &c.edges {
            outgoing.entry(edge.requester).or_default().push(edge);
            if let Key::Concept(k) = edge.requester {
                graph.concepts.insert(k.application, ());
            }
        }
        for &start in c.members.iter() {
            let Some(app) = application(start) else { continue };
            let mut seen = map();
            let mut stack = vec![(start, Phase::Source, None)];
            while let Some((key, phase, head)) = stack.pop() {
                if seen.get(&key).is_some_and(|&old| old <= phase) {
                    continue;
                }
                seen.insert(key, phase);
                if key.retire_on_cycle() {
                    graph.cuts.insert(key, app);
                }
                for edge in outgoing.get(&key).ok_or(Abort::InvalidCut)? {
                    let mut label = edge.label;
                    if phase != Phase::Source {
                        label.phase = phase;
                    }
                    if let Some(target) = application(edge.requested) {
                        if matches!((key, edge.requested), (Key::Concept(_), Key::Selection(_))) {
                            continue;
                        }
                        if graph.concepts.is_empty()
                            && let Some(at) = head
                        {
                            label.anchor = at;
                        }
                        if graph
                            .calls
                            .get(&app)
                            .is_none_or(|old| label.projected_order() < old.label.projected_order())
                        {
                            graph.calls.insert(app, Call { target, label });
                        }
                    } else {
                        let head = match edge.requested {
                            Key::Reference(r) if r.mode == q::ReferenceMode::Probe => Some(r.site),
                            _ => head,
                        };
                        stack.push((edge.requested, label.phase, head));
                    }
                }
            }
        }
        Ok(graph)
    }

    // Each application has one least-labelled outgoing edge. Resolve the
    // loops first and then copy each tail's destination back to its callers.
    fn project(&self) -> Result<Map<Term, Diagnostic>, Abort> {
        let mut answers = map();
        let mut positions = map();
        let mut path = Vec::new();
        for &start in self.calls.keys() {
            let mut at = start;
            while !answers.contains_key(&at) && !positions.contains_key(&at) {
                positions.insert(at, path.len());
                path.push(at);
                at = self.calls.get(&at).ok_or(Abort::InvalidCut)?.target;
            }
            if let Some(&index) = positions.get(&at) {
                for app in &path[index..] {
                    let call = self.calls[app];
                    let kind = if self.concepts.contains_key(&call.target) {
                        FaultKind::ConceptCycle
                    } else {
                        FaultKind::AliasCycle
                    };
                    answers.insert(call.target, (kind, call.label.anchor));
                }
            }
            for app in path.drain(..).rev() {
                positions.remove(&app);
                if !answers.contains_key(&app) {
                    answers.insert(app, answers[&self.calls[&app].target]);
                }
            }
        }
        Ok(answers)
    }
}

// A member probe keeps its phase only across the declaration it reads.
// A separate alias in the same component still starts a source dependency.
// If a symbol is requested in both modes, its source edge wins.
fn has_source(c: &Stalled) -> bool {
    let mut probes = map();
    for edge in &c.edges {
        if let Key::Reference(r) = edge.requested
            && matches!(r.mode, q::ReferenceMode::Symbol(_))
        {
            let isolated = matches!(edge.label.phase, Phase::Member { probe: true, .. });
            *probes.entry(edge.requested).or_insert(true) &= isolated;
        }
    }
    c.edges.iter().any(|edge| match edge.requested {
        Key::Creation(_) | Key::Signature(_) | Key::Slot(_) => true,
        Key::AliasBody(_) => !probes.get(&edge.requester).copied().unwrap_or(false),
        _ => false,
    })
}

pub(super) fn cut(db: &Db<'_>, c: &Stalled) -> Result<Cut<Answer>, Abort> {
    let contains_concept = c.members.iter().any(|k| matches!(k, Key::Concept(_)));
    let creation = c.members.iter().any(|k| matches!(k, Key::Creation(_)));
    if has_source(c) || !c.members.iter().any(|key| key.retire_on_cycle()) {
        let kind = if creation {
            FaultKind::InstanceCycle
        } else if contains_concept {
            FaultKind::ConceptCycle
        } else {
            FaultKind::AliasCycle
        };
        return shared(db, c, kind);
    }
    let graph = Graph::collect(c)?;
    let answers = graph.project()?;
    let mut outcomes = Vec::with_capacity(c.members.len());
    for &key in c.members.iter() {
        let Some(app) = graph.cuts.get(&key) else {
            outcomes.push(None);
            continue;
        };
        let &(kind, site) = answers.get(app).ok_or(Abort::InvalidCut)?;
        outcomes.push(Some(Answer::fail(key, db.cycle_report(c.id, kind, site))));
    }
    Ok(Cut::Projected { contains_concept, outcomes })
}

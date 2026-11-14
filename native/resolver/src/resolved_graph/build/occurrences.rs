//! Per-use argument observations over retained native binder frames.
use super::*;
use crate::templates::SourceApplicationId;
use crate::templates::uses::UseId;
use std::collections::HashSet;

#[derive(Default)]
pub(super) struct State {
    targets: Map<(UseId, Option<SourceApplicationId>), Target>,
    active: HashSet<(UseId, Option<SourceApplicationId>)>,
    completed: HashSet<(usize, SourceApplicationId, Option<SourceApplicationId>)>,
    active_frames: HashSet<(usize, SourceApplicationId, Option<SourceApplicationId>)>,
}

impl Builder<'_, '_> {
    pub(super) fn publish_application_occurrences(
        &mut self,
        node: usize,
        frame: SourceApplicationId,
        outer: Option<SourceApplicationId>,
    ) -> Result<(), Error> {
        let record = self
            .session
            .source_application_frame(frame)
            .ok_or_else(|| {
                error(
                    "E_GRAPH_UNSUPPORTED",
                    "application has no retained occurrence frame",
                    self.nodes[node].origin.clone(),
                )
            })?;
        let arguments = record.ordered_arguments.ok_or_else(|| {
            error(
                "E_GRAPH_UNSUPPORTED",
                "application has no completed argument-use pack",
                self.nodes[node].origin.clone(),
            )
        })?;
        if self.session.uses.len(arguments) == 0 && self.nodes[node].context.bindings.is_empty() {
            self.nodes[node].context.arguments.clear();
            self.occurrences.completed.insert((node, frame, outer));
            return Ok(());
        }
        Err(error(
            "E_GRAPH_UNSUPPORTED",
            "retained argument occurrences are not yet published",
            self.nodes[node].origin.clone(),
        ))
    }
}

use crate::{Action, ActionId, BuildError};

/// Return each action once, with dependencies before their consumers.
/// Input actions can arrive in any order. Independent nodes need no particular tie-break.
pub fn plan(_actions: &[Action]) -> Result<Vec<ActionId>, BuildError> {
    todo!("Day 1: validate the graph and produce a topological order")
}

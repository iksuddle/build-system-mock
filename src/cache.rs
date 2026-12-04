use std::{
    collections::HashMap,
    future::Future,
    sync::{Arc, Mutex},
};

use crate::{Action, Artifact, WorkerResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionKey(pub [u8; 32]);

pub type ActionCache = Arc<Mutex<HashMap<ActionKey, Artifact>>>;

/// SHA-256 of an unambiguous encoding of the action kind, config, and ordered input
/// bytes. Graph node names and dependency names are not part of the execution inputs.
pub fn action_key(_action: Action, _inputs: &[Artifact]) -> ActionKey {
    todo!("Day 3: compute the action key")
}

/// Restore a successful result or execute the worker and store its successful output.
/// Concurrent misses for the same key may do duplicate work in this exercise.
pub async fn execute_cached<F, Fut>(
    _cache: &ActionCache,
    _action: Action,
    _inputs: Vec<Artifact>,
    _worker: F,
) -> WorkerResult
where
    F: FnOnce(Action, Vec<Artifact>) -> Fut,
    Fut: Future<Output = WorkerResult>,
{
    todo!("Day 3: add lookup and publication around one worker call")
}

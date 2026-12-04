use std::{future::Future, time::Duration};

use crate::{Action, Artifact, Artifacts, BuildError, WorkerResult};

#[derive(Clone, Copy, Debug)]
pub struct BuildOptions {
    pub jobs: usize,
    pub action_timeout: Option<Duration>,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            jobs: 1,
            action_timeout: None,
        }
    }
}

/// Validate the whole graph before invoking the worker. Give each action its dependency
/// artifacts in `Action::deps` order. A successful run returns all artifacts by action ID.
///
/// Day 1 only requires sequential execution. Day 2 adds bounded concurrency, per-action
/// deadlines that start at execution, and cancellation of remaining tasks on error.
pub async fn build<F, Fut>(
    _actions: &[Action],
    _options: BuildOptions,
    _worker: F,
) -> Result<Artifacts, BuildError>
where
    F: Fn(Action, Vec<Artifact>) -> Fut,
    Fut: Future<Output = WorkerResult> + Send + 'static,
{
    todo!("Day 1: run a valid plan sequentially; Day 2: make it concurrent")
}

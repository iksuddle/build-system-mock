use std::{collections::HashMap, future::Future, time::Duration};

use crate::{Action, ActionId, Artifact, Artifacts, BuildError, WorkerResult, planner};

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
    actions: &[Action],
    options: BuildOptions,
    worker: F,
) -> Result<Artifacts, BuildError>
where
    F: Fn(Action, Vec<Artifact>) -> Fut,
    Fut: Future<Output = WorkerResult> + Send + 'static,
{
    if options.jobs == 0 {
        return Err(BuildError::InvalidJobLimit);
    }

    let actions_map: HashMap<ActionId, Action> = actions.iter().map(|&a| (a.id, a)).collect();
    let actions_sequence = planner::plan(actions)?;

    let mut artifacts: Artifacts = HashMap::new();

    for id in actions_sequence {
        let &action = actions_map.get(id).expect("planned action always exists");

        let inputs: Vec<String> = action
            .deps
            .iter()
            .map(|dep| {
                artifacts
                    .get(dep)
                    .expect("planned order ensures artifacts are present")
                    .clone()
            })
            .collect();

        match worker(action, inputs).await {
            Ok(artifact) => artifacts.insert(id, artifact),
            Err(msg) => return Err(BuildError::TaskFailed(msg)),
        };
    }

    Ok(artifacts)
}

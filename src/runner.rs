use std::{
    collections::{HashMap, VecDeque},
    future::Future,
    time::Duration,
};

use tokio::task::JoinSet;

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

type TaskResult = Result<(ActionId, Artifact), BuildError>;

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

    // validate actions
    planner::plan(actions)?;

    let mut ready: VecDeque<ActionId> = VecDeque::new();
    let mut remaining_deps: HashMap<ActionId, usize> = HashMap::new();
    let mut dependents: HashMap<ActionId, Vec<ActionId>> = HashMap::new();
    let action_map: HashMap<ActionId, Action> = actions
        .iter()
        .map(|&action| {
            if action.deps.is_empty() {
                ready.push_back(action.id);
            } else {
                remaining_deps.insert(action.id, action.deps.len());
            }
            for &dep in action.deps {
                dependents.entry(dep).or_default().push(action.id);
            }

            (action.id, action)
        })
        .collect();

    let mut artifacts: Artifacts = HashMap::new();

    let mut tasks_set: JoinSet<TaskResult> = JoinSet::new();

    while !ready.is_empty() || !tasks_set.is_empty() {
        // fill free slots
        while tasks_set.len() < options.jobs {
            let Some(id) = ready.pop_front() else { break };
            let &action = action_map.get(id).expect("all planned actions must exist");
            let inputs = action
                .deps
                .iter()
                .map(|dep| {
                    artifacts
                        .get(dep)
                        .expect("all inputs must exist for a ready task")
                        .clone()
                })
                .collect();
            let future = worker(action, inputs);
            let action_timeout = options.action_timeout;
            tasks_set.spawn(async move {
                let result = match action_timeout {
                    Some(limit) => tokio::time::timeout(limit, future)
                        .await
                        .map_err(|_| BuildError::TimedOut(id))?,
                    None => future.await,
                };
                result
                    .map(|artifact| (id, artifact))
                    .map_err(|msg| BuildError::WorkerFailed {
                        action: id,
                        message: msg,
                    })
            });
        }

        if let Some(join_result) = tasks_set.join_next().await {
            match join_result {
                Ok(worker_result) => match worker_result {
                    Ok((id, artifact)) => {
                        artifacts.insert(id, artifact);

                        if let Some(depends) = dependents.get(id) {
                            for &depend in depends {
                                let count = remaining_deps.get_mut(depend).expect("should exist");
                                *count -= 1;
                                if *count == 0 {
                                    ready.push_back(depend);
                                }
                            }
                        }
                    }
                    Err(err) => {
                        tasks_set.shutdown().await;
                        return Err(err);
                    }
                },
                Err(err) => {
                    tasks_set.shutdown().await;
                    return Err(BuildError::TaskFailed(err.to_string()));
                }
            };
        }
    }

    Ok(artifacts)
}

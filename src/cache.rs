use std::{
    collections::HashMap,
    future::Future,
    sync::{Arc, Mutex},
};

use sha2::{Digest, Sha256};

use crate::{Action, Artifact, WorkerResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionKey(pub [u8; 32]);

pub type ActionCache = Arc<Mutex<HashMap<ActionKey, Artifact>>>;

/// SHA-256 of an unambiguous encoding of the action kind, config, and ordered input
/// bytes. Graph node names and dependency names are not part of the execution inputs.
pub fn action_key(action: Action, inputs: &[Artifact]) -> ActionKey {
    let mut hasher = Sha256::new();
    let mut hash_field = |field: &str| {
        hasher.update((field.len() as u64).to_le_bytes());
        hasher.update(field.as_bytes());
    };

    hash_field(&action.kind.to_string());
    hash_field(action.config);
    for input in inputs {
        hash_field(input);
    }

    ActionKey(hasher.finalize().into())
}

/// Restore a successful result or execute the worker and store its successful output.
/// Concurrent misses for the same key may do duplicate work in this exercise.
pub async fn execute_cached<F, Fut>(
    cache: &ActionCache,
    action: Action,
    inputs: Vec<Artifact>,
    worker: F,
) -> WorkerResult
where
    F: FnOnce(Action, Vec<Artifact>) -> Fut,
    Fut: Future<Output = WorkerResult>,
{
    let action_key = action_key(action, &inputs);

    {
        let cache = cache.lock().unwrap();

        if let Some(artifact) = cache.get(&action_key) {
            return Ok(artifact.clone());
        }
    }

    match worker(action, inputs).await {
        Ok(artifact) => {
            let mut cache = cache.lock().unwrap();
            cache.insert(action_key, artifact.clone());

            Ok(artifact)
        }
        Err(err) => Err(err),
    }
}

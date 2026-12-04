// Each day is a separate integration crate and uses a different subset of this probe.
#![allow(dead_code)]

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use firmware_build_lab::{Action, ActionId, ActionKind, Artifact, WorkerResult};

pub fn node(id: ActionId, deps: &'static [ActionId]) -> Action {
    Action {
        id,
        kind: ActionKind::Compile,
        deps,
        config: id,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Started(ActionId, Vec<Artifact>),
    Finished(ActionId),
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub events: Vec<Event>,
    pub active: usize,
    pub peak: usize,
}

#[derive(Clone, Default)]
pub struct Probe(Arc<Mutex<Snapshot>>);

impl Probe {
    pub async fn execute(
        self,
        action: Action,
        inputs: Vec<Artifact>,
        delay_ms: u64,
        fail: bool,
    ) -> WorkerResult {
        {
            let mut state = self.0.lock().unwrap();
            state.events.push(Event::Started(action.id, inputs.clone()));
            state.active += 1;
            state.peak = state.peak.max(state.active);
        }
        let _active = ActiveWorker(&self.0);
        if delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        }
        if fail {
            return Err("simulated failure".to_owned());
        }
        self.0
            .lock()
            .unwrap()
            .events
            .push(Event::Finished(action.id));
        Ok(format!("{}({})", action.id, inputs.join(",")))
    }

    pub fn snapshot(&self) -> Snapshot {
        self.0.lock().unwrap().clone()
    }
}

struct ActiveWorker<'a>(&'a Mutex<Snapshot>);

impl Drop for ActiveWorker<'_> {
    fn drop(&mut self) {
        self.0.lock().unwrap().active -= 1;
    }
}

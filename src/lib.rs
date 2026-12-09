pub mod cache;
pub mod firmware;
pub mod planner;
pub mod runner;

use std::{collections::HashMap, fmt::Display};

pub type ActionId = &'static str;
pub type Artifact = String;
pub type Artifacts = HashMap<ActionId, Artifact>;
pub type WorkerResult = Result<Artifact, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Compile,
    Link,
    Simulate,
}

impl Display for ActionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                ActionKind::Compile => "compile",
                ActionKind::Link => "link",
                ActionKind::Simulate => "simulate",
            }
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub id: ActionId,
    pub kind: ActionKind,
    /// An ordered list of input slots. A dependency can appear in more than one slot.
    pub deps: &'static [ActionId],
    /// Source, toolchain configuration, or simulation scenario, depending on the action.
    pub config: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BuildError {
    DuplicateAction(ActionId),
    UnknownDependency {
        action: ActionId,
        dependency: ActionId,
    },
    Cycle,
    InvalidJobLimit,
    WorkerFailed {
        action: ActionId,
        message: String,
    },
    TimedOut(ActionId),
    TaskFailed(String),
}

mod common;

use common::{Event, Probe, node};
use firmware_build_lab::{
    BuildError, WorkerResult,
    planner::plan,
    runner::{BuildOptions, build},
};

#[test]
fn plan_orders_an_unordered_diamond() {
    let actions = [
        node("simulate", &["link-right", "link-left"]),
        node("link-left", &["compile"]),
        node("link-right", &["compile"]),
        node("compile", &[]),
    ];
    let ordered = plan(&actions).unwrap();
    assert_eq!(ordered.len(), actions.len());
    assert_eq!(ordered.first(), Some(&"compile"));
    assert_eq!(ordered.last(), Some(&"simulate"));
    assert!(ordered[1..3].contains(&"link-left"));
    assert!(ordered[1..3].contains(&"link-right"));
    assert_eq!(plan(&[]).unwrap(), Vec::<&str>::new());
}

#[test]
fn plan_rejects_duplicate_ids() {
    assert_eq!(
        plan(&[node("compile", &[]), node("compile", &[])]),
        Err(BuildError::DuplicateAction("compile"))
    );
}

#[test]
fn plan_rejects_unknown_dependencies() {
    assert_eq!(
        plan(&[node("link", &["missing"])]),
        Err(BuildError::UnknownDependency {
            action: "link",
            dependency: "missing"
        })
    );
}

#[test]
fn plan_rejects_self_loops_and_longer_cycles() {
    assert_eq!(plan(&[node("self", &["self"])]), Err(BuildError::Cycle));
    let mixed = [
        node("root", &[]),
        node("first", &["second"]),
        node("second", &["first"]),
    ];
    assert_eq!(plan(&mixed), Err(BuildError::Cycle));
}

#[tokio::test]
async fn sequential_build_passes_artifacts_in_dependency_order() {
    let actions = [
        node("simulate", &["right", "left", "right"]),
        node("left", &["compile"]),
        node("compile", &[]),
        node("right", &["compile"]),
    ];
    let probe = Probe::default();
    let worker = probe.clone();
    let artifacts = build(&actions, BuildOptions::default(), move |action, inputs| {
        worker.clone().execute(action, inputs, 1, false)
    })
    .await
    .unwrap();

    assert_eq!(artifacts.len(), actions.len());
    assert_eq!(
        artifacts["simulate"],
        "simulate(right(compile()),left(compile()),right(compile()))"
    );
    let snapshot = probe.snapshot();
    assert_eq!(snapshot.peak, 1);
    assert_eq!(snapshot.events.len(), 2 * actions.len());
    assert_eq!(
        snapshot.events.first(),
        Some(&Event::Started("compile", vec![]))
    );
    assert_eq!(snapshot.events.last(), Some(&Event::Finished("simulate")));
}

#[tokio::test]
async fn invalid_graph_starts_no_work() {
    let actions = [node("root", &[]), node("self", &["self"])];
    let result = build(
        &actions,
        BuildOptions::default(),
        |_, _| -> std::future::Ready<WorkerResult> {
            panic!("a worker was called before graph validation finished")
        },
    )
    .await;
    assert_eq!(result, Err(BuildError::Cycle));
}

#[tokio::test]
async fn zero_parallelism_is_rejected() {
    let options = BuildOptions {
        jobs: 0,
        ..BuildOptions::default()
    };
    let result = build(
        &[node("root", &[])],
        options,
        |_, _| -> std::future::Ready<WorkerResult> { panic!("a worker was called with jobs = 0") },
    )
    .await;
    assert_eq!(result, Err(BuildError::InvalidJobLimit));
}

mod common;

use std::time::Duration;

use common::{Event, Probe, node};
use firmware_build_lab::{
    BuildError,
    runner::{BuildOptions, build},
};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn independent_actions_overlap_without_exceeding_job_limit() {
    let actions = [
        node("a", &[]),
        node("b", &[]),
        node("c", &[]),
        node("d", &[]),
    ];
    let probe = Probe::default();
    let worker = probe.clone();
    let options = BuildOptions {
        jobs: 2,
        ..BuildOptions::default()
    };
    let started = Instant::now();

    let artifacts = build(&actions, options, move |action, inputs| {
        worker.clone().execute(action, inputs, 100, false)
    })
    .await
    .unwrap();

    assert_eq!(artifacts.len(), 4);
    assert_eq!(probe.snapshot().peak, 2);
    let elapsed = started.elapsed();
    assert!(
        (Duration::from_millis(200)..Duration::from_millis(240)).contains(&elapsed),
        "expected two waves of 100 ms in virtual time, got {elapsed:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn ready_dependent_does_not_wait_for_an_unrelated_slow_action() {
    let actions = [
        node("slow", &[]),
        node("model", &[]),
        node("firmware", &[]),
        node("simulate", &["firmware", "model"]),
    ];
    let probe = Probe::default();
    let worker = probe.clone();
    let options = BuildOptions {
        jobs: 3,
        ..BuildOptions::default()
    };

    build(&actions, options, move |action, inputs| {
        let delay_ms = match action.id {
            "slow" => 200,
            "firmware" => 40,
            _ => 20,
        };
        worker.clone().execute(action, inputs, delay_ms, false)
    })
    .await
    .unwrap();

    let events = probe.snapshot().events;
    let index = |event| events.iter().position(|seen| *seen == event).unwrap();
    let model_finished = index(Event::Finished("model"));
    let firmware_finished = index(Event::Finished("firmware"));
    let sim_started = index(Event::Started(
        "simulate",
        vec!["firmware()".to_owned(), "model()".to_owned()],
    ));
    let slow_finished = index(Event::Finished("slow"));
    assert!(
        model_finished < sim_started && firmware_finished < sim_started,
        "{events:?}"
    );
    assert!(sim_started < slow_finished, "{events:?}");
}

#[tokio::test(start_paused = true)]
async fn failure_does_not_start_dependents_and_drains_running_tasks() {
    let actions = [
        node("compile", &[]),
        node("slow", &[]),
        node("link", &["compile"]),
    ];
    let probe = Probe::default();
    let worker = probe.clone();
    let options = BuildOptions {
        jobs: 2,
        ..BuildOptions::default()
    };
    let started = Instant::now();

    let result = build(&actions, options, move |action, inputs| {
        let fail = action.id == "compile";
        let delay_ms = if fail { 30 } else { 500 };
        worker.clone().execute(action, inputs, delay_ms, fail)
    })
    .await;

    assert_eq!(
        result,
        Err(BuildError::WorkerFailed {
            action: "compile",
            message: "simulated failure".to_owned()
        })
    );
    let snapshot = probe.snapshot();
    assert_eq!(
        snapshot.active, 0,
        "a worker is still in flight: {snapshot:?}"
    );
    assert!(snapshot.events.contains(&Event::Started("slow", vec![])));
    assert!(
        !snapshot
            .events
            .iter()
            .any(|event| matches!(event, Event::Started("link", _)))
    );
    assert!(!snapshot.events.contains(&Event::Finished("slow")));
    assert!(
        started.elapsed() < Duration::from_millis(100),
        "waited on the slow worker"
    );
}

#[tokio::test(start_paused = true)]
async fn slow_worker_is_stopped_by_its_action_deadline() {
    let probe = Probe::default();
    let worker = probe.clone();
    let options = BuildOptions {
        jobs: 1,
        action_timeout: Some(Duration::from_millis(30)),
    };
    let started = Instant::now();

    let result = build(&[node("simulate", &[])], options, move |action, inputs| {
        worker.clone().execute(action, inputs, 100, false)
    })
    .await;

    assert_eq!(result, Err(BuildError::TimedOut("simulate")));
    assert!(started.elapsed() < Duration::from_millis(100));
    let snapshot = probe.snapshot();
    assert_eq!(snapshot.active, 0);
    assert_eq!(snapshot.events, [Event::Started("simulate", vec![])]);
}

#[tokio::test(start_paused = true)]
async fn time_waiting_for_dependencies_does_not_use_an_action_deadline() {
    let options = BuildOptions {
        jobs: 1,
        action_timeout: Some(Duration::from_millis(60)),
    };
    let actions = [node("compile", &[]), node("link", &["compile"])];
    let artifacts = build(&actions, options, |action, inputs| {
        Probe::default().execute(action, inputs, 40, false)
    })
    .await
    .unwrap();
    assert_eq!(artifacts["link"], "link(compile())");
}

#[tokio::test(start_paused = true)]
async fn time_waiting_for_a_job_slot_does_not_use_an_action_deadline() {
    let options = BuildOptions {
        jobs: 1,
        action_timeout: Some(Duration::from_millis(60)),
    };
    let actions = [node("control", &[]), node("model", &[])];
    let artifacts = build(&actions, options, |action, inputs| {
        Probe::default().execute(action, inputs, 40, false)
    })
    .await
    .unwrap();
    assert_eq!(artifacts.len(), 2);
}

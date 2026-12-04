use std::sync::{Arc, Mutex};

use firmware_build_lab::{
    Action, ActionId, ActionKind, Artifact, WorkerResult,
    cache::{ActionCache, action_key, execute_cached},
    firmware::{Scenario, firmware_actions},
    runner::{BuildOptions, build},
};

#[test]
fn recipe_wires_compiler_linker_and_simulator() {
    let actions = firmware_actions("source-v1", Scenario::ColdStart);
    let action = |id| *actions.iter().find(|action| action.id == id).unwrap();
    let control = action("compile-control");
    assert_eq!(control.kind, ActionKind::Compile);
    assert_eq!(control.config, "source-v1");
    assert!(control.deps.is_empty());
    assert_eq!(action("compile-model").kind, ActionKind::Compile);
    assert!(action("compile-model").deps.is_empty());
    assert_eq!(action("link-firmware").kind, ActionKind::Link);
    assert_eq!(action("link-firmware").deps, ["compile-control"]);
    let simulate = action("simulate");
    assert_eq!(simulate.kind, ActionKind::Simulate);
    assert_eq!(simulate.config, "cold-start");
    assert_eq!(simulate.deps, ["link-firmware", "compile-model"]);
}

#[test]
fn keys_track_semantic_inputs() {
    let action = Action {
        id: "simulate",
        kind: ActionKind::Simulate,
        deps: &["firmware", "model"],
        config: "nominal",
    };
    let inputs = ["image-v1".to_owned(), "model-v1".to_owned()];
    let key = action_key(action, &inputs);
    let renamed = Action {
        id: "renamed-sim",
        deps: &["renamed-fw", "renamed-model"],
        ..action
    };
    assert_eq!(key, action_key(renamed, &inputs));
    assert_ne!(
        key,
        action_key(
            Action {
                config: "cold-start",
                ..action
            },
            &inputs
        )
    );
    assert_ne!(
        key,
        action_key(
            Action {
                kind: ActionKind::Link,
                ..action
            },
            &inputs
        )
    );
    assert_ne!(
        key,
        action_key(action, &["image-v2".to_owned(), "model-v1".to_owned()])
    );
    assert_ne!(
        key,
        action_key(action, &[inputs[1].clone(), inputs[0].clone()])
    );
}

#[test]
fn key_encoding_preserves_field_boundaries() {
    let action = Action {
        id: "link",
        kind: ActionKind::Link,
        deps: &["left", "right"],
        config: "target",
    };
    let first = action_key(action, &["ab".to_owned(), "c".to_owned()]);
    let second = action_key(action, &["a".to_owned(), "bc".to_owned()]);
    assert_ne!(first, second);
}

#[tokio::test]
async fn cache_reuses_successes_but_not_failures() {
    let action = Action {
        id: "compile",
        kind: ActionKind::Compile,
        deps: &[],
        config: "source",
    };
    let cache = ActionCache::default();
    let first = execute_cached(&cache, action, vec![], |_, _| async {
        Err("offline".to_owned())
    })
    .await;
    assert_eq!(first, Err("offline".to_owned()));
    assert!(cache.lock().unwrap().is_empty());

    let second = execute_cached(&cache, action, vec![], |_, _| async {
        Ok("object".to_owned())
    })
    .await;
    assert_eq!(second, Ok("object".to_owned()));
    let hit = execute_cached(
        &cache,
        action,
        vec![],
        |_, _| -> std::future::Ready<WorkerResult> {
            panic!("the worker was invoked for a cache hit")
        },
    )
    .await;
    assert_eq!(hit, second);
}

#[tokio::test]
async fn caching_skips_unchanged_actions_across_firmware_runs() {
    let cache = ActionCache::default();
    let options = BuildOptions {
        jobs: 2,
        ..BuildOptions::default()
    };
    for (source, scenario, mut expected_calls, expected_report) in [
        (
            "control-v1",
            Scenario::Nominal,
            vec![
                "compile-control",
                "compile-model",
                "link-firmware",
                "simulate",
            ],
            "nominal PASS image(obj(control-v1))",
        ),
        (
            "control-v1",
            Scenario::Nominal,
            vec![],
            "nominal PASS image(obj(control-v1))",
        ),
        (
            "control-v1",
            Scenario::ColdStart,
            vec!["simulate"],
            "cold-start FAIL image(obj(control-v1))",
        ),
        (
            "control-v2",
            Scenario::ColdStart,
            vec!["compile-control", "link-firmware", "simulate"],
            "cold-start FAIL image(obj(control-v2))",
        ),
    ] {
        let actions = firmware_actions(source, scenario);
        let calls = Arc::new(Mutex::new(Vec::new()));
        let artifacts = build(&actions, options, |action, inputs| {
            let cache = Arc::clone(&cache);
            let calls = Arc::clone(&calls);
            async move {
                execute_cached(&cache, action, inputs, |action, inputs| async move {
                    run_stub_worker(&calls, action, inputs)
                })
                .await
            }
        })
        .await
        .unwrap();

        let mut executed = calls.lock().unwrap().clone();
        executed.sort_unstable();
        expected_calls.sort_unstable();
        assert_eq!(executed, expected_calls, "{source} {scenario:?}");
        assert_eq!(artifacts["simulate"], expected_report);
    }
}

// Stand-in for compiler, linker, and simulator processes. Only the harness uses it.
fn run_stub_worker(
    calls: &Mutex<Vec<ActionId>>,
    action: Action,
    inputs: Vec<Artifact>,
) -> WorkerResult {
    calls.lock().unwrap().push(action.id);
    match action.kind {
        ActionKind::Compile if inputs.is_empty() => Ok(format!("obj({})", action.config)),
        ActionKind::Link if inputs.len() == 1 => Ok(format!("image({})", inputs[0])),
        ActionKind::Simulate if inputs.len() == 2 && inputs[1].starts_with("obj(") => {
            let verdict = match action.config {
                "nominal" => "PASS",
                "cold-start" => "FAIL",
                other => return Err(format!("unknown scenario {other}")),
            };
            Ok(format!("{} {verdict} {}", action.config, inputs[0]))
        }
        _ => Err(format!("wrong inputs for {}", action.id)),
    }
}

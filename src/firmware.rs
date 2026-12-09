use crate::{Action, ActionKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Nominal,
    ColdStart,
}

/// Actions: compile-control, compile-model, link-firmware, simulate.
/// Link only the controller; simulate with the linked firmware and the compiled model,
/// in that input order. The model source stays fixed when the controller source changes.
/// Use "nominal" and "cold-start" as the respective simulation configs.
pub fn firmware_actions(control_source: &'static str, scenario: Scenario) -> [Action; 4] {
    let compile_control = action("compile-control", ActionKind::Compile, &[], control_source);
    let compile_model = action("compile-model", ActionKind::Compile, &[], "model-v1");
    let link_firmware = action(
        "link-firmware",
        ActionKind::Link,
        &["compile-control"],
        control_source,
    );
    let simulate = action(
        "simulate",
        ActionKind::Simulate,
        &["link-firmware", "compile-model"],
        match scenario {
            Scenario::Nominal => "nominal",
            Scenario::ColdStart => "cold-start",
        },
    );

    [compile_control, compile_model, link_firmware, simulate]
}

fn action(
    id: &'static str,
    kind: ActionKind,
    deps: &'static [&'static str],
    config: &'static str,
) -> Action {
    Action {
        id,
        kind,
        deps,
        config,
    }
}

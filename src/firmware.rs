use crate::Action;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Nominal,
    ColdStart,
}

/// Actions: compile-control, compile-model, link-firmware, simulate.
/// Link only the controller; simulate with the linked firmware and the compiled model,
/// in that input order. The model source stays fixed when the controller source changes.
/// Use "nominal" and "cold-start" as the respective simulation configs.
pub fn firmware_actions(_control_source: &'static str, _scenario: Scenario) -> [Action; 4] {
    todo!("Day 3: describe the firmware and simulation as a build graph")
}

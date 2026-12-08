# Firmware Build Lab

A small, test-driven build-system exercise using a mock firmware pipeline.

The test suite simulates building firmware for a virtual device and running it against a hardware model.

Because the controller and device model don't depend on each other, the runner should compile them concurrently. The simulation must wait until both inputs are ready. If you modify only the simulation scenario, the runner should reuse the cached firmware and model from the previous run and re-execute only the final simulation step.

The goal is to make (build systems and async Rust) fundamentals stick by hacking together something small using both. To try the exercise yourself, start from the first commit, which contains the starter code and tests, and consult the [practice guide](docs/practice.md). I don't want to give you an estimate of how long it'd take, but you can probably get a good idea by looking at [the tests](tests/).

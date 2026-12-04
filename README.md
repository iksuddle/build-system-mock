# Firmware Build Lab

A three-day, test-driven Rust project for a 60-minute CoderPad interview. **You write the planner, Tokio runner, firmware build graph, and incremental cache.** The starter provides the types, function signatures, and tests. The tests use fake workers so you can focus on the behavior of a build system.

Allow about two hours per day before Wednesday. Each day has its own test target:

| Day | Build | Test target |
| --- | --- | --- |
| 1 | Validate a DAG, compute a build order, and run actions sequentially | `day1_graph` |
| 2 | Run independent actions concurrently; enforce limits, deadlines, and fail-fast behavior | `day2_tokio` |
| 3 | Describe a firmware build and simulation, add an action cache, and do a timed mock | `day3_incremental` |

## Start with one red test

```sh
cargo test --locked --no-run
cargo test --locked --test day1_graph plan_orders_an_unordered_diamond
```

The first command should compile all the tests. The second should fail at the `todo!()` in [`src/planner.rs`](src/planner.rs). Make one test pass, run the rest of that day's suite, and use the next failure to choose what to implement. Earlier milestones should stay green as you move forward. Run `cargo test --locked` once you've completed all three days.

Use the [day-by-day guide](docs/practice.md) for the six-hour schedule and the [CoderPad prompt](docs/coderpad.md) for the final hour. The Tokio performance tests use **virtual time and worker event traces**. They check that your scheduler overlaps work and releases dependents promptly without relying on how fast your laptop is.

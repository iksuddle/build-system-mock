# Scheduler challenge: bounded async build execution

Do this after the practice milestones. Give yourself a blank `build` function in a scratch copy. The graph planner is provided for this mock: it returns a valid topological order or a graph error.

```sh
scratch="$(mktemp -d)"
cp Cargo.toml Cargo.lock "$scratch/"
cp -R src tests "$scratch/"
cd "$scratch"
```

In the copy, keep the `BuildOptions` definition and the `build` signature in `src/runner.rs`. Replace the function body with `todo!()` and remove any runner helpers you wrote. Leave the planner and tests intact. Before starting the timer, check that `cargo test --locked --no-run` compiles.

## Prompt

Implement `build(actions, options, worker)`. An action may start only when every prerequisite has produced an artifact. Return all artifacts by action ID. The worker takes the action and its inputs in dependency order; it yields a future that can succeed or fail. Reject invalid graphs and `jobs = 0` without starting any work.

1. First get a correct sequential run working.
2. Add concurrency: at most `jobs` actions may run at once. If a slot is free and a dependent becomes ready, it should not have to wait for unrelated work.
3. On worker failure, stop scheduling and cancel and drain tasks still in flight. If time remains, add per-action deadlines without charging time spent waiting for dependencies.

## Run the clock

| Minutes | Goal                                                                                                                                         |
| ------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| 0–8     | Restate the contract and draw a join in the graph. Say how readiness, artifacts, and in-flight work are represented.                         |
| 8–23    | Get a sequential build working. Run `cargo test --locked --test day1_graph`.                                                                 |
| 23–43   | Add bounded concurrent execution. Run the Day 2 overlap and dependency tests.                                                                |
| 43–55   | Handle failure and, if time allows, deadlines. Run `cargo test --locked --test day2_tokio`.                                                  |
| 55–60   | Walk through a failure while another task is sleeping. State time and space complexity, one test you would add, and any unfinished behavior. |

Score the mock on four things: **correct artifact flow**, **useful bounded concurrency**, **clean failure behavior**, and **whether you can explain the invariants while coding**. Finish a working baseline and state what's incomplete if you run out of time.

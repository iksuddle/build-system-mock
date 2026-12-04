# Three days of build-system practice

Read the current test before the implementation file. For each step, say what behavior the failing test demonstrates, write the smallest general implementation that satisfies it, then rerun the earlier tests. Avoid spending practice time on a CLI, actual compilers, or distributed infrastructure.

## Day 1 — Graphs and a sequential executor (120 min)

| Minutes | Work                                                                                                                                                                                                                                            |
| ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0–10    | Draw the diamond from `plan_orders_an_unordered_diamond`. Mark prerequisites, consumers, and possible topological orders. Predict what happens when an action refers to a missing node.                                                         |
| 10–55   | Implement `plan` in [`src/planner.rs`](../src/planner.rs). Start with the unordered diamond, then make duplicate IDs, missing dependencies, and cycles fail predictably. Aim for `O(V + E)` time and explain what `V` and `E` count.            |
| 55–100  | Implement the sequential version of `build` in [`src/runner.rs`](../src/runner.rs). Validate the graph before calling any worker. Await each action and give it the artifacts in the declared dependency order, including repeated input slots. |
| 100–120 | Run the whole Day 1 suite. Explain how a cycle with a valid independent branch could cause partial work if you only checked as you went. Sketch what state you'd need to run more than one action at once.                                      |

```sh
cargo test --locked --test day1_graph plan_
cargo test --locked --test day1_graph sequential_build
cargo test --locked --test day1_graph
```

**Working model:** An action ID identifies a node; its artifact is the output bytes (represented here by a `String`). A topological order lists every action after its prerequisites; it does not impose an order among independent actions. The worker is an async callback so the build engine can schedule actions without knowing how a compiler or simulator works.

**If stuck:** Write down what makes an action ready. When it finishes, ask which other nodes can have changed readiness. For Rust syntax, read [Futures and the Async Syntax](https://doc.rust-lang.org/book/ch17-01-futures-and-syntax.html).

## Day 2 — A bounded Tokio scheduler (120 min)

| Minutes | Work                                                                                                                                                                                                                                                 |
| ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0–15    | Explain why awaiting a worker inside a `for` loop still runs that loop sequentially. Read the [Tokio spawning tutorial](https://tokio.rs/tokio/tutorial/spawning) and skim [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html). |
| 15–70   | Rewrite `build` to keep up to `jobs` **ready** actions in flight. Get the overlap test green, then make a dependent start when all its inputs are available even if unrelated work is still running. Keep the Day 1 suite green.                     |
| 70–105  | Return the failing action's error, stop scheduling, and ensure active workers stop before the function returns. Add the per-action timeout; its clock starts when the action executes, after dependency and job-slot waits.                          |
| 105–120 | Explain aloud what happens when one worker sleeps, one finishes, and one action is still waiting on an input. Then explain why a blocking worker call is different and whether a Tokio timeout can preempt it.                                       |

```sh
cargo test --locked --test day2_tokio independent_actions
cargo test --locked --test day2_tokio ready_dependent
cargo test --locked --test day2_tokio
cargo test --locked --test day1_graph
```

**What the tests measure:** Four independent 100 ms actions at `jobs = 2` should take roughly 200 ms of **Tokio virtual time** and peak at two active workers. The separate dependency test checks event order so a scheduler that waits for an entire batch cannot pass. The failure test checks that a dependent never starts and an unrelated sleeping task is no longer active when `build` returns.

**If stuck:** Look at the bounds on `F` and `Fut` in `build`. Which one can a spawned task own? Compare what dropping a single [`JoinHandle`](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html) does with the lifecycle methods on `JoinSet`. Read [`tokio::time::timeout`](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html) before deciding where the deadline belongs.

## Day 3 — Incremental builds and timed mock (120 min)

| Minutes | Work                                                                                                                                                                                                                                                                   |
| ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0–10    | Predict what should run after a scenario change and after a firmware source edit. Explain why a cache key for `simulate` needs both its configuration and the bytes of its inputs.                                                                                     |
| 10–50   | Describe the four-action firmware graph in [`src/firmware.rs`](../src/firmware.rs). Implement `action_key` and `execute_cached` in [`src/cache.rs`](../src/cache.rs), one test at a time. Cache only successes, and keep the mutex guard out of the worker's `.await`. |
| 50–60   | Run all tests. Explain the cold build, warm build, scenario change, and source edit: which actions actually ran, and why?                                                                                                                                              |
| 60–120  | Do the [60-minute CoderPad mock](coderpad.md) in a scratch copy. No notes or completed runner open during the mock.                                                                                                                                                    |

```sh
cargo test --locked --test day3_incremental recipe_
cargo test --locked --test day3_incremental key
cargo test --locked --test day3_incremental cache_reuses
cargo test --locked --test day3_incremental
cargo test --locked
```

**What the tests measure:** A cold run calls all four workers. A warm run calls none. A scenario-only change reruns `simulate`. A controller source edit reruns the controller compile, firmware link, and simulation, while reusing the compiled model. These checks count worker calls instead of benchmarking tiny cache lookups. `FAIL` in a simulation report is a valid artifact, distinct from an execution error.

**If stuck:** Check whether two different field lists can encode to the same bytes _before_ hashing them. Use the [`sha2` example](https://docs.rs/sha2/latest/sha2/) for the hash API. Keep the cache in memory; persistent storage and concurrent miss coalescing are outside the exercise.

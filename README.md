<div align="center">
  <img src="./assets/arcana-logo.png" alt="Arcana" width=500
</div>

# Arcana

A deterministic, high-performance **Behavior Tree** and **Utility AI** engine written in Rust.

## Features

- **Zero-Allocation Runtime Execution:** Per-agent task states are allocated contiguously inside a [`bumpalo`](https://crates.io/crates/bumpalo) arena, eliminating per-tick heap allocations and improving cache locality.
- **Typed Hierarchical Blackboard:** Share state across global and per-agent scopes via `Blackboard` with parent fallback and type-safe accessors.
- **Rich Control Flow & Utility AI:**
  - **Composites:** `Sequence`, `ReactiveSequence`, `Selector`, `ActiveSelector` (priority preemption), `UtilitySelector` (dynamic utility scoring), `Parallel` (`RequireOne` / `RequireAll`).
  - **Guards:** `Filter` (entry preconditions) and `Monitor` (continuous condition checks while running).
  - **Decorators:** `Inverter`, `Repeat`, `Timeout`, `Cooldown`, `WithUtility`, `SubTree`.
- **Zero-Overhead Tracing:** Plug in `ConsoleTrace`, `RecordingTrace`, or `MultiSink` via `TraceSink` to inspect node transitions with zero cost when disabled.

## Quick Start

Add `arcana` and `bumpalo` to your `Cargo.toml`:

```toml
[dependencies]
arcana = { git = "[https://github.com/](https://github.com/)<your-username>/arcana" }
bumpalo = "3"
```

# Example
```rust
use arcana::core::{Blackboard, Status, TickContext, TreeBuilder};
use arcana::debug::ConsoleTrace;
use bumpalo::Bump;

fn main() {
    // 1. Build and validate the immutable tree structure
    let tree = TreeBuilder::new()
        .active_selector("root")
            .monitor("low_health_retreat")
                .condition("is_hurt", |ctx| ctx.get_input::<i64>("hp").unwrap_or(100) < 25)
                .action("retreat", |_| Status::Running)
            .end()
            .utility_selector("combat")
                .action_with_utility("heavy_attack", |_| Status::Success, |_| 0.8)
                .action_with_utility("light_attack", |_| Status::Success, |_| 0.4)
            .end()
        .end()
        .build()
        .expect("Failed to build behavior tree");

    // 2. Initialize agent state and arena memory
    let mut bb = Blackboard::new();
    bb.set("hp", 80_i64).unwrap();

    let arena = Bump::new();
    let mut instance = tree.instantiate(&arena);
    let mut trace = ConsoleTrace;

    // 3. Tick the tree in your simulation loop
    let mut ctx = TickContext::new(&mut bb, 0.016, 0.0);
    ctx.trace = Some(&mut trace);

    let status = instance.tick(&mut ctx);
    println!("Tick status: {:?}", status);
}
```
## Architecture Overview

Arcana separates static tree topology from mutable execution state:

1. `Node` & `Tree`: Immutable definitions built via `TreeBuilder` and validated upfront (`validate()`). A single `Tree` can be shared across thousands of agents.
2. `Task` & `TreeInstance`: Lightweight execution state allocated in a `Bump` arena per agent.
3. `TickContext`: Carries frame timing (`delta_time`, `time`), the agent's ``&mut Blackboard``, and an optional `&mut dyn TraceSink`.

## License

This project is dual-licensed under either the [Apache License 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT).

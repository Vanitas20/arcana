use std::hint::black_box;

use arcana::core::{Blackboard, Status, TickContext, TreeBuilder};
use bumpalo::Bump;
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_tree_tick_and_instantiate(c: &mut Criterion) {
    let tree = TreeBuilder::new()
        .active_selector("root")
            .monitor("low_hp")
                .condition("is_hurt", |ctx| ctx.get_input::<i64>("hp").unwrap_or(100) < 25)
                .action("retreat", |_| Status::Running)
            .end()
            .utility_selector("combat")
                .action_with_utility("heavy_attack", |_| Status::Success, |_| 0.8)
                .action_with_utility("light_attack", |_| Status::Success, |_| 0.4)
            .end()
        .end()
        .build()
        .unwrap();

    let mut bb = Blackboard::new();
    bb.set("hp", 80_i64).unwrap();

    let mut arena = Bump::new();
    let mut instance = tree.instantiate(&arena);
    let mut ctx = TickContext::new(&mut bb, 0.016, 0.0);

    c.bench_function("tree_tick", |b| {
        b.iter(|| {
            let status = instance.tick(&mut ctx);
            black_box(status);
        });
    });

    c.bench_function("tree_instantiate_with_arena_reset", |b| {
        b.iter(|| {
            arena.reset();
            let inst = tree.instantiate(&arena);
            black_box(inst);
        });
    });
}

criterion_group!(benches, bench_tree_tick_and_instantiate);
criterion_main!(benches);

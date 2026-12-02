use arcana::core::{LeafBehavior, Node, Status, TickContext};
use bumpalo::Bump;

pub fn tick_leaf(
    behavior: impl LeafBehavior + 'static,
    ctx: &mut TickContext,
) -> Status {
    let node = Node::leaf("test", behavior);
    let arena = Bump::new();
    let mut task = node.create_task(&arena);
    task.tick(ctx)
}

pub fn inc_calls(ctx: &mut TickContext) -> i64 {
    let next = ctx.get_input::<i64>("calls").unwrap_or(0) + 1;
    let _ = ctx.set_input("calls", next);
    next
}

pub fn get_calls(ctx: &TickContext) -> i64 {
    ctx.get_input::<i64>("calls").unwrap_or(0)
}

pub fn inc_key(ctx: &mut TickContext, key: &'static str) -> i64 {
    let next = ctx.get_input::<i64>(key).unwrap_or(0) + 1;
    let _ = ctx.set_input(key, next);
    next
}

pub fn get_key(ctx: &TickContext, key: &str) -> i64 {
    ctx.get_input::<i64>(key).unwrap_or(0)
}

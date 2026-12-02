use bumpalo::Bump;

use crate::core::{
    Behavior, DecoratorBehavior, Status, Task, TaskLogic, TickContext,
};

/// A decorator behavior that encapsulates a child hierarchy as a reusable sub-tree.
///
/// Transparently delegates ticks, lifecycle resets, aborts, and utility calculations to its inner root.
pub struct SubTree;

impl Behavior for SubTree {
    fn type_name(&self) -> &'static str {
        "SubTree"
    }
}

impl DecoratorBehavior for SubTree {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        child: &'a mut Task<'a>,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(SubTreeLogic { child })
    }
}

pub struct SubTreeLogic<'a> {
    child: &'a mut Task<'a>,
}

impl<'a> TaskLogic for SubTreeLogic<'a> {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        self.child.tick(ctx)
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.child.reset(ctx);
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        self.child.abort(ctx);
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        self.child.calculate_utility(ctx)
    }
}

use bumpalo::Bump;

use crate::core::{
    Behavior, DecoratorBehavior, Status, Task, TaskLogic, TickContext,
};

/// Function pointer signature used to compute a dynamic utility score from a [`TickContext`].
pub type UtilityFn = fn(&mut TickContext) -> f32;

/// A decorator behavior that overrides the utility score of its wrapped child branch.
///
/// Transparently forwards execution ticks, resets, and aborts to the child while reporting
/// the score computed by its [`UtilityFn`] to parent [`UtilitySelector`](crate::nodes::UtilitySelector) nodes.
pub struct WithUtility {
    scorer: UtilityFn,
}

impl WithUtility {
    /// Creates a new [`WithUtility`] decorator using the given scoring callback.
    pub fn new(scorer: UtilityFn) -> Self {
        Self { scorer }
    }
}

impl Behavior for WithUtility {
    fn type_name(&self) -> &'static str {
        "WithUtility"
    }
}

impl DecoratorBehavior for WithUtility {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        child: &'a mut Task<'a>,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(WithUtilityLogic {
            scorer: self.scorer,
            child,
        })
    }
}

pub struct WithUtilityLogic<'a> {
    scorer: UtilityFn,
    child:  &'a mut Task<'a>,
}

impl<'a> TaskLogic for WithUtilityLogic<'a> {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        self.child.tick(ctx)
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        (self.scorer)(ctx)
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.child.reset(ctx);
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        self.child.abort(ctx);
    }
}

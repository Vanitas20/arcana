use bumpalo::Bump;

use crate::{
    core::{Behavior, LeafBehavior, Status, TaskLogic, TickContext},
    nodes::UtilityFn,
};

/// Function pointer signature executed by an [`Action`] leaf node on each tick.
pub type ActionFn = fn(ctx: &mut TickContext) -> Status;

/// A leaf behavior that executes a user-provided callback function.
///
/// Optionally carries a custom utility scoring function for use with
/// [`UtilitySelector`](crate::nodes::UtilitySelector).
pub struct Action {
    act_fn:     ActionFn,
    utility_fn: Option<UtilityFn>,
}

impl Action {
    /// Creates a new [`Action`] with the given execution callback and a default utility score of `0.0`.
    pub fn new(act_fn: ActionFn) -> Self {
        Self {
            act_fn,
            utility_fn: None,
        }
    }

    /// Creates a new [`Action`] with both an execution callback and a custom [`UtilityFn`] scorer.
    pub fn with_utility(act_fn: ActionFn, utility_fn: UtilityFn) -> Self {
        Self {
            act_fn,
            utility_fn: Some(utility_fn),
        }
    }
}

impl Behavior for Action {
    fn type_name(&self) -> &'static str {
        "Action"
    }

    fn validate_self(&self) -> Result<(), String> {
        Ok(())
    }
}

impl LeafBehavior for Action {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(ActionLogic {
            act_fn:     self.act_fn,
            utility_fn: self.utility_fn,
        })
    }
}

struct ActionLogic {
    act_fn:     ActionFn,
    utility_fn: Option<UtilityFn>,
}

impl TaskLogic for ActionLogic {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        (self.act_fn)(ctx)
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        match self.utility_fn {
            Some(func) => func(ctx),
            None => 0.0,
        }
    }
}

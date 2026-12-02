use bumpalo::Bump;

use crate::core::{Behavior, LeafBehavior, Status, TaskLogic, TickContext};

/// Function pointer signature evaluated by a [`Condition`] leaf node.
pub type ConditionFn = fn(ctx: &mut TickContext) -> bool;

/// A leaf behavior that evaluates a boolean predicate against the [`TickContext`].
///
/// Maps `true` to [`Status::Success`] and `false` to [`Status::Failure`]. Never returns [`Status::Running`].
pub struct Condition {
    cond_fn: ConditionFn,
}

impl Condition {
    /// Creates a new [`Condition`] from the given boolean predicate.
    pub fn new(cond_fn: ConditionFn) -> Self {
        Self { cond_fn }
    }
}

struct ConditionLogic {
    cond_fn: ConditionFn,
}

impl TaskLogic for ConditionLogic {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        match (self.cond_fn)(ctx) {
            true => Status::Success,
            false => Status::Failure,
        }
    }
}

impl Behavior for Condition {
    fn type_name(&self) -> &'static str {
        "Condition"
    }

    fn validate_self(&self) -> Result<(), String> {
        Ok(())
    }
}

impl LeafBehavior for Condition {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(ConditionLogic {
            cond_fn: self.cond_fn,
        })
    }
}

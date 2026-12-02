use bumpalo::Bump;

use super::sequence::SequenceLogic;
use crate::core::{Behavior, CompositeBehavior, Task, TaskLogic};

/// A composite behavior that guards a sequence of actions behind one or more preconditions.
///
/// Evaluates its leading condition children once upon initialization. If all conditions succeed,
/// executes the remaining action children sequentially without re-checking the conditions while running.
pub struct Filter {
    condition_count: usize,
    action_count:    usize,
}

impl Filter {
    /// Creates a new [`Filter`] expecting `condition_count` leading conditions followed by `action_count` actions.
    pub fn new(condition_count: usize, action_count: usize) -> Self {
        Self {
            condition_count,
            action_count,
        }
    }
}

impl Behavior for Filter {
    fn type_name(&self) -> &'static str {
        "Filter"
    }

    fn validate_self(&self) -> Result<(), String> {
        if self.condition_count == 0 {
            return Err("Filter must have at least one condition".into());
        }
        if self.action_count == 0 {
            return Err("Filter must have at least one action".into());
        }
        Ok(())
    }
}

impl CompositeBehavior for Filter {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(SequenceLogic::new(children))
    }
}

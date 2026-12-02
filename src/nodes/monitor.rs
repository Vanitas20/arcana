use bumpalo::Bump;

use crate::core::{
    Behavior, CompositeBehavior, Status, Task, TaskLogic, TickContext,
};

/// A composite behavior that continuously monitors preconditions while executing a single action.
///
/// Re-evaluates all leading conditions on every tick. If any condition fails while the action is
/// [`Status::Running`], the action is immediately aborted and the monitor returns [`Status::Failure`]
pub struct Monitor {
    condition_count: usize,
}

impl Monitor {
    /// Creates a new [`Monitor`] expecting `condition_count` leading conditions followed by a single action.
    pub fn new(condition_count: usize) -> Self {
        Self { condition_count }
    }
}

impl Behavior for Monitor {
    fn type_name(&self) -> &'static str {
        "Monitor"
    }

    fn validate_self(&self) -> Result<(), String> {
        if self.condition_count == 0 {
            return Err("Monitor must have at least one condition".into());
        }
        Ok(())
    }
}

impl CompositeBehavior for Monitor {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(MonitorLogic {
            condition_count: self.condition_count,
            children,
        })
    }
}

struct MonitorLogic<'a> {
    condition_count: usize,
    children:        &'a mut [Task<'a>],
}

impl<'a> TaskLogic for MonitorLogic<'a> {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        let (conditions, actions) =
            self.children.split_at_mut(self.condition_count);
        let action = &mut actions[0];

        for cond in conditions.iter_mut() {
            if cond.tick(ctx) == Status::Failure {
                if action.status() == Status::Running {
                    action.abort(ctx);
                }
                return Status::Failure;
            }
        }

        action.tick(ctx)
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        Task::reset_all(self.children, ctx);
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        Task::abort_running(self.children, ctx);
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        Task::max_utility(self.children, ctx)
    }
}

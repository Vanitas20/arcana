use bumpalo::Bump;

use crate::core::{
    Behavior, CompositeBehavior, Status, Task, TaskLogic, TickContext,
};

/// Threshold policy governing when a [`Parallel`] composite succeeds or fails.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParallelPolicy {
    /// Triggers as soon as at least one child reaches the target status.
    RequireOne,

    /// Triggers only after every child reaches the target status.
    RequireAll,
}

/// A composite behavior that ticks all children concurrently within the same frame.
///
/// Completion is determined by the configured success and failure [`ParallelPolicy`] rules.
/// When a terminal threshold is reached, any remaining [`Status::Running`] children are aborted.
pub struct Parallel {
    success_policy: ParallelPolicy,
    failure_policy: ParallelPolicy,
}

impl Parallel {
    /// Creates a new [`Parallel`] composite with the specified success and failure policies.
    ///
    /// Note that combining [`ParallelPolicy::RequireOne`] for both policies will fail tree validation.
    pub fn new(
        success_policy: ParallelPolicy,
        failure_policy: ParallelPolicy,
    ) -> Self {
        Self {
            success_policy,
            failure_policy,
        }
    }
}

impl Behavior for Parallel {
    fn type_name(&self) -> &'static str {
        "Parallel"
    }

    fn validate_self(&self) -> Result<(), String> {
        if self.success_policy == ParallelPolicy::RequireOne
            && self.failure_policy == ParallelPolicy::RequireOne
        {
            return Err(
                "Parallel cannot have both success and failure policies set to RequireOne".into(),
            );
        }
        Ok(())
    }
}

impl CompositeBehavior for Parallel {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(ParallelLogic {
            success_policy: self.success_policy,
            failure_policy: self.failure_policy,
            children,
        })
    }
}

pub struct ParallelLogic<'a> {
    success_policy: ParallelPolicy,
    failure_policy: ParallelPolicy,
    children:       &'a mut [Task<'a>],
}

impl<'a> TaskLogic for ParallelLogic<'a> {
    fn on_abort(&mut self, ctx: &mut TickContext) {
        Task::abort_running(self.children, ctx);
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        Task::reset_all(self.children, ctx);
    }

    fn update(&mut self, ctx: &mut TickContext) -> Status {
        let total = self.children.len();
        let mut success_count: usize = 0;
        let mut failure_count: usize = 0;

        for task in self.children.iter_mut() {
            match task.tick(ctx) {
                Status::Success => success_count += 1,
                Status::Failure => failure_count += 1,
                _ => {}
            }
        }

        let is_success = match self.success_policy {
            ParallelPolicy::RequireOne => success_count >= 1,
            ParallelPolicy::RequireAll => success_count == total,
        };
        if is_success {
            Task::abort_running(self.children, ctx);
            return Status::Success;
        }

        let is_failure = match self.failure_policy {
            ParallelPolicy::RequireOne => failure_count >= 1,
            ParallelPolicy::RequireAll => failure_count == total,
        };
        if is_failure {
            Task::abort_running(self.children, ctx);
            return Status::Failure;
        }

        Status::Running
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        Task::max_utility(self.children, ctx)
    }
}

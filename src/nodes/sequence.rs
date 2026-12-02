use bumpalo::Bump;

use crate::core::{
    Behavior, CompositeBehavior, Status, Task, TaskLogic, TickContext,
};

/// A composite node that ticks its children sequentially from first to last.
///
/// * Returns [`Status::Success`] if all children succeed.
/// * Returns [`Status::Failure`] immediately if any child fails.
/// * Returns [`Status::Running`] if the active child is still running.
pub struct Sequence;

impl Behavior for Sequence {
    fn type_name(&self) -> &'static str {
        "Sequence"
    }
}

impl CompositeBehavior for Sequence {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(SequenceLogic {
            current_idx: 0,
            children,
        })
    }
}

pub struct SequenceLogic<'a> {
    current_idx: usize,
    children:    &'a mut [Task<'a>],
}

impl<'a> SequenceLogic<'a> {
    /// Creates a [`SequenceLogic`] with the given `children`.
    pub fn new(children: &'a mut [Task<'a>]) -> Self {
        Self {
            current_idx: 0,
            children,
        }
    }
}

impl<'a> TaskLogic for SequenceLogic<'a> {
    fn on_initialize(&mut self, _ctx: &mut TickContext) {
        self.current_idx = 0;
    }
    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.current_idx = 0;
        Task::reset_all(self.children, ctx);
    }

    fn update(&mut self, ctx: &mut TickContext) -> Status {
        while self.current_idx < self.children.len() {
            let Some(task) = self.children.get_mut(self.current_idx) else {
                return Status::Failure;
            };

            match task.tick(ctx) {
                Status::Running => return Status::Running,
                Status::Failure => return Status::Failure,
                _ => self.current_idx += 1,
            }
        }

        Status::Success
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        Task::abort_running(self.children, ctx);
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        Task::max_utility(self.children, ctx)
    }
}

/// A composite behavior that executes children sequentially while continuously re-checking preceding nodes.
///
/// Unlike [`Sequence`], every tick restarts evaluation from the first child. If an earlier child fails
/// while a later child is [`Status::Running`], the running child is immediately aborted.
pub struct ReactiveSequence;

impl Behavior for ReactiveSequence {
    fn type_name(&self) -> &'static str {
        "ReactiveSequence"
    }
}

impl CompositeBehavior for ReactiveSequence {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(ReactiveSequenceLogic { children })
    }
}

struct ReactiveSequenceLogic<'a> {
    children: &'a mut [Task<'a>],
}

impl<'a> TaskLogic for ReactiveSequenceLogic<'a> {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        for i in 0..self.children.len() {
            match self.children[i].tick(ctx) {
                Status::Success => continue,
                Status::Running => {
                    Task::abort_running(&mut self.children[i + 1..], ctx);
                    return Status::Running;
                }
                _ => {
                    Task::abort_running(&mut self.children[i + 1..], ctx);
                    return Status::Failure;
                }
            }
        }
        Status::Success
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

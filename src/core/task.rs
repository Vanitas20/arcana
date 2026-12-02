use crate::core::{Node, Status, TickContext};

/// Defines the per-agent execution lifecycle and state translations for a [`Task`].
pub trait TaskLogic {
    /// Called once when the task translations into execution from a non-running state.
    fn on_initialize(&mut self, _ctx: &mut TickContext) {}

    /// Executes one step of the task's logic and returns its resulting [`Status`].
    fn update(&mut self, ctx: &mut TickContext) -> Status;

    /// Called when the task finishes execution with a non-running `status`.
    fn on_terminate(&mut self, _ctx: &mut TickContext, _status: Status) {}

    /// Resets any internal task state back to its initial values.
    fn on_reset(&mut self, _ctx: &mut TickContext) {}

    /// Performs cleanup when a running task is interrupted via [`Task::abort`].
    fn on_abort(&mut self, _ctx: &mut TickContext) {}

    /// Computes a heuristic utility score used by utility-based selectors.
    fn calculate_utility(&self, _ctx: &mut TickContext) -> f32 {
        0.0
    }
}

/// Wraps a [`Node`] reference, its current [`Status`], and its arena-allocated [`TaskLogic`].
pub struct Task<'a> {
    node:   &'a Node,
    status: Status,
    logic:  &'a mut (dyn TaskLogic + 'a),
}

impl<'a> Task<'a> {
    /// Creates a new [`Task<'a>`] bound to `node` and `logic` with [`Status::Invalid`].
    pub fn new(node: &'a Node, logic: &'a mut dyn TaskLogic) -> Self {
        Self {
            node,
            status: Status::Invalid,
            logic,
        }
    }

    /// Returns a reference to the underlying [`Node`].
    pub fn node(&self) -> &'a Node {
        self.node
    }

    /// Returns the current execution [`Status`] of this task.
    pub fn status(&self) -> Status {
        self.status
    }

    /// Executes one lifecycle tick of this task and returns its updated [`Status`].
    pub fn tick(&mut self, ctx: &mut TickContext) -> Status {
        if self.status != Status::Running {
            self.logic.on_initialize(ctx);
        }

        let next = self.logic.update(ctx);
        self.change_status(ctx, next);

        if self.status != Status::Running {
            self.logic.on_terminate(ctx, self.status);
        }

        self.status
    }

    /// Resets this task and sets its status back to [`Status::Invalid`].
    pub fn reset(&mut self, ctx: &mut TickContext) {
        self.logic.on_reset(ctx);
        self.status = Status::Invalid;
    }

    /// interrupts this task if it is currently [`Status::Running`], transitioning it to [`Status::Aborted`].
    pub fn abort(&mut self, ctx: &mut TickContext) {
        if self.status != Status::Running {
            return;
        }

        self.logic.on_terminate(ctx, Status::Aborted);
        self.change_status(ctx, Status::Aborted);
        self.logic.on_abort(ctx);
    }

    /// Delegates utility score calculation to the underlying [`TaskLogic`].
    pub fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        self.logic.calculate_utility(ctx)
    }

    /// Resets every [`Task`] in the `tasks` slice.
    pub fn reset_all(tasks: &'a mut [Task<'_>], ctx: &mut TickContext) {
        for task in tasks {
            task.reset(ctx);
        }
    }

    /// Aborts all tasks in `tasks` whose status is currently [`Status::Running`].
    pub fn abort_running(tasks: &'a mut [Task<'_>], ctx: &mut TickContext) {
        for task in tasks {
            if task.status() == Status::Running {
                task.abort(ctx);
            }
        }
    }

    /// Returns the maximum utility score across all tasks in `tasks`, or `0.0` if empty.
    pub fn max_utility(tasks: &[Task<'_>], ctx: &mut TickContext) -> f32 {
        tasks
            .iter()
            .map(|t| t.calculate_utility(ctx))
            .fold(0.0, f32::max)
    }

    fn change_status(&mut self, ctx: &mut TickContext, next: Status) {
        let prev = self.status;
        self.status = next;

        if (prev != next || next != Status::Running)
            && let Some(trace) = ctx.trace.take()
        {
            trace.on_status_changed(self.node, prev, next, ctx);
            ctx.trace = Some(trace);
        }
    }
}

use bumpalo::Bump;

use crate::core::{
    Behavior, DecoratorBehavior, Status, Task, TaskLogic, TickContext,
};

/// A decorator behavior that aborts its child if execution exceeds a time limit.
///
/// Tracks elapsed time using [`TickContext::delta_time`] (or [`TickContext::time`]). If the child
/// does not finish before the duration expires, it is aborted and [`Status::Failure`] is returned.
pub struct Timeout {
    duration: f32,
}

impl Timeout {
    /// Creates a new [`Timeout`] decorator with the maximum allowed duration in seconds.
    pub fn new(duration: f32) -> Self {
        Self { duration }
    }
}

impl Behavior for Timeout {
    fn type_name(&self) -> &'static str {
        "Timeout"
    }
}

impl DecoratorBehavior for Timeout {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        child: &'a mut Task<'a>,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(TimeoutLogic {
            duration: self.duration,
            elapsed: 0.0,
            child,
        })
    }
}

struct TimeoutLogic<'a> {
    duration: f32,
    elapsed:  f32,
    child:    &'a mut Task<'a>,
}

impl<'a> TaskLogic for TimeoutLogic<'a> {
    fn on_initialize(&mut self, _ctx: &mut TickContext) {
        self.elapsed = 0.0;
    }

    fn update(&mut self, ctx: &mut TickContext) -> Status {
        self.elapsed += ctx.delta_time;
        if self.elapsed >= self.duration {
            self.child.abort(ctx);
            return Status::Failure;
        }
        self.child.tick(ctx)
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.elapsed = 0.0;
        self.child.reset(ctx);
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        if self.child.status() == Status::Running {
            self.child.abort(ctx);
        }
    }
}

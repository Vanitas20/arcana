use bumpalo::Bump;

use crate::core::{
    Behavior, DecoratorBehavior, Status, Task, TaskLogic, TickContext,
};

/// A decorator behavior that repeatedly executes its child up to a fixed iteration limit.
///
/// Succeeds once the child succeeds `limit` times, or fails immediately if the child returns [`Status::Fai
pub struct Repeat {
    limit: usize,
}

impl Repeat {
    /// Creates a new [`Repeat`] decorator that runs its child `limit` times.
    ///
    /// Passing a `limit` of `0` will fail tree validation.
    pub fn new(limit: usize) -> Self {
        Self { limit }
    }
}

impl Behavior for Repeat {
    fn type_name(&self) -> &'static str {
        "Repeat"
    }

    fn validate_self(&self) -> Result<(), String> {
        if self.limit == 0 {
            return Err("Repeat limit must be greater than 0".into());
        }
        Ok(())
    }
}

impl DecoratorBehavior for Repeat {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        child: &'a mut Task<'a>,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(RepeatLogic {
            counter: 0,
            limit: self.limit,
            child,
        })
    }
}

struct RepeatLogic<'a> {
    counter: usize,
    limit:   usize,
    child:   &'a mut Task<'a>,
}

impl<'a> TaskLogic for RepeatLogic<'a> {
    fn on_initialize(&mut self, _ctx: &mut TickContext) {
        self.counter = 0;
    }

    fn on_terminate(&mut self, _ctx: &mut TickContext, _status: Status) {
        self.counter = 0;
    }

    fn update(&mut self, ctx: &mut TickContext) -> Status {
        if self.limit == 0 {
            return Status::Success;
        }

        loop {
            match self.child.tick(ctx) {
                Status::Running => return Status::Running,
                Status::Failure => return Status::Failure,
                Status::Success => {
                    self.counter += 1;
                    if self.counter >= self.limit {
                        return Status::Success;
                    }
                    self.child.reset(ctx);
                }
                Status::Invalid | Status::Aborted => return Status::Failure,
            }
        }
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.counter = 0;
        self.child.reset(ctx);
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        if self.child.status() == Status::Running {
            self.child.abort(ctx);
        }
    }
}

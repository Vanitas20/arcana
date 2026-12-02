use bumpalo::Bump;

use crate::core::{
    Behavior, DecoratorBehavior, Status, Task, TaskLogic, TickContext,
};

/// A decorator behavior that negates the terminal status of its child.
///
/// Maps [`Status::Success`] to [`Status::Failure`] and [`Status::Failure`] to [`Status::Success`],
/// while passing [`Status::Running`] through unchanged.
pub struct Inverter;

impl Behavior for Inverter {
    fn type_name(&self) -> &'static str {
        "Inverter"
    }
}

impl DecoratorBehavior for Inverter {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        child: &'a mut Task<'a>,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(InverterLogic { child })
    }
}

struct InverterLogic<'a> {
    child: &'a mut Task<'a>,
}

impl<'a> TaskLogic for InverterLogic<'a> {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        let status = self.child.tick(ctx);

        match status {
            Status::Success => Status::Failure,
            Status::Failure => Status::Success,
            _ => status,
        }
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.child.reset(ctx);
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        if self.child.status() == Status::Running {
            self.child.abort(ctx);
        }
    }
}

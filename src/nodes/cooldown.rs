use bumpalo::Bump;

use crate::core::{
    Behavior, DecoratorBehavior, PortInfo, PortList, Status, Task, TaskLogic,
    TickContext,
};

/// A decorator node that blocks child execution for a given duration after completion.
///
/// While on cooldown, this node immediately returns [`Status::Failure`] without ticking its child.
///
/// * Returns [`Status::Failure`] if node is not ready.
/// * Returns [`Status::Running`] if the child is still running.
/// * Returns [`Status::Success`] if
pub struct Cooldown {
    seconds:     f32,
    seconds_key: Option<&'static str>,
}

impl Cooldown {
    /// Creates a [`Cooldown`] decorator node with given `seconds`.
    pub fn new(seconds: f32) -> Self {
        Self {
            seconds,
            seconds_key: None,
        }
    }

    /// Creates a [`Cooldown`] decorator node with the given `seconds` and `key` from the blakboard.
    pub fn with_key(seconds: f32, key: &'static str) -> Self {
        Self {
            seconds,
            seconds_key: Some(key),
        }
    }
}

impl Behavior for Cooldown {
    fn type_name(&self) -> &'static str {
        "Cooldown"
    }

    fn provided_ports(&self) -> PortList {
        match self.seconds_key {
            Some(key) => vec![PortInfo::input::<f32>(key)],
            None => Vec::new(),
        }
    }

    fn validate_self(&self) -> Result<(), String> {
        if self.seconds < 0.0 {
            return Err("Cooldown seconds cannot be negative".into());
        }
        Ok(())
    }
}

impl DecoratorBehavior for Cooldown {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        child: &'a mut Task<'a>,
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(CooldownLogic {
            seconds: self.seconds,
            seconds_key: self.seconds_key,
            ready_at: 0.0,
            child,
        })
    }
}

struct CooldownLogic<'a> {
    seconds:     f32,
    seconds_key: Option<&'static str>,
    ready_at:    f32,
    child:       &'a mut Task<'a>,
}

impl<'a> CooldownLogic<'a> {
    fn cooldown_seconds(&self, ctx: &TickContext) -> f32 {
        if let Some(key) = self.seconds_key
            && let Ok(v) = ctx.blackboard.get_numeric::<f32>(key)
        {
            return v.max(0.0);
        }
        self.seconds
    }
}

impl<'a> TaskLogic for CooldownLogic<'a> {
    fn update(&mut self, ctx: &mut TickContext) -> Status {
        if ctx.time < self.ready_at {
            return Status::Failure;
        }

        let status = self.child.tick(ctx);
        if status == Status::Running {
            return Status::Running;
        }

        self.ready_at = ctx.time + self.cooldown_seconds(ctx);
        status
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

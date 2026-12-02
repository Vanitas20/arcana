use bumpalo::Bump;

use crate::core::{Node, Status, Task, TickContext};

/// An immutable, validated behavior tree definition that can be shared across multiple agents.
pub struct Tree {
    root: Node,
}

impl Tree {
    pub(crate) fn new(root: Node) -> Result<Self, String> {
        root.validate()?;
        Ok(Self { root })
    }

    /// Validates the entire node hierarchy starting from the root.
    ///
    /// # Errors
    ///
    /// Returns an error message if any composite node is empty or a node parameter is invalid.
    pub fn validate(&self) -> Result<(), String> {
        self.root.validate()
    }

    /// Returns a reference to the root [`Node`].
    pub fn root(&self) -> &Node {
        &self.root
    }

    /// Allocates and returns a stateful [`TreeInstance`] inside the given `arena`.
    pub fn instantiate<'a>(&'a self, arena: &'a Bump) -> TreeInstance<'a> {
        TreeInstance {
            root_task: self.root.create_task(arena),
        }
    }
}

/// A stateful execution instance of a [`Tree`] allocated for a single agent.
pub struct TreeInstance<'a> {
    root_task: Task<'a>,
}

impl<'a> TreeInstance<'a> {
    /// Advances the behavior tree by one tick and resets the root task if it finishes.
    pub fn tick(&mut self, ctx: &mut TickContext<'_, '_>) -> Status {
        let status = self.root_task.tick(ctx);
        if status != Status::Running {
            self.root_task.reset(ctx);
        }
        status
    }

    /// Aborts the currently runnig branch starting from the root task.
    pub fn abort(&mut self, ctx: &mut TickContext<'_, '_>) {
        self.root_task.abort(ctx);
    }

    /// Computes an utility score for the root task.
    pub fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        self.root_task.calculate_utility(ctx)
    }

    /// Returns a shared reference to the root [`Task`].
    pub fn root_task(&self) -> &Task<'a> {
        &self.root_task
    }

    /// Returns a mutable reference to the root [`Task`].
    pub fn root_task_mut(&mut self) -> &mut Task<'a> {
        &mut self.root_task
    }
}

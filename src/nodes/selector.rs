use bumpalo::Bump;

use crate::core::{
    Behavior, CompositeBehavior, Status, Task, TaskLogic, TickContext,
};

/// A composite behavior that evaluates its children in order until one succeeds or runs.
///
/// Returns [`Status::Success`] as soon as a child succeeds, or [`Status::Failure`] if all children fail.
/// If a child returns [`Status::Running`], subsequent ticks resume directly from that child.
pub struct Selector;

impl Behavior for Selector {
    fn type_name(&self) -> &'static str {
        "Selector"
    }
}

impl CompositeBehavior for Selector {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(SelectorLogic {
            current_idx: 0,
            children,
        })
    }
}

struct SelectorLogic<'a> {
    current_idx: usize,
    children:    &'a mut [Task<'a>],
}

impl<'a> TaskLogic for SelectorLogic<'a> {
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
                Status::Success => return Status::Success,
                Status::Running => return Status::Running,
                _ => self.current_idx += 1,
            }
        }

        Status::Failure
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        Task::abort_running(self.children, ctx);
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        Task::max_utility(self.children, ctx)
    }
}

/// A priority-based composite behavior that re-evaluates higher-priority children on every tick.
///
/// Always starts evaluation from the first child. If a higher-priority child transitions out of
/// [`Status::Failure`], any previously running lower-priority child is aborted via [`Task::abort`].
pub struct ActiveSelector;

impl Behavior for ActiveSelector {
    fn type_name(&self) -> &'static str {
        "ActiveSelector"
    }
}

impl CompositeBehavior for ActiveSelector {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        arena.alloc(ActiveSelectorLogic {
            base: SelectorLogic {
                current_idx: 0,
                children,
            },
        })
    }
}

struct ActiveSelectorLogic<'a> {
    base: SelectorLogic<'a>,
}

impl<'a> TaskLogic for ActiveSelectorLogic<'a> {
    fn on_initialize(&mut self, ctx: &mut TickContext) {
        self.base.on_initialize(ctx);
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.base.on_reset(ctx);
    }

    fn update(&mut self, ctx: &mut TickContext) -> Status {
        let prev = self.base.current_idx;

        self.base.current_idx = 0;

        let result = self.base.update(ctx);

        if prev < self.base.children.len()
            && prev != self.base.current_idx
            && let Some(prev_child) = self.base.children.get_mut(prev)
            && prev_child.status() == Status::Running
        {
            prev_child.abort(ctx);
        }

        result
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        self.base.on_abort(ctx);
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        self.base.calculate_utility(ctx)
    }
}

/// A composite behavior that orders and executes children by descending utility score.
///
/// On initialization, queries [`Task::calculate_utility`] for each child and sorts them from highest
/// to lowest score (treating `NaN` as lowest priority). Once a child returns [`Status::Running`],
/// the selector remains committed to it until completion or abort.
pub struct UtilitySelector;

impl Behavior for UtilitySelector {
    fn type_name(&self) -> &'static str {
        "UtilitySelector"
    }
}

impl CompositeBehavior for UtilitySelector {
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a) {
        let count = children.len();
        arena.alloc(UtilitySelectorLogic {
            current_idx: 0,
            sorted_indices: arena.alloc_slice_fill_default(count),
            utilities: arena.alloc_slice_fill_default(count),
            children,
        })
    }
}

struct UtilitySelectorLogic<'a> {
    current_idx:    usize,
    sorted_indices: &'a mut [usize],
    utilities:      &'a mut [f32],
    children:       &'a mut [Task<'a>],
}

impl<'a> TaskLogic for UtilitySelectorLogic<'a> {
    fn on_initialize(&mut self, ctx: &mut TickContext) {
        let count = self.children.len();

        for i in 0..count {
            let u = self.children[i].calculate_utility(ctx);
            self.utilities[i] = if u.is_nan() { f32::NEG_INFINITY } else { u };
            self.sorted_indices[i] = i;
        }

        for i in 1..count {
            let idx = self.sorted_indices[i];
            let u = self.utilities[idx];
            let mut j = i;
            while j > 0 && self.utilities[self.sorted_indices[j - 1]] < u {
                self.sorted_indices[j] = self.sorted_indices[j - 1];
                j -= 1;
            }
            self.sorted_indices[j] = idx;
        }

        self.current_idx = 0;
    }

    fn update(&mut self, ctx: &mut TickContext) -> Status {
        while self.current_idx < self.sorted_indices.len() {
            let child_idx = self.sorted_indices[self.current_idx];
            match self.children[child_idx].tick(ctx) {
                Status::Running => return Status::Running,
                Status::Success => return Status::Success,
                _ => self.current_idx += 1,
            }
        }
        Status::Failure
    }

    fn on_reset(&mut self, ctx: &mut TickContext) {
        self.current_idx = 0;
        Task::reset_all(self.children, ctx);
    }

    fn on_abort(&mut self, ctx: &mut TickContext) {
        Task::abort_running(self.children, ctx);
    }

    fn calculate_utility(&self, ctx: &mut TickContext) -> f32 {
        Task::max_utility(self.children, ctx)
    }
}

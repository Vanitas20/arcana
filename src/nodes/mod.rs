//! Built-in behavior implementations for leaves, composites, decorators, and guards.
//!
//! # Categories
//!
//! - **Leaves:** [`Action`] and [`Condition`] for executing user callbacks and predicates.
//! - **Composites:** [`Sequence`], [`ReactiveSequence`], [`Selector`], [`ActiveSelector`], [`UtilitySelector`], and [`Parallel`] (configured with [`ParallelPolicy`]).
//! - **Decorators:** [`Inverter`], [`Repeat`], [`Timeout`], [`Cooldown`], [`WithUtility`], and [`SubTree`].
//! - **Guards:** [`Filter`] (precondition check on entry) and [`Monitor`] (continuous condition check while running).

// Leaves
mod action;
pub use action::{Action, ActionFn};

mod condition;
pub use condition::{Condition, ConditionFn};

// Composites
mod sequence;
pub use sequence::{ReactiveSequence, Sequence};

mod selector;
pub use selector::{ActiveSelector, Selector, UtilitySelector};

mod parallel;
pub use parallel::{Parallel, ParallelPolicy};

// Decorators
mod subtree;
pub use subtree::SubTree;

mod withutility;
pub use withutility::{UtilityFn, WithUtility};

mod inverter;
pub use inverter::Inverter;

mod repeat;
pub use repeat::Repeat;

mod timeout;
pub use timeout::Timeout;

mod cooldown;
pub use cooldown::Cooldown;

// Filter
mod filter;
pub use filter::Filter;

// Monitor
mod monitor;
pub use monitor::Monitor;

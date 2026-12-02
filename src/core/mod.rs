//! Core runtime abstractions for building and executing behavior trees.
//!
//! This module separates immutable tree topology ([`Node`], [`Tree`]) from per-agent
//! mutable execution state ([`Task`], [`TreeInstance`]) allocated inside a [`bumpalo::Bump`] arena:
//!
//! - **Tree Construction:** [`TreeBuilder`], [`Node`], [`NodeKind`], and behavior traits ([`LeafBehavior`], [`DecoratorBehavior`], [`CompositeBehavior`]).
//! - **Execution & Lifecycle:** [`Tree`], [`TreeInstance`], [`Task`], [`TaskLogic`], and [`Status`].
//! - **Shared State & Context:** [`Blackboard`], [`Value`], [`TickContext`], and [`PortList`].

mod status;
pub use status::Status;

mod blackboard;
pub use blackboard::{Blackboard, BlackboardError, BlackboardInput, Value};

mod port;
pub use port::{PortDirection, PortInfo, PortList};

mod tickcontext;
pub use tickcontext::TickContext;

mod node;
pub use node::{
    Behavior, CompositeBehavior, DecoratorBehavior, LeafBehavior, Node,
    NodeKind,
};

mod task;
pub use task::{Task, TaskLogic};

mod tree;
pub use tree::{Tree, TreeInstance};

mod builder;
pub use builder::TreeBuilder;

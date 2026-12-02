//! Arcana is a deterministic, hight-performance Behavior Tree and Utility AI engine for Rust.
//!
//! # Key Features
//!
//! - **Arena-Allocated Execution:** Runtime state is allocated contiguously inside a [`bumpalo::Bump`] arena, avoiding avoiding per-tick heap allocations and pointer chasing.
//! - **Typed Hierarchical Blackboard:** Share state across subtrees and agents via [`core::Blackboard`] with parent fallback scopes and type-safe accessors.
//! - **Utility & Reactive Control Flow:** Combine classic control-flow nodes ([`nodes::Sequence`], [`nodes::Selector`]) with priority preemption ([`nodes::ActiveSelector`]), continuous condition monitoring ([`nodes::Monitor`]), and dynamic utility scoring ([`nodes::UtilitySelector`]).
//! - **Zero-Overhead Tracing:** Attach a [`debug::TraceSink`] only when inspecting execution, with zero runtime cost when disabled.
//!
//! # Modules
//!
//! - [`core`] - Fundamental tree runtime, [`core::Node`], [`core::Task`], [`core::Blackboard`], and [`core::TreeBuilder`].
//! - [`nodes`] - Standart library of leaf, composite, decorator, and guard behaviors.
//! - [`debug`] - Execution tracing and diagnostic sinks.
//!
//! # Quick Start
//!
//! ```rust
//! use arcana::core::{Blackboard, Status, TickContext, TreeBuilder};
//! use bumpalo::Bump;
//!
//! let tree = TreeBuilder::new()
//!     .sequence("patrol_and_attack")
//!         .condition("has_target", |ctx| ctx.get_input::<bool>("target_visible").unwrap_or(false))
//!         .action("attack", |_| Status::Success)
//!     .end()
//!     .build()
//!     .expect("valid behavior tree");
//!
//! let mut bb = Blackboard::new();
//! bb.set("target_visible", true).unwrap();
//!
//! let arena = Bump::new();
//! let mut instance = tree.instantiate(&arena);
//! let mut ctx = TickContext::new(&mut bb, 0.016, 0.0);
//!
//! assert_eq!(instance.tick(&mut ctx), Status::Success);
//! ```

#![warn(missing_docs)]

pub mod core;
pub mod debug;
pub mod nodes;

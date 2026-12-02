//! Executiong tracing and diagnostic tools for behavior trees.
//!
//! Provides the [`TraceSink`] trait along with built-in implementations for inspecting
//! node status transitions at runtime:
//!
//! - [`ConsoleTrace`] - Prints live status changes directly in standart output.
//! - [`RecordingTrace`] - Captures [`TraceEvent`] entries in memory for assertions and replay.
//! - [`MultiSink`] - Fans out trace events to multiple [`TraceSink`] backends simultaneously.

#![warn(missing_docs)]

mod tracesink;
pub use tracesink::{
    ConsoleTrace, MultiSink, RecordingTrace, TraceEvent, TraceSink,
};

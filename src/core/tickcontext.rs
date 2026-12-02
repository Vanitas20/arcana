use std::borrow::Cow;

use crate::{
    core::{Blackboard, BlackboardError, BlackboardInput, Value},
    debug::TraceSink,
};

/// Carries per-tick timing data and a mutable [`Blackboard`] reference through the tree.
pub struct TickContext<'ctx, 'bb> {
    /// The active agent's hierarchical blackboard.
    pub blackboard: &'ctx mut Blackboard<'bb>,

    /// Trace for debug
    pub trace: Option<&'ctx mut dyn TraceSink>,

    /// Elapsed time in seconds since the previous tick.
    pub delta_time: f32,

    /// Total elapsed simulation or application time in seconds.
    pub time: f32,
}

impl<'ctx, 'bb> TickContext<'ctx, 'bb> {
    /// Creates a new [`TickContext`] with the given `blackboard`, `delta_time`, and `time`.
    #[must_use]
    pub fn new(
        blackboard: &'ctx mut Blackboard<'bb>,
        delta_time: f32,
        time: f32,
    ) -> Self {
        Self {
            blackboard,
            trace: None,
            delta_time,
            time,
        }
    }

    /// Reads a typed value from the blackboard for `key`, returning `None` if missing or invalid.
    pub fn get_input<'b, T>(&'b self, key: &str) -> Option<T>
    where
        T: BlackboardInput<'b>,
    {
        T::extract(self.blackboard, key).ok()
    }

    /// Writes `value` into the blackboard under `key`.
    ///
    /// # Errors
    ///
    /// Returns [`BlackboardError::EmptyKey`] if `key` is empty.
    pub fn set_input<K, V>(
        &mut self,
        key: K,
        value: V,
    ) -> Result<(), BlackboardError>
    where
        K: Into<Cow<'static, str>>,
        V: Into<Value>,
    {
        self.blackboard.set(key, value)
    }
}

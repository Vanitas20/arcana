use crate::core::{Node, Status, TickContext};

/// Receives runtime execution events emitted by tasks during behavior tree ticks.
pub trait TraceSink {
    /// Called whenever a task transitions to a new [`Status`] (or finishes a non-running tick).
    fn on_status_changed(
        &mut self,
        node: &Node,
        prev: Status,
        new: Status,
        ctx: &mut TickContext,
    );
}

/// A [`TraceSink`] implementation that prints status transitions to standard output.
pub struct ConsoleTrace;

impl TraceSink for ConsoleTrace {
    fn on_status_changed(
        &mut self,
        node: &Node,
        prev: Status,
        new: Status,
        _ctx: &mut TickContext,
    ) {
        println!("{} {} -> {}", node.name(), prev, new);
    }
}

/// A single recorded status transition emitted during tree execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEvent {
    /// The instance name of the node that changed status.
    pub node: &'static str,
    /// The previous status before the transition.
    pub prev: Status,
    /// The new status after the transition.
    pub new:  Status,
}

/// A [`TraceSink`] implementation that stores status transitions in memory for test assertions.
#[derive(Default)]
pub struct RecordingTrace {
    events: Vec<TraceEvent>,
}

impl RecordingTrace {
    /// Creates an empty [`RecordingTrace`].
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Returns a slice of all recorded [`TraceEvent`] items.
    pub fn events(&self) -> &[TraceEvent] {
        &self.events
    }

    /// Clears all recorded events.
    pub fn clear(&mut self) {
        self.events.clear();
    }
}

impl TraceSink for RecordingTrace {
    fn on_status_changed(
        &mut self,
        node: &Node,
        prev: Status,
        new: Status,
        _ctx: &mut TickContext,
    ) {
        self.events.push(TraceEvent {
            node: node.name(),
            prev,
            new,
        });
    }
}

/// A composite [`TraceSink`] that forwards every event to multiple registered sinks.
#[derive(Default)]
pub struct MultiSink<'a> {
    sinks: Vec<&'a mut dyn TraceSink>,
}

impl<'a> MultiSink<'a> {
    /// Creates an empty [`MultiSink`].
    pub fn new() -> Self {
        Self { sinks: Vec::new() }
    }

    /// Registers a new [`TraceSink`] to receive forwarded events.
    pub fn add(&mut self, sink: &'a mut dyn TraceSink) {
        self.sinks.push(sink);
    }

    /// Removes and returns the sink at `index`.
    ///
    /// # Errors
    ///
    /// Returns an error message if `index` is out of bounds.
    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index < self.sinks.len() {
            self.sinks.remove(index);
            Ok(())
        } else {
            Err(format!("no sink at index {index}"))
        }
    }
}

impl TraceSink for MultiSink<'_> {
    fn on_status_changed(
        &mut self,
        node: &Node,
        prev: Status,
        new: Status,
        ctx: &mut TickContext,
    ) {
        for sink in &mut self.sinks {
            sink.on_status_changed(node, prev, new, ctx);
        }
    }
}

use std::fmt::{self, Display, Formatter};

/// Represents the execution state of a [`Task`](crate::core::Task) after a tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The task has not been ticked yet or has been reset.
    Invalid,
    /// The task is still executing and needs more ticks to complete.
    Running,
    /// The task completed its goal successfully.
    Success,
    /// The task failed to complete its goal.
    Failure,
    /// The task was interrupted while in the [`Status::Running`] state.
    Aborted,
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Success => write!(f, "Success"),
            Self::Failure => write!(f, "Failure"),
            Self::Running => write!(f, "Running"),
            Self::Invalid => write!(f, "Invalid"),
            Self::Aborted => write!(f, "Aborted"),
        }
    }
}

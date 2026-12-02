use std::any::TypeId;

/// Specifies the data-flow direction of a blackboard port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortDirection {
    /// The node reads data from the blackboard using this key.
    Input,

    /// The node writes data to the blackboard using this key.
    Output,

    /// The node both reads and updates data using this key.
    InOut,
}

/// Describes a single blackboard key and expected value type declared by a node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortInfo {
    /// The blackboard key name associated with this port.
    pub name: &'static str,

    /// The data-flow direction of this port.
    pub direction: PortDirection,

    /// The expected Rust [`TypeId`] of the value stored under this key.
    pub value_type: TypeId,
}

impl PortInfo {
    /// Creates an [`Input`](PortDirection::Input) port expecting a value of type `T`.
    pub fn input<T: 'static>(name: &'static str) -> Self {
        Self {
            name,
            direction: PortDirection::Input,
            value_type: TypeId::of::<T>(),
        }
    }

    /// Creates an [`Output`](PortDirection::Output) port producing a value of type `T`.
    pub fn output<T: 'static>(name: &'static str) -> Self {
        Self {
            name,
            direction: PortDirection::Output,
            value_type: TypeId::of::<T>(),
        }
    }

    /// Creates an [`InOut`](PortDirection::InOut) port reading and writting a value of type `T`.
    pub fn inout<T: 'static>(name: &'static str) -> Self {
        Self {
            name,
            direction: PortDirection::InOut,
            value_type: TypeId::of::<T>(),
        }
    }
}

/// A collection of [`PortInfo`] declarations exposed by a node.
pub type PortList = Vec<PortInfo>;

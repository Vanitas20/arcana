use bumpalo::Bump;

use crate::core::{PortList, Task, TaskLogic};

/// Defines the shared metadata, port declarations, and validation rules for a behavior tree node.
pub trait Behavior {
    /// Returns the static type identifier of this node (for example, `"Sequence"` or `"Timeout"`).
    fn type_name(&self) -> &'static str;

    /// Returns the list of blackboard ports read or written by this node.
    fn provided_ports(&self) -> PortList {
        Vec::new()
    }

    /// Validates node-specific configuraion parameters.
    ///
    /// # Errors
    ///
    /// Returns an error message if the node's internal configuration is invalid.
    fn validate_self(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Defines task allocation for leaf nodes that have no children.
pub trait LeafBehavior: Behavior {
    /// Allocates a new [`TaskLogic`] instance for this leaf node inside `arena`.
    #[allow(clippy::mut_from_ref)]
    fn create_logic<'a>(&self, arena: &'a Bump)
    -> &'a mut (dyn TaskLogic + 'a);
}

/// Defines task allocation for decorator nodes that wrap a single child task.
pub trait DecoratorBehavior: Behavior {
    /// Allocates a new [`TaskLogic`] instance wrapping `child` inside `arena`.
    #[allow(clippy::mut_from_ref)]
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        child: &'a mut Task<'a>,
    ) -> &'a mut (dyn TaskLogic + 'a);
}

/// Defines task allocation for composite nodes that manage multiple child task.
pub trait CompositeBehavior: Behavior {
    /// Allocates a new [`TaskLogic`] instance managing `children` inside `arena`.
    #[allow(clippy::mut_from_ref)]
    fn create_logic<'a>(
        &self,
        arena: &'a Bump,
        children: &'a mut [Task<'a>],
    ) -> &'a mut (dyn TaskLogic + 'a);
}

/// Represents a named node within a behavior tree hierarchy.
pub struct Node {
    name: &'static str,
    kind: NodeKind,
}

/// Categorizes a [`Node`] by its structural arity and behavior implementation.
pub enum NodeKind {
    /// A terminal node with no children (such as an action or condition).
    Leaf(Box<dyn LeafBehavior>),

    /// A node that wrap and modifies the execution of a single child node.
    Decorator {
        /// The decorator's behavior implementation.
        behavior: Box<dyn DecoratorBehavior>,

        /// The wrapped child node.
        child: Box<Node>,
    },

    /// A control-flow node that coordinates multiple child nodes.
    Composite {
        /// The composite's behavior implementation.
        behavior: Box<dyn CompositeBehavior>,

        /// The ordered list of child nodes.
        children: Vec<Node>,
    },
}

impl Node {
    /// Returns the instance name of this node.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Returns `true` if this node is a [`NodeKind::Leaf`].
    pub fn is_leaf(&self) -> bool {
        matches!(self.kind, NodeKind::Leaf(_))
    }

    /// Returns `true` if this node is a [`NodeKind::Decorator`].
    pub fn is_decorator(&self) -> bool {
        matches!(self.kind, NodeKind::Decorator { .. })
    }

    /// Returns `true` if this node is a [`NodeKind::Composite`].
    pub fn is_composite(&self) -> bool {
        matches!(self.kind, NodeKind::Composite { .. })
    }

    /// Returns the type_name reported by the enderlying behavior.
    pub fn type_name(&self) -> &'static str {
        match &self.kind {
            NodeKind::Leaf(b) => b.type_name(),
            NodeKind::Decorator { behavior, .. } => behavior.type_name(),
            NodeKind::Composite { behavior, .. } => behavior.type_name(),
        }
    }

    /// Returns the blackboard ports declared by the enderlying behavior.
    pub fn provided_ports(&self) -> PortList {
        match &self.kind {
            NodeKind::Leaf(b) => b.provided_ports(),
            NodeKind::Decorator { behavior, .. } => behavior.provided_ports(),
            NodeKind::Composite { behavior, .. } => behavior.provided_ports(),
        }
    }

    /// Validates the entire node hierarchy starting from the root.
    ///
    /// # Errors
    ///
    /// Returns an error message if any composite node is empty or a node parameter is invalid.
    pub fn validate(&self) -> Result<(), String> {
        match &self.kind {
            NodeKind::Leaf(b) => b.validate_self(),
            NodeKind::Decorator { behavior, child } => {
                behavior.validate_self()?;
                child.validate()
            }
            NodeKind::Composite { behavior, children } => {
                if children.is_empty() {
                    return Err(format!(
                        "Composite '{}' cannot be empty",
                        self.name
                    ));
                }
                behavior.validate_self()?;
                for child in children {
                    child.validate()?;
                }
                Ok(())
            }
        }
    }

    /// Creates a new leaf [`Node`] from the given `name` and [`LeafBehavior`].
    pub fn leaf(
        name: &'static str,
        behavior: impl LeafBehavior + 'static,
    ) -> Self {
        Self {
            name,
            kind: NodeKind::Leaf(Box::new(behavior)),
        }
    }

    /// Creates a new decorator [`Node`] wrapping `child` with the given [`DecoratorBehavior`].
    pub fn decorator(
        name: &'static str,
        behavior: impl DecoratorBehavior + 'static,
        child: Node,
    ) -> Self {
        Self {
            name,
            kind: NodeKind::Decorator {
                behavior: Box::new(behavior),
                child:    Box::new(child),
            },
        }
    }

    /// Creates a new composite [`Node`] managing `children` with the given [`CompositeBehavior`].
    pub fn composite(
        name: &'static str,
        behavior: impl CompositeBehavior + 'static,
        children: Vec<Node>,
    ) -> Self {
        Self {
            name,
            kind: NodeKind::Composite {
                behavior: Box::new(behavior),
                children,
            },
        }
    }

    /// Recursively instantiates a [`Task`] tree for this node inside `arena`.
    pub fn create_task<'a>(&'a self, arena: &'a Bump) -> Task<'a> {
        let logic: &'a mut dyn TaskLogic = match &self.kind {
            NodeKind::Leaf(b) => b.create_logic(arena),
            NodeKind::Decorator { behavior, child } => {
                let child_task = arena.alloc(child.create_task(arena));
                behavior.create_logic(arena, child_task)
            }
            NodeKind::Composite { behavior, children } => {
                let child_tasks = arena.alloc_slice_fill_iter(
                    children.iter().map(|c| c.create_task(arena)),
                );
                behavior.create_logic(arena, child_tasks)
            }
        };
        Task::new(self, logic)
    }
}

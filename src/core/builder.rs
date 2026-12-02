use crate::{
    core::{Node, Tree},
    nodes::{
        Action, ActionFn, ActiveSelector, Condition, ConditionFn, Cooldown,
        Filter, Inverter, Monitor, Parallel, ParallelPolicy, ReactiveSequence,
        Repeat, Selector, Sequence, SubTree, Timeout, UtilityFn,
        UtilitySelector, WithUtility,
    },
};

enum FrameKind {
    Sequence,
    ReactiveSequence,
    Selector,
    ActiveSelector,
    UtilitySelector,
    Parallel {
        success: ParallelPolicy,
        failure: ParallelPolicy,
    },
    Filter {
        conditions: Vec<Node>,
        actions:    Vec<Node>,
    },
    Monitor {
        conditions: Vec<Node>,
        action:     Option<Node>,
    },
    SubTree,
    WithUtility {
        scorer: UtilityFn,
    },
    Inverter,
    Timeout {
        duration: f32,
    },
    Repeat {
        limit: usize,
    },
    Cooldown {
        seconds:     f32,
        seconds_key: Option<&'static str>,
    },
}

struct BuilderFrame {
    name:     &'static str,
    kind:     FrameKind,
    children: Vec<Node>,
}

impl BuilderFrame {
    fn new(name: &'static str, kind: FrameKind) -> Self {
        Self {
            name,
            kind,
            children: Vec::new(),
        }
    }

    fn attach(&mut self, child: Node) -> Result<(), String> {
        match &mut self.kind {
            FrameKind::SubTree
            | FrameKind::Inverter
            | FrameKind::Timeout { .. }
            | FrameKind::WithUtility { .. }
            | FrameKind::Repeat { .. }
            | FrameKind::Cooldown { .. } => {
                if !self.children.is_empty() {
                    return Err(format!(
                        "Decorator '{}' can only have one child",
                        self.name
                    ));
                }
                self.children.push(child);
                Ok(())
            }
            FrameKind::Filter {
                conditions,
                actions,
            } => {
                if child.type_name() == "Action" {
                    actions.push(child);
                } else {
                    conditions.push(child);
                }
                Ok(())
            }
            FrameKind::Monitor { conditions, action } => {
                if child.type_name() == "Action" {
                    if action.is_some() {
                        return Err(format!(
                            "Monitor '{}' can only have a single action",
                            self.name
                        ));
                    }
                    *action = Some(child);
                } else {
                    conditions.push(child);
                }
                Ok(())
            }
            _ => {
                self.children.push(child);
                Ok(())
            }
        }
    }

    fn finish(mut self) -> Result<Node, String> {
        let name = self.name;
        match self.kind {
            FrameKind::Sequence => {
                Ok(Node::composite(name, Sequence, self.children))
            }
            FrameKind::ReactiveSequence => {
                Ok(Node::composite(name, ReactiveSequence, self.children))
            }
            FrameKind::Selector => {
                Ok(Node::composite(name, Selector, self.children))
            }
            FrameKind::ActiveSelector => {
                Ok(Node::composite(name, ActiveSelector, self.children))
            }
            FrameKind::UtilitySelector => {
                Ok(Node::composite(name, UtilitySelector, self.children))
            }
            FrameKind::Parallel { success, failure } => Ok(Node::composite(
                name,
                Parallel::new(success, failure),
                self.children,
            )),
            FrameKind::Filter {
                mut conditions,
                actions,
            } => {
                let cond_count = conditions.len();
                let act_count = actions.len();
                conditions.extend(actions);
                Ok(Node::composite(
                    name,
                    Filter::new(cond_count, act_count),
                    conditions,
                ))
            }
            FrameKind::Monitor {
                mut conditions,
                action,
            } => {
                let action = action.ok_or_else(|| {
                    format!("Monitor '{}' must have exactly one action", name)
                })?;
                let cond_count = conditions.len();
                conditions.push(action);
                Ok(Node::composite(name, Monitor::new(cond_count), conditions))
            }
            FrameKind::SubTree => {
                let child = self.children.pop().ok_or_else(|| {
                    format!("Decorator '{}' requires a child", name)
                })?;
                Ok(Node::decorator(name, SubTree, child))
            }
            FrameKind::WithUtility { scorer } => {
                let child = self.children.pop().ok_or_else(|| {
                    format!("Decorator '{}' requires a child", name)
                })?;
                Ok(Node::decorator(name, WithUtility::new(scorer), child))
            }
            FrameKind::Inverter => {
                let child = self.children.pop().ok_or_else(|| {
                    format!("Decorator '{}' requires a child", name)
                })?;
                Ok(Node::decorator(name, Inverter, child))
            }
            FrameKind::Timeout { duration } => {
                let child = self.children.pop().ok_or_else(|| {
                    format!("Decorator '{}' requires a child", name)
                })?;
                Ok(Node::decorator(name, Timeout::new(duration), child))
            }
            FrameKind::Repeat { limit } => {
                let child = self.children.pop().ok_or_else(|| {
                    format!("Decorator '{}' requires a child", name)
                })?;
                Ok(Node::decorator(name, Repeat::new(limit), child))
            }
            FrameKind::Cooldown {
                seconds,
                seconds_key,
            } => {
                let child = self.children.pop().ok_or_else(|| {
                    format!("Decorator '{}' requires a child", name)
                })?;
                let behavior = match seconds_key {
                    Some(key) => Cooldown::with_key(seconds, key),
                    None => Cooldown::new(seconds),
                };
                Ok(Node::decorator(name, behavior, child))
            }
        }
    }
}

/// Fluent builder for constructing and validating an immutable [`Tree`].
///
/// Composite and decorator nodes open a new scope that must be closed with [`TreeBuilder::end`].
///
/// # Examples
///
/// ```rust
/// use arcana::core::{Blackboard, Status, TickContext, TreeBuilder};
/// use bumpalo::Bump;
///
/// let tree = TreeBuilder::new()
///     .utility_selector("combat_ai")
///         .with_utility("heal_priority", |ctx| {
///             if ctx.get_input::<i64>("hp").unwrap_or(100) < 30 { 0.95 } else { 0.1 }
///         })
///             .action("use_medkit", |ctx| {
///                 let _ = ctx.set_input("hp", 100_i64);
///                 Status::Success
///             })
///        .end()
///         .action_with_utility("patrol", |_| Status::Success, |_| 0.5)
///     .end()
///     .build()
///     .expect("valid behavior tree");
///
/// let mut bb = Blackboard::new();
/// bb.set("hp", 20_i64).unwrap();
///
/// let arena = Bump::new();
/// let mut instance = tree.instantiate(&arena);
/// let mut ctx = TickContext::new(&mut bb, 0.016, 0.0);
///
/// assert_eq!(instance.tick(&mut ctx), Status::Success);
/// assert_eq!(bb.get_exact::<i64>("hp").unwrap(), 100);
/// ```
#[derive(Default)]
pub struct TreeBuilder {
    stack: Vec<BuilderFrame>,
    root:  Option<Node>,
    error: Option<String>,
}

impl TreeBuilder {
    /// Creates an empty [`TreeBuilder`].
    pub fn new() -> Self {
        Self::default()
    }

    // --- Leaves ---

    /// Adds an [`Action`] leaf node to the current parent.
    pub fn action(mut self, name: &'static str, act_fn: ActionFn) -> Self {
        self.attach_leaf(Node::leaf(name, Action::new(act_fn)));
        self
    }

    /// Adds an [`Action`] leaf node with [`UtilityFn`] to the current parent.
    /// Can be used effectively in combination with [`UtilitySelector`]
    /// or any other utility-based nodes.
    pub fn action_with_utility(
        mut self,
        name: &'static str,
        act_fn: ActionFn,
        utility_fn: UtilityFn,
    ) -> Self {
        self.attach_leaf(Node::leaf(
            name,
            Action::with_utility(act_fn, utility_fn),
        ));
        self
    }

    /// Adds a [`Condition`] leaf node to the current parent.
    pub fn condition(
        mut self,
        name: &'static str,
        cond_fn: ConditionFn,
    ) -> Self {
        self.attach_leaf(Node::leaf(name, Condition::new(cond_fn)));
        self
    }

    // --- Composites ---

    /// Adds a [`Sequence`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn sequence(self, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::Sequence)
    }

    /// Adds a [`ReactiveSequence`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn reactive_sequence(self, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::ReactiveSequence)
    }

    /// Adds a [`Selector`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn selector(self, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::Selector)
    }

    /// Adds an [`ActiveSelector`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn active_selector(self, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::ActiveSelector)
    }

    /// Adds an [`UtilitySelector`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn utility_selector(self, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::UtilitySelector)
    }

    /// Adds a [`Parallel`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn parallel(
        self,
        name: &'static str,
        success: ParallelPolicy,
        failure: ParallelPolicy,
    ) -> Self {
        self.push_frame(name, FrameKind::Parallel { success, failure })
    }

    /// Adds a [`Filter`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn filter(self, name: &'static str) -> Self {
        self.push_frame(
            name,
            FrameKind::Filter {
                conditions: Vec::new(),
                actions:    Vec::new(),
            },
        )
    }

    /// Adds a [`Monitor`] composite node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn monitor(self, name: &'static str) -> Self {
        self.push_frame(
            name,
            FrameKind::Monitor {
                conditions: Vec::new(),
                action:     None,
            },
        )
    }

    // --- Decorators ---

    /// Adds an [`SubTree`] decorator node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn subtree(self, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::SubTree)
    }

    /// Adds an [`WithUtility`] decorator node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn with_utility(self, name: &'static str, scorer: UtilityFn) -> Self {
        self.push_frame(name, FrameKind::WithUtility { scorer })
    }

    /// Adds an [`Inverter`] decorator node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn inverter(self, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::Inverter)
    }

    /// Adds an [`Timeout`] decorator node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn timeout(self, name: &'static str, duration: f32) -> Self {
        self.push_frame(name, FrameKind::Timeout { duration })
    }

    /// Adds a [`Repeat`] decorator node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn repeat(self, limit: usize, name: &'static str) -> Self {
        self.push_frame(name, FrameKind::Repeat { limit })
    }

    /// Adds a [`Cooldown`] decorator node to the current parent.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn cooldown(self, seconds: f32, name: &'static str) -> Self {
        self.push_frame(
            name,
            FrameKind::Cooldown {
                seconds,
                seconds_key: None,
            },
        )
    }

    /// Adds a [`Cooldown`] decorator node whose duration can be overridden by a blackboard key.
    ///
    /// Must be closed with a matching [`TreeBuilder::end`] call.
    pub fn cooldown_from_key(
        self,
        default_seconds: f32,
        key: &'static str,
        name: &'static str,
    ) -> Self {
        self.push_frame(
            name,
            FrameKind::Cooldown {
                seconds:     default_seconds,
                seconds_key: Some(key),
            },
        )
    }

    // --- end/build and helpers ---

    /// Closes the current composite or decorator node.
    pub fn end(mut self) -> Self {
        if self.error.is_some() {
            return self;
        }

        let Some(frame) = self.stack.pop() else {
            self.error =
                Some("TreeBuilder: end() called without an open node".into());
            return self;
        };

        match frame.finish() {
            Ok(node) => self.attach_leaf(node),
            Err(err) => self.error = Some(err),
        }
        self
    }

    /// Consumes the builder and constructs a validated [`Tree`].
    ///
    /// # Errors
    ///
    /// Returns an error if [`TreeBuilder::end`] calls are mismatched, the builder is empty,
    /// or tree validation fails.
    pub fn build(self) -> Result<Tree, String> {
        if let Some(err) = self.error {
            return Err(err);
        }
        if !self.stack.is_empty() {
            return Err("TreeBuilder: mismatched .end() calls".into());
        }
        let root = self.root.ok_or_else(|| {
            "TreeBuilder: cannot build an empty tree".to_string()
        })?;

        Tree::new(root)
    }

    fn push_frame(mut self, name: &'static str, kind: FrameKind) -> Self {
        if self.error.is_none() {
            self.stack.push(BuilderFrame::new(name, kind));
        }
        self
    }

    fn attach_leaf(&mut self, node: Node) {
        if self.error.is_some() {
            return;
        }

        if let Some(top) = self.stack.last_mut() {
            if let Err(err) = top.attach(node) {
                self.error = Some(err);
            }
        } else if self.root.is_none() {
            self.root = Some(node);
        } else {
            self.error =
                Some("TreeBuilder: root node is already closed".into());
        }
    }
}

use arcana::{
    core::{Blackboard, Status, TickContext},
    nodes::Action,
};

use crate::tick_leaf;

#[test]
fn action_returns_status_from_callback() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);

    assert_eq!(
        tick_leaf(Action::new(|_| Status::Success), &mut ctx),
        Status::Success
    );
    assert_eq!(
        tick_leaf(Action::new(|_| Status::Failure), &mut ctx),
        Status::Failure
    );
    assert_eq!(
        tick_leaf(Action::new(|_| Status::Running), &mut ctx),
        Status::Running
    );
}

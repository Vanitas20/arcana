use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, Inverter},
};
use bumpalo::Bump;

use crate::{get_calls, inc_calls};

#[test]
fn inverter_flips_terminal_statuses() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let inv_success = Node::decorator(
        "inv_success",
        Inverter,
        Node::leaf("child", Action::new(|_| Status::Success)),
    );
    assert_eq!(inv_success.create_task(&arena).tick(&mut ctx), Status::Failure);

    let inv_failure = Node::decorator(
        "inv_failure",
        Inverter,
        Node::leaf("child", Action::new(|_| Status::Failure)),
    );
    assert_eq!(inv_failure.create_task(&arena).tick(&mut ctx), Status::Success);
}

#[test]
fn inverter_propagates_running_and_inverts_upon_completion() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let inv = Node::decorator(
        "inv",
        Inverter,
        Node::leaf(
            "child",
            Action::new(|ctx| {
                if inc_calls(ctx) == 1 {
                    Status::Running
                } else {
                    Status::Success
                }
            }),
        ),
    );

    let mut task = inv.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn inverter_aborts_running_child() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let inv = Node::decorator(
        "inv",
        Inverter,
        Node::leaf("child", Action::new(|_| Status::Running)),
    );

    let mut task = inv.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
}

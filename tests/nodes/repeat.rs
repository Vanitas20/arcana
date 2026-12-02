use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, Repeat},
};
use bumpalo::Bump;

use crate::{get_calls, inc_calls};

#[test]
fn repeat_succeeds_after_reaching_limit() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rep = Node::decorator(
        "rep",
        Repeat::new(3),
        Node::leaf(
            "child",
            Action::new(|ctx| {
                inc_calls(ctx);
                Status::Success
            }),
        ),
    );

    let mut task = rep.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 3);
}

#[test]
fn repeat_fails_immediately_on_child_failure() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rep = Node::decorator(
        "rep",
        Repeat::new(3),
        Node::leaf(
            "child",
            Action::new(|ctx| {
                inc_calls(ctx);
                Status::Failure
            }),
        ),
    );

    let mut task = rep.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_calls(&ctx), 1);
}

#[test]
fn repeat_stays_running_across_ticks_and_can_abort() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rep = Node::decorator(
        "rep",
        Repeat::new(10),
        Node::leaf(
            "child",
            Action::new(|ctx| {
                inc_calls(ctx);
                Status::Running
            }),
        ),
    );

    let mut task = rep.create_task(&arena);
    for expected_calls in 1..=4 {
        assert_eq!(task.tick(&mut ctx), Status::Running);
        assert_eq!(get_calls(&ctx), expected_calls);
    }

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
    assert_eq!(get_calls(&ctx), 4);
}

#[test]
fn repeat_rejects_zero_limit_on_validation() {
    let rep = Node::decorator(
        "rep",
        Repeat::new(0),
        Node::leaf("child", Action::new(|_| Status::Success)),
    );
    assert!(rep.validate().is_err());
}

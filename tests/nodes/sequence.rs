use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, Sequence},
};
use bumpalo::Bump;

use crate::{get_calls, get_key, inc_calls, inc_key};

#[test]
fn sequence_succeeds_if_all_children_succeed() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let seq = Node::composite(
        "seq",
        Sequence,
        vec![
            Node::leaf(
                "child1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "child2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = seq.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn sequence_fails_immediately_when_child_fails() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let seq = Node::composite(
        "seq",
        Sequence,
        vec![
            Node::leaf("child1", Action::new(|_| Status::Failure)),
            Node::leaf(
                "child2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = seq.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_calls(&ctx), 0);
}

#[test]
fn sequence_resumes_from_running_child_on_subsequent_ticks() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let seq = Node::composite(
        "seq",
        Sequence,
        vec![
            Node::leaf(
                "child1",
                Action::new(|ctx| {
                    let _ = inc_key(ctx, "c1");
                    Status::Success
                }),
            ),
            Node::leaf(
                "child2",
                Action::new(|ctx| {
                    let count = inc_key(ctx, "c2");
                    if count < 3 {
                        Status::Running
                    } else {
                        Status::Success
                    }
                }),
            ),
        ],
    );

    let mut task = seq.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 2);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 3);
}

#[test]
fn sequence_aborts_running_child() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let seq = Node::composite(
        "seq",
        Sequence,
        vec![
            Node::leaf("child1", Action::new(|_| Status::Success)),
            Node::leaf("child2", Action::new(|_| Status::Running)),
        ],
    );

    let mut task = seq.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
}

#[test]
fn sequence_rejects_empty_children_on_validation() {
    let seq = Node::composite("seq", Sequence, Vec::new());
    assert!(seq.validate().is_err());
}

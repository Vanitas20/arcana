use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, Condition, ReactiveSequence},
};
use bumpalo::Bump;

use crate::{get_calls, get_key, inc_calls, inc_key};

#[test]
fn reactive_sequence_succeeds_when_all_children_succeed() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rseq = Node::composite(
        "rseq",
        ReactiveSequence,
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

    let mut task = rseq.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn reactive_sequence_fails_immediately_when_first_child_fails() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rseq = Node::composite(
        "rseq",
        ReactiveSequence,
        vec![
            Node::leaf(
                "child1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Failure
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

    let mut task = rseq.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_calls(&ctx), 1);
}

#[test]
fn reactive_sequence_reevaluates_preceding_children_while_later_child_runs() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rseq = Node::composite(
        "rseq",
        ReactiveSequence,
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| {
                    let _ = inc_key(ctx, "c1");
                    true
                }),
            ),
            Node::leaf(
                "child",
                Action::new(|ctx| {
                    let count = inc_key(ctx, "c2");
                    if count < 2 {
                        Status::Running
                    } else {
                        Status::Success
                    }
                }),
            ),
        ],
    );

    let mut task = rseq.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 2);
    assert_eq!(get_key(&ctx, "c2"), 2);
}

#[test]
fn reactive_sequence_aborts_running_child_when_preceding_condition_fails() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rseq = Node::composite(
        "rseq",
        ReactiveSequence,
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| {
                    let count = inc_key(ctx, "c1");
                    count < 2
                }),
            ),
            Node::leaf(
                "child",
                Action::new(|ctx| {
                    let _ = inc_key(ctx, "c2");
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = rseq.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);

    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "c1"), 2);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn reactive_sequence_aborts_running_child_on_direct_abort() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let rseq = Node::composite(
        "rseq",
        ReactiveSequence,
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
                    let _ = inc_key(ctx, "c2");
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = rseq.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn reactive_sequence_rejects_empty_children_on_validation() {
    let rseq = Node::composite("rseq", ReactiveSequence, Vec::new());
    assert!(rseq.validate().is_err());
}

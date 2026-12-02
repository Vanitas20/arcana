use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, Selector},
};
use bumpalo::Bump;

use crate::helpers::{get_key, inc_key};

#[test]
fn selector_succeeds_on_first_child_without_running_remaining() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        Selector,
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_key(ctx, "c1");
                    Status::Success
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 0);
}

#[test]
fn selector_falls_back_to_next_child_on_failure() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        Selector,
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_key(ctx, "c1");
                    Status::Failure
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn selector_fails_when_all_children_fail() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        Selector,
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_key(ctx, "c1");
                    Status::Failure
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn selector_resumes_from_running_child_across_ticks() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        Selector,
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_key(ctx, "c1");
                    Status::Failure
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    if inc_key(ctx, "c2") < 3 {
                        Status::Running
                    } else {
                        Status::Success
                    }
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);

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
fn selector_aborts_running_child() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        Selector,
        vec![
            Node::leaf("act1", Action::new(|_| Status::Failure)),
            Node::leaf("act2", Action::new(|_| Status::Running)),
        ],
    );

    let mut task = sel.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
}

#[test]
fn selector_rejects_empty_children_on_validation() {
    let sel = Node::composite("sel", Selector, Vec::new());
    assert!(sel.validate().is_err());
}

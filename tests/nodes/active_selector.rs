use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, ActiveSelector},
};
use bumpalo::Bump;

use crate::helpers::{get_key, inc_key};

#[test]
fn active_selector_succeeds_on_first_child_without_running_remaining() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![
            Node::leaf(
                "first",
                Action::new(|ctx| {
                    inc_key(ctx, "c1");
                    Status::Success
                }),
            ),
            Node::leaf(
                "second",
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
fn active_selector_falls_back_to_second_child_on_first_failure() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![
            Node::leaf(
                "first",
                Action::new(|ctx| {
                    inc_key(ctx, "c1");
                    Status::Failure
                }),
            ),
            Node::leaf(
                "second",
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
fn active_selector_keeps_running_first_child_until_it_succeeds() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![
            Node::leaf(
                "first",
                Action::new(|ctx| {
                    if inc_key(ctx, "c1") == 2 {
                        Status::Success
                    } else {
                        Status::Running
                    }
                }),
            ),
            Node::leaf(
                "second",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 0);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 2);
    assert_eq!(get_key(&ctx, "c2"), 0);
}

#[test]
fn active_selector_falls_back_when_running_first_child_fails_on_next_tick() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![
            Node::leaf(
                "first",
                Action::new(|ctx| {
                    if inc_key(ctx, "c1") == 2 {
                        Status::Failure
                    } else {
                        Status::Running
                    }
                }),
            ),
            Node::leaf(
                "second",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 0);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 2);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn active_selector_preempts_lower_priority_running_child_when_higher_priority_activates()
 {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![
            Node::leaf(
                "high_priority",
                Action::new(|ctx| {
                    if inc_key(ctx, "c1") == 1 {
                        Status::Failure
                    } else {
                        Status::Success
                    }
                }),
            ),
            Node::leaf(
                "low_priority",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 2);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn active_selector_aborts_and_restarts_from_first_child() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![
            Node::leaf(
                "first",
                Action::new(|ctx| {
                    if inc_key(ctx, "c1") == 2 {
                        Status::Failure
                    } else {
                        Status::Running
                    }
                }),
            ),
            Node::leaf(
                "second",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Success
                }),
            ),
            Node::leaf(
                "third",
                Action::new(|ctx| {
                    inc_key(ctx, "c3");
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 0);
    assert_eq!(get_key(&ctx, "c3"), 0);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 2);
    assert_eq!(get_key(&ctx, "c2"), 1);
    assert_eq!(get_key(&ctx, "c3"), 0);
}

#[test]
fn active_selector_fails_when_all_children_fail() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![
            Node::leaf(
                "first",
                Action::new(|ctx| {
                    inc_key(ctx, "c1");
                    Status::Failure
                }),
            ),
            Node::leaf(
                "second",
                Action::new(|ctx| {
                    inc_key(ctx, "c2");
                    Status::Failure
                }),
            ),
            Node::leaf(
                "third",
                Action::new(|ctx| {
                    inc_key(ctx, "c3");
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = sel.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);
    assert_eq!(get_key(&ctx, "c3"), 1);
}

#[test]
fn active_selector_keeps_running_across_multiple_ticks() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sel = Node::composite(
        "sel",
        ActiveSelector,
        vec![Node::leaf(
            "first",
            Action::new(|ctx| {
                inc_key(ctx, "c1");
                Status::Running
            }),
        )],
    );

    let mut task = sel.create_task(&arena);

    for expected in 1..=3 {
        assert_eq!(task.tick(&mut ctx), Status::Running);
        assert_eq!(get_key(&ctx, "c1"), expected);
    }
}

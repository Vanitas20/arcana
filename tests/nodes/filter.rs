use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    debug::RecordingTrace,
    nodes::{Action, Condition, Filter},
};
use bumpalo::Bump;

use crate::helpers::{get_key, inc_key};

#[test]
fn filter_succeeds_when_condition_passes_and_action_succeeds() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let filter = Node::composite(
        "fil",
        Filter::new(1, 1),
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    true
                }),
            ),
            Node::leaf(
                "act",
                Action::new(|ctx| {
                    inc_key(ctx, "act_calls");
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = filter.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn filter_fails_when_condition_passes_and_action_fails() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let filter = Node::composite(
        "fil",
        Filter::new(1, 1),
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    true
                }),
            ),
            Node::leaf(
                "act",
                Action::new(|ctx| {
                    inc_key(ctx, "act_calls");
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = filter.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn filter_does_not_reevaluate_conditions_while_action_is_running() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let filter = Node::composite(
        "fil",
        Filter::new(1, 1),
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    true
                }),
            ),
            Node::leaf(
                "act",
                Action::new(|ctx| {
                    inc_key(ctx, "act_calls");
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = filter.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 2);
}

#[test]
fn filter_fails_without_running_action_when_condition_is_false() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let filter = Node::composite(
        "fil",
        Filter::new(1, 1),
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    false
                }),
            ),
            Node::leaf(
                "act",
                Action::new(|ctx| {
                    inc_key(ctx, "act_calls");
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = filter.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 0);
}

#[test]
fn filter_short_circuits_on_first_false_condition() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let filter = Node::composite(
        "fil",
        Filter::new(2, 1),
        vec![
            Node::leaf(
                "cond1",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    false
                }),
            ),
            Node::leaf(
                "cond2",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    true
                }),
            ),
            Node::leaf(
                "act",
                Action::new(|ctx| {
                    inc_key(ctx, "act_calls");
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = filter.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 0);
}

#[test]
fn filter_aborts_running_action() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let filter = Node::composite(
        "fil",
        Filter::new(1, 1),
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    true
                }),
            ),
            Node::leaf(
                "act",
                Action::new(|ctx| {
                    inc_key(ctx, "act_calls");
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = filter.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn filter_evaluates_conditions_and_actions_in_declaration_order() {
    let mut bb = Blackboard::new();
    let mut trace = RecordingTrace::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    ctx.trace = Some(&mut trace);
    let arena = Bump::new();

    let filter = Node::composite(
        "fil",
        Filter::new(2, 1),
        vec![
            Node::leaf("cond1", Condition::new(|_| true)),
            Node::leaf("cond2", Condition::new(|_| true)),
            Node::leaf("act", Action::new(|_| Status::Success)),
        ],
    );

    let mut task = filter.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);

    let visited: Vec<&str> = trace
        .events()
        .iter()
        .filter(|e| e.node != "fil")
        .map(|e| e.node)
        .collect();
    assert_eq!(visited, vec!["cond1", "cond2", "act"]);
}

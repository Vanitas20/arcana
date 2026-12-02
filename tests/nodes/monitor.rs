use arcana::{
    core::{Blackboard, Node, Status, TickContext, TreeBuilder},
    debug::RecordingTrace,
    nodes::{Action, Condition, Monitor},
};
use bumpalo::Bump;

use crate::helpers::{get_key, inc_key};

#[test]
fn monitor_succeeds_when_condition_passes_and_action_succeeds() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(1),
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

    let mut task = monitor.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn monitor_fails_when_condition_passes_and_action_fails() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(1),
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

    let mut task = monitor.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn monitor_stays_running_when_condition_passes_and_action_runs() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(1),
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

    let mut task = monitor.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn monitor_fails_immediately_when_condition_is_false_on_first_tick() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(1),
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

    let mut task = monitor.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 0);
}

#[test]
fn monitor_aborts_running_action_and_fails_when_condition_becomes_false() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(1),
        vec![
            Node::leaf(
                "cond",
                Condition::new(|ctx| inc_key(ctx, "cond_calls") != 2),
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

    let mut task = monitor.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "cond_calls"), 1);
    assert_eq!(get_key(&ctx, "act_calls"), 1);

    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "cond_calls"), 2);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn monitor_evaluates_all_conditions_before_running_action() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(3),
        vec![
            Node::leaf(
                "cond1",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    true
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
                "cond3",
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

    let mut task = monitor.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "cond_calls"), 3);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

#[test]
fn monitor_builder_rejects_multiple_actions() {
    let res = TreeBuilder::new()
        .monitor("mon")
        .action("act1", |_| Status::Success)
        .action("act2", |_| Status::Success)
        .end()
        .build();

    assert!(res.is_err());
}

#[test]
fn monitor_short_circuits_on_false_condition() {
    let mut bb = Blackboard::new();
    let mut trace = RecordingTrace::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    ctx.trace = Some(&mut trace);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(3),
        vec![
            Node::leaf("cond1", Condition::new(|_| true)),
            Node::leaf("cond2", Condition::new(|_| false)),
            Node::leaf("cond3", Condition::new(|_| true)),
            Node::leaf(
                "act",
                Action::new(|ctx| {
                    inc_key(ctx, "act_calls");
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = monitor.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_key(&ctx, "act_calls"), 0);

    let visited: Vec<&str> = trace
        .events()
        .iter()
        .filter(|e| e.node != "mon")
        .map(|e| e.node)
        .collect();
    assert_eq!(visited, vec!["cond1", "cond2"]);
}

#[test]
fn monitor_aborts_running_child_directly() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let monitor = Node::composite(
        "mon",
        Monitor::new(2),
        vec![
            Node::leaf(
                "cond1",
                Condition::new(|ctx| {
                    inc_key(ctx, "cond_calls");
                    true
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
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = monitor.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "cond_calls"), 2);
    assert_eq!(get_key(&ctx, "act_calls"), 1);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
    assert_eq!(get_key(&ctx, "cond_calls"), 2);
    assert_eq!(get_key(&ctx, "act_calls"), 1);
}

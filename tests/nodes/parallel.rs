use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, Parallel, ParallelPolicy},
};
use bumpalo::Bump;

use crate::helpers::{get_calls, inc_calls, inc_key};

#[test]
fn parallel_succeeds_when_all_required_succeed() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireAll, ParallelPolicy::RequireOne),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn parallel_fails_when_one_fails_under_require_one_failure_policy() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireAll, ParallelPolicy::RequireOne),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "act3",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_calls(&ctx), 3);
}

#[test]
fn parallel_fails_when_all_required_fail() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireOne, ParallelPolicy::RequireAll),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Failure
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn parallel_succeeds_when_one_succeeds_under_require_one_success_policy() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireOne, ParallelPolicy::RequireAll),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Failure
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "act3",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 3);
}

#[test]
fn parallel_rejects_both_require_one_policies_on_validation() {
    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireOne, ParallelPolicy::RequireOne),
        vec![Node::leaf("act1", Action::new(|_| Status::Success))],
    );
    assert!(par.validate().is_err());
}

#[test]
fn parallel_completes_when_threshold_reached_with_running_sibling() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireOne, ParallelPolicy::RequireAll),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn parallel_aborts_all_running_children() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireOne, ParallelPolicy::RequireAll),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Running
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Running
                }),
            ),
            Node::leaf(
                "act3",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_calls(&ctx), 3);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
    assert_eq!(get_calls(&ctx), 3);
}

#[test]
fn parallel_running_child_transitions_to_success_on_second_tick() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireAll, ParallelPolicy::RequireOne),
        vec![Node::leaf(
            "act1",
            Action::new(|ctx| {
                if inc_calls(ctx) == 1 {
                    Status::Running
                } else {
                    Status::Success
                }
            }),
        )],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn parallel_keeps_running_across_ticks_when_all_children_run() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireAll, ParallelPolicy::RequireOne),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Running
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Running
                }),
            ),
            Node::leaf(
                "act3",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Running
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_calls(&ctx), 3);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_calls(&ctx), 6);
}

#[test]
fn parallel_rejects_empty_children_on_validation() {
    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireAll, ParallelPolicy::RequireOne),
        Vec::new(),
    );
    assert!(par.validate().is_err());
}

#[test]
fn parallel_require_all_both_stays_running_on_mixed_outcomes() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireAll, ParallelPolicy::RequireAll),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Failure
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn parallel_completes_when_last_running_child_succeeds_on_second_tick() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let par = Node::composite(
        "par",
        Parallel::new(ParallelPolicy::RequireAll, ParallelPolicy::RequireOne),
        vec![
            Node::leaf(
                "act1",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    Status::Success
                }),
            ),
            Node::leaf(
                "act2",
                Action::new(|ctx| {
                    inc_calls(ctx);
                    if inc_key(ctx, "c2") == 1 {
                        Status::Running
                    } else {
                        Status::Success
                    }
                }),
            ),
        ],
    );

    let mut task = par.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 4);
}

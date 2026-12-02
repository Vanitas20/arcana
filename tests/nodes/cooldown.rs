use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, Cooldown},
};
use bumpalo::Bump;

use crate::{get_calls, inc_calls};

#[test]
fn cooldown_blocks_execution_until_duration_elapses() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 1.0);
    let arena = Bump::new();

    let cd = Node::decorator(
        "cd",
        Cooldown::new(2.0),
        Node::leaf(
            "child",
            Action::new(|ctx| {
                inc_calls(ctx);
                Status::Success
            }),
        ),
    );
    let mut task = cd.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 1);

    ctx.time = 2.5;
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(get_calls(&ctx), 1);

    ctx.time = 3.0;
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 2);
}

#[test]
fn cooldown_starts_timer_only_after_child_finishes() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let cd = Node::decorator(
        "cd",
        Cooldown::new(5.0),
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
    let mut task = cd.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Running);

    ctx.time = 1.0;
    assert_eq!(task.tick(&mut ctx), Status::Success);

    ctx.time = 5.5;
    assert_eq!(task.tick(&mut ctx), Status::Failure);

    ctx.time = 6.0;
    assert_eq!(task.tick(&mut ctx), Status::Success);
}

#[test]
fn cooldown_overrides_duration_from_blackboard_key() {
    let mut bb = Blackboard::new();
    bb.set("custom_cd", 0.5_f32).unwrap();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let cd = Node::decorator(
        "cd",
        Cooldown::with_key(10.0, "custom_cd"),
        Node::leaf("child", Action::new(|_| Status::Success)),
    );
    let mut task = cd.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Success);

    ctx.time = 0.5;
    assert_eq!(task.tick(&mut ctx), Status::Success);
}

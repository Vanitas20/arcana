use arcana::{
    core::{Blackboard, Node, Status, TickContext, TreeBuilder},
    debug::RecordingTrace,
    nodes::{Action, Sequence, SubTree, WithUtility},
};
use bumpalo::Bump;

use crate::helpers::{get_key, inc_key};

#[test]
fn subtree_executes_inner_hierarchy_and_returns_status() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let inner = Node::composite(
        "inner_seq",
        Sequence,
        vec![
            Node::leaf(
                "step1",
                Action::new(|ctx| {
                    inc_key(ctx, "steps");
                    Status::Success
                }),
            ),
            Node::leaf(
                "step2",
                Action::new(|ctx| {
                    inc_key(ctx, "steps");
                    Status::Success
                }),
            ),
        ],
    );

    let root = Node::decorator("combat_subtree", SubTree, inner);
    let mut task = root.create_task(&arena);

    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "steps"), 2);
}

#[test]
fn subtree_shares_blackboard_with_parent_tree() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let outer = Node::composite(
        "root_seq",
        Sequence,
        vec![
            Node::leaf(
                "acquire_target",
                Action::new(|ctx| {
                    let _ = ctx.set_input("target_id", 42_i64);
                    Status::Success
                }),
            ),
            Node::decorator(
                "attack_subtree",
                SubTree,
                Node::leaf(
                    "deal_damage",
                    Action::new(|ctx| {
                        let target =
                            ctx.get_input::<i64>("target_id").unwrap_or(0);
                        let _ = ctx.set_input("damage_dealt", target * 10);
                        Status::Success
                    }),
                ),
            ),
            Node::leaf(
                "verify_damage",
                Action::new(|ctx| {
                    if ctx.get_input::<i64>("damage_dealt") == Some(420) {
                        Status::Success
                    } else {
                        Status::Failure
                    }
                }),
            ),
        ],
    );

    let mut task = outer.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
}

#[test]
fn subtree_keeps_execution_state_isolated_between_instances() {
    let arena = Bump::new();

    let tree = TreeBuilder::new()
        .sequence("root")
        .action("first", |ctx| {
            inc_key(ctx, "first_calls");
            Status::Success
        })
        .action("second", |ctx| {
            if inc_key(ctx, "second_calls") == 1 {
                Status::Running
            } else {
                Status::Success
            }
        })
        .end()
        .build()
        .unwrap();

    let mut inst1 = tree.instantiate(&arena);
    let mut inst2 = tree.instantiate(&arena);

    let mut bb1 = Blackboard::new();
    let mut ctx1 = TickContext::new(&mut bb1, 0.0, 0.0);
    assert_eq!(inst1.tick(&mut ctx1), Status::Running);
    assert_eq!(get_key(&ctx1, "first_calls"), 1);
    assert_eq!(get_key(&ctx1, "second_calls"), 1);

    let mut bb2 = Blackboard::new();
    let mut ctx2 = TickContext::new(&mut bb2, 0.0, 0.0);
    assert_eq!(inst2.tick(&mut ctx2), Status::Running);
    assert_eq!(get_key(&ctx2, "first_calls"), 1);
    assert_eq!(get_key(&ctx2, "second_calls"), 1);
}

#[test]
fn subtree_aborts_running_inner_node() {
    let mut bb = Blackboard::new();
    let mut trace = RecordingTrace::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    ctx.trace = Some(&mut trace);
    let arena = Bump::new();

    let sub = Node::decorator(
        "sub",
        SubTree,
        Node::leaf("inner_act", Action::new(|_| Status::Running)),
    );

    let mut task = sub.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);

    let aborted_inner = trace
        .events()
        .iter()
        .any(|e| e.node == "inner_act" && e.new == Status::Aborted);
    assert!(aborted_inner);
}

#[test]
fn subtree_resets_inner_state_on_reset() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sub = Node::decorator(
        "sub",
        SubTree,
        Node::composite(
            "inner_seq",
            Sequence,
            vec![
                Node::leaf(
                    "first",
                    Action::new(|ctx| {
                        inc_key(ctx, "first_calls");
                        Status::Success
                    }),
                ),
                Node::leaf("second", Action::new(|_| Status::Running)),
            ],
        ),
    );

    let mut task = sub.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "first_calls"), 1);

    task.reset(&mut ctx);

    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(get_key(&ctx, "first_calls"), 2);
}

#[test]
fn subtree_propagates_utility_from_inner_root() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let sub = Node::decorator(
        "sub",
        SubTree,
        Node::decorator(
            "inner_util",
            WithUtility::new(|_| 0.77),
            Node::leaf("act", Action::new(|_| Status::Success)),
        ),
    );

    let task = sub.create_task(&arena);
    assert_eq!(task.calculate_utility(&mut ctx), 0.77);
}

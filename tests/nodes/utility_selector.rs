use arcana::{
    core::{Blackboard, Node, Status, TickContext},
    nodes::{Action, UtilitySelector},
};
use bumpalo::Bump;

use crate::{get_calls, get_key, inc_calls, inc_key};

#[test]
fn utility_selector_picks_child_with_highest_utility() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::composite(
        "uselector",
        UtilitySelector,
        vec![
            Node::leaf(
                "child1",
                Action::with_utility(
                    |ctx| {
                        let _ = inc_calls(ctx);
                        Status::Success
                    },
                    |_| 0.2,
                ),
            ),
            Node::leaf(
                "child2",
                Action::with_utility(
                    |ctx| {
                        let _ = inc_calls(ctx);
                        Status::Success
                    },
                    |_| 0.9,
                ),
            ),
            Node::leaf(
                "child3",
                Action::with_utility(
                    |ctx| {
                        let _ = inc_calls(ctx);
                        Status::Success
                    },
                    |_| 0.5,
                ),
            ),
        ],
    );

    let mut task = util.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_calls(&ctx), 1);
    assert_eq!(task.calculate_utility(&mut ctx), 0.9);
}

#[test]
fn utility_selector_falls_back_to_next_highest_when_best_fails() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::composite(
        "uselector",
        UtilitySelector,
        vec![
            Node::leaf(
                "child1",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c1");
                        Status::Failure
                    },
                    |_| 0.9,
                ),
            ),
            Node::leaf(
                "child2",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c2");
                        Status::Success
                    },
                    |_| 0.3,
                ),
            ),
            Node::leaf(
                "child3",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c3");
                        Status::Success
                    },
                    |_| 0.7,
                ),
            ),
        ],
    );

    let mut task = util.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c3"), 1);
    assert_eq!(get_key(&ctx, "c2"), 0);
}

#[test]
fn utility_selector_fails_when_all_children_fail() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::composite(
        "uselector",
        UtilitySelector,
        vec![
            Node::leaf(
                "child1",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c1");
                        Status::Failure
                    },
                    |_| 0.9,
                ),
            ),
            Node::leaf(
                "child2",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c2");
                        Status::Failure
                    },
                    |_| 0.3,
                ),
            ),
            Node::leaf(
                "child3",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c3");
                        Status::Failure
                    },
                    |_| 0.7,
                ),
            ),
        ],
    );

    let mut task = util.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Failure);
    assert_eq!(task.calculate_utility(&mut ctx), 0.9);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c3"), 1);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn utility_selector_preserves_declaration_order_on_equal_utilities() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::composite(
        "uselector",
        UtilitySelector,
        vec![
            Node::leaf(
                "child1",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c1");
                        Status::Success
                    },
                    |_| 0.5,
                ),
            ),
            Node::leaf(
                "child2",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c2");
                        Status::Success
                    },
                    |_| 0.5,
                ),
            ),
        ],
    );

    let mut task = util.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(task.calculate_utility(&mut ctx), 0.5);
    assert_eq!(get_key(&ctx, "c1"), 1);
    assert_eq!(get_key(&ctx, "c2"), 0);
}

#[test]
fn utility_selector_treats_nan_utility_as_lowest_priority() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::composite(
        "uselector",
        UtilitySelector,
        vec![
            Node::leaf(
                "child1",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c1");
                        Status::Success
                    },
                    |_| f32::NAN,
                ),
            ),
            Node::leaf(
                "child2",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c2");
                        Status::Success
                    },
                    |_| 0.1,
                ),
            ),
        ],
    );

    let mut task = util.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(task.calculate_utility(&mut ctx), 0.1);
    assert_eq!(get_key(&ctx, "c1"), 0);
    assert_eq!(get_key(&ctx, "c2"), 1);
}

#[test]
fn utility_selector_reports_max_child_utility_when_nested() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let inner = Node::composite(
        "inner",
        UtilitySelector,
        vec![
            Node::leaf(
                "act2",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c2");
                        Status::Success
                    },
                    |_| 0.3,
                ),
            ),
            Node::leaf(
                "act3",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c3");
                        Status::Success
                    },
                    |_| 0.75,
                ),
            ),
        ],
    );

    let outter = Node::composite(
        "outter",
        UtilitySelector,
        vec![
            Node::leaf(
                "act1",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c1");
                        Status::Success
                    },
                    |_| 0.5,
                ),
            ),
            inner,
        ],
    );

    let mut task = outter.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(task.calculate_utility(&mut ctx), 0.75);
    assert_eq!(get_key(&ctx, "c1"), 0);
    assert_eq!(get_key(&ctx, "c2"), 0);
    assert_eq!(get_key(&ctx, "c3"), 1);
}

#[test]
fn utility_selector_aborts_running_child() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::composite(
        "uselector",
        UtilitySelector,
        vec![
            Node::leaf(
                "child1",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c1");
                        Status::Running
                    },
                    |_| 0.5,
                ),
            ),
            Node::leaf(
                "child2",
                Action::with_utility(
                    |ctx| {
                        inc_key(ctx, "c2");
                        Status::Running
                    },
                    |_| 0.75,
                ),
            ),
        ],
    );

    let mut task = util.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(task.calculate_utility(&mut ctx), 0.75);
    assert_eq!(get_key(&ctx, "c1"), 0);
    assert_eq!(get_key(&ctx, "c2"), 1);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
}

#[test]
fn utility_selector_rejects_empty_children_on_validation() {
    let node = Node::composite("usel", UtilitySelector, Vec::new());
    assert!(node.validate().is_err())
}

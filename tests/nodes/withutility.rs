use arcana::{
    core::{Blackboard, Node, Status, TickContext, TreeBuilder},
    debug::RecordingTrace,
    nodes::{Action, WithUtility},
};
use bumpalo::Bump;

#[test]
fn with_utility_overrides_child_utility() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::decorator(
        "withutility",
        WithUtility::new(|_| 0.8),
        Node::leaf("child", Action::with_utility(|_| Status::Success, |_| 0.2)),
    );

    let task = util.create_task(&arena);
    assert_eq!(task.calculate_utility(&mut ctx), 0.8);
}

#[test]
fn with_utility_evaluates_dynamically_from_blackboard() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let _ = ctx.set_input("threat_level", 0.85);

    let util = Node::decorator(
        "withutility",
        WithUtility::new(|ctx| ctx.get_input::<f32>("threat_level").unwrap()),
        Node::leaf("child", Action::new(|_| Status::Success)),
    );

    let task = util.create_task(&arena);
    assert_eq!(task.calculate_utility(&mut ctx), 0.85);

    let _ = ctx.set_input("threat_level", 0.15);
    assert_eq!(task.calculate_utility(&mut ctx), 0.15);
}

#[test]
fn with_utility_transparently_propagates_child_status() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util_success = Node::decorator(
        "withutility",
        WithUtility::new(|_| 0.0),
        Node::leaf("child", Action::new(|_| Status::Success)),
    );
    let mut success_task = util_success.create_task(&arena);
    assert_eq!(success_task.tick(&mut ctx), Status::Success);
    assert_eq!(success_task.calculate_utility(&mut ctx), 0.0);

    let util_fails = Node::decorator(
        "withutility",
        WithUtility::new(|_| 0.0),
        Node::leaf("child", Action::new(|_| Status::Failure)),
    );
    let mut fails_task = util_fails.create_task(&arena);
    assert_eq!(fails_task.tick(&mut ctx), Status::Failure);
    assert_eq!(fails_task.calculate_utility(&mut ctx), 0.0);

    let util_running = Node::decorator(
        "withutility",
        WithUtility::new(|_| 0.0),
        Node::leaf("child", Action::new(|_| Status::Running)),
    );
    let mut running_task = util_running.create_task(&arena);
    assert_eq!(running_task.tick(&mut ctx), Status::Running);
    assert_eq!(running_task.calculate_utility(&mut ctx), 0.0);
}

#[test]
fn with_utility_aborts_running_child() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    let arena = Bump::new();

    let util = Node::decorator(
        "withutility",
        WithUtility::new(|_| 0.0),
        Node::leaf("child", Action::new(|_| Status::Running)),
    );

    let mut task = util.create_task(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Running);
    assert_eq!(task.calculate_utility(&mut ctx), 0.0);

    task.abort(&mut ctx);
    assert_eq!(task.status(), Status::Aborted);
    assert_eq!(task.calculate_utility(&mut ctx), 0.0);
}

#[test]
fn with_utility_scores_composite_branch_inside_utility_selector() {
    let mut bb = Blackboard::new();
    let mut trace = RecordingTrace::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);
    ctx.trace = Some(&mut trace);
    let arena = Bump::new();

    let util = TreeBuilder::new()
        .utility_selector("us")
        .with_utility("first_branch_utility", |_| 0.9)
        .sequence("first_branch")
        .action("child", |_| Status::Success)
        .end()
        .end()
        .action_with_utility("second_branch", |_| Status::Failure, |_| 0.4)
        .end()
        .build()
        .unwrap();

    let mut task = util.instantiate(&arena);
    assert_eq!(task.tick(&mut ctx), Status::Success);
    assert_eq!(task.calculate_utility(&mut ctx), 0.9);

    let visited: Vec<&str> = trace
        .events()
        .iter()
        .filter(|e| e.node != "us")
        .map(|e| e.node)
        .rev()
        .collect();
    assert_eq!(visited, vec!["first_branch_utility", "first_branch", "child"]);
}

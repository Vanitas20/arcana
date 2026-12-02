use arcana::{
    core::{Blackboard, Status, TickContext},
    nodes::Condition,
};

use crate::tick_leaf;

#[test]
fn condition_maps_bool_to_status() {
    let mut bb = Blackboard::new();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);

    assert_eq!(tick_leaf(Condition::new(|_| true), &mut ctx), Status::Success);
    assert_eq!(tick_leaf(Condition::new(|_| false), &mut ctx), Status::Failure);
}

#[test]
fn condition_reads_state_from_blackboard() {
    let mut bb = Blackboard::new();
    bb.set("has_ammo", true).unwrap();
    let mut ctx = TickContext::new(&mut bb, 0.0, 0.0);

    let check_ammo = Condition::new(|ctx| {
        ctx.get_input::<bool>("has_ammo").unwrap_or(false)
    });

    assert_eq!(tick_leaf(check_ammo, &mut ctx), Status::Success);
}

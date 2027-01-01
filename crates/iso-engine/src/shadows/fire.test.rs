use iso_engine_core::lighting::MapArea;

use super::*;
use crate::shadows::world::tests::{METRICS, cell, volumes};

const SLOTS: usize = 4;
const FIRE: FireSource = FireSource {
    x: 3.5,
    y: 3.5,
    intensity: 1.0,
};

fn caster(x: i32, y: i32) -> FireCaster {
    FireCaster {
        volume: 0,
        cell: cell(x, y),
    }
}

fn plan(
    shadows: &mut FireShadows,
    casters: &[FireCaster],
    fires: &[FireSource],
    seconds: f32,
) -> (Vec<FirePatch>, Vec<SlotWrite>) {
    shadows.plan(casters, fires, &volumes(), METRICS, seconds)
}

fn shadows() -> FireShadows {
    FireShadows::new(CastFireConfig::DEFAULT, SLOTS)
}

#[test]
fn a_patch_lists_the_cells_with_shadow() {
    let (columns, rows, per) = (3, 2, 4);
    let mut stamp = ShadowStamp {
        area: MapArea {
            min_x: -1,
            min_y: 0,
            max_x: 1,
            max_y: 1,
        },
        pixels_per_tile: per,
        width: columns * per,
        height: rows * per,
        alpha: vec![0; (columns * rows * per * per) as usize],
    };
    let patch = |stamp| FirePatch {
        caster: caster(10, 20),
        slot: 0,
        stamp: Rc::new(stamp),
        opacity: 0.5,
    };
    assert!(patch(stamp.clone()).cells().is_empty());
    stamp.alpha[(2 * columns * per + per + 3) as usize] = 255;
    assert_eq!(patch(stamp).cells(), vec![(cell(10, 20), (per, 0))]);
}

#[test]
fn no_shadow_without_a_fire_in_reach_bright_enough() {
    let mut shadows = shadows();
    let out = FireSource {
        intensity: 0.0,
        ..FIRE
    };
    let none = FireCaster {
        volume: 9,
        ..caster(5, 3)
    };
    for (casters, fires) in [
        (vec![caster(5, 3)], vec![]),
        (vec![], vec![FIRE]),
        (vec![caster(400, 400)], vec![FIRE]),
        (vec![caster(5, 3)], vec![out]),
        (vec![none], vec![FIRE]),
    ] {
        let (patches, writes) = plan(&mut shadows, &casters, &fires, 0.1);
        assert!(patches.is_empty() && writes.is_empty());
    }
}

#[test]
fn a_shadow_is_sent_once_and_eases_in() {
    let mut shadows = shadows();
    let (first, writes) = plan(&mut shadows, &[caster(5, 3)], &[FIRE], 0.0);
    assert_eq!((first.len(), writes.len()), (1, 1));
    assert_eq!((first[0].slot, first[0].opacity), (writes[0].slot, 0.0));
    let mut last = 0.0;
    for _ in 0..4 {
        let (patches, writes) = plan(&mut shadows, &[caster(5, 3)], &[FIRE], 0.3);
        assert!(writes.is_empty());
        assert!(patches[0].opacity >= last);
        last = patches[0].opacity;
    }
    assert!(last > 0.0 && last <= CastFireConfig::DEFAULT.opacity);
}

#[test]
fn the_nearest_casters_take_the_slots() {
    let mut shadows = shadows();
    let casters: Vec<FireCaster> = (0..SLOTS as i32 + 3)
        .map(|n| caster(4 + n % 3, 3 + n / 3))
        .collect();
    let (patches, _) = plan(&mut shadows, &casters, &[FIRE], 0.1);
    let slots: std::collections::HashSet<usize> = patches.iter().map(|patch| patch.slot).collect();
    assert_eq!((patches.len(), slots.len()), (SLOTS, SLOTS));
}

/// A shadow on screen does not need its stamp to be remembered.
#[test]
fn a_shadow_stays_when_the_stamps_are_forgotten() {
    let config = CastFireConfig {
        kept: 0,
        ..CastFireConfig::DEFAULT
    };
    let mut shadows = FireShadows::new(config, SLOTS);
    let casters = [caster(5, 3), caster(3, 5), caster(5, 5)];
    for _ in 0..3 {
        assert_eq!(plan(&mut shadows, &casters, &[FIRE], 0.1).0.len(), 3);
    }
    assert!(shadows.stamps.len() <= 1);
}

#[test]
fn a_shadow_too_big_for_a_slot_is_left_out() {
    let config = CastFireConfig {
        slot_texels: 8,
        ..CastFireConfig::DEFAULT
    };
    let mut shadows = FireShadows::new(config, SLOTS);
    let (patches, writes) = plan(&mut shadows, &[caster(5, 3)], &[FIRE], 0.1);
    assert!(patches.is_empty() && writes.is_empty());
}

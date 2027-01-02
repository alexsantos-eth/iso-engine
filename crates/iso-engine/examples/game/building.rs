//! What the player builds: lamps, with the wood of the trees they fell.

use iso_engine::building::{Placing, PlacingConfig, PlacingPlayer, PlacingStep};
use iso_engine::footprint::{Footprint, FootprintAxis};
use iso_engine::game::{Ghost, Land};
use iso_engine::inventory::{Inventory, ItemAmount};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;

use super::{Forest, HERO, Kind, Plant, WOOD};

/// A lamp takes one cell, and nobody may stand on it.
const LAMP: ((i32, i32), bool) = ((1, 1), false);

/// What a lamp costs.
pub fn price() -> [ItemAmount; 1] {
    [ItemAmount::new(WOOD, 2)]
}

/// What the player has in hand to build, if anything.
#[derive(Default)]
pub struct Builder(Option<Placing<Kind>>);

impl Builder {
    /// One frame: E fells the tree beside the player, B takes a lamp in hand and then puts it up, and Q puts it away.
    pub fn play(&mut self, land: &mut Land<Forest>, hero: &mut Walker, bag: &mut Inventory) {
        if mq::is_key_pressed(mq::KeyCode::E) {
            fell(land, hero, bag);
        }
        if mq::is_key_pressed(mq::KeyCode::Q) {
            self.0 = None;
        }
        let config = PlacingConfig::DEFAULT;
        let (at, has_wood) = (hero.point(), bag.covers(&price()));
        let has_room = |_: &Kind, cell| has_wood && land.room_for(&[cell]).is_some();
        let says_yes = mq::is_key_pressed(mq::KeyCode::B);
        let Some(placing) = &mut self.0 else {
            if says_yes {
                self.take_lamp(land, at, bag);
            }
            return;
        };
        if says_yes {
            placing.confirm(&config, at, |cell| climb(land, hero, cell));
        }
        let player = PlacingPlayer {
            at,
            steers: hero.walk != GridPoint { x: 0.0, y: 0.0 },
            holds: mq::is_key_down(mq::KeyCode::B),
        };
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        match placing.follow(&config, player, elapsed_ms, has_room) {
            PlacingStep::Walks(way) => hero.walk = way,
            PlacingStep::Raises => {
                let (cell, kind) = (placing.cell, placing.plan);
                if land.put(Plant { cell, kind }) {
                    bag.pay(&price());
                }
                // With the button held, one more goes up as the player walks on.
                placing.raised(player.holds);
            }
            PlacingStep::Waits | PlacingStep::Stuck => {}
        }
    }

    /// Takes a lamp in hand, with the player at `at`.
    pub fn take_lamp(&mut self, land: &Land<Forest>, at: GridPoint, bag: &Inventory) {
        let has_wood = bag.covers(&price());
        let has_room = |_: &Kind, cell| has_wood && land.room_for(&[cell]).is_some();
        let config = PlacingConfig::DEFAULT;
        self.0 = Some(Placing::new(&config, Kind::Lamp, LAMP, at, has_room));
    }

    /// The lamp in hand, for the engine to show.
    pub fn ghost(&self) -> Option<Ghost<'_>> {
        self.0.as_ref().map(|placing| Ghost {
            source: Some("/lamp.png"),
            cell: placing.cell,
            footprint: Footprint::new(1, 1, FootprintAxis::X),
            fits: placing.fits,
        })
    }
}

/// The cell of the nearest tree beside the player.
pub fn tree_beside(land: &Land<Forest>, hero: &Walker) -> Option<WorldCoord> {
    let at = iso_engine::actors::column_of(hero.point());
    let far = |cell: WorldCoord| (cell.x - at.x).pow(2) + (cell.y - at.y).pow(2);
    let trees = land
        .entities_around(at, 1)
        .filter(|plant| plant.kind == Kind::Tree && far(plant.cell) <= 2);
    trees.map(|tree| tree.cell).min_by_key(|&cell| far(cell))
}

/// Takes that tree and puts its wood in the bag.
fn fell(land: &mut Land<Forest>, hero: &Walker, bag: &mut Inventory) {
    if let Some(cell) = tree_beside(land, hero) {
        land.take(cell);
        bag.add(WOOD, 2, &super::stacks);
    }
}

/// The blocks up to `cell` from the player, or `None` if they cannot go there.
fn climb(land: &Land<Forest>, hero: &Walker, cell: WorldCoord) -> Option<i32> {
    let (here, there) = (hero.elevation, land.column_at(cell)?.elevation);
    HERO.body
        .can_stand_on(land, cell.x, cell.y, here)
        .then_some((f64::from(there) - here).ceil().max(0.0) as i32)
}

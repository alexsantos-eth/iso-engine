//! What is on the screen over the world: a line of text, the map, the compass and the bag.

use iso_engine::inventory::Inventory;
use iso_engine::macroquad::prelude as mq;
use iso_engine::minimap::{Bearing, CompassStyle, Minimap, MinimapStyle};
use iso_engine::prelude::*;

const MAP_WIDTH: f32 = 170.0;
const SLOT: f32 = 46.0;

/// A line of text over a dark band.
pub fn line(text: &str) {
    let band = mq::Color::new(0.0, 0.0, 0.0, 0.45);
    mq::draw_rectangle(0.0, 0.0, mq::screen_width(), 44.0, band);
    mq::draw_text(text, 16.0, 30.0, 28.0, mq::WHITE);
}

/// The world around the player with its lamps, and the way home under it.
pub fn map(map: &Minimap, home: Option<Bearing>) {
    let middle = (
        mq::screen_width() - MAP_WIDTH / 2.0 - 16.0,
        MAP_WIDTH / 2.0 + 60.0,
    );
    MinimapStyle::DEFAULT.draw(map, middle, MAP_WIDTH, |()| mq::ORANGE);
    let under = (middle.0, middle.1 + MAP_WIDTH / 2.0 + 40.0);
    CompassStyle::DEFAULT.draw(under, 56.0, home);
}

/// The colours of the ground on the map.
pub fn colour(column: &TerrainColumn<BasicMaterial>) -> [u8; 3] {
    match column.surface {
        BasicMaterial::Water => [62, 118, 196],
        BasicMaterial::Shore => [222, 204, 146],
        BasicMaterial::Cover => [104, 158, 72],
        _ => [150, 118, 84],
    }
}

/// The slots at the bottom of the screen.
pub fn bag(bag: &Inventory) {
    let left = (mq::screen_width() - bag.capacity() as f32 * SLOT) / 2.0;
    let top = mq::screen_height() - SLOT - 14.0;
    for (index, slot) in bag.slots().iter().enumerate() {
        let x = left + index as f32 * SLOT;
        let side = SLOT - 6.0;
        mq::draw_rectangle(x, top, side, side, mq::Color::new(0.0, 0.0, 0.0, 0.45));
        mq::draw_rectangle_lines(x, top, side, side, 2.0, mq::Color::new(1.0, 1.0, 1.0, 0.35));
        let Some(stack) = slot else { continue };
        let (middle, cap) = (x + side / 2.0, mq::Color::from_hex(0xd8_4a_3c));
        if stack.item == super::WOOD {
            mq::draw_rectangle(middle - 13.0, top + 10.0, 26.0, 9.0, mq::BROWN);
            mq::draw_circle(middle - 13.0, top + 14.5, 4.5, mq::BEIGE);
        } else {
            mq::draw_rectangle(middle - 4.0, top + 17.0, 8.0, 12.0, mq::BEIGE);
            mq::draw_poly(middle, top + 15.0, 20, 10.0, 0.0, cap);
        }
        mq::draw_text(
            stack.count.to_string(),
            x + side - 13.0,
            top + side - 4.0,
            20.0,
            mq::WHITE,
        );
    }
}

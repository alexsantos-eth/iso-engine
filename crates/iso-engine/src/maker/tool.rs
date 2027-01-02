use iso_engine_core::maker::{
    MakerChoices, MakerCommand, MakerConfig, MakerEditor, MakerPointer, Painted,
};
use iso_engine_core::projection::ScreenPoint;
use macroquad::prelude::{MouseButton, is_mouse_button_down, mouse_position};

use super::{Blueprints, MakerStyle};
use crate::game::{Engine, draw_cell_edge};
use crate::input::{Action, Bindings};

/// An editor for the world of an engine, moved with the mouse, a finger and the keyboard.
pub struct Maker<W: Blueprints<Entity: Clone>> {
    /// What is in hand and what can be taken back. The interface of the game changes it.
    pub editor: MakerEditor<W::Entity, W::Material>,
    /// Its keys.
    pub keys: Bindings<MakerCommand>,
    /// How the cell about to be changed is marked.
    pub style: MakerStyle,
}

impl<W: Blueprints<Entity: Clone>> Maker<W> {
    /// An editor with free hands and the engine's own keys.
    pub fn new(config: MakerConfig<W::Material>, choices: MakerChoices<W::Material>) -> Self {
        Self {
            editor: MakerEditor::new(config, choices),
            keys: Bindings::default(),
            style: MakerStyle::DEFAULT,
        }
    }

    /// Reads the keys and the pointer for a frame. Say `on_interface` when the pointer is on a button of the game.
    pub fn play(&mut self, engine: &mut Engine<W>, on_interface: bool) -> Painted {
        for &command in MakerCommand::LISTED {
            if self.keys.pressed(command) {
                self.editor.obey(command, &mut engine.land);
            }
        }
        let (x, y) = mouse_position();
        let point = ScreenPoint {
            x: f64::from(x),
            y: f64::from(y),
        };
        let down = is_mouse_button_down(MouseButton::Left);
        self.point_at(engine, point, (down, on_interface))
    }

    /// Follows a pointer of your own for a frame: whether it is `down`, and whether it is on the interface.
    pub fn point_at(
        &mut self,
        engine: &mut Engine<W>,
        point: ScreenPoint,
        (down, on_interface): (bool, bool),
    ) -> Painted {
        let pointer = MakerPointer {
            cell: engine.cell_under(point),
            down,
            on_interface,
        };
        self.editor.follow(&mut engine.land, pointer)
    }

    /// Marks the cell about to be changed. Call it from [`Game::interface`](crate::game::Game::interface).
    pub fn draw(&self, engine: &Engine<W>) {
        let hovered = self.editor.hovered().filter(|_| self.editor.armed);
        if let Some(ground) = hovered.and_then(|cell| engine.land.column_at(cell)) {
            let pen = (self.style.outline_width, self.style.outline);
            draw_cell_edge(
                ground.coord,
                f64::from(ground.elevation),
                engine.view(),
                pen,
            );
        }
    }
}

#[cfg(test)]
#[path = "tool.test.rs"]
mod tests;

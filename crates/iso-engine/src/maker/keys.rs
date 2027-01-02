use iso_engine_core::maker::{MakerCommand, MakerTool};
use macroquad::prelude::KeyCode;

use crate::input::{Action, Button, Slots};

impl Action for MakerCommand {
    const LISTED: &'static [Self] = &[
        Self::Take(MakerTool::Raise),
        Self::Take(MakerTool::Lower),
        Self::Take(MakerTool::Surface),
        Self::Take(MakerTool::Tint),
        Self::Take(MakerTool::Top),
        Self::Take(MakerTool::Place),
        Self::Take(MakerTool::Erase),
        Self::PutDown,
        Self::Undo,
        Self::Turn,
        Self::NextSurface,
        Self::PreviousSurface,
        Self::NextTint,
        Self::PreviousTint,
        Self::NextTop,
        Self::PreviousTop,
        Self::NextBlueprint,
        Self::PreviousBlueprint,
    ];

    fn id(self) -> Option<&'static str> {
        Some(match self {
            Self::Take(MakerTool::Raise) => "make-raise",
            Self::Take(MakerTool::Lower) => "make-lower",
            Self::Take(MakerTool::Surface) => "make-surface",
            Self::Take(MakerTool::Tint) => "make-tint",
            Self::Take(MakerTool::Top) => "make-top",
            Self::Take(MakerTool::Place) => "make-place",
            Self::Take(MakerTool::Erase) => "make-erase",
            Self::PutDown => "make-put-down",
            Self::Undo => "make-undo",
            Self::Turn => "make-turn",
            Self::NextSurface => "make-next-surface",
            Self::PreviousSurface => "make-previous-surface",
            Self::NextTint => "make-next-tint",
            Self::PreviousTint => "make-previous-tint",
            Self::NextTop => "make-next-top",
            Self::PreviousTop => "make-previous-top",
            Self::NextBlueprint => "make-next-blueprint",
            Self::PreviousBlueprint => "make-previous-blueprint",
        })
    }

    fn defaults(self) -> Slots {
        let key = match self {
            Self::Take(MakerTool::Raise) => KeyCode::Key1,
            Self::Take(MakerTool::Lower) => KeyCode::Key2,
            Self::Take(MakerTool::Surface) => KeyCode::Key3,
            Self::Take(MakerTool::Tint) => KeyCode::Key4,
            Self::Take(MakerTool::Top) => KeyCode::Key5,
            Self::Take(MakerTool::Place) => KeyCode::Key6,
            Self::Take(MakerTool::Erase) => KeyCode::Key7,
            Self::PutDown => KeyCode::Key0,
            Self::Undo => KeyCode::Z,
            Self::Turn => KeyCode::R,
            Self::NextSurface => KeyCode::Apostrophe,
            Self::PreviousSurface => KeyCode::Semicolon,
            Self::NextTint => KeyCode::Equal,
            Self::PreviousTint => KeyCode::Minus,
            Self::NextTop => KeyCode::Period,
            Self::PreviousTop => KeyCode::Comma,
            Self::NextBlueprint => KeyCode::RightBracket,
            Self::PreviousBlueprint => KeyCode::LeftBracket,
        };
        [Some(Button::Key(key)), None]
    }
}

#[cfg(test)]
#[path = "keys.test.rs"]
mod tests;

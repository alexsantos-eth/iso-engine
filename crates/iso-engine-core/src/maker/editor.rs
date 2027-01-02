use super::{
    EditableWorld, History, MakerBrush, MakerConfig, MakerStep, MakerStroke, MakerTool, apply_brush,
};
use crate::grid::{ChunkCoord, WorldCoord};
use crate::terrain::{BasicMaterial, Material};

/// What there is to choose from, besides blueprints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MakerChoices<M = BasicMaterial> {
    /// What the ground can be made of.
    pub surfaces: Vec<M>,
    /// How many colours the ground has.
    pub tints: usize,
    /// How many tops the ground has, besides the plain one.
    pub tops: usize,
}

/// What a key or a button of an editor asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MakerCommand {
    /// Takes a tool in hand.
    Take(MakerTool),
    /// Leaves the hands free.
    PutDown,
    /// Takes the last stroke back.
    Undo,
    /// Turns what is about to be put up.
    Turn,
    /// Goes to the next material.
    NextSurface,
    /// Goes to the material before.
    PreviousSurface,
    /// Goes to the next colour.
    NextTint,
    /// Goes to the colour before.
    PreviousTint,
    /// Goes to the next top.
    NextTop,
    /// Goes to the top before.
    PreviousTop,
    /// Goes to the next blueprint.
    NextBlueprint,
    /// Goes to the blueprint before.
    PreviousBlueprint,
}

/// Where the mouse or the finger is in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MakerPointer {
    /// The cell under it.
    pub cell: Option<WorldCoord>,
    /// Whether it is pressed.
    pub down: bool,
    /// Whether it is on the interface. A press that begins there never paints.
    pub on_interface: bool,
}

/// What came of a frame with the pointer on the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Painted {
    /// Nothing was asked for, or nothing changed.
    Nothing,
    /// The cell is past the chunk that is edited.
    Outside,
    /// A cell changed.
    Changed {
        /// The cell.
        cell: WorldCoord,
        /// What changed in it.
        what: MakerStroke,
    },
}

/// A press of the pointer, from when it goes down until it is let go.
enum Press<E, M> {
    /// The pointer is up.
    Up,
    /// It went down on the interface, or with free hands.
    Idle,
    /// It is painting; `last` is the cell it has just been through.
    Painting {
        step: MakerStep<E, M>,
        last: Option<WorldCoord>,
        changed: bool,
    },
}

/// Someone editing a world: what they have in hand, the stroke they are on and what they can take back.
pub struct MakerEditor<E, M = BasicMaterial> {
    /// What is in hand.
    pub brush: MakerBrush<M>,
    /// Whether it is in use. With free hands the pointer changes nothing.
    pub armed: bool,
    /// The only chunk that can be changed, or `None` for all of them.
    pub only: Option<ChunkCoord>,
    /// What commands choose from.
    pub choices: MakerChoices<M>,
    config: MakerConfig<M>,
    history: History<E, M>,
    press: Press<E, M>,
    hovered: Option<WorldCoord>,
}

/// The one after `current` of `count`, or the one before; the last is followed by the first.
fn cycled(current: usize, count: usize, forward: bool) -> usize {
    let Some(last) = count.checked_sub(1) else {
        return current;
    };
    match (current.min(last), forward) {
        (at, true) => (at + 1) % count,
        (0, false) => last,
        (at, false) => at - 1,
    }
}

impl<E: Clone, M: Material> MakerEditor<E, M> {
    /// Someone with free hands, who can change every chunk. The first surface is the one in their brush.
    pub fn new(config: MakerConfig<M>, choices: MakerChoices<M>) -> Self {
        let surface = choices.surfaces.first().copied().unwrap_or(config.shore);
        Self {
            brush: MakerBrush::new(surface),
            armed: false,
            only: None,
            choices,
            config,
            history: History::new(config.undo_steps),
            press: Press::Up,
            hovered: None,
        }
    }

    /// The same, but for a single chunk.
    pub fn within(mut self, chunk: ChunkCoord) -> Self {
        self.only = Some(chunk);
        self
    }

    /// Its limits.
    pub const fn config(&self) -> &MakerConfig<M> {
        &self.config
    }

    /// The cell under the pointer, to mark it.
    pub const fn hovered(&self) -> Option<WorldCoord> {
        self.hovered
    }

    /// How many strokes can be taken back.
    pub fn undo_count(&self) -> usize {
        self.history.len()
    }

    /// Takes `tool` in hand.
    pub const fn take(&mut self, tool: MakerTool) {
        self.brush.tool = tool;
        self.armed = true;
    }

    /// Does what `command` says; says whether anything came of it.
    pub fn obey<W>(&mut self, command: MakerCommand, world: &mut W) -> bool
    where
        W: EditableWorld<Entity = E, Material = M>,
    {
        let before = (self.brush, self.armed);
        let blueprints = world.blueprint_count();
        let MakerChoices {
            surfaces,
            tints,
            tops,
        } = &self.choices;
        let brush = &mut self.brush;
        match command {
            MakerCommand::Take(tool) => self.take(tool),
            MakerCommand::PutDown => self.armed = false,
            MakerCommand::Undo => return self.undo(world).is_some(),
            MakerCommand::Turn => {
                brush.blueprint = world.turned(brush.blueprint).unwrap_or(brush.blueprint);
            }
            MakerCommand::NextSurface | MakerCommand::PreviousSurface => {
                let forward = command == MakerCommand::NextSurface;
                let current = surfaces.iter().position(|it| *it == brush.surface);
                let next = current.map_or(0, |at| cycled(at, surfaces.len(), forward));
                brush.surface = surfaces.get(next).copied().unwrap_or(brush.surface);
            }
            MakerCommand::NextTint | MakerCommand::PreviousTint => {
                brush.tint = cycled(brush.tint, *tints, command == MakerCommand::NextTint);
            }
            MakerCommand::NextTop | MakerCommand::PreviousTop => {
                let current = brush.top.map_or(0, |top| top + 1);
                let next = cycled(current, *tops + 1, command == MakerCommand::NextTop);
                brush.top = next.checked_sub(1);
            }
            MakerCommand::NextBlueprint | MakerCommand::PreviousBlueprint => {
                let forward = command == MakerCommand::NextBlueprint;
                brush.blueprint = cycled(brush.blueprint, blueprints, forward);
            }
        }
        before != (self.brush, self.armed)
    }

    /// Follows the pointer for a frame: with the button held, each cell it goes through gets a stroke.
    pub fn follow<W>(&mut self, world: &mut W, pointer: MakerPointer) -> Painted
    where
        W: EditableWorld<Entity = E, Material = M>,
    {
        self.hovered = pointer.cell.filter(|_| !pointer.on_interface);
        if !pointer.down {
            self.lift();
            return Painted::Nothing;
        }
        if matches!(self.press, Press::Up) {
            self.press = if self.armed && !pointer.on_interface {
                Press::Painting {
                    step: MakerStep::new(world),
                    last: None,
                    changed: false,
                }
            } else {
                Press::Idle
            };
        }
        let Press::Painting {
            step,
            last,
            changed,
        } = &mut self.press
        else {
            return Painted::Nothing;
        };
        let Some(cell) = self.hovered.filter(|cell| *last != Some(*cell)) else {
            return Painted::Nothing;
        };
        let anchor = world.anchor_at(cell).unwrap_or(cell);
        let is_outside = |cell| self.only.is_some_and(|only| world.chunk_of(cell) != only);
        if is_outside(cell) || (self.brush.tool == MakerTool::Erase && is_outside(anchor)) {
            return Painted::Outside;
        }
        *last = Some(cell);
        step.keep(world, cell);
        step.keep(world, anchor);
        match apply_brush(world, &self.config, &self.brush, cell) {
            MakerStroke::Nothing => Painted::Nothing,
            what => {
                *changed = true;
                Painted::Changed { cell, what }
            }
        }
    }

    /// Ends the stroke, which can be taken back from now on if it changed anything.
    fn lift(&mut self) {
        let press = std::mem::replace(&mut self.press, Press::Up);
        if let Press::Painting {
            step,
            changed: true,
            ..
        } = press
        {
            self.history.record(step);
        }
    }

    /// Adds a step for something the game changed on its own. Take it before the change.
    pub fn remember(&mut self, step: MakerStep<E, M>) {
        self.lift();
        self.history.record(step);
    }

    /// Takes the last stroke back and says which chunks changed, or `None` if there is none.
    pub fn undo<W>(&mut self, world: &mut W) -> Option<Vec<ChunkCoord>>
    where
        W: EditableWorld<Entity = E, Material = M>,
    {
        self.lift();
        Some(self.history.undo()?.restore(world))
    }
}

#[cfg(test)]
#[path = "editor.test.rs"]
mod tests;

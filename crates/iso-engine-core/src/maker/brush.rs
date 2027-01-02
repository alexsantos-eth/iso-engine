use crate::terrain::BasicMaterial;

/// What a stroke of the brush does to the cell under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MakerTool {
    /// Lifts the ground one block.
    Raise,
    /// Sinks the ground one block.
    Lower,
    /// Changes what the ground is made of.
    Surface,
    /// Gives the cell one of the colours of its ground.
    Tint,
    /// Gives the cell one of the tops of its ground, or the plain one.
    Top,
    /// Puts something up.
    Place,
    /// Takes away what stands on the cell or, if nothing does, its colour and its top.
    Erase,
}

impl MakerTool {
    /// Every tool, in the order a panel would list them.
    pub const ALL: [Self; 7] = [
        Self::Raise,
        Self::Lower,
        Self::Surface,
        Self::Tint,
        Self::Top,
        Self::Place,
        Self::Erase,
    ];
}

/// A tool and what it works with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MakerBrush<M = BasicMaterial> {
    /// The tool.
    pub tool: MakerTool,
    /// What [`MakerTool::Surface`] makes the ground of.
    pub surface: M,
    /// The colour [`MakerTool::Tint`] gives, by its place among those of the game.
    pub tint: usize,
    /// The top [`MakerTool::Top`] gives, by its place among those of the game; `None` is the plain one.
    pub top: Option<usize>,
    /// What [`MakerTool::Place`] puts up, by its place among the blueprints of the game.
    pub blueprint: usize,
}

impl<M> MakerBrush<M> {
    /// A brush that raises the ground, with `surface` and the first of everything else.
    pub const fn new(surface: M) -> Self {
        Self {
            tool: MakerTool::Raise,
            surface,
            tint: 0,
            top: None,
            blueprint: 0,
        }
    }
}

/// The name of `id` turned a quarter turn, where names say the axis: `bench_x` for `bench_y`.
pub fn turned_id(id: &str) -> Option<String> {
    let mut segments: Vec<&str> = id.split('_').collect();
    let axis = segments
        .iter()
        .position(|segment| matches!(*segment, "x" | "y"))?;
    segments[axis] = if segments[axis] == "x" { "y" } else { "x" };
    Some(segments.join("_"))
}

#[cfg(test)]
#[path = "brush.test.rs"]
mod tests;

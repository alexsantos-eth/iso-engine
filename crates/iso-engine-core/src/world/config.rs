use crate::grid::ChunkGrid;

/// How far chunks are loaded, prefetched and kept around each focus, counted in chunks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkRadii {
    /// Chunks needed around each focus; these are the ones made visible.
    pub load: i32,
    /// Chunks discovered ahead of the focus, once the needed ones are in.
    pub prefetch: i32,
    /// Chunks kept before they are offered for unloading, so that crossing an edge does not thrash.
    pub keep: i32,
}

impl ChunkRadii {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        load: 1,
        prefetch: 2,
        keep: 3,
    };

    /// The same radii, raised where needed so that each one reaches as far as the one before.
    pub fn normalized(self) -> Self {
        let load = self.load.max(1);
        let prefetch = self.prefetch.max(load);
        Self {
            load,
            prefetch,
            keep: self.keep.max(prefetch),
        }
    }
}

impl Default for ChunkRadii {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How a world is streamed: the size of its chunks, how far they reach and how many change per tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamConfig {
    /// The chunks the world is made of.
    pub grid: ChunkGrid,
    /// How far they reach around each focus.
    pub radii: ChunkRadii,
    /// Chunks whose terrain is made per tick.
    pub discovered_per_tick: usize,
    /// Chunks that start to be shown per tick.
    pub shown_per_tick: usize,
    /// Chunks out of reach that stop being shown per tick.
    pub hidden_per_tick: usize,
}

impl StreamConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        grid: ChunkGrid::DEFAULT,
        radii: ChunkRadii::DEFAULT,
        discovered_per_tick: 1,
        shown_per_tick: 1,
        hidden_per_tick: 1,
    };
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Time that placing entities may take from each tick, when it runs on the caller's thread.
#[derive(Clone, Copy)]
pub struct PlacementBudget {
    /// The clock to measure with, in milliseconds.
    pub now_ms: fn() -> f64,
    /// Milliseconds per tick; the step that runs past them is finished.
    pub ms_per_tick: f64,
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;

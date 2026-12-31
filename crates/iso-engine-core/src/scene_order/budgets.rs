/// Chunks needed around each focus chunk: the ring a shown chunk needs for its edges.
pub const CHUNK_LOAD_RADIUS: i32 = 1;

/// Chunks loaded ahead around each focus chunk once the needed ones are in, within the budget.
pub const CHUNK_PREFETCH_RADIUS: i32 = 2;

/// Chunks kept loaded around each focus chunk, past the prefetched ones, so an edge does not thrash.
pub const CHUNK_KEEP_RADIUS: i32 = 3;

/// Chunks generated per frame.
pub const CHUNKS_LOADED_PER_FRAME: i32 = 1;

/// Chunks the scene starts showing per frame once it is built.
pub const CHUNKS_SHOWN_PER_FRAME: i32 = 1;

/// Chunks out of view the scene hides per frame.
pub const CHUNKS_HIDDEN_PER_FRAME: i32 = 1;

#[cfg(test)]
#[path = "budgets.test.rs"]
mod tests;

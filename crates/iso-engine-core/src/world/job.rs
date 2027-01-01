#[cfg(not(target_arch = "wasm32"))]
use std::thread::JoinHandle;

use super::content::{PlacedChunk, PlacementTask};
use crate::grid::ChunkCoord;

/// A placement that panicked on its thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PlacementFailed;

/// What a job ends in.
pub(super) type Outcome<E, M> = Result<PlacedChunk<E, M>, PlacementFailed>;

/// The placing of one chunk, from its start until the chunk takes it.
pub(super) struct PlacementJob<T, E, M> {
    /// The chunk it is for.
    pub(super) coord: ChunkCoord,
    state: State<T, E, M>,
}

enum State<T, E, M> {
    Stepped(T),
    #[cfg(not(target_arch = "wasm32"))]
    Thread(JoinHandle<PlacedChunk<E, M>>),
    Done(Outcome<E, M>),
}

impl<E, M, T> PlacementJob<T, E, M>
where
    E: Send + 'static,
    M: Send + 'static,
    T: PlacementTask<E, M>,
{
    /// A job that runs on a thread of its own, or in steps where there are none.
    pub(super) fn spawned(coord: ChunkCoord, task: T) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let state = State::Thread(std::thread::spawn(move || finish(task)));
            Self { coord, state }
        }
        #[cfg(target_arch = "wasm32")]
        Self::stepped(coord, task)
    }

    /// A job whose steps run when [`Self::advance`] is called.
    pub(super) fn stepped(coord: ChunkCoord, task: T) -> Self {
        Self {
            coord,
            state: State::Stepped(task),
        }
    }

    /// Runs steps, one at least, until `out_of_time` or the end; a thread needs no help.
    pub(super) fn advance(&mut self, out_of_time: &mut dyn FnMut() -> bool) {
        while let State::Stepped(task) = &mut self.state {
            if let Some(placed) = task.step() {
                self.state = State::Done(Ok(placed));
            } else if out_of_time() {
                return;
            }
        }
    }

    /// Whether [`Self::wait`] would return at once.
    pub(super) fn is_finished(&self) -> bool {
        match &self.state {
            State::Stepped(_) => false,
            #[cfg(not(target_arch = "wasm32"))]
            State::Thread(handle) => handle.is_finished(),
            State::Done(_) => true,
        }
    }

    /// Finishes whatever is left and hands the chunk over.
    pub(super) fn wait(self) -> Outcome<E, M> {
        match self.state {
            State::Stepped(task) => Ok(finish(task)),
            #[cfg(not(target_arch = "wasm32"))]
            State::Thread(handle) => handle.join().map_err(|_| PlacementFailed),
            State::Done(outcome) => outcome,
        }
    }
}

/// Runs `task` from where it is to its end.
fn finish<E, M, T: PlacementTask<E, M>>(mut task: T) -> PlacedChunk<E, M> {
    loop {
        if let Some(placed) = task.step() {
            return placed;
        }
    }
}

#[cfg(test)]
#[path = "job.test.rs"]
mod tests;

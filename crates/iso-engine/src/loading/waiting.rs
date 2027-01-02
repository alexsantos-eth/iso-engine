use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;

use macroquad::window::next_frame;

/// Waits for `work` and calls `draw` once a frame meanwhile, so that the screen is alive while the game loads.
pub async fn draw_while<T>(work: impl Future<Output = T>, mut draw: impl FnMut()) -> T {
    let mut work = pin!(work);
    loop {
        let step = poll_fn(|context| Poll::Ready(work.as_mut().poll(context))).await;
        if let Poll::Ready(done) = step {
            return done;
        }
        draw();
        next_frame().await;
    }
}

#[cfg(test)]
#[path = "waiting.test.rs"]
mod tests;

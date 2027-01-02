use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::Poll;

/// How many files are asked for at once, unless a game says otherwise.
pub const DEFAULT_GROUP: usize = 24;

/// Waits for all the futures of a `group`.
async fn join_all<F: Future>(group: Vec<F>) -> Vec<F::Output> {
    let mut pending: Vec<Pin<Box<F>>> = group.into_iter().map(Box::pin).collect();
    let mut done: Vec<Option<F::Output>> = pending.iter().map(|_| None).collect();
    poll_fn(|context| {
        for (future, slot) in pending.iter_mut().zip(&mut done) {
            if slot.is_none()
                && let Poll::Ready(output) = future.as_mut().poll(context)
            {
                *slot = Some(output);
            }
        }
        if done.iter().all(Option::is_some) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    done.into_iter().flatten().collect()
}

/// Waits for two futures at once and gives what both brought.
pub async fn load_both<A: Future, B: Future>(one: A, other: B) -> (A::Output, B::Output) {
    let (mut one, mut other) = (pin!(one), pin!(other));
    let (mut first, mut second) = (None, None);
    poll_fn(|context| {
        if first.is_none()
            && let Poll::Ready(output) = one.as_mut().poll(context)
        {
            first = Some(output);
        }
        if second.is_none()
            && let Poll::Ready(output) = other.as_mut().poll(context)
        {
            second = Some(output);
        }
        match (first.take(), second.take()) {
            (Some(one), Some(other)) => Poll::Ready((one, other)),
            left => {
                (first, second) = left;
                Poll::Pending
            }
        }
    })
    .await
}

/// Waits for all of `futures`, `at_once` of them at a time, and gives what they brought in their order.
pub async fn load_together<F: Future>(
    futures: impl IntoIterator<Item = F>,
    at_once: usize,
) -> Vec<F::Output> {
    let mut futures = futures.into_iter();
    let mut done = Vec::new();
    loop {
        let group: Vec<F> = futures.by_ref().take(at_once.max(1)).collect();
        if group.is_empty() {
            return done;
        }
        done.extend(join_all(group).await);
    }
}

#[cfg(test)]
#[path = "together.test.rs"]
mod tests;

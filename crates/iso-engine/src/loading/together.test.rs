use std::cell::Cell;
use std::task::{Context, Waker};

use super::*;

/// What `future` gives, and how many times it had to be asked.
fn run<F: Future>(future: F) -> (F::Output, u32) {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    for asked in 1.. {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return (output, asked);
        }
    }
    unreachable!("it goes on until it is ready")
}

/// A file that takes `frames` to arrive.
async fn file(name: u32, mut frames: u32, open: &Cell<(u32, u32)>) -> u32 {
    let (now, most) = open.get();
    open.set((now + 1, most.max(now + 1)));
    poll_fn(|_| {
        if frames == 0 {
            return Poll::Ready(());
        }
        frames -= 1;
        Poll::Pending
    })
    .await;
    let (now, most) = open.get();
    open.set((now - 1, most));
    name
}

#[test]
fn files_come_back_in_their_order_however_long_they_take() {
    let open = Cell::new((0, 0));
    let files = [5, 0, 3].into_iter().zip(0..);
    let (names, asked) = run(load_together(
        files.map(|(frames, name)| file(name, frames, &open)),
        DEFAULT_GROUP,
    ));
    assert_eq!(names, [0, 1, 2]);
    assert_eq!(asked, 6, "as long as the slowest one");
}

#[test]
fn no_more_than_a_group_is_open_at_once() {
    let open = Cell::new((0, 0));
    let (names, _) = run(load_together((0..70).map(|name| file(name, 1, &open)), 24));
    assert_eq!(names.len(), 70);
    assert_eq!(open.get(), (0, 24));
    let one_by_one = Cell::new((0, 0));
    run(load_together(
        (0..3).map(|name| file(name, 1, &one_by_one)),
        0,
    ));
    assert_eq!(one_by_one.get(), (0, 1), "a group has at least one");
}

#[test]
fn nothing_to_load_is_ready_at_once() {
    let none = std::iter::empty::<std::future::Ready<u8>>();
    assert_eq!(run(load_together(none, 24)), (vec![], 1));
}

#[test]
fn two_things_load_at_once() {
    for (one, other) in [(4, 2), (1, 4), (4, 4)] {
        let open = Cell::new((0, 0));
        let both = load_both(file(1, one, &open), file(2, other, &open));
        assert_eq!(run(both), ((1, 2), 5));
        assert_eq!(open.get(), (0, 2));
    }
}

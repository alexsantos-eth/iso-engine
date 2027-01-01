use super::*;
use std::task::{Context, Waker};

fn poll_once(drawing: Drawing) -> Poll<bool> {
    let mut whole = Box::pin(survives(drawing));
    whole.as_mut().poll(&mut Context::from_waker(Waker::noop()))
}

#[test]
fn a_check_passes_unless_it_panics() {
    assert_eq!(poll_once(check(async {})), Poll::Ready(true));
    assert_eq!(
        poll_once(check(async { panic!("a failed assertion") })),
        Poll::Ready(false)
    );
    assert_eq!(poll_once(check(std::future::pending())), Poll::Pending);
}

#[test]
fn without_a_display_a_suite_is_skipped() {
    assert!(GpuSuite::default().can_run(true, true));
    assert!(!GpuSuite::default().can_run(false, false));
}

#[test]
#[should_panic(expected = "ISO_ENGINE_GPU_REQUIRED")]
fn without_a_display_a_required_suite_fails() {
    GpuSuite::DEFAULT.can_run(false, true);
}

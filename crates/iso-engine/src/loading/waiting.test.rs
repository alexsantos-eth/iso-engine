use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::gpu::{GpuSuite, check};

async fn the_screen_is_drawn_while_the_work_goes_on() {
    let work = async {
        for _ in 0..3 {
            next_frame().await;
        }
        "done"
    };
    let drawn = Rc::new(Cell::new(0));
    let count = Rc::clone(&drawn);
    let result = draw_while(work, move || count.set(count.get() + 1)).await;
    assert_eq!(result, "done");
    assert!(drawn.get() >= 1, "it was drawn {} times", drawn.get());
    let ready = draw_while(async { 7 }, || panic!("there was nothing to wait for")).await;
    assert_eq!(ready, 7);
}

#[test]
fn it_draws_while_it_waits() {
    GpuSuite::DEFAULT.run(
        "loading::waiting::tests::it_draws_while_it_waits",
        &[("the screen is drawn while the work goes on", || {
            check(the_screen_is_drawn_while_the_work_goes_on())
        })],
    );
}

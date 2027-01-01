use super::*;
use crate::terrain::TerrainMaterial;

const AT: ChunkCoord = ChunkCoord { cx: 2, cy: 3 };

/// Places one entity per step.
struct Counting {
    left: u32,
    placed: Vec<u32>,
}

fn counting(left: u32) -> Counting {
    Counting {
        left,
        placed: Vec::new(),
    }
}

impl PlacementTask<u32> for Counting {
    fn step(&mut self) -> Option<PlacedChunk<u32>> {
        if self.left == 0 {
            return Some(PlacedChunk {
                columns: Vec::new(),
                entities: std::mem::take(&mut self.placed),
            });
        }
        self.placed.push(self.left);
        self.left -= 1;
        None
    }
}

struct Broken;

impl PlacementTask<u32> for Broken {
    fn step(&mut self) -> Option<PlacedChunk<u32>> {
        panic!("this task always fails")
    }
}

fn entities(outcome: Outcome<u32, TerrainMaterial>) -> Vec<u32> {
    outcome.expect("a chunk").entities
}

#[test]
fn a_stepped_job_stops_when_it_runs_out_of_time_and_goes_on_later() {
    let mut job = PlacementJob::stepped(AT, counting(3));
    job.advance(&mut || true);
    assert!(!job.is_finished());
    for _ in 0..3 {
        job.advance(&mut || true);
    }
    assert!(job.is_finished());
    job.advance(&mut || false);
    assert_eq!(entities(job.wait()), [3, 2, 1]);
}

#[test]
fn waiting_finishes_what_is_left() {
    let mut job = PlacementJob::stepped(AT, counting(3));
    job.advance(&mut || true);
    assert_eq!(entities(job.wait()), [3, 2, 1]);
}

#[test]
fn a_thread_gives_the_same_as_the_steps() {
    let mut job = PlacementJob::spawned(AT, counting(40));
    assert_eq!(job.coord, AT);
    job.advance(&mut || false);
    let stepped = PlacementJob::stepped(AT, counting(40));
    assert_eq!(entities(job.wait()), entities(stepped.wait()));
}

#[test]
fn a_thread_that_panics_is_an_error_and_not_a_crash() {
    let job = PlacementJob::spawned(AT, Broken);
    assert_eq!(job.wait().unwrap_err(), PlacementFailed);
}

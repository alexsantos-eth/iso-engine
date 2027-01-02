use serde_json::json;

use super::*;

fn thing(cell: [i32; 2], blueprint: &str) -> ReportEntity {
    ReportEntity {
        cell,
        elevation: 1,
        blueprint: blueprint.to_owned(),
    }
}

#[test]
fn a_player_is_on_the_nearest_cell() {
    let player = ReportPlayer::new(GridPoint { x: 2.6, y: -0.4 }, 1.5);
    assert_eq!(player.cell, [3, 0]);
    assert_eq!((player.x, player.y, player.elevation), (2.6, -0.4, 1.5));
}

#[test]
fn what_stands_there_comes_in_the_same_order() {
    let (a, b, c) = (thing([0, 2], "b"), thing([1, 0], "a"), thing([1, 0], "b"));
    let report = Report::default().with_entities([c.clone(), a.clone(), b.clone(), c.clone()]);
    assert_eq!(report.entities, [a, b, c]);
}

#[test]
fn it_is_written_with_what_the_game_adds() {
    let mut report = Report {
        frames: 9,
        steps: 3,
        steps_taken: 2,
        shots: vec!["a.png".to_owned()],
        ..Report::default()
    };
    report.extras.insert("coins".to_owned(), json!(4));
    let written = serde_json::to_value(&report).expect("it can be written");
    assert_eq!(written["stepsTaken"], 2);
    assert_eq!(written["coins"], 4);
    assert_eq!(written["player"], Value::Null);
    assert_eq!(
        report.summary(),
        "scene: 2 of 3 steps in 9 frames, 1 shot(s), 0 note(s)"
    );
}

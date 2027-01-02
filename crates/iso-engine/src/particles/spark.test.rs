use super::*;
use crate::sprites::DrawKind;

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 0.0,
    origin_y: 0.0,
};
const KEY: DrawKey = DrawKey {
    depth: 1.0,
    layer: 3,
};
const AT: AirPoint = AirPoint {
    x: 1.0,
    y: 1.0,
    height: 2.0,
};

fn push(style: &SparkStyle, glow: f32) -> Vec<SpriteDraw> {
    let mut out = Vec::new();
    let tones = (Color::from_hex(0xffe08a), Color::from_hex(0xffa638));
    style.push(KEY, (AT, 0.05), tones, glow, VIEW, &mut out);
    out
}

fn colour_of(draw: &SpriteDraw) -> Color {
    match &draw.kind {
        DrawKind::Glow { colour, .. } => *colour,
        _ => panic!("not light"),
    }
}

#[test]
fn a_spark_is_a_halo_a_streak_and_a_point() {
    let spark = push(&SparkStyle::DEFAULT, 0.5);
    assert_eq!(spark.len(), 3);
    let alphas: Vec<f32> = spark.iter().map(|draw| colour_of(draw).a).collect();
    assert_eq!(alphas, [0.5 * 0.32, 0.5 * 0.85, 0.5]);
    assert_eq!(colour_of(&spark[0]).g, 154.0 / 255.0);
}

#[test]
fn a_spark_that_went_out_is_not_drawn() {
    assert!(push(&SparkStyle::DEFAULT, 0.0).is_empty());
}

#[test]
fn a_game_changes_the_tone_of_the_halo() {
    let cold = SparkStyle {
        halo_tone: Color::new(0.4, 0.8, 1.0, 1.0),
        ..SparkStyle::default()
    };
    assert_eq!(
        colour_of(&push(&cold, 0.5)[0]),
        Color::new(0.4, 0.8, 1.0, 0.5)
    );
}

use macroquad::prelude::*;

use super::*;
use crate::gpu::{GpuSuite, check};

async fn what_is_written_is_drawn_as_shadow() {
    let texture = AlphaTexture::new(16, 16);
    assert!(texture.write((0, 0), (16, 16), &[0; 256]));
    assert!(texture.write((8, 4), (4, 2), &[255; 8]));
    assert!(!texture.write((14, 0), (4, 2), &[255; 8]), "past the side");
    assert!(!texture.write((0, 0), (4, 2), &[255; 7]), "of another size");
    assert!(!texture.write((0, 0), (0, 2), &[]), "with nothing in it");
    next_frame().await;
    clear_background(WHITE);
    draw_texture(texture.texture(), 0.0, 0.0, WHITE);
    let shot = get_screen_data();
    let light = |x, y| shot.get_pixel(x, u32::from(shot.height) - 1 - y).g;
    assert!(light(9, 5) < 0.1, "covered");
    assert!(light(4, 5) > 0.9 && light(9, 10) > 0.9, "clear");
}

#[test]
fn alpha_textures_draw() {
    GpuSuite::DEFAULT.run(
        "gpu::alpha::tests::alpha_textures_draw",
        &[("what is written is drawn as shadow", || {
            check(what_is_written_is_drawn_as_shadow())
        })],
    );
}

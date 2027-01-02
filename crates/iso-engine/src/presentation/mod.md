# Presentation

What happens between the world being drawn and the player seeing it. The scene goes to a texture, and one last pass over
it gives it the colour of the hour, puts the character in focus and lets the lights glow.

```rust,no_run
use iso_engine::macroquad::prelude::*;
use iso_engine::presentation::{
    FrameLook, GradeConfig, GradeMaterial, GradeTransition, PhaseGrade, SceneTarget, ScreenEffect,
};

const NIGHT: PhaseGrade = PhaseGrade {
    tint: Color::new(0.32, 0.42, 0.74, 1.0),
    saturation: 0.75,
    ..PhaseGrade::NEUTRAL
};

async fn run() {
    let mut scene = SceneTarget::new(screen_width(), screen_height());
    let last_pass = GradeMaterial::load(GradeConfig::DEFAULT, &ScreenEffect::default()).ok();
    let mut colour = GradeTransition::new(PhaseGrade::NEUTRAL);
    colour.set_target(NIGHT);
    loop {
        scene.resize(screen_width(), screen_height());
        scene.begin();
        clear_background(BLACK);
        // Draw the world here.
        let grade = colour.advance(get_frame_time());
        scene.present(last_pass.as_ref(), &FrameLook { grade, night: 1.0, ..FrameLook::default() });
        // Draw the interface here: it is over the scene, sharp and with its own colours.
        next_frame().await;
    }
}
```

Without a material, `present` draws the scene as it is. That is what a game does when `load` fails.

## The parts

- **Colour.** A `PhaseGrade` for each phase of your day. `GradeTransition` fades from one to the next, and
  `is_settled` says when it is there.
- **Depth of field.** A second pass writes how far each pixel is in a `DepthMap`. `DepthFrame` says what is in focus,
  and the `DepthStamp` of each draw goes on its vertices with `over`. Say how each thing sits with `Focus`: an upright
  sprite blurs as one thing, and ground blurs pixel by pixel.
- **Haze.** The far land fades into the colour of `PhaseGrade::haze`. It uses the depth map too.
- **Light.** Lamps and windows, from [`lights`](crate::lights).
- **Lens.** Highlights that open into discs, and darker corners.
- **Menus.** `BlurFade` blurs all of it behind an open menu.

Where nothing was drawn in the depth map, a pixel is as far as its height on the screen says. An empty map, cleared with
`begin` and `end`, already gives a tilt-shift look. Without a map nothing blurs.

## Your own effect

A `ScreenEffect` runs inside the same pass, which is much cheaper on a phone than another one. Its GLSL defines three
functions; return the same value from those you do not need:

| Function | Gets | Returns |
| --- | --- | --- |
| `vec2 effectWarp(vec2 point)` | A point of the screen, from 0 to 1 | The point of the scene to show there |
| `vec3 effectScene(vec3 colour, vec2 point)` | The scene, blurred | Its colour, before it is graded |
| `vec3 effectTone(vec3 colour, vec2 point)` | The finished picture | What the player sees |

It can read the scene from `Texture`, and its own uniforms, which `GradeMaterial::set_effect` sets.

## Configuration

`GradeConfig` has one field for each part. Its values are compiled into the shader, so they cost nothing per frame and
are set once, in `GradeMaterial::load`.

| Type | Sets |
| --- | --- |
| `DepthConfig` | Width of the sharp band, strength of the blur, size of the map |
| `LensConfig` | Samples and highlights of the blur, saturation, corners |
| `HazeConfig` | Where the haze starts and how fast it thickens |
| `MoonConfig` | Colours of the night |
| `FireLook` | Colours and strength of the light of the lamps |
| `LightMapConfig` | The one your `LightMap` has |
| `BlurFade` | Strength and length of the blur behind menus |

If you change `DepthConfig`, give it to `DepthMap::with_config` and `DepthFrame::with_config` as well.

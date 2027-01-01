/// The glass the scene is seen through: how it blurs, its colour and its corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LensConfig {
    /// Samples of the blur. More is smoother and slower.
    pub taps: usize,
    /// How much more a bright point weighs in the blur than a dark one, so that lights open into discs.
    pub highlight: f32,
    /// Saturation added everywhere, as a share of the scene's.
    pub saturation: f32,
    /// Saturation added where the scene is in focus.
    pub focus_saturation: f32,
    /// Where the darkening of the corners starts: 0 is the centre and 1 a corner.
    pub vignette_start: f32,
    /// How much darker the very corners are; 0 turns it off.
    pub vignette: f32,
}

impl LensConfig {
    /// A soft lens that barely darkens the corners.
    pub const DEFAULT: Self = Self {
        taps: 24,
        highlight: 2.0,
        saturation: 0.0,
        focus_saturation: 0.02,
        vignette_start: 0.55,
        vignette: 0.14,
    };
}

impl Default for LensConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The GLSL of the turn each pixel gives the bokeh's spiral: interleaved gradient noise.
pub(crate) const BOKEH_TURN_GLSL: &str = r#"
mat2 bokehTurn() {
    float noise = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    float angle = noise * 6.2831853;
    float c = cos(angle);
    float s = sin(angle);
    return mat2(c, s, -s, c);
}
"#;

/// The turn between two consecutive taps, in radians: `π (3 − √5)`.
const GOLDEN_ANGLE: f32 = 2.399_963;

/// The `count` taps of a Vogel spiral over the unit disc: tap `i` at radius `√((i + ½) / n)`.
pub fn vogel_offsets(count: usize) -> Vec<(f32, f32)> {
    (0..count)
        .map(|i| {
            let radius = ((i as f32 + 0.5) / count as f32).sqrt();
            let theta = i as f32 * GOLDEN_ANGLE;
            (theta.cos() * radius, theta.sin() * radius)
        })
        .collect()
}

/// `value` written as a GLSL float literal.
fn glsl_float(value: f32) -> String {
    format!("{value:?}")
}

/// `colour` written in GLSL.
pub(crate) fn glsl_vec3([r, g, b]: [f32; 3]) -> String {
    format!("vec3({r:?}, {g:?}, {b:?})")
}

/// The GLSL that blurs the glow map by the same disc as the scene: `glowBokeh`, the plain mean of the taps.
pub(crate) fn glow_lens_glsl(lens: &LensConfig) -> String {
    let taps: String = vogel_offsets(lens.taps.max(1))
        .iter()
        .map(|(x, y)| {
            format!(
                "    sum += texture2D(GlowMap, point + turn * vec2({}, {}) * scale);\n",
                glsl_float(*x),
                glsl_float(*y)
            )
        })
        .collect();
    format!(
        r#"
vec4 glowBokeh(vec2 point, float radius) {{
    if (radius < 0.05) {{
        return texture2D(GlowMap, point);
    }}
    vec2 scale = TexelSize * radius;
    mat2 turn = bokehTurn();
    vec4 sum = vec4(0.0);
{taps}    return sum / {count}.0;
}}
"#,
        count = lens.taps.max(1)
    )
}

/// The GLSL the presentation includes: `bokeh`, `lensTone` and `vignette`.
pub(crate) fn lens_glsl(lens: &LensConfig) -> String {
    let f = glsl_float;
    let taps: String = vogel_offsets(lens.taps.max(1))
        .iter()
        .map(|(x, y)| {
            format!(
                "    bokehTap(point, turn * vec2({}, {}) * scale, sum);\n",
                f(*x),
                f(*y)
            )
        })
        .collect();
    format!(
        r#"
void bokehTap(vec2 point, vec2 offset, inout vec4 sum) {{
    vec3 tap = texture2D(Texture, point + offset).rgb;
    float luma = dot(tap, vec3(0.299, 0.587, 0.114));
    float weight = 1.0 + {highlight} * luma * luma * luma * luma;
    sum += vec4(tap * weight, weight);
}}

vec3 bokeh(vec2 point, float radius) {{
    if (radius < 0.05) {{
        return texture2D(Texture, point).rgb;
    }}
    vec2 scale = TexelSize * radius;
    mat2 turn = bokehTurn();
    vec4 sum = vec4(0.0);
{taps}    return sum.rgb / sum.a;
}}

vec3 lensTone(vec3 colour, float focus) {{
    float luma = dot(colour, vec3(0.299, 0.587, 0.114));
    return mix(vec3(luma), colour, 1.0 + {scene_sat} + {focus_sat} * focus);
}}

float vignette(vec2 point) {{
    float reach = length(point - 0.5) * 1.41421356;
    return 1.0 - {vig_strength} * smoothstep({vig_start}, 1.0, reach);
}}
"#,
        highlight = f(lens.highlight),
        scene_sat = f(lens.saturation),
        focus_sat = f(lens.focus_saturation),
        vig_strength = f(lens.vignette),
        vig_start = f(lens.vignette_start),
    )
}

#[cfg(test)]
#[path = "lens.test.rs"]
mod tests;

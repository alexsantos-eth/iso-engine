use super::SceneConfig;
use crate::presentation::glsl_vec3;

/// The GLSL every vertex of the scene goes through.
pub(super) const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec4 color;
#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
varying vec4 data;
varying vec2 screen;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    data = normal;
    screen = position.xy;
}"#;

/// What the fragment stage is given.
const INPUTS: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying lowp vec4 color;
#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
varying vec4 data;
varying vec2 screen;

uniform sampler2D Texture;
uniform sampler2D ShadowMap;
uniform vec2 PageUV;
uniform vec4 Sun;
uniform float Relief;
uniform float Moon;
uniform vec4 Shade;
uniform sampler2D FireAim;
uniform vec2 ScreenSize;
uniform float FireOn;
uniform float Time;
uniform vec4 Wake[6];
uniform vec4 Plane;
"#;

/// What it does with it, in terms of the constants `constants` writes.
const BODY: &str = r#"
vec2 hash2(vec2 cell) {
    cell = mod(cell, 64.0);
    vec2 h = vec2(dot(cell, vec2(127.1, 311.7)), dot(cell, vec2(269.5, 183.3)));
    return fract(sin(h) * 43758.5453);
}

float hash1(vec2 cell) {
    return hash2(cell).x;
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash1(i), hash1(i + vec2(1.0, 0.0)), f.x),
               mix(hash1(i + vec2(0.0, 1.0)), hash1(i + vec2(1.0, 1.0)), f.x), f.y);
}

vec3 cells(vec2 p, float phase) {
    vec2 n = floor(p);
    vec2 f = fract(p);
    float d1 = 8.0;
    float d2 = 8.0;
    float s1 = 0.0;
    float s2 = 0.0;
    float total = 0.0;
    for (int j = -1; j <= 1; j++) {
        for (int i = -1; i <= 1; i++) {
            vec2 g = vec2(float(i), float(j));
            vec2 h = hash2(n + g);
            vec2 o = 0.5 + 0.42 * sin(phase + 6.2831 * h);
            vec2 r = g + o - f;
            float d = length(r);
            total += exp(-6.0 * d);
            if (d < d1) {
                d2 = d1;
                s2 = s1;
                d1 = d;
                s1 = h.x + h.y;
            } else if (d < d2) {
                d2 = d;
                s2 = h.x + h.y;
            }
        }
    }
    float nearest = exp(-6.0 * d1);
    float gap = log(nearest / max(total - nearest, 0.0001)) / 6.0;
    return vec3(d1, d1 + max(gap, 0.0), fract((s1 + s2) * 7.31));
}

vec3 water_sheen(vec2 q, vec3 colour, float deep) {
    float h = vnoise(q * 1.7 + vec2(Time * 0.12, -Time * 0.09)) + 0.5 * vnoise(q * 3.9 - vec2(Time * 0.2, 0.0));
    vec2 slope = vec2(vnoise(q * 1.7 + vec2(0.35 + Time * 0.12, -Time * 0.09)) + 0.5 * vnoise(q * 3.9 + vec2(0.35 - Time * 0.2, 0.0)) - h,
                      vnoise(q * 1.7 + vec2(Time * 0.12, 0.35 - Time * 0.09)) + 0.5 * vnoise(q * 3.9 + vec2(-Time * 0.2, 0.35)) - h);
    vec3 n = normalize(vec3(-slope * WATER_TILT, 1.0));
    vec3 view = vec3(0.41, -0.41, 0.82);
    float glint = pow(max(dot(reflect(-view, n), Sun.xyz), 0.0), 40.0);
    return colour + GLINT_COLOUR * glint * Sun.w * GLINT * smoothstep(0.05, 0.6, deep);
}

vec4 water_paint(vec2 p, float shore) {
    float t = Time;
    float deep = smoothstep(0.0, DEEP_REACH, shore);
    vec3 colour = mix(SHALLOW, MIDDLE, smoothstep(0.0, 0.45, deep));
    colour = mix(colour, DEEP, smoothstep(0.35, 1.0, deep));

    vec2 q = p + 0.10 * vec2(sin(p.y * 1.9 + t * 0.9), cos(p.x * 1.7 + t * 0.8));
    float stir = -1.0;
    vec2 pw = p + 0.11 * vec2(sin(p.y * 3.1 + t * 0.7), cos(p.x * 2.7 - t * 0.6));
    float lace_fade = 0.0;
    for (int i = 0; i < 5; i++) {
        vec4 a = Wake[i];
        vec4 b = Wake[i + 1];
        if (a.z > 0.0) {
            if (b.z <= 0.0) {
                b = a;
            }
            vec2 along = b.xy - a.xy;
            float h = clamp(dot(pw - a.xy, along) / max(dot(along, along), 0.0001), 0.0, 1.0);
            vec2 away = pw - (a.xy + along * h);
            float strength = mix(a.z, b.z, h);
            float age = mix(a.w, b.w, h);
            float r = length(away);
            float reach = 0.35 + 1.1 * strength + 0.5 * age;
            float fall = 1.0 - smoothstep(0.0, reach, r);
            q += away / max(r, 0.01) * fall * fall * strength * 0.30 * sin(r * 11.0 - t * 5.0);
            float width = 0.04 + 0.07 * strength + 0.34 * age;
            float edge = width - r + 0.08 * (vnoise(pw * 5.0 + t * 0.05) - 0.5);
            float join = clamp(0.5 + 0.5 * (edge - stir) / 0.09, 0.0, 1.0);
            stir = mix(stir, edge, join) + 0.09 * join * (1.0 - join);
            lace_fade = mix(lace_fade, strength, join);
        }
    }
    q += 0.28 * vec2(sin(p.y * 0.9 + p.x * 0.6 + t * 0.3), cos(p.x * 1.1 - p.y * 0.5 + t * 0.25));
    vec3 net = cells(q * 2.0 + vec2(0.0, t * 0.05), t * 0.55);
    vec3 fine = cells(q * 4.3 + vec2(7.3, 1.7 - t * 0.04), t * 0.8 + 2.0);
    float lit_net = smoothstep(0.5, 0.95, 0.5 + 0.5 * sin(6.2831 * (net.z + t * 0.03)));
    float lit_fine = smoothstep(0.6, 0.97, 0.5 + 0.5 * sin(6.2831 * (fine.z + t * 0.04)));
    float gap = net.y - net.x;
    float lines = ((1.0 - smoothstep(0.0, 0.03, gap)) * 0.6 + (1.0 - smoothstep(0.0, 0.14, gap)) * 0.16) * lit_net;
    float fine_gap = fine.y - fine.x;
    float fine_lines = ((1.0 - smoothstep(0.0, 0.03, fine_gap)) * 0.22 + (1.0 - smoothstep(0.0, 0.12, fine_gap)) * 0.08) * lit_fine;
    colour += LINES * (lines + fine_lines) * mix(0.85, 0.45, deep);
    colour = water_sheen(q, colour, deep);

    float swell = vnoise(p * 2.1 + vec2(t * 0.07, -t * 0.05)) - 0.5;
    float reach = FOAM_REACH + 0.08 * sin(t * 0.9 + swell * 7.0) + 0.35 * swell;
    float band = (reach - shore) / 0.4;
    vec2 lump = vec2(vnoise(q * 4.7 + 3.0), vnoise(q * 4.7 + 17.0)) - 0.5;
    vec3 bubbles = cells(q * 3.2 + vec2(3.1, 9.4) + 0.55 * lump, t * 0.35);
    float bubble_size = 0.09 + 0.17 * bubbles.z;
    float hole = smoothstep(bubble_size, bubble_size + 0.05, bubbles.x + 0.10 * (vnoise(q * 9.0) - 0.5));
    float dense = smoothstep(0.55, 1.0, band);
    float foam = smoothstep(0.0, 0.25, band) * mix(hole, 1.0, dense);
    float lace = (1.0 - smoothstep(0.03 + 0.04 * fine.z, 0.07 + 0.06 * fine.z, fine.x + 0.05 * (vnoise(q * 11.0) - 0.5))) * smoothstep(-0.45, -0.05, band) * step(band, 0.0);
    float shore_foam = max(foam, lace * 0.9);
    float trail = smoothstep(0.0, 0.07, stir) * mix(smoothstep(0.35, 0.6, vnoise(pw * 7.0 + t * 0.04)), 1.0, 0.45);
    float trail_foam = trail * min(lace_fade * 2.5, 0.85);
    vec3 white = FOAM;
    float body = mix(0.62, 0.97, dense);
    return vec4(mix(colour, white, clamp(trail_foam, 0.0, 1.0) * body), clamp(shore_foam, 0.0, 1.0) * body);
}

vec2 wake_push(vec2 p) {
    float t = Time;
    vec2 pw = p + 0.11 * vec2(sin(p.y * 3.1 + t * 0.7), cos(p.x * 2.7 - t * 0.6));
    vec2 push = vec2(0.0);
    for (int i = 0; i < 5; i++) {
        vec4 a = Wake[i];
        vec4 b = Wake[i + 1];
        if (a.z > 0.0) {
            if (b.z <= 0.0) {
                b = a;
            }
            vec2 along = b.xy - a.xy;
            float h = clamp(dot(pw - a.xy, along) / max(dot(along, along), 0.0001), 0.0, 1.0);
            vec2 away = pw - (a.xy + along * h);
            float strength = mix(a.z, b.z, h);
            float age = mix(a.w, b.w, h);
            float r = length(away);
            float reach = 0.35 + 1.1 * strength + 0.5 * age;
            float fall = 1.0 - smoothstep(0.0, reach, r);
            push += away / max(r, 0.01) * fall * fall * strength * 0.30 * sin(r * 11.0 - t * 5.0);
        }
    }
    return push;
}

float wall_foam(float s, float h) {
    float t = Time;
    float lap = 0.5 + 0.5 * sin(t * 0.9 + s * 0.7);
    float crest = 0.10 + 0.06 * sin(s * 6.0 + t * 1.3) + 0.035 * sin(s * 13.0 - t * 1.9)
        + 0.07 * (vnoise(vec2(s * 2.5, t * 0.35)) - 0.5);
    crest = max(crest * (0.55 + 0.45 * lap) + 0.10 * lap, 0.02);
    vec2 q = vec2(s * 3.2, h * 5.2);
    vec2 lump = vec2(vnoise(q * 1.5 + 3.0), vnoise(q * 1.5 + 17.0)) - 0.5;
    vec3 bubbles = cells(q + vec2(3.1, 9.4) + 0.55 * lump, t * 0.35);
    float size = 0.09 + 0.17 * bubbles.z;
    float hole = smoothstep(size, size + 0.05, bubbles.x + 0.10 * (vnoise(q * 3.0) - 0.5));
    float body = 1.0 - smoothstep(crest - 0.06, crest + 0.015, h + 0.02 * sin(s * 21.0 + t * 2.0));
    float dense = smoothstep(crest * 0.7, 0.0, h);
    float foam = body * mix(hole, 1.0, dense);
    return clamp(foam, 0.0, 1.0);
}

vec3 light_by(vec3 colour, vec3 n, bool terrain, float gain, float heat) {
    float light = AMBIENT + Sun.w * max(dot(n, Sun.xyz), 0.0);
    if (terrain) {
        float flat_light = AMBIENT + Sun.w * max(Sun.z, 0.0);
        light = mix(light, flat_light, (1.0 - Relief) * smoothstep(0.2, 0.5, n.z));
    }
    float facing = 0.0;
    float warmth = 0.0;
    float cold = 0.0;
    if (FireOn > 0.5) {
        vec4 lamps = texture2D(FireAim, screen / ScreenSize);
        lamps = (lamps * 255.0 - 128.0) / 127.0;
        vec3 aim = lamps.rgb;
        float above = terrain ? 0.0 : max(lamps.a, 0.0) * max(n.z, 0.0);
        cold = clamp(-lamps.a / max(length(aim), 0.01), 0.0, 1.0);
        facing = (dot(n, aim) + above) * AIM_RANGE;
        warmth = (dot(n, aim * vec3(1.0, 1.0, 0.35)) + above) * AIM_RANGE;
    }
    float rim = max(dot(n, MOON_DIR), 0.0);
    rim = Moon * rim * rim * (terrain ? MOON_RIM_GROUND : MOON_RIM);
    light *= clamp(1.0 + facing * FIRE_SHAPING, 0.5, 1.5);
    light = max(1.0 + (light - 1.0) * gain, 0.0);
    float sunlit = clamp(Sun.w * max(dot(n, Sun.xyz), 0.0) / (1.0 - AMBIENT), 0.0, 1.0);
    vec3 hue = Shade.rgb / max(dot(Shade.rgb, vec3(0.299, 0.587, 0.114)), 0.001);
    colour *= mix(vec3(1.0), hue, Shade.a * (1.0 - sunlit));
    vec3 lit = colour * pow(clamp(light, 0.0, 1.8), 0.4545) + MOON_TINT * rim;
    float ember = clamp(warmth * FIRE_TINT, 0.0, 1.0) * heat;
    return mix(lit, mix(FIRE_COLOUR, COLD_COLOUR, cold) * (0.45 + 0.9 * dot(lit, vec3(0.299, 0.587, 0.114))), ember);
}

vec2 normal_at(vec2 at) {
    vec2 local = mod(at, PageUV);
    return at - local + vec2(local.x * 0.5, PageUV.y * 0.6666667 + local.y * 0.5);
}

vec3 shade(vec3 colour, vec2 at, bool sheet, bool terrain) {
    vec4 map = sheet ? texture2D(Texture, at + vec2(0.5, 0.0)) : texture2D(Texture, normal_at(at));
    if (map.a < 0.5) {
        return colour;
    }
    return light_by(colour, normalize(map.rgb * 2.0 - 1.0), terrain, 1.0, terrain ? 0.0 : (sheet ? FIRE_HEAT_SHEET : FIRE_HEAT));
}

float bayer2(vec2 cell) {
    cell = mod(floor(cell), 2.0);
    return fract(cell.x / 2.0 + cell.y * cell.y * 0.75);
}

float bayer4(vec2 cell) {
    return bayer2(0.5 * cell) * 0.25 + bayer2(cell);
}

void main() {
    if (data.z > 0.5) {
        float cover = texture2D(ShadowMap, data.xy).a;
        gl_FragColor = vec4(Shade.rgb, cover * color.a);
    } else {
        if (data.w > 0.0 && bayer4(gl_FragCoord.xy) < data.w) {
            discard;
        }
        if (data.x > 4.5 && data.x < 5.5) {
            vec3 paint = water_paint(uv, data.y).rgb;
            gl_FragColor = vec4(light_by(paint, vec3(0.0, 0.0, 1.0), false, 1.0, 0.0), 1.0);
            return;
        }
        if (data.x > 6.5 && data.x < 7.5) {
            float foam = wall_foam(uv.x, uv.y);
            float tint = 0.35 * (1.0 - smoothstep(0.0, 0.3, uv.y)) + 0.12 * vnoise(vec2(uv.x * 6.0, uv.y * 9.0 + Time * 0.3));
            vec3 white = mix(FOAM, FOAM_SHADE, tint);
            gl_FragColor = vec4(light_by(white, vec3(0.0, 0.0, 1.0), false, 1.0, 0.0), foam * 0.95);
            return;
        }
        if (data.x > 5.5 && data.x < 6.5) {
            float foam = water_paint(uv, data.y).a;
            gl_FragColor = vec4(light_by(FOAM, vec3(0.0, 0.0, 1.0), false, 1.0, 0.0), foam);
            return;
        }
        vec2 at = uv;
        if (data.x < 3.5 && data.y > 9.5) {
            float ripple = sin(at.y * 300.0 + Time * 1.6) + 0.5 * sin(at.y * 710.0 - Time * 2.1);
            float shove = ripple * (data.y - 10.0);
            vec2 span = (screen - Plane.xy) / Plane.zw;
            vec2 cell = vec2(span.x - span.y, -span.x - span.y) * 0.5;
            vec2 push = wake_push(cell);
            shove += (push.x - push.y) * Plane.z * (data.y - 10.0) / WOBBLE_PX;
            float left = data.z * 2.0;
            float right = -data.w;
            float room = min(uv.x - left, right - uv.x) / max(right - left, 0.0001);
            at.x += shove * smoothstep(0.0, 0.2, room);
        }
        vec4 sprite = color * texture2D(Texture, at);
        vec3 lit;
        if (data.x > 7.5) {
            float left = data.y;
            float right = data.z * 2.5;
            vec3 n = normalize(vec3(right, -left, max(1.0 - left - right, 0.0)) + vec3(0.0, 0.0, 0.0001));
            lit = light_by(sprite.rgb, n, false, (data.x - 8.0) * 8.0, FIRE_HEAT);
        } else if (data.x > 0.5 && data.x < 1.5) {
            lit = sprite.rgb;
        } else {
            lit = shade(sprite.rgb, uv, data.x > 1.5 && data.x < 2.5, data.x > 2.5 && data.x < 3.5);
        }
        gl_FragColor = vec4(lit, sprite.a);
    }
}"#;

/// The fragment stage that paints with the values of `config`.
pub(super) fn fragment(config: &SceneConfig) -> String {
    format!("{INPUTS}{}{BODY}", constants(config))
}

/// The values of `config` as GLSL constants.
fn constants(config: &SceneConfig) -> String {
    let (light, water) = (&config.light, &config.water);
    let numbers = [
        ("AMBIENT", light.ambient),
        ("MOON_RIM", light.moon_rim),
        ("MOON_RIM_GROUND", light.moon_rim_ground),
        ("FIRE_SHAPING", light.fire_shaping),
        ("AIM_RANGE", config.lights.aim_range),
        ("FIRE_TINT", light.fire_tint),
        ("FIRE_HEAT", light.fire_heat),
        ("FIRE_HEAT_SHEET", light.fire_heat_sheet),
        ("WATER_TILT", water.tilt),
        ("GLINT", water.glint),
        ("DEEP_REACH", water.deep_reach),
        ("FOAM_REACH", water.foam_reach),
        ("WOBBLE_PX", config.ripple.max(0.001)),
    ]
    .map(|(name, value)| format!("const float {name} = {value:?};\n"));
    let vectors = [
        ("MOON_DIR", light.moon_direction),
        ("MOON_TINT", light.moon_colour),
        ("FIRE_COLOUR", light.fire_colour),
        ("COLD_COLOUR", light.cold_colour),
        ("SHALLOW", water.shallow),
        ("MIDDLE", water.middle),
        ("DEEP", water.deep),
        ("LINES", water.lines),
        ("FOAM", water.foam),
        ("FOAM_SHADE", water.foam_shade),
        ("GLINT_COLOUR", water.glint_colour),
    ]
    .map(|(name, value)| format!("const vec3 {name} = {};\n", glsl_vec3(value)));
    numbers.concat() + &vectors.concat()
}

#[cfg(test)]
#[path = "shader.test.rs"]
mod tests;

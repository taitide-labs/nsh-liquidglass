//! Native WGSL optical shaders: 1:1 Liquid Glass lens, page gather ripple, and screen sweep.

use std::sync::OnceLock;

use nsh_core::shader::{Shader, ShaderError, UniformValue};

/// Core Liquid Glass WGSL fragment shader.
///
/// Faithfully implements the upstream `engine.ts` optics on NSH's live GPU backdrop:
/// - Rounded-box SDF with smooth-union droplets (`drop0..drop3`) and optional blob neck.
/// - Bevel height field `t = pow(-d / bevel, 1/1.4)`, `h = sqrt(1 - (1 - t)^2)` and
///   finite-difference normal (`42.0 * scale`).
/// - Three refraction modes: Edge (chromatic split), Bezel (Glisse 7-tap RGB dispersion +
///   diagonal rim shine), and Radial (clamped inward card pull + 32-tap golden-angle frost).
/// - sRGB `dim(k) = pow(k, 1/2.2)` top reflection, 3-band inner shading, Fresnel^6,
///   studio/cursor rim highlight, luminance-preserving press glow, pointer light, warm caustic,
///   hairline border, and dual-offset soft drop shadow.
/// - Zero `nsh.time` reads: `Shader::animated() == false` (zero idle GPU polling).
pub const LENS_WGSL: &str = r#"
struct Uniforms {
    shape: vec4f,
    optics: vec4f,
    frost: vec4f,
    light: vec4f,
    accent: vec4f,
    shadow: vec4f,
    surface: vec4f,
    tint: vec4f,
    border: vec4f,
    border_dim: vec4f,
    glow: vec4f,
    pointer: vec4f,
    drop0: vec4f,
    drop1: vec4f,
    drop2: vec4f,
    drop3: vec4f,
    blob: vec4f,
    blob_shape: vec4f,
    anim_glow: f32,
    anim_clear: f32,
    anim_merge: f32,
    anim_mirror: f32,
}

fn dim1(k: f32) -> f32 {
    return pow(clamp(k, 0.0, 1.0), 1.0 / 2.2);
}

fn dim3(k: vec3f) -> vec3f {
    return pow(clamp(k, vec3f(0.0), vec3f(1.0)), vec3f(1.0 / 2.2));
}

fn round_rect(p: vec2f, b: vec2f, r: f32) -> f32 {
    let rad = min(r, min(b.x, b.y));
    let q = abs(p) - b + vec2f(rad);
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - rad;
}

fn melt(a: f32, b: f32, k: f32) -> f32 {
    let kk = max(k, 1e-3);
    let h = clamp(0.5 + 0.5 * (a - b) / kk, 0.0, 1.0);
    return mix(a, b, h) - kk * h * (1.0 - h);
}

fn body_sdf(p: vec2f, half: vec2f) -> f32 {
    let body_center = vec2f(uniforms.shape.z, 0.0);
    var d = round_rect(p - body_center, half, uniforms.shape.x);
    let merge_t = clamp(uniforms.anim_merge, 0.0, 1.0);
    let bridge_boost = 4.0 * merge_t * (1.0 - merge_t) * 7.5;
    if (uniforms.drop0.z > 0.0) {
        let pos0 = mix(uniforms.drop0.xy, body_center + vec2f(half.x * 0.5, 0.0), merge_t);
        let rad0 = uniforms.drop0.z * (1.0 - 0.18 * merge_t);
        let c0 = length(p - pos0) - rad0;
        d = melt(c0, d, uniforms.drop0.w + bridge_boost);
    }
    if (uniforms.drop1.z > 0.0) {
        let pos1 = mix(uniforms.drop1.xy, body_center + vec2f(half.x * 0.35, 0.0), merge_t);
        let rad1 = uniforms.drop1.z * (1.0 - 0.25 * merge_t);
        let c1 = length(p - pos1) - rad1;
        d = melt(c1, d, uniforms.drop1.w + bridge_boost);
    }
    if (uniforms.drop2.z > 0.0) {
        let pos2 = mix(uniforms.drop2.xy, body_center + vec2f(half.x * 0.2, 0.0), merge_t);
        let rad2 = uniforms.drop2.z * (1.0 - 0.35 * merge_t);
        let c2 = length(p - pos2) - rad2;
        d = melt(c2, d, uniforms.drop2.w + bridge_boost);
    }
    if (uniforms.drop3.z > 0.0) {
        let pos3 = mix(uniforms.drop3.xy, body_center, merge_t);
        let rad3 = uniforms.drop3.z * (1.0 - 0.45 * merge_t);
        let c3 = length(p - pos3) - rad3;
        d = melt(c3, d, uniforms.drop3.w + bridge_boost);
    }
    if (uniforms.blob_shape.y > 0.0) {
        var k = uniforms.blob_shape.y;
        if (uniforms.blob_shape.w > 0.0) {
            let n = (p.x - uniforms.blob_shape.z) / uniforms.blob_shape.w;
            k = k * exp(0.2 - sqrt(n * n + 0.04));
        }
        let b = round_rect(p - uniforms.blob.xy, uniforms.blob.zw, uniforms.blob_shape.x);
        d = melt(b, d, k);
    }
    return d;
}

fn bevel_height(p: vec2f, half: vec2f, bevel: f32) -> f32 {
    let d = body_sdf(p, half);
    let t = pow(clamp(-d / max(bevel, 1e-3), 0.0, 1.0), 1.0 / 1.4);
    let omt = 1.0 - t;
    return sqrt(max(1.0 - omt * omt, 0.0));
}

fn sample_bg(local_pt: vec2f, canvas_half: vec2f) -> vec3f {
    let uv = (local_pt + canvas_half) / max(nsh.size, vec2f(1e-4));
    let c = sample_backdrop(uv);
    return c.rgb + (1.0 - c.a) * uniforms.surface.rgb;
}

fn radial_ratio(d: f32, half: vec2f) -> f32 {
    let span = max(min(half.x, half.y) * uniforms.frost.w / 0.35, 1.0);
    return clamp(1.0 - abs(d) / span, 0.0, 1.0);
}

fn radial_bend(q: vec2f, d: f32, half: vec2f) -> vec2f {
    let c = q - vec2f(uniforms.shape.z, 0.0);
    let k = pow(radial_ratio(d, half), uniforms.frost.z) * smoothstep(1.5, -0.5, d);
    let max_pull = min(half.x, half.y) * 0.14;
    let pull = min(uniforms.optics.x, max_pull);
    return -c / max(length(c), 1e-4) * k * pull;
}

fn frosted_spiral(center_pt: vec2f, canvas_half: vec2f, sigma: f32) -> vec3f {
    var sum = vec3f(0.0);
    var total = 0.0;
    let inv_two_s2 = -0.5 / max(sigma * sigma, 1e-3);
    for (var i = 0; i < 32; i = i + 1) {
        let f = f32(i) + 0.5;
        let r = sqrt(f / 32.0) * 2.5 * sigma;
        let a = f * 2.39996323;
        let w = exp(r * r * inv_two_s2);
        let offset = vec2f(cos(a), sin(a)) * r;
        sum = sum + sample_bg(center_pt + offset, canvas_half) * w;
        total = total + w;
    }
    return sum / max(total, 1e-4);
}

fn frosted_radial(q: vec2f, dq: f32, half: vec2f, canvas_half: vec2f, sigma: f32) -> vec3f {
    var sum = vec3f(0.0);
    var total = 0.0;
    let inv_two_s2 = -0.5 / max(sigma * sigma, 1e-3);
    for (var i = 0; i < 32; i = i + 1) {
        let f = f32(i) + 0.5;
        let r = sqrt(f / 32.0) * 2.5 * sigma;
        let a = f * 2.39996323;
        let t = q + vec2f(cos(a), sin(a)) * r;
        let dt = body_sdf(t, half);
        let w = exp(r * r * inv_two_s2) * step(dt, 0.0);
        sum = sum + sample_bg(t + radial_bend(t, dt, half), canvas_half) * w;
        total = total + w;
    }
    if (total > 1e-4) {
        return sum / total;
    }
    return sample_bg(q + radial_bend(q, dq, half), canvas_half);
}

fn bent_rgb(base_pt: vec2f, bend: vec2f, split: f32, half: vec2f) -> vec3f {
    let r = sample_bg(base_pt + bend * (1.0 + split), half).r;
    let g = sample_bg(base_pt + bend, half).g;
    let b = sample_bg(base_pt + bend * (1.0 - split), half).b;
    return vec3f(r, g, b);
}

fn bezel_seven_tap(base_pt: vec2f, spread: vec2f, half: vec2f) -> vec3f {
    let a = sample_bg(base_pt + spread, half);
    let b = sample_bg(base_pt + spread * 0.6667, half);
    let c = sample_bg(base_pt + spread * 0.3333, half);
    let d = sample_bg(base_pt, half);
    let f = sample_bg(base_pt - spread * 0.3333, half);
    let g = sample_bg(base_pt - spread * 0.6667, half);
    let k = sample_bg(base_pt - spread, half);
    return vec3f(
        (a.r + b.r * 0.6667 + c.r * 0.3333) * 0.5,
        (b.g * 0.3333 + c.g * 0.6667 + d.g + f.g * 0.6667 + g.g * 0.3333) / 3.0,
        (f.b * 0.3333 + g.b * 0.6667 + k.b) * 0.5
    );
}

fn shade(uv: vec2f) -> vec4f {
    let size = max(nsh.size, vec2f(1.0));
    let canvas_half = size * 0.5;
    let ov = max(uniforms.shadow.w, 0.0);
    let glass_size = max(size - vec2f(2.0 * ov), vec2f(2.0));
    let half = glass_size * 0.5;
    let pt = uv * size;
    let local = pt - canvas_half;
    let scale = max(min(glass_size.x, glass_size.y) / 120.0, 0.25);
    let device_px = 1.0 / max(nsh.scale, 1.0);
    let bevel = clamp(uniforms.shape.y * scale, 1.5, min(half.x, half.y));
    let clear_t = clamp(uniforms.anim_clear, 0.0, 1.0);
    let dyn_refract = uniforms.optics.x * (1.0 + 0.55 * clear_t);
    let dyn_magnify = uniforms.optics.y + 0.16 * clear_t;
    let dyn_disp = uniforms.optics.z * (1.0 + 0.65 * clear_t);

    let dist = body_sdf(local, half);
    let ny = local.y / max(half.y, 1.0);
    let nx = (local.x - uniforms.shape.z) / max(half.x, 1.0);

    let v_fade = smoothstep(-0.1, 0.9, ny) * 0.92 + 0.08;
    let outside = smoothstep(-4.0 * scale, 14.0 * scale, dist);
    let sh_soft = max(uniforms.shadow.y, 1.0);
    let sh_off = uniforms.shadow.z;
    let near_sh = 1.0 - smoothstep(-6.0 * scale, sh_soft, body_sdf(local - vec2f(0.0, sh_off), half));
    let far_sh = 1.0 - smoothstep(-10.0 * scale, sh_soft * 1.5, body_sdf(local - vec2f(0.0, sh_off * 1.6), half));
    let edge_dist_x = min(pt.x, size.x - pt.x);
    let edge_dist_y = min(pt.y, size.y - pt.y);
    let canvas_fade = smoothstep(0.0, max(min(12.0, ov), 1.0), min(edge_dist_x, edge_dist_y));
    let sh = clamp((near_sh + far_sh) * uniforms.shadow.x * v_fade * outside, 0.0, 0.85) * canvas_fade;
    let outside_col = vec4f(0.0, 0.0, 0.0, 1.0 - dim1(1.0 - sh));

    let aa = max(device_px * 0.85, 0.35);
    let mask = 1.0 - smoothstep(-aa, aa, dist);
    if (mask <= 0.0) {
        return outside_col;
    }

    let eps = max(1.25 * scale, 0.45);
    let h = bevel_height(local, half, bevel);
    let gx = (bevel_height(local + vec2f(eps, 0.0), half, bevel) - h) / eps;
    let gy = (bevel_height(local + vec2f(0.0, eps), half, bevel) - h) / eps;
    let normal = normalize(vec3f(-vec2f(gx, gy) * 42.0 * scale, 1.0));
    let depth = clamp(1.0 - h, 0.0, 1.0);
    let edge_band = max(uniforms.frost.w, 0.05);
    let edge = 1.0 - smoothstep(0.0, bevel * edge_band, -dist);
    let dx = body_sdf(local + vec2f(eps, 0.0), half) - dist;
    let dy = body_sdf(local + vec2f(0.0, eps), half) - dist;
    let dir = normalize(vec2f(dx, dy) + vec2f(1e-6));

    var glass = uniforms.surface.rgb;
    let mode = uniforms.shape.w;
    let textured = uniforms.surface.w;
    let frost_blur = uniforms.frost.x;
    let frost_mix = uniforms.frost.y;
    let bend_curve = max(uniforms.frost.z, 0.1);

    if (textured > 0.5 && mode > 0.5 && mode < 1.5) {
        let bx = clamp(-dist / bevel, 0.0, 1.0);
        let pull = dyn_refract * (1.0 - sqrt(max((2.0 - bx) * bx, 0.0)));
        let zoom = max(1.0 + dyn_magnify, 0.5);
        let base_pt = vec2f(uniforms.shape.z, 0.0) + (local - vec2f(uniforms.shape.z, 0.0)) / zoom - dir * pull;
        let spread = dir * pull * dyn_disp;
        if (frost_blur > 0.0 && clear_t < 0.85) {
            let fr = frosted_spiral(base_pt, canvas_half, frost_blur);
            let sharp = bezel_seven_tap(base_pt, spread, canvas_half);
            glass = mix(fr, sharp, clear_t);
        } else if (dot(spread, spread) >= 0.04) {
            glass = bezel_seven_tap(base_pt, spread, canvas_half);
        } else {
            glass = sample_bg(base_pt, canvas_half);
        }
    } else if (textured > 0.5 && mode >= 1.5) {
        if (frost_blur > 0.0) {
            let fr = frosted_radial(local, dist, half, canvas_half, frost_blur);
            if (frost_mix < 0.999) {
                let sharp = bent_rgb(local, radial_bend(local, dist, half), dyn_disp * 0.35, canvas_half);
                glass = mix(sharp, fr, frost_mix);
            } else {
                glass = fr;
            }
        } else {
            glass = bent_rgb(local, radial_bend(local, dist, half), dyn_disp * 0.35, canvas_half);
        }
    } else if (textured > 0.5) {
        let magnified = local / (dyn_magnify * h + 1.0);
        let bend = -dir * dyn_refract * pow(edge, bend_curve);
        let split = dyn_disp * 0.35;
        if (frost_blur > 0.0 && clear_t < 0.85) {
            let fr = frosted_spiral(magnified + bend, canvas_half, frost_blur);
            let sharp = bent_rgb(magnified, bend, split, canvas_half);
            glass = mix(mix(sharp, fr, frost_mix), sharp, clear_t);
        } else {
            glass = bent_rgb(magnified, bend, split, canvas_half);
        }
    } else {
        glass = mix(uniforms.surface.rgb, uniforms.tint.rgb, 1.0 - edge * uniforms.tint.w);
    }

    let sat = uniforms.accent.w;
    if (abs(sat - 1.0) > 1e-3) {
        let lum = dot(glass, vec3f(0.2126, 0.7152, 0.0722));
        glass = max(mix(vec3f(lum), glass, sat), vec3f(0.0));
    }

    let top_refl = uniforms.light.w;
    let top_val = (1.0 - smoothstep(-0.05, 0.75, ny)) * (1.0 - nx * 0.12) * top_refl * 0.6 + 0.02 * top_refl;
    glass = glass * dim3(vec3f(1.0) - vec3f(1.0, 1.0, 0.72) * top_val);

    let frost_cover = uniforms.optics.w * (1.0 - 0.92 * clear_t);
    glass = mix(glass, uniforms.tint.rgb, frost_cover * step(0.5, textured));

    let up = clamp(-dir.y, 0.0, 1.0);
    let right = clamp(dir.x, 0.0, 1.0);
    let left = clamp(-dir.x, 0.0, 1.0);
    let down = clamp(dir.y, 0.0, 1.0);
    let inner = uniforms.light.z;
    let inner_band = smoothstep(bevel * -0.19, bevel * -0.024, dist);
    glass = glass * dim1(1.0 - inner_band * (up + left * 0.6 + right * 0.3 + down * 0.15) * inner * 2.2);
    let deep_band = smoothstep(bevel * -0.73, bevel * -0.13, dist);
    glass = glass * dim1(1.0 - deep_band * left * inner * 2.0);
    let hx = (dist + bevel * 0.45) / max(bevel * 0.26, 0.5);
    let ring = exp(-hx * hx);
    glass = glass * dim1(1.0 - ring * (right * 0.9 + up * 0.5 + left * 0.4 + down * 0.3) * inner * 1.5);

    let fresnel = pow(clamp(1.0 - normal.z, 0.0, 1.0), 6.0);
    let rim_w = max(device_px * 1.1, scale) * max(uniforms.accent.y, 0.5);
    let rim_line = 1.0 - smoothstep(0.0, rim_w * 1.6, abs(dist + rim_w * 1.8));
    let fall = exp(-(local.y / (30.0 * scale)) * (local.y / (30.0 * scale)));
    let studio = right * right * fall * 0.9 + down * down * 0.2 + left * left * 0.55;
    let ldir = normalize(uniforms.border_dim.yz + vec2f(1e-5, 0.0));
    let lcos = dot(dir, ldir);
    let facing = clamp(lcos, 0.0, 1.0);
    let away = clamp(-lcos, 0.0, 1.0);
    let aimed = facing * facing * 0.9 + away * away * 0.55;
    let lean = uniforms.border_dim.w * 0.4;
    let rim_dir = mix(studio, aimed, lean);
    let front = mix(right, facing, lean);
    let rim_amt = uniforms.light.x;
    glass = glass + vec3f(1.0) * (rim_line * rim_dir * rim_amt + fresnel * front * uniforms.light.y * step(0.001, rim_amt));

    let mirror_amt = uniforms.anim_mirror * step(0.5, textured) * (1.0 - frost_cover);
    if (mirror_amt > 0.01) {
        let into = clamp(-dist / max(bevel * 0.65, 1.0), 0.0, 1.0);
        if (into < 1.0) {
            let reach = max(bevel * 1.15, 8.0) * (1.0 - into);
            let rim_at = local - dir * dist;
            let inside = min(half.x, half.y);
            var seen = vec3f(0.0);
            var under = vec3f(0.0);
            for (var mi = 0; mi < 3; mi = mi + 1) {
                let ahead = reach * (0.4 + 0.3 * f32(mi));
                let wt = select(0.35, 0.3, mi == 2);
                seen = seen + sample_bg(rim_at + dir * ahead, canvas_half) * wt;
                under = under + sample_bg(rim_at - dir * min(ahead, inside), canvas_half) * wt;
            }
            let differs = (seen - under) * 1.45;
            let much = min(max(max(abs(differs.r), abs(differs.g)), abs(differs.b)), 1.0);
            let hue = differs / max(much, 1e-4);
            let m_band = pow(1.0 - into, 2.2) * 0.35 * smoothstep(0.0, rim_w * 1.8, -dist);
            let m_strength = min(max(rim_line * 0.55, m_band), 1.0) * much * mirror_amt;
            glass = glass * (vec3f(1.0) - max(-hue, vec3f(0.0)) * m_strength * 0.45);
            glass = glass + max(clamp(under + hue, vec3f(0.0), vec3f(1.0)) - glass, vec3f(0.0)) * m_strength;
        }
    }

    let total_glow = uniforms.glow.w + max(uniforms.anim_glow, 0.0);
    if (total_glow > 0.0) {
        let glow_r = max(uniforms.glow.z, max(half.x, half.y) * 1.15);
        let gd = (local - uniforms.glow.xy) / max(glow_r, 1.0);
        let glow_here = total_glow * exp(-dot(gd, gd));
        let glass_l = max(dot(glass, vec3f(0.2126, 0.7152, 0.0722)), 1e-4);
        glass = glass * (pow(glass_l, 1.0 / (1.0 + glow_here)) / glass_l);
    }

    if (uniforms.pointer.w > 0.0) {
        let white = uniforms.pointer.w * max(1.0 - length(local - uniforms.pointer.xy) / max(uniforms.pointer.z, 1e-3), 0.0);
        if (white > 0.0) {
            glass = mix(glass, vec3f(1.0), min(white, 1.0));
        }
    }

    glass = glass + vec3f(1.0, 0.92, 0.86) * smoothstep(0.72, 0.98, depth) * down * uniforms.accent.x;

    let b_width = uniforms.border_dim.x;
    if (b_width > 0.0 && uniforms.border.w > 0.0) {
        let line_mask = smoothstep(-b_width - aa, -b_width + aa, dist) * uniforms.border.w;
        glass = mix(glass, uniforms.border.rgb, line_mask);
    }

    if (uniforms.accent.z > 0.0) {
        let to_light = abs(dir.x + dir.y);
        let along = max(-dist, 0.0) / (1.22 * sqrt(max(1.0, to_light)));
        if (along < 1.0) {
            glass = mix(glass, vec3f(1.0), uniforms.accent.z * pow(min(1.0, to_light), 1.5) * (1.0 - pow(along, 1.5)));
        }
    }

    return mix(outside_col, vec4f(clamp(glass, vec3f(0.0), vec3f(1.0)), 1.0), mask);
}
"#;

/// Page-gather and ripple WGSL screen effect (`glass-gather.ts`) for Toast arrival & sweep anticipation.
pub const GATHER_WGSL: &str = r#"
struct Uniforms {
    origin: vec4f,
    params: vec4f,
}

fn shade(uv: vec2f) -> vec4f {
    let size = max(nsh.size, vec2f(1.0));
    let pt = uv * size;
    let delta = uniforms.origin.xy - pt;
    let dist = length(delta);
    let span = max(uniforms.origin.z, 40.0);
    let dir = delta / max(dist, 1e-4);

    let pull = uniforms.origin.w;
    let move_px = dir * pull * 0.16 * span * exp(-dist / (1.15 * span));

    let ring_r = uniforms.params.x * span;
    let tight = max(uniforms.params.y, 8.0);
    let u = (dist - ring_r) / tight;
    let crest = exp(-u * u);
    let trough = exp(-((u + 2.6) / 1.4) * ((u + 2.6) / 1.4));
    let wave_px = dir * (crest * 22.0 - trough * 8.0) * uniforms.params.z;

    let total_shift = (move_px + wave_px) / size;
    let split = dir * (crest * uniforms.params.w * uniforms.params.z) / size;

    let r = sample_content(uv + total_shift + split).r;
    let g = sample_content(uv + total_shift).g;
    let b = sample_content(uv + total_shift - split).b;
    let a = sample_content(uv + total_shift).a;
    return vec4f(r, g, b, max(a, 1.0));
}
"#;

/// Full-screen liquid sweep transition WGSL shader (`glass-sweep.ts`) with OKLCH cosine palette band.
pub const SWEEP_WGSL: &str = r#"
struct Uniforms {
    sweep: vec4f,
    palette_a: vec4f,
    palette_b: vec4f,
    progress: f32,
}

fn cosine_band(t: f32) -> vec3f {
    let phase = 6.2831853 * (t * 0.85 + 0.12);
    return clamp(uniforms.palette_a.rgb + uniforms.palette_b.rgb * cos(phase + vec3f(0.0, 1.05, 2.1)), vec3f(0.0), vec3f(1.0));
}

fn shade(uv: vec2f) -> vec4f {
    let dir = uniforms.sweep.xy;
    let progress = max(uniforms.sweep.z, uniforms.progress);
    let width = max(uniforms.sweep.w, 0.05);

    let proj = dot(uv - vec2f(0.5), dir) + 0.5;
    let front = mix(-width, 1.0 + width, progress);
    let signed_d = proj - front;

    let band = exp(-(signed_d * signed_d) / (width * width * 0.35));
    let refract_uv = uv + dir * (band * 0.032);
    let split = dir * (band * 0.008);

    let r = sample_content(refract_uv + split).r;
    let g = sample_content(refract_uv).g;
    let b = sample_content(refract_uv - split).b;
    let base = vec3f(r, g, b);

    let tint = cosine_band(clamp(signed_d / width * 0.5 + 0.5, 0.0, 1.0));
    let lift = band * 0.32 * uniforms.palette_a.w;
    let color = mix(base, tint, lift) + vec3f(band * 0.14 * uniforms.palette_b.w);
    return vec4f(clamp(color, vec3f(0.0), vec3f(1.0)), 1.0);
}
"#;

static LENS_SHADER: OnceLock<Result<Shader, String>> = OnceLock::new();
static GATHER_SHADER: OnceLock<Result<Shader, String>> = OnceLock::new();
static SWEEP_SHADER: OnceLock<Result<Shader, String>> = OnceLock::new();

/// Compiles and caches the core Liquid Glass lens WGSL shader.
///
/// # Errors
/// Returns a [`ShaderError`] if WGSL compilation fails.
pub fn compile_lens_shader() -> Result<Shader, ShaderError> {
    Shader::compile(LENS_WGSL)
}

/// Compiles and caches the page gather ripple WGSL shader.
///
/// # Errors
/// Returns a [`ShaderError`] if WGSL compilation fails.
pub fn compile_gather_shader() -> Result<Shader, ShaderError> {
    Shader::compile(GATHER_WGSL)
}

/// Compiles and caches the full-screen sweep transition WGSL shader.
///
/// # Errors
/// Returns a [`ShaderError`] if WGSL compilation fails.
pub fn compile_sweep_shader() -> Result<Shader, ShaderError> {
    Shader::compile(SWEEP_WGSL)
}

/// Returns a cloned handle to the globally cached lens shader.
pub fn lens_shader() -> Option<Shader> {
    LENS_SHADER
        .get_or_init(|| compile_lens_shader().map_err(|e| e.to_string()))
        .as_ref()
        .ok()
        .cloned()
}

/// Returns a cloned handle to the globally cached gather shader.
pub fn gather_shader() -> Option<Shader> {
    GATHER_SHADER
        .get_or_init(|| compile_gather_shader().map_err(|e| e.to_string()))
        .as_ref()
        .ok()
        .cloned()
}

/// Returns a cloned handle to the globally cached sweep shader.
pub fn sweep_shader() -> Option<Shader> {
    SWEEP_SHADER
        .get_or_init(|| compile_sweep_shader().map_err(|e| e.to_string()))
        .as_ref()
        .ok()
        .cloned()
}

/// Converts a 4-float array into an NSH shader [`UniformValue`].
#[must_use]
pub fn vec4_uniform(v: [f32; 4]) -> UniformValue {
    UniformValue::from(v)
}

// Final Rendering's path tracer: rays marched through the carved height grid's max-height
// pyramid, lit by a sun (an area light: soft shadows) and a sky (its blocked share is the
// ambient occlusion), with one bounce of light off the material. `trace` adds a batch of
// samples to each pixel of a tile; `measure` works out how much grain is left.
//
// Every function that gives a value ends in a plain return (Windows' shader compiler
// refuses one that returns only from inside an if), and every loop has a fixed bound.

struct Scene {
    // the grid: cells across and up, the pyramid's levels, whether cells are painted
    grid: vec4<u32>,
    // the lowest underside and highest top (cells), a cell's edge (mm), the picture's seed
    // (a whole number: each turntable frame its own)
    heights: vec4<f32>,
    // the camera, mm: the middle it is fitted round (w: the eye's distance from it, 0 for no
    // perspective), the picture's right (w: half the shorter side, on the middle's plane),
    // up (w: slid right) and the way it looks (w: slid up)
    middle: vec4<f32>,
    right: vec4<f32>,
    up: vec4<f32>,
    forward: vec4<f32>,
    // the whole picture's width and height, and this tile's left and top
    image: vec4<u32>,
    // the tile's width and height, the samples taken before this batch, and this batch's
    batch: vec4<u32>,
    // towards the sun (w: the cosine of its radius), its light (w: the bounding sphere's
    // radius, mm), the sky straight up and at the horizon
    sun: vec4<f32>,
    sun_colour: vec4<f32>,
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    // the material's colour, linear (w: 0 wood, 1 plain, 2 plastic, 3 metal), and its shine:
    // specular share, gloss, deepening power, scale
    colour: vec4<f32>,
    shine: vec4<f32>,
    // wood grain, as surface.wgsl: two drifts along it, two bunchings across, then its
    // sharpness, its shift for each mm down, its spacing and its depth (0: no grain)
    drifts: vec4<f32>,
    bunches: vec4<f32>,
    grain: vec4<f32>,
    // each level of the pyramid: cells across and up, where it starts
    levels: array<vec4<u32>, 16>,
};

@group(0) @binding(0) var<uniform> scene: Scene;
// the pyramid's highest tops and lowest undersides, in cells, level after level
@group(0) @binding(1) var<storage, read> tops: array<f32>;
@group(0) @binding(2) var<storage, read> unders: array<f32>;
// each cell's paint, 0x01RRGGBB in sRGB (0: none)
@group(0) @binding(3) var<storage, read> paint: array<u32>;
// each pixel of the tile: the light summed (w: how many samples met material)
@group(0) @binding(4) var<storage, read_write> light: array<vec4<f32>>;
// the sums of its mapped brightness and of that squared
@group(0) @binding(5) var<storage, read_write> moments: array<vec2<f32>>;
// what its middle ray met: normal and depth (mm, huge for nothing), then albedo and 1 for a hit
@group(0) @binding(6) var<storage, read_write> surface: array<vec4<f32>>;
// each `measure` workgroup's sum of its pixels' grain, and how many show material
@group(0) @binding(7) var<storage, read_write> sums: array<vec2<f32>>;

const EMPTY: f32 = -1.0e29;
const NOTHING: f32 = 1.0e30;
const PI: f32 = 3.141592653589793;
const TAU: f32 = 6.283185307179586;
// as march.rs
const MOST_STEPS: u32 = 8192u;
const MOST_A_BATCH: u32 = 16u;
// how far off a surface a ray from it starts, cells
const LIFT: f32 = 0.02;
// the brightest one sample may be: a rare glint cannot hold the warm-up up
const BRIGHTEST: f32 = 16.0;

struct Hit {
    t: f32,
    column: u32,
    row: u32,
    // 0 top, 1 underside, 2..5 a side facing -x, +x, -y, +y
    face: u32,
    found: bool,
};

// ---- the march, the twin of march.rs ----

fn nudge(t: f32) -> f32 {
    return t + 2.0e-3 + abs(t) * 1.0e-6;
}

// the span of the ray inside the box lo..hi: start, end, the axis it came in through (3:
// it starts inside), and 1 if it meets the box at all
fn clip_box(o: vec3<f32>, d: vec3<f32>, lo: vec3<f32>, hi: vec3<f32>) -> vec4<f32> {
    var near = -NOTHING;
    var far = NOTHING;
    var axis = 3.0;
    var ok = 1.0;
    for (var a = 0u; a < 3u; a++) {
        if d[a] == 0.0 {
            if o[a] < lo[a] || o[a] > hi[a] {
                ok = 0.0;
            }
        } else {
            let t0 = (lo[a] - o[a]) / d[a];
            let t1 = (hi[a] - o[a]) / d[a];
            if min(t0, t1) > near {
                near = min(t0, t1);
                axis = f32(a);
            }
            far = min(far, max(t0, t1));
        }
    }
    if near < 0.0 {
        near = 0.0;
        axis = 3.0;
    }
    if near > far {
        ok = 0.0;
    }
    return vec4<f32>(near, far, axis, ok);
}

// how far along the ray it leaves cell `cell` (of `size` cells) across one axis
fn exit_along(at: f32, d: f32, cell: u32, size: f32) -> f32 {
    var out = NOTHING;
    if d > 0.0 {
        out = (f32(cell + 1u) * size - at) / d;
    } else if d < 0.0 {
        out = (f32(cell) * size - at) / d;
    }
    return out;
}

// the first column the ray from `o` along unit `d` (cells) meets
fn march(o: vec3<f32>, d: vec3<f32>) -> Hit {
    var hit: Hit;
    hit.found = false;
    let base = scene.levels[0];
    let lo = vec3<f32>(0.0, 0.0, scene.heights.x);
    let hi = vec3<f32>(f32(base.x), f32(base.y), scene.heights.y);
    let clipped = clip_box(o, d, lo, hi);
    if clipped.w == 0.0 || scene.heights.y < scene.heights.x {
        return hit;
    }
    var t = clipped.x;
    let end = clipped.y;
    var axis = u32(clipped.z);
    // where the ray last crossed into a cell, before the nudge past its edge
    var crossed = t;
    let top = scene.grid.z - 1u;
    var level = top;
    for (var i = 0u; i < MOST_STEPS; i++) {
        if t > end {
            break;
        }
        let at = o + d * t;
        let l = scene.levels[level];
        let size = f32(1u << level);
        let column = u32(clamp(i32(floor(at.x / size)), 0, i32(l.x) - 1));
        let row = u32(clamp(i32(floor(at.y / size)), 0, i32(l.y) - 1));
        let tx = t + exit_along(at.x, d.x, column, size);
        let ty = t + exit_along(at.y, d.y, row, size);
        var leave = end;
        var across = 3u;
        if tx < leave {
            leave = tx;
            across = 0u;
        }
        if ty < leave {
            leave = ty;
            across = 1u;
        }
        let k = l.z + row * l.x + column;
        let high = tops[k];
        let low = unders[k];
        let za = o.z + d.z * t;
        let zb = o.z + d.z * leave;
        if min(za, zb) > high || max(za, zb) < low {
            crossed = leave;
            t = nudge(leave);
            axis = across;
            level = min(level + 1u, top);
            continue;
        }
        if level > 0u {
            level -= 1u;
            continue;
        }
        // the column itself, between its underside and its top
        var enter = t;
        var out = leave;
        var through_z = false;
        if d.z != 0.0 {
            let a = (low - o.z) / d.z;
            let b = (high - o.z) / d.z;
            if min(a, b) > enter {
                enter = min(a, b);
                through_z = true;
            }
            out = min(out, max(a, b));
        }
        if enter > out {
            crossed = leave;
            t = nudge(leave);
            axis = across;
            level = min(level + 1u, top);
            continue;
        }
        hit.found = true;
        hit.t = enter;
        hit.column = column;
        hit.row = row;
        if through_z || axis >= 2u {
            hit.face = select(1u, 0u, d.z < 0.0);
        } else {
            // met on its edge: where the ray crossed it, not the nudge past; the side faces
            // back the way the ray came
            hit.t = crossed;
            hit.face = 2u + axis * 2u + select(1u, 0u, d[axis] > 0.0);
        }
        break;
    }
    return hit;
}

// ---- the surface met ----

fn top_of(c: i32, r: i32, own: f32) -> f32 {
    let cc = clamp(c, 0, i32(scene.grid.x) - 1);
    let rr = clamp(r, 0, i32(scene.grid.y) - 1);
    let h = tops[u32(rr) * scene.grid.x + u32(cc)];
    return select(h, own, h <= EMPTY);
}

// the slope's normal at a cell's middle, from its neighbours either side
fn slope_normal(c: i32, r: i32, own: f32) -> vec3<f32> {
    let here = top_of(c, r, own);
    let dx = (top_of(c + 1, r, here) - top_of(c - 1, r, here)) * 0.5;
    let dy = (top_of(c, r + 1, here) - top_of(c, r - 1, here)) * 0.5;
    return normalize(vec3<f32>(-dx, -dy, 1.0));
}

// the top's normal at `p` (cells), blended between the four cell middles round it
fn smooth_normal(p: vec3<f32>, own: f32) -> vec3<f32> {
    let f = p.xy - vec2<f32>(0.5);
    let c0 = floor(f);
    let w = f - c0;
    let c = i32(c0.x);
    let r = i32(c0.y);
    let n = mix(
        mix(slope_normal(c, r, own), slope_normal(c + 1, r, own), w.x),
        mix(slope_normal(c, r + 1, own), slope_normal(c + 1, r + 1, own), w.x),
        w.y,
    );
    return normalize(n);
}

// the normal where `hit` met the material at `p` (cells): a real wall (a drop of more than
// a cell and a half, or the block's edge) faces straight out, a steep slope stays smooth
fn normal_at(hit: Hit, p: vec3<f32>) -> vec3<f32> {
    let own = tops[hit.row * scene.grid.x + hit.column];
    var n = vec3<f32>(0.0, 0.0, -1.0);
    if hit.face == 0u {
        n = smooth_normal(p, own);
    } else if hit.face >= 2u {
        let side = hit.face - 2u;
        let outward = select(1.0, -1.0, (side & 1u) == 0u);
        var face = vec3<f32>(outward, 0.0, 0.0);
        var c = i32(hit.column) + i32(outward);
        var r = i32(hit.row);
        if side >= 2u {
            face = vec3<f32>(0.0, outward, 0.0);
            c = i32(hit.column);
            r = i32(hit.row) + i32(outward);
        }
        n = face;
        let inside = c >= 0 && r >= 0 && c < i32(scene.grid.x) && r < i32(scene.grid.y);
        if inside {
            let beside = tops[u32(r) * scene.grid.x + u32(c)];
            if beside > EMPTY && beside > own - 1.5 {
                n = smooth_normal(p, own);
            }
        }
    }
    return n;
}

// ---- the material's colour: grain as surface.wgsl draws it, end grain on walls ----

fn waves(along: f32, pair: vec4<f32>, spacing: f32) -> f32 {
    return pair.x * spacing * sin(TAU * along / (pair.y * spacing))
        + pair.z * spacing * sin(TAU * along / (pair.w * spacing));
}

// how lit the wood is at `p` (mm): 1 between grain lines, 1 - depth on one
fn grain(p: vec3<f32>) -> f32 {
    let spacing = scene.grain.z;
    let across = p.y + waves(p.x, scene.drifts, spacing) + waves(p.y, scene.bunches, spacing)
        + scene.grain.y * p.z;
    let line = pow(0.5 + 0.5 * cos(TAU * across / spacing), scene.grain.x);
    return 1.0 - scene.grain.w * line;
}

// the growth rings on a face cut across the grain (a wall facing along x): arcs round a
// heart far under the board, darker, the end grain soaking up more finish
fn end_grain(p: vec3<f32>) -> f32 {
    let spacing = scene.grain.z;
    let heart = vec2<f32>(p.y + waves(p.z, scene.bunches, spacing), p.z + spacing * 12.0);
    let line = pow(0.5 + 0.5 * cos(TAU * length(heart) / spacing), scene.grain.x * 0.5);
    return (1.0 - scene.grain.w * 1.3 * line) * 0.78;
}

fn linear_from_gamma(rgb: vec3<f32>) -> vec3<f32> {
    let low = rgb / 12.92;
    let high = pow((rgb + 0.055) / 1.055, vec3<f32>(2.4));
    return select(high, low, rgb < vec3<f32>(0.04045));
}

// the colour of the material at `p` (mm) facing `n`, in cell (column, row), linear
fn albedo_at(column: u32, row: u32, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var colour = scene.colour.rgb;
    if scene.colour.w == 0.0 && scene.grain.w > 0.0 {
        // walls: side grain where they run along the grain, end grain across it
        let wall = 1.0 - smoothstep(0.35, 0.75, abs(n.z));
        let across = wall * abs(n.x);
        colour *= mix(grain(p), end_grain(p), across);
    }
    colour = pow(max(colour, vec3<f32>(0.0)), vec3<f32>(scene.shine.z)) * scene.shine.w;
    if scene.grid.w == 1u {
        let painted = paint[row * scene.grid.x + column];
        if (painted >> 24u) != 0u {
            let srgb = vec3<f32>(
                f32((painted >> 16u) & 255u),
                f32((painted >> 8u) & 255u),
                f32(painted & 255u),
            ) / 255.0;
            colour = linear_from_gamma(srgb);
        }
    }
    return clamp(colour, vec3<f32>(0.0), vec3<f32>(0.95));
}

// ---- random numbers and directions ----

fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn random(state: ptr<function, u32>) -> f32 {
    *state = pcg(*state);
    return f32(*state >> 8u) / 16777216.0;
}

// two directions square to `n` and to each other
fn basis(n: vec3<f32>) -> mat3x3<f32> {
    let s = select(-1.0, 1.0, n.z >= 0.0);
    let a = -1.0 / (s + n.z);
    let b = n.x * n.y * a;
    let t = vec3<f32>(1.0 + s * n.x * n.x * a, s * b, -s * n.x);
    let u = vec3<f32>(b, s + n.y * n.y * a, -n.y);
    return mat3x3<f32>(t, u, n);
}

// a direction round `axis` whose cosine with it is `cosine`, turned `turn` of the way round
fn around(axis: vec3<f32>, cosine: f32, turn: f32) -> vec3<f32> {
    let sine = sqrt(max(0.0, 1.0 - cosine * cosine));
    let phi = TAU * turn;
    return basis(axis) * vec3<f32>(cos(phi) * sine, sin(phi) * sine, cosine);
}

// a direction over `n`, more of them near `n` (as light falls on a matt surface)
fn cosine_weighted(n: vec3<f32>, state: ptr<function, u32>) -> vec3<f32> {
    let u = random(state);
    return around(n, sqrt(1.0 - u), random(state));
}

// a direction into the sun's disc
fn towards_sun(state: ptr<function, u32>) -> vec3<f32> {
    let cosine = 1.0 - random(state) * (1.0 - scene.sun.w);
    return around(scene.sun.xyz, cosine, random(state));
}

// a direction in a shiny reflection round `mirror`, tighter for a higher gloss
fn glossy(mirror: vec3<f32>, state: ptr<function, u32>) -> vec3<f32> {
    let cosine = pow(random(state), 1.0 / (scene.shine.y + 1.0));
    return around(mirror, cosine, random(state));
}

// ---- light ----

fn sky(d: vec3<f32>) -> vec3<f32> {
    var out = scene.horizon.rgb * 0.35;
    if d.z >= 0.0 {
        out = mix(scene.horizon.rgb, scene.zenith.rgb, sqrt(d.z));
    }
    return out;
}

// a mirror-like reflection's colour: the metal's own, else white
fn tint(albedo: vec3<f32>) -> vec3<f32> {
    return select(vec3<f32>(1.0), albedo, scene.colour.w == 3.0);
}

// the sun's light at `p` (cells) facing `n`, seen from `towards` (unit, towards the viewer)
fn direct(p: vec3<f32>, n: vec3<f32>, towards: vec3<f32>, albedo: vec3<f32>, state: ptr<function, u32>) -> vec3<f32> {
    var out = vec3<f32>(0.0);
    let l = towards_sun(state);
    let facing = dot(n, l);
    if facing > 0.0 && !march(p + n * LIFT, l).found {
        let ks = scene.shine.x;
        out = albedo * (1.0 - ks) * facing;
        if ks > 0.0 {
            let mirror = reflect(-l, n);
            let gloss = scene.shine.y;
            let shiny = ks * (gloss + 2.0) * 0.5 * pow(max(dot(mirror, towards), 0.0), gloss);
            out += tint(albedo) * shiny * facing;
        }
        out *= scene.sun_colour.rgb;
    }
    return out;
}

// where the camera's ray through `pixel` (picture pixels from its top left) starts and its
// way, mm: the twin of View::ray
fn camera_ray(pixel: vec2<f32>) -> array<vec3<f32>, 2> {
    let size = vec2<f32>(f32(scene.image.x), f32(scene.image.y));
    let shorter = min(size.x, size.y) / 2.0;
    let u = (pixel.x - size.x / 2.0) / shorter * scene.right.w - scene.up.w;
    let v = (size.y / 2.0 - pixel.y) / shorter * scene.right.w - scene.forward.w;
    let on_plane = scene.middle.xyz + scene.right.xyz * u + scene.up.xyz * v;
    var out: array<vec3<f32>, 2>;
    if scene.middle.w > 0.0 {
        let eye = scene.middle.xyz - scene.forward.xyz * scene.middle.w;
        out[0] = eye;
        out[1] = normalize(on_plane - eye);
    } else {
        out[0] = on_plane - scene.forward.xyz * 2.0 * scene.sun_colour.w;
        out[1] = scene.forward.xyz;
    }
    return out;
}

// what the ray from `origin` along `d` (mm) meets: the hit, and the point in cells
struct Seen {
    hit: Hit,
    p: vec3<f32>,
    n: vec3<f32>,
    albedo: vec3<f32>,
    // how far, mm
    depth: f32,
};

fn see(origin: vec3<f32>, d: vec3<f32>) -> Seen {
    var seen: Seen;
    let cell = scene.heights.z;
    let o = origin / cell;
    seen.hit = march(o, d);
    seen.depth = NOTHING;
    if seen.hit.found {
        seen.p = o + d * seen.hit.t;
        seen.n = normal_at(seen.hit, seen.p);
        seen.albedo = albedo_at(seen.hit.column, seen.hit.row, seen.p * cell, seen.n);
        seen.depth = seen.hit.t * cell;
    }
    return seen;
}

// one sample of the light coming back along the ray: its colour, and 1 if it met material
fn sample(origin: vec3<f32>, d: vec3<f32>, state: ptr<function, u32>) -> vec4<f32> {
    let first = see(origin, d);
    var out = vec4<f32>(0.0);
    if first.hit.found {
        let n = first.n;
        let back = -d;
        var colour = direct(first.p, n, back, first.albedo, state);
        // one bounce: a shiny reflection, or light scattered off a matt surface
        var way = cosine_weighted(n, state);
        var carried = first.albedo;
        if random(state) < scene.shine.x {
            way = glossy(reflect(d, n), state);
            carried = tint(first.albedo);
        }
        if dot(way, n) > 0.0 {
            let cell = scene.heights.z;
            let second = see((first.p + n * LIFT) * cell, way);
            if second.hit.found {
                // the light on what the bounce met: the sun, and the sky as it sees it
                let ambient = mix(scene.horizon.rgb, scene.zenith.rgb, 0.5)
                    * (0.5 + 0.5 * second.n.z) * 0.5;
                colour += carried
                    * (direct(second.p, second.n, -way, second.albedo, state) + second.albedo * ambient);
            } else {
                colour += carried * sky(way);
            }
        }
        out = vec4<f32>(min(colour, vec3<f32>(BRIGHTEST)), 1.0);
    }
    return out;
}

fn brightness(c: vec3<f32>) -> f32 {
    let l = max(dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0);
    return l / (1.0 + l);
}

@compute @workgroup_size(8, 8)
fn trace(@builtin(global_invocation_id) id: vec3<u32>) {
    let w = scene.batch.x;
    let h = scene.batch.y;
    if id.x >= w || id.y >= h {
        return;
    }
    let i = id.y * w + id.x;
    let pixel = vec2<u32>(scene.image.z + id.x, scene.image.w + id.y);
    if scene.batch.z == 0u {
        // a fresh tile: what the pixel's middle ray meets guides the clean-up
        let ray = camera_ray(vec2<f32>(pixel) + vec2<f32>(0.5));
        let middle = see(ray[0], ray[1]);
        surface[2u * i] = vec4<f32>(middle.n, middle.depth);
        surface[2u * i + 1u] = vec4<f32>(middle.albedo, select(0.0, 1.0, middle.hit.found));
        light[i] = vec4<f32>(0.0);
        moments[i] = vec2<f32>(0.0);
    }
    var sum = light[i];
    var m = moments[i];
    for (var s = 0u; s < MOST_A_BATCH; s++) {
        if s >= scene.batch.w {
            break;
        }
        let seed = u32(scene.heights.w);
        var state = pcg(pixel.x + pcg(pixel.y * 65537u + pcg(scene.batch.z + s + seed * 7919u)));
        let jitter = vec2<f32>(random(&state), random(&state));
        let ray = camera_ray(vec2<f32>(pixel) + jitter);
        let one = sample(ray[0], ray[1], &state);
        sum += one;
        let b = brightness(one.rgb);
        m += vec2<f32>(b, b * b);
    }
    light[i] = sum;
    moments[i] = m;
}

var<workgroup> parts: array<vec2<f32>, 256>;

// each workgroup's pixels' grain (the variance of their mean brightness) summed, with how
// many of them show material: the warm-up's measure, the twin of warm_up::grain
@compute @workgroup_size(256)
fn measure(
    @builtin(global_invocation_id) id: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
    @builtin(workgroup_id) group: vec3<u32>,
) {
    let count = scene.batch.x * scene.batch.y;
    let n = f32(scene.batch.z + scene.batch.w);
    var part = vec2<f32>(0.0);
    if id.x < count && light[id.x].w > 0.0 {
        let mean = moments[id.x].x / n;
        let spread = max(moments[id.x].y / n - mean * mean, 0.0);
        part = vec2<f32>(spread / max(n - 1.0, 1.0), 1.0);
    }
    parts[local] = part;
    workgroupBarrier();
    for (var s = 128u; s > 0u; s >>= 1u) {
        if local < s {
            parts[local] += parts[local + s];
        }
        workgroupBarrier();
    }
    if local == 0u {
        sums[group.x] = parts[0];
    }
}

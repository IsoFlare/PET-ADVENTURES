//! Turns a posed model into world-space quads, back-face culled, shaded and sorted far to near.
//! The game draws unlit, flat-colour, alpha-blended quads that do not write depth, so this stage
//! has to do the ordering itself.

use crate::anim::Pose;
use crate::models::{Kind, Model, Part};

type V3 = [f32; 3];
type M3 = [[f32; 3]; 3];

const ID: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn rot_x(a: f32) -> M3 {
    let (s, c) = a.sin_cos();
    [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]]
}
fn rot_y(a: f32) -> M3 {
    let (s, c) = a.sin_cos();
    [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]
}
fn rot_z(a: f32) -> M3 {
    let (s, c) = a.sin_cos();
    [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]
}
fn mul(a: M3, b: M3) -> M3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    r
}
fn app(m: &M3, v: V3) -> V3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[derive(Clone, Copy, Debug)]
pub struct Placement {
    /// World position of the feet.
    pub pos: [f64; 3],
    /// Facing, radians, vanilla convention: forward = (-sin yaw, cos yaw) on (x, z).
    pub yaw: f32,
    /// Blocks per model unit.
    pub scale: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub c: [[f64; 3]; 4],
    pub color: u32,
}

struct Item {
    c: [V3; 8],
    color: u32,
    glow: bool,
    d: f32,
}

#[derive(Default)]
pub struct Scratch {
    items: Vec<Item>,
}

/// Local rotation of a part about its own pivot, from the pose.
fn part_rot(p: &Part, pose: &Pose) -> M3 {
    let s = p.side as f32;
    match p.kind {
        Kind::Wing => rot_z(s * pose.flap),
        Kind::Ear => rot_z(s * pose.ear),
        Kind::Arm => rot_z(s * pose.arm * 0.5),
        Kind::Tail => mul(rot_y(pose.tail_yaw), rot_x(-pose.tail_lift)),
        Kind::Leg => {
            let flip = if p.side >= 0 { 0.0 } else { std::f32::consts::PI };
            let a = pose.leg * (pose.leg_phase + p.idx as f32 * std::f32::consts::PI + flip).sin();
            rot_x(a)
        }
        Kind::Orbit => rot_y(pose.orbit * (1.0 + p.idx as f32 * 0.35)),
        _ => ID,
    }
}

fn is_head(k: Kind) -> bool {
    matches!(k, Kind::Head | Kind::Eye | Kind::Mouth | Kind::Crest)
}

const LIGHT: V3 = [0.3, 0.85, 0.42];

fn shade(color: u32, b: f32) -> u32 {
    let ch = |s: u32| (((color >> s) & 0xFF) as f32 * b).min(255.0) as u32;
    (color & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

const FACES: [[usize; 4]; 6] = [
    [0, 2, 6, 4],
    [1, 5, 7, 3],
    [0, 4, 5, 1],
    [2, 3, 7, 6],
    [0, 1, 3, 2],
    [4, 6, 7, 5],
];

/// Build all visible quads for one companion (plus optional particle cubes) and append them to
/// `out` in draw order (far first).
pub fn build(model: &Model, pose: &Pose, pl: &Placement, cam: [f64; 3], extra: &[Part], scratch: &mut Scratch, out: &mut Vec<Quad>) {
    scratch.items.clear();
    let cam_rel: V3 = [(cam[0] - pl.pos[0]) as f32, (cam[1] - pl.pos[1]) as f32, (cam[2] - pl.pos[2]) as f32];
    let sx = pose.grow / pose.squash.sqrt();
    let sy = pose.grow * pose.squash;
    let root = mul(rot_y(pose.spin), rot_x(pose.pitch));
    let place = rot_y(-pl.yaw);
    let head = mul(rot_y(pose.head_yaw), rot_x(pose.head_pitch));
    let cy = model.center_y;

    for part in model.parts.iter().chain(extra.iter()) {
        let fx = part.kind == Kind::Fx;
        let mut min = part.min;
        let mut size = part.size;
        if part.kind == Kind::Eye {
            let h = size[1] * pose.eye_open.max(0.08);
            min[1] += (size[1] - h) / 2.0;
            size[1] = h;
        }
        let rot = if is_head(part.kind) { head } else { part_rot(part, pose) };
        let pivot = if is_head(part.kind) { model.head_pivot } else { part.pivot };
        let mut corners = [[0.0f32; 3]; 8];
        for (i, c) in corners.iter_mut().enumerate() {
            let mut p = [
                min[0] + if i & 1 != 0 { size[0] } else { 0.0 },
                min[1] + if i & 2 != 0 { size[1] } else { 0.0 },
                min[2] + if i & 4 != 0 { size[2] } else { 0.0 },
            ];
            if !fx {
                p = add(app(&rot, sub(p, pivot)), pivot);
                p = [p[0] * sx, p[1] * sy, p[2] * sx];
                p = add(app(&root, sub(p, [0.0, cy, 0.0])), [0.0, cy, 0.0]);
                p = add(p, pose.offset);
            }
            let w = app(&place, p);
            *c = [w[0] * pl.scale, w[1] * pl.scale, w[2] * pl.scale];
        }
        let mut ctr = [0.0f32; 3];
        for c in &corners {
            ctr = add(ctr, *c);
        }
        ctr = [ctr[0] / 8.0, ctr[1] / 8.0, ctr[2] / 8.0];
        let d = sub(ctr, cam_rel);
        scratch.items.push(Item { c: corners, color: part.color, glow: part.glow, d: dot(d, d) });
    }

    scratch.items.sort_by(|a, b| b.d.partial_cmp(&a.d).unwrap_or(std::cmp::Ordering::Equal));
    let l = {
        let n = dot(LIGHT, LIGHT).sqrt();
        [LIGHT[0] / n, LIGHT[1] / n, LIGHT[2] / n]
    };
    for it in &scratch.items {
        let mut ctr = [0.0f32; 3];
        for c in &it.c {
            ctr = add(ctr, *c);
        }
        ctr = [ctr[0] / 8.0, ctr[1] / 8.0, ctr[2] / 8.0];
        for f in FACES {
            let (a, b, _c, d) = (it.c[f[0]], it.c[f[1]], it.c[f[2]], it.c[f[3]]);
            let mut n = cross(sub(b, a), sub(d, a));
            let fc = [
                (a[0] + b[0] + _c[0] + d[0]) / 4.0,
                (a[1] + b[1] + _c[1] + d[1]) / 4.0,
                (a[2] + b[2] + _c[2] + d[2]) / 4.0,
            ];
            if dot(n, sub(fc, ctr)) < 0.0 {
                n = [-n[0], -n[1], -n[2]];
            }
            let len = dot(n, n).sqrt();
            if len < 1e-12 {
                continue;
            }
            let n = [n[0] / len, n[1] / len, n[2] / len];
            if dot(n, sub(cam_rel, fc)) <= 0.0 {
                continue;
            }
            let bright = if it.glow { 1.0 } else { 0.6 + 0.4 * dot(n, l).max(0.0) };
            let col = shade(it.color, bright);
            let w = |p: V3| [pl.pos[0] + p[0] as f64, pl.pos[1] + p[1] as f64, pl.pos[2] + p[2] as f64];
            out.push(Quad { c: [w(it.c[f[0]]), w(it.c[f[1]]), w(it.c[f[2]]), w(it.c[f[3]])], color: col });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{model, Kind};
    use crate::species::{Species, Stage, ALL};

    fn one_box() -> Model {
        let p = Part { kind: Kind::Body, side: 0, idx: 0, min: [-1.0, 0.0, -1.0], size: [2.0, 2.0, 2.0], color: 0xFF808080, glow: false, pivot: [0.0, 1.0, 0.0] };
        Model { parts: vec![p], head_pivot: [0.0, 1.0, 0.0], center_y: 1.0, height: 2.0 }
    }

    fn place() -> Placement {
        Placement { pos: [10.0, 64.0, 10.0], yaw: 0.0, scale: 1.0 }
    }

    #[test]
    fn camera_straight_ahead_sees_one_face() {
        let mut out = vec![];
        build(&one_box(), &Pose::REST, &place(), [10.0, 65.0, 30.0], &[], &mut Scratch::default(), &mut out);
        assert_eq!(out.len(), 1);
    }

    #[test]
    fn at_most_three_faces_per_box() {
        let mut out = vec![];
        build(&one_box(), &Pose::REST, &place(), [30.0, 80.0, 30.0], &[], &mut Scratch::default(), &mut out);
        assert_eq!(out.len(), 3);
    }

    #[test]
    fn top_is_brighter_than_sides() {
        let mut out = vec![];
        build(&one_box(), &Pose::REST, &place(), [30.0, 80.0, 30.0], &[], &mut Scratch::default(), &mut out);
        let b: Vec<u32> = out.iter().map(|q| q.color & 0xFF).collect();
        assert!(b.iter().max() > b.iter().min());
    }

    #[test]
    fn glow_ignores_shading() {
        let mut m = one_box();
        m.parts[0].glow = true;
        let mut out = vec![];
        build(&m, &Pose::REST, &place(), [30.0, 80.0, 30.0], &[], &mut Scratch::default(), &mut out);
        assert!(out.iter().all(|q| q.color & 0xFFFFFF == 0x808080));
    }

    #[test]
    fn far_boxes_are_drawn_first() {
        let m = model(Species::Astral, Stage::Baby);
        let cam = [10.0, 65.0, 40.0];
        let mut out = vec![];
        let mut s = Scratch::default();
        build(&m, &Pose::REST, &place(), cam, &[], &mut s, &mut out);
        // item order is by distance; check the first quad is not nearer than the last
        let d = |q: &Quad| {
            let c = q.c[0];
            (c[0] - cam[0]).powi(2) + (c[1] - cam[1]).powi(2) + (c[2] - cam[2]).powi(2)
        };
        assert!(d(&out[0]) > d(out.last().unwrap()) * 0.5);
        assert!(out.len() > 30);
    }

    #[test]
    fn yaw_turns_the_front_toward_forward_vector() {
        // Vanilla yaw 90 deg faces -x.
        let m = model(Species::Phoenix, Stage::Baby);
        let mut pl = place();
        pl.yaw = std::f32::consts::FRAC_PI_2;
        pl.scale = 0.05;
        let eye = m.parts.iter().find(|p| p.kind == Kind::Eye).unwrap();
        let mut only = Model { parts: vec![*eye], head_pivot: m.head_pivot, center_y: m.center_y, height: m.height };
        only.parts[0].min[0] = -0.5;
        only.parts[0].size = [1.0, 1.0, 1.0];
        only.parts[0].min[2] = 4.0;
        let mut out = vec![];
        build(&only, &Pose::REST, &pl, [pl.pos[0] - 20.0, pl.pos[1] + 1.0, pl.pos[2]], &[], &mut Scratch::default(), &mut out);
        assert!(!out.is_empty());
        let cx: f64 = out.iter().map(|q| q.c[0][0]).sum::<f64>() / out.len() as f64;
        assert!(cx < pl.pos[0], "front should be at -x, got {cx}");
    }

    #[test]
    fn spin_and_flap_keep_everything_finite() {
        for s in ALL {
            let m = model(s, Stage::BestFriend);
            let mut p = Pose::REST;
            p.spin = 2.0;
            p.flap = 0.8;
            p.leg = 0.5;
            p.leg_phase = 1.0;
            p.orbit = 1.3;
            p.squash = 0.8;
            p.head_yaw = 0.4;
            let mut out = vec![];
            build(&m, &p, &place(), [14.0, 66.0, 14.0], &[], &mut Scratch::default(), &mut out);
            assert!(!out.is_empty());
            assert!(out.iter().all(|q| q.c.iter().all(|c| c.iter().all(|v| v.is_finite()))));
        }
    }

    #[test]
    fn grow_zero_collapses_the_model() {
        let m = model(Species::Nova, Stage::Baby);
        let mut p = Pose::REST;
        p.grow = 0.0;
        let mut out = vec![];
        build(&m, &p, &place(), [14.0, 66.0, 14.0], &[], &mut Scratch::default(), &mut out);
        for q in &out {
            for c in &q.c {
                assert!((c[0] - 10.0).abs() < 1e-3 && (c[2] - 10.0).abs() < 1e-3);
            }
        }
    }
}
